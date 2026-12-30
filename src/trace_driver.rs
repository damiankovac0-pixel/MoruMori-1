//! What stands behind `trace.rs` with the feature `trace`, and the program that uses it. It knows of
//! the search only what datagen knows: `workers`, `clear`, `iterate`, the table and the keys.
use super::{Look, Why};
use crate::position::Position;
use crate::search::{self, Limits, Shared, Worker};
use crate::types::Move;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::FromRawFd;
use std::sync::atomic::Ordering::Relaxed;

const PLY: i32 = 1024;
const WHYS: usize = 40;
/// Plies left, 0 (quiescence) to 40.
const DEEP: usize = 41;
/// Places of a move: 1 to 40.
const PLACES: usize = 41;

fn bucket(left: i32) -> usize {
    ((left + PLY / 2) / PLY).clamp(0, DEEP as i32 - 1) as usize
}
fn name(why: u8) -> String {
    if why == LATE { return "Late".into() } else if why == SHORT { return "NodeShort".into() }
    // SAFETY: only values of the enum are ever stored.
    format!("{:?}", unsafe { std::mem::transmute::<u8, Why>(why) })
}
/// Two reasons that no exit gives: a look too short, a node made shorter.
const LATE: u8 = 200;
const SHORT: u8 = 201;

fn of_quiescence(why: u8) -> bool {
    (Why::QsHash as u8..=Why::Qs1 as u8).contains(&why)
}
fn hashes(why: u8) -> bool {
    [Why::HashHigh, Why::HashLow, Why::QsHash].iter().any(|&w| w as u8 == why)
}
/// What a veto speaks of: a move, or of the node its exits, the table's word, the rest of the quiets, its depth.
fn code(mv: Move, why: u8) -> u64 {
    if !mv.is_none() {
        mv.0 as u64
    } else if why == SHORT {
        0x1_0003
    } else if why == Why::Rest as u8 {
        0x1_0002
    } else if hashes(why) {
        0x1_0001
    } else {
        0x1_0000
    }
}
fn mix(hash: u64, code: u64) -> u64 {
    (hash ^ code.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xD6E8_FEB8_6659_FD93)
}

#[derive(Clone, Copy, Default)]
struct Said {
    key: u64,
    search: u32,
    mv: u16,
    /// A `Why`, or `LATE` for a look; then the numbers of the look.
    why: u8,
    looked: bool,
    again: bool,
    passed: bool,
    number: u8,
    ply: u8,
    full: i32,
    given: i32,
}
#[derive(Clone, Copy, Default)]
struct Told {
    key: u64,
    search: u32,
    /// The last exit before the moves, and whether it came after the last end.
    exit: Option<u8>,
    exit_last: bool,
    exit_left: i32,
    ended: bool,
    rest: bool,
    best: Move,
    score: i32,
    beta: i32,
    asked: i32,
    left: i32,
    ply: u8,
}

#[derive(Clone, Copy, Default)]
struct Looks {
    n: u64,
    full: i64,
    given: i64,
    passed: u64,
    nodes: u64,
    lost: u64,
}

struct State {
    on: bool,
    counting: bool,
    /// The search is stopped at so many nodes: what comes then is no answer.
    limit: u64,
    search: u32,
    said: Vec<Said>,
    told: Vec<Told>,
    vetoes: Vec<u64>,
    sieve: [u64; 64],
    since: [u64; 260],
    exits: [[u64; DEEP]; WHYS],
    noted: [[u64; DEEP]; WHYS],
    entered: [[u64; DEEP]; 2],
    shorter: [u64; DEEP],
    looks: [[Looks; DEEP]; 4],
    places: Vec<[Looks; DEEP]>,
    /// By reason and depth: how many came by, and those drawn by lot.
    lots: Vec<[(u64, Vec<String>); DEEP]>,
    per_lot: usize,
    dice: u64,
}
static mut STATE: Option<Box<State>> = None;

#[inline(always)]
#[allow(static_mut_refs)]
fn state() -> Option<&'static mut State> {
    // SAFETY: the one searching thread of this program is the only one that asks.
    unsafe { STATE.as_deref_mut().filter(|s| s.on) }
}
#[allow(static_mut_refs)]
fn all() -> &'static mut State {
    // SAFETY: as above.
    unsafe { STATE.as_deref_mut().expect("the driver has begun") }
}

impl State {
    fn new(size: usize, per_lot: usize) -> State {
        State {
            on: false,
            counting: false,
            limit: u64::MAX,
            search: 0,
            said: vec![Said::default(); size],
            told: vec![Told::default(); size / 2],
            vetoes: Vec::new(),
            sieve: [0; 64],
            since: [0; 260],
            exits: [[0; DEEP]; WHYS],
            noted: [[0; DEEP]; WHYS],
            entered: [[0; DEEP]; 2],
            shorter: [0; DEEP],
            looks: [[Looks::default(); DEEP]; 4],
            places: vec![[Looks::default(); DEEP]; PLACES],
            lots: (0..WHYS + 1).map(|_| std::array::from_fn(|_| (0, Vec::new()))).collect(),
            per_lot,
            dice: 0x9E37_79B9_7F4A_7C15,
        }
    }
    fn roll(&mut self) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        self.dice.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }
    fn vetoed(&self, key: u64) -> bool {
        self.sieve[(key >> 58) as usize] >> (key >> 52 & 63) & 1 != 0 && self.vetoes.contains(&key)
    }
    fn forbid(&mut self, vetoes: &[u64]) {
        self.vetoes = vetoes.to_vec();
        self.sieve = [0; 64];
        for key in vetoes {
            self.sieve[(key >> 58) as usize] |= 1 << (key >> 52 & 63);
        }
    }
    fn said(&mut self, hash: u64, mv: Move) -> &mut Said {
        let key = mix(hash, mv.0 as u64);
        let (search, i) = (self.search, (key >> 24) as usize & (self.said.len() - 1));
        let x = &mut self.said[i];
        if x.key != key || x.search != search {
            *x = Said { key, search, mv: mv.0, ..Said::default() };
        }
        x
    }
    fn told(&mut self, hash: u64) -> &mut Told {
        let (search, i) = (self.search, (hash >> 24) as usize & (self.told.len() - 1));
        let x = &mut self.told[i];
        if x.key != hash || x.search != search {
            *x = Told { key: hash, search, ..Told::default() };
        }
        x
    }
    fn find_said(&self, hash: u64, mv: Move) -> Option<Said> {
        let key = mix(hash, mv.0 as u64);
        let x = self.said[(key >> 24) as usize & (self.said.len() - 1)];
        (x.key == key && x.search == self.search).then_some(x)
    }
    fn find_told(&self, hash: u64) -> Option<Told> {
        let x = self.told[(hash >> 24) as usize & (self.told.len() - 1)];
        (x.key == hash && x.search == self.search).then_some(x)
    }
    /// One of the decisions of this kind goes into the lot, all with the same chance.
    fn draw(&mut self, why: usize, left: i32, bar: i32, pos: &Position, mv: Move, given: i32) {
        if self.per_lot == 0 || bar.abs() > 1000 {
            return;
        }
        self.lots[why][bucket(left)].0 += 1;
        let (n, have) = (self.lots[why][bucket(left)].0, self.lots[why][bucket(left)].1.len());
        let at = if have < self.per_lot { have } else { (self.roll() % n) as usize };
        if at < self.per_lot {
            let text = format!("{left}\t{given}\t{bar}\t{}\t{}", if mv.is_none() { "-".into() } else { mv.to_uci() }, pos.fen());
            let lot = &mut self.lots[why][bucket(left)].1;
            if at < lot.len() { lot[at] = text } else { lot.push(text) }
        }
    }
}

#[derive(Clone, Copy)]
pub struct At<'a> {
    pos: &'a Position,
    ply: usize,
    beta: i32,
    asked: i32,
    testing: bool,
}

pub fn enter(pos: &Position, ply: usize, _alpha: i32, beta: i32, left: i32, testing: bool, nodes: u64) -> At<'_> {
    if let Some(s) = state() {
        s.since[ply.min(259)] = nodes;
        if s.counting {
            s.entered[testing as usize][bucket(left)] += 1;
        }
    }
    At { pos, ply, beta, asked: left, testing }
}

impl At<'_> {
    /// May the move, or the node, be given up for this?
    pub fn gives_up(&self, mv: Move, why: Why, left: i32, bar: i32) -> bool {
        let Some(s) = state() else { return true };
        let w = why as u8;
        if !self.testing && !s.vetoes.is_empty() && s.vetoed(mix(self.pos.hash, code(mv, w))) {
            return false;
        }
        if s.counting {
            s.exits[w as usize][bucket(left)] += 1;
            if !self.testing && why != Why::Rest {
                s.draw(w as usize, left, bar, self.pos, mv, 0);
            }
        }
        if self.testing {
            return true;
        }
        let ply = self.ply.min(255) as u8;
        if !mv.is_none() {
            let x = s.said(self.pos.hash, mv);
            (x.why, x.looked, x.full, x.given, x.ply) = (w, false, left - PLY, 0, ply);
        } else if why == Why::Rest {
            s.told(self.pos.hash).rest = true;
        } else {
            let asked = self.asked;
            let x = s.told(self.pos.hash);
            (x.exit, x.exit_last, x.exit_left, x.ply) = (Some(w), true, left, ply);
            if !x.ended {
                (x.asked, x.left) = (asked, left);
            }
        }
        true
    }
    /// The depth of a look, or of the node: `given`, or `full` where the driver forbids less.
    pub fn shorter(&self, mv: Move, full: i32, given: i32) -> i32 {
        let Some(s) = state() else { return given };
        if given >= full {
            return given;
        }
        if !self.testing && !s.vetoes.is_empty() && s.vetoed(mix(self.pos.hash, code(mv, if mv.is_none() { SHORT } else { LATE }))) {
            return full;
        }
        if s.counting && mv.is_none() {
            s.shorter[bucket(full)] += 1;
        }
        given
    }
    #[allow(clippy::too_many_arguments)]
    pub fn looked(&self, look: Look, mv: Move, number: usize, full: i32, given: i32, alpha: i32, score: i32, nodes: u64) {
        let Some(s) = state() else { return };
        let spent = nodes - s.since[self.ply.min(259)];
        s.since[self.ply.min(259)] = nodes;
        if nodes >= s.limit {
            return;
        }
        let passed = score > alpha;
        if s.counting {
            let deep = bucket(full + PLY);
            let add = |x: &mut Looks| {
                x.n += 1;
                x.full += full as i64;
                x.given += given as i64;
                x.passed += passed as u64;
                x.nodes += spent;
                x.lost += if passed { 0 } else { spent };
            };
            add(&mut s.looks[look as usize][deep]);
            if look != Look::Again && look != Look::Open {
                add(&mut s.places[number.clamp(1, PLACES - 1)][deep]);
            }
            if !passed && given < full && !self.testing {
                s.draw(WHYS, full + PLY, alpha, self.pos, mv, given);
            }
        }
        if self.testing {
            return;
        }
        let x = s.said(self.pos.hash, mv);
        (x.why, x.looked, x.again, x.passed, x.full, x.given) = (LATE, true, look == Look::Again, passed, full, given);
        (x.number, x.ply) = (number.min(255) as u8, self.ply.min(255) as u8);
    }
    pub fn note(&self, why: Why, left: i32, nodes: u64) {
        let Some(s) = state() else { return };
        let spent = nodes - s.since[self.ply.min(259)];
        s.since[self.ply.min(259)] = nodes;
        if s.counting {
            s.exits[why as usize][bucket(left)] += 1;
            s.noted[why as usize][bucket(left)] += spent;
        }
    }
    pub fn ended(&self, best: Move, score: i32, left: i32) {
        let Some(s) = state() else { return };
        if self.testing {
            return;
        }
        let (beta, asked, ply) = (self.beta, self.asked, self.ply.min(255) as u8);
        let x = s.told(self.pos.hash);
        (x.ended, x.exit_last, x.best, x.score, x.beta, x.asked, x.left, x.ply) = (true, false, best, score, beta, asked, left, ply);
    }
}

// ----- The judge: any own engine over UCI -----

struct Judge {
    to: std::process::ChildStdin,
    from: BufReader<std::process::ChildStdout>,
    known: HashMap<u64, (Move, i32)>,
}

impl Judge {
    fn new(engine: &str, hash: &str) -> Judge {
        let mut child = std::process::Command::new(engine)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("the judge starts");
        let mut j = Judge { to: child.stdin.take().unwrap(), from: BufReader::new(child.stdout.take().unwrap()), known: HashMap::new() };
        j.say(&format!("setoption name Hash value {hash}\nucinewgame"));
        j
    }
    fn say(&mut self, text: &str) {
        self.to.write_all(format!("{text}\n").as_bytes()).unwrap();
    }
    /// Best move and score of the position these moves lead to.
    fn ask(&mut self, root: &str, path: &[Move], nodes: u64) -> (String, i32) {
        let moves: Vec<String> = path.iter().map(|m| m.to_uci()).collect();
        self.say(&format!("position fen {root} moves {}\ngo nodes {nodes}", moves.join(" ")));
        let (mut score, mut line) = (0, String::new());
        loop {
            line.clear();
            assert!(self.from.read_line(&mut line).unwrap() > 0, "the judge is gone");
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.first() == Some(&"bestmove") {
                return (t[1].to_string(), score);
            }
            if let Some(i) = t.iter().position(|&x| x == "score") {
                let bound = matches!(t.get(i + 3), Some(&"lowerbound" | &"upperbound"));
                let v: i32 = t[i + 2].parse().unwrap();
                if !bound {
                    score = if t[i + 1] == "cp" { v } else { (32000 - 2 * v.abs()) * v.signum() };
                }
            }
        }
    }
    /// The same as a move, remembered for the later rounds of one root.
    fn best(&mut self, root: &str, path: &[Move], pos: &Position, nodes: u64) -> (Move, i32, bool) {
        let key = path.iter().fold(pos.hash, |k, m| mix(k, m.0 as u64));
        if let Some(&(m, v)) = self.known.get(&key) {
            return (m, v, false);
        }
        let (m, v) = self.ask(root, path, nodes);
        let m = pos.parse_move(&m).unwrap_or(Move::NONE);
        self.known.insert(key, (m, v));
        (m, v, true)
    }
}

// ----- One search again, with some decisions forbidden -----

unsafe extern "C" {
    fn fork() -> i32;
    fn pipe(fds: *mut i32) -> i32;
    fn close(fd: i32) -> i32;
    fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    fn _exit(code: i32) -> !;
}

#[derive(Clone, Debug)]
struct Fault {
    /// What to forbid: the decision, and for a move that never came the end of the list.
    keys: Vec<u64>,
    /// The same kind of decision somewhere else in the same search.
    sham: Vec<u64>,
    why: u8,
    text: String,
}

struct Case<'a> {
    fen: &'a str,
    root: Position,
    nodes: u64,
    look: u64,
    right: Move,
    /// What the judge says the right move is worth, and what the moves played so far are.
    worth: i32,
    other: HashMap<u16, i32>,
}

struct Played {
    best: Move,
    score: i32,
    end: String,
    faults: Vec<Fault>,
    judged: Vec<(u64, Move, i32)>,
}

fn think(w: &mut Worker, pos: &Position, nodes: u64, log: bool) -> search::SearchResult {
    w.sh.tt.new_search();
    w.sh.stop.store(false, Relaxed);
    w.keys.clear();
    all().search += 1;
    all().limit = nodes;
    all().on = log;
    let r = w.iterate(pos, &Limits { nodes: Some(nodes), silent: true, ..Limits::default() });
    all().on = false;
    r
}

/// Play the search in a copy of this process. Where a wrong move comes out, the copy follows it down.
fn replay(w: &mut Worker, judge: &mut Judge, case: &Case, vetoes: &[u64], walk: bool) -> Played {
    let mut fds = [0i32; 2];
    // SAFETY: plain system calls; the copy never returns from here.
    unsafe {
        assert_eq!(pipe(fds.as_mut_ptr()), 0);
        let pid = fork();
        assert!(pid >= 0, "no copy");
        if pid == 0 {
            close(fds[0]);
            all().counting = false;
            all().forbid(vetoes);
            let r = think(w, &case.root, case.nodes, true);
            let mut out = format!("{}\t{}\n", r.best.0, r.score);
            if walk {
                out += &follow(judge, case, r.best, r.score, r.depth);
            }
            std::fs::File::from_raw_fd(fds[1]).write_all(out.as_bytes()).unwrap();
            _exit(0);
        }
        close(fds[1]);
        let mut text = String::new();
        std::fs::File::from_raw_fd(fds[0]).read_to_string(&mut text).unwrap();
        waitpid(pid, std::ptr::null_mut(), 0);
        let mut lines = text.lines();
        let head = lines.next().expect("the copy has answered");
        let (m, v) = head.split_once('\t').unwrap();
        let mut p = Played { best: Move(m.parse().unwrap()), score: v.parse().unwrap(), end: String::new(), faults: Vec::new(), judged: Vec::new() };
        for l in lines {
            let t: Vec<&str> = l.splitn(5, '\t').collect();
            let keys = |s: &str| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
            match t[0] {
                "F" => p.faults.push(Fault { why: t[1].parse().unwrap(), keys: keys(t[2]), sham: keys(t[3]), text: t[4].into() }),
                "J" => p.judged.push((t[1].parse().unwrap(), Move(t[2].parse().unwrap()), t[3].parse().unwrap())),
                _ => p.end = l.into(),
            }
        }
        p
    }
}

/// The same kind of decision at about the same depth, at a place drawn by lot.
fn elsewhere(why: u8, mv: bool, left: i32) -> Vec<u64> {
    let s = all();
    for _ in 0..60_000 {
        let i = s.roll() as usize;
        if mv {
            let x = s.said[i & (s.said.len() - 1)];
            let short = x.looked && x.given < x.full && !x.passed;
            if x.search == s.search && (x.why == why && (why != LATE || short)) && (x.full + PLY - left).abs() <= PLY {
                return vec![x.key];
            }
        } else {
            let x = s.told[i & (s.told.len() - 1)];
            let same = match why {
                SHORT => x.ended && x.left < x.asked && (x.asked - left).abs() <= PLY,
                w if w == Why::Rest as u8 => x.rest && (x.left - left).abs() <= PLY,
                w => x.exit == Some(w) && (x.exit_left - left).abs() <= PLY,
            };
            if x.search == s.search && same {
                return vec![mix(x.key, code(Move::NONE, why))];
            }
        }
    }
    Vec::new()
}

/// Down the line that speaks for the wrong move: at our nodes the judge's move, at the opponent's the one
/// the short search believed in. Everything that stood in the way is written down.
fn follow(judge: &mut Judge, case: &Case, best: Move, score: i32, depth: i32) -> String {
    let mut out = String::new();
    if best == case.right {
        return "right".into();
    }
    let worth = case.other.get(&best.0).copied();
    // The right move is held for less than it is worth, the one played for more, or both.
    let under = case.worth > score;
    let over = worth.is_none_or(|v| v < score);
    let mut ends = Vec::new();
    for (on, path, a) in [(under, vec![], score), (over, vec![best], 3 - score)] {
        if on {
            let kind = if path.is_empty() { "under" } else { "over" };
            let end = down(judge, case, path, a, depth, kind, &mut out);
            ends.push(format!("{kind}:{end}"));
        }
    }
    out + &format!("E\t{}", ends.join(" "))
}

fn down(judge: &mut Judge, case: &Case, mut path: Vec<Move>, a: i32, depth: i32, kind: &str, out: &mut String) -> &'static str {
    let mut forced = path.is_empty().then_some(case.right);
    let mut trail = String::new();
    let mut fault = |why: u8, mvs: &[(u64, Move, u8)], left: i32, extra: String, pos: &Position, path: &[Move], trail: &str| {
        let keys: Vec<String> = mvs.iter().map(|&(h, m, w)| mix(h, code(m, w)).to_string()).collect();
        let mv = mvs[0].1;
        let sham: Vec<String> = elsewhere(why, !mv.is_none(), left).iter().map(u64::to_string).collect();
        *out += &format!(
            "F\t{why}\t{}\t{}\t{kind}\t{}\t{}\t{}\t{extra}\t{}\t{}\t{trail}\n",
            keys.join(","), sham.join(","), name(why), path.len(), left, if mv.is_none() { "-".into() } else { mv.to_uci() }, pos.fen()
        );
    };
    let mut judged = String::new();
    let end = loop {
        if path.len() > 24 {
            break "long";
        }
        // ----- Ours: the judge knows a move that is worth more than `a` -----
        let mut pos = case.root;
        path.iter().for_each(|&m| pos.make(m));
        if pos.legal_moves().len == 0 || pos.halfmove >= 90 {
            break "over";
        }
        let node = all().find_told(pos.hash);
        let mv = match forced.take() {
            Some(m) => m,
            None => {
                let (m, v, new) = judge.best(case.fen, &path, &pos, case.look);
                if new {
                    let key = path.iter().fold(pos.hash, |k, m| mix(k, m.0 as u64));
                    judged += &format!("J\t{key}\t{}\t{v}\n", m.0);
                }
                if m.is_none() || v <= a {
                    break "unsure";
                }
                m
            }
        };
        let left = node.map_or(if path.is_empty() { depth * PLY } else { 0 }, |n| n.left);
        let was_short = |n: Told| n.ended && n.asked - n.left >= PLY / 2;
        if let Some(n) = node.filter(|&n| was_short(n)) {
            fault(SHORT, &[(pos.hash, Move::NONE, SHORT)], n.asked, format!("{}", n.asked - n.left), &pos, &path, &trail);
        }
        trail += &format!(" {}[{:.1}", mv.to_uci(), left as f32 / PLY as f32);
        match all().find_said(pos.hash, mv) {
            Some(x) if !x.looked => {
                trail += &format!(" {}]", name(x.why));
                fault(x.why, &[(pos.hash, mv, x.why)], x.full + PLY, String::new(), &pos, &path, &trail);
                if of_quiescence(x.why) {
                    break "leaf";
                }
                break "left out";
            }
            Some(x) => {
                trail += &format!(" n{} {:.1}of{:.1}{}]", x.number, x.given as f32 / PLY as f32, x.full as f32 / PLY as f32, if x.again { " again" } else { "" });
                if x.given < x.full {
                    fault(LATE, &[(pos.hash, mv, LATE)], x.full + PLY, format!("n{} -{}{}", x.number, x.full - x.given, if x.again { " again" } else { "" }), &pos, &path, &trail);
                }
            }
            None => {
                trail += "]";
                let Some(n) = node else { break "not seen" };
                if n.exit_last && let Some(w) = n.exit {
                    // Given up as worth no more than `a`; else it was worth enough, and the fault lies higher.
                    if [Why::HashLow, Why::Razor, Why::Low1, Why::QsHash].iter().any(|&x| x as u8 == w) && !(n.ended && hashes(w)) {
                        fault(w, &[(pos.hash, Move::NONE, w)], n.exit_left, String::new(), &pos, &path, &trail);
                        break "node low";
                    }
                    if !n.ended {
                        break "was high";
                    }
                }
                if n.left <= 0 {
                    break "leaf";
                }
                if n.rest {
                    let w = Why::Rest as u8;
                    fault(w, &[(pos.hash, Move::NONE, w), (pos.hash, mv, w)], n.left, String::new(), &pos, &path, &trail);
                    break "list ended";
                }
                break if n.score >= n.beta { "was high" } else { "not tried" };
            }
        }
        path.push(mv);
        // ----- Theirs: what made the short search believe that it is worth less -----
        pos.make(mv);
        let Some(n) = all().find_told(pos.hash) else { break if pos.legal_moves().len == 0 { "over" } else { "rule" } };
        if was_short(n) {
            fault(SHORT, &[(pos.hash, Move::NONE, SHORT)], n.asked, format!("{}", n.asked - n.left), &pos, &path, &trail);
        }
        if n.exit_last && let Some(w) = n.exit {
            if !(hashes(w) && n.ended && !n.best.is_none()) {
                trail += &format!(" ({} {:.1})", name(w), n.exit_left as f32 / PLY as f32);
                if w == Why::QsPat as u8 {
                    break "pat";
                }
                fault(w, &[(pos.hash, Move::NONE, w)], n.exit_left, String::new(), &pos, &path, &trail);
                break "node high";
            }
        }
        if n.best.is_none() || n.score < n.beta || !pos.is_pseudo_legal(n.best) || !pos.is_legal(n.best) {
            break if n.left <= 0 { "leaf" } else { "mixed" };
        }
        trail += &format!(" ({}{})", n.best.to_uci(), if n.exit_last { " H" } else { "" });
        path.push(n.best);
    };
    *out += &judged;
    end
}

// ----- The program -----

/// trace STRETCHES FROM TO PHASES NODES HASH JUDGE VERDICTS JUDGEHASH LOOK ROUNDS LOTS
/// STRETCHES: a line a stretch of one game, a number and then positions, tabs between. PHASES: those looked at (3,5,7,9);
/// the ones before them warm the tables. VERDICTS: position, best move, score, depth of the judge's long search; what is
/// missing there is asked. LOOK: nodes of the judge below the root. LOTS: decisions kept by lot for each reason and depth.
pub fn run(a: &[String]) {
    let a = a.to_vec();
    std::thread::Builder::new().stack_size(256 << 20).spawn(move || inner(&a)).unwrap().join().unwrap();
}

#[allow(static_mut_refs)]
fn inner(a: &[String]) {
    let number = |i: usize| a[i].parse::<u64>().unwrap();
    let phases: Vec<usize> = a[3].split(',').map(|x| x.parse().unwrap()).collect();
    let (nodes, look, rounds) = (number(4), number(9), number(10));
    // SAFETY: before any search.
    unsafe { STATE = Some(Box::new(State::new((nodes as usize * 8).next_power_of_two().min(1 << 22), number(11) as usize))) };
    let mut verdicts: HashMap<String, (String, i32)> = HashMap::new();
    for l in std::fs::read_to_string(&a[7]).unwrap_or_default().lines() {
        let t: Vec<&str> = l.split('\t').collect();
        verdicts.insert(t[0].into(), (t[1].into(), t[2].parse().unwrap()));
    }
    let mut judge = Judge::new(&a[6], &a[8]);
    let mut crew = search::workers(&Shared::new(number(5) as usize, 1));
    let text = std::fs::read_to_string(&a[0]).unwrap();
    let last = *phases.iter().max().unwrap();
    let mut searched = 0;
    for line in text.lines().skip(number(1) as usize).take((number(2) - number(1)) as usize) {
        let mut parts = line.split('\t');
        let id = parts.next().unwrap();
        crew[0].sh.tt.clear();
        search::clear(&mut crew);
        let w = &mut crew[0];
        for (phase, fen) in parts.enumerate().take(last + 1) {
            let root = Position::read_fen(fen, false).unwrap();
            if rounds > 0 && phases.contains(&phase) && root.legal_moves().len > 1 {
                study(w, &mut judge, &mut verdicts, id, phase, fen, &root, nodes, look, rounds);
            }
            all().counting = phases.contains(&phase);
            all().forbid(&[]);
            let r = think(w, &root, nodes, true);
            if all().counting {
                searched += r.nodes;
            }
            all().counting = false;
        }
    }
    shape(searched);
}

#[allow(clippy::too_many_arguments)]
fn study(w: &mut Worker, judge: &mut Judge, verdicts: &mut HashMap<String, (String, i32)>, id: &str, phase: usize, fen: &str, root: &Position, nodes: u64, look: u64, rounds: u64) {
    let long = nodes * 40;
    judge.known.clear();
    let (right, worth) = verdicts.entry(fen.into()).or_insert_with(|| {
        judge.say("ucinewgame");
        judge.ask(fen, &[], long)
    }).clone();
    let mut case = Case { fen, root: *root, nodes, look, right: root.parse_move(&right).unwrap(), worth, other: HashMap::new() };
    // What a move is worth to the judge, asked once.
    let mut value = |judge: &mut Judge, case: &mut Case, m: Move| -> i32 {
        if m == case.right {
            return case.worth;
        }
        *case.other.entry(m.0).or_insert_with(|| {
            let key = format!("{fen}|{}", m.to_uci());
            verdicts.entry(key).or_insert_with(|| {
                judge.say("ucinewgame");
                (String::new(), -judge.ask(fen, &[m], long / 4).1)
            }).1
        })
    };
    let first = replay(w, judge, &case, &[], false);
    let v = value(judge, &mut case, first.best);
    let gap = worth - v;
    println!("P\t{id}\t{phase}\t{}\t{right}\t{}\t{worth}\t{v}\t{gap}", first.best.to_uci(), first.score);
    if gap < 8 || worth.abs().min(v.abs()) > 700 || first.score.abs() > 3000 {
        return;
    }
    let cured = |judge: &mut Judge, case: &mut Case, p: &Played, value: &mut dyn FnMut(&mut Judge, &mut Case, Move) -> i32| case.worth - value(judge, case, p.best) < 8;
    let (mut faults, mut found, mut sham_found): (Vec<Fault>, u64, u64) = (Vec::new(), 0, 0);
    let mut ends = Vec::new();
    judge.say("ucinewgame");
    for round in 1..=rounds {
        let keys: Vec<u64> = faults.iter().flat_map(|f| f.keys.clone()).collect();
        let p = replay(w, judge, &case, &keys, true);
        for &(k, m, v) in &p.judged {
            judge.known.insert(k, (m, v));
        }
        if round > 1 && cured(judge, &mut case, &p, &mut value) {
            found = round - 1;
            break;
        }
        ends.push(p.end.trim_start_matches("E\t").to_string());
        let before = faults.len();
        for f in p.faults {
            if !faults.iter().any(|g| g.keys == f.keys) {
                faults.push(f);
            }
        }
        if faults.len() == before {
            break;
        }
        let shams: Vec<u64> = faults.iter().flat_map(|f| f.sham.clone()).collect();
        let p = replay(w, judge, &case, &shams, false);
        if sham_found == 0 && cured(judge, &mut case, &p, &mut value) {
            sham_found = round;
        }
    }
    println!("W\t{id}\t{phase}\t{gap}\t{found}\t{sham_found}\t{}\t{}", faults.len(), ends.join(" | "));
    for (i, f) in faults.iter().enumerate() {
        let alone = replay(w, judge, &case, &f.keys, false);
        let alone = cured(judge, &mut case, &alone, &mut value);
        let sham = if f.sham.is_empty() { None } else { Some(replay(w, judge, &case, &f.sham, false)) };
        let sham = sham.map(|p| cured(judge, &mut case, &p, &mut value));
        let needed = (found > 0).then(|| {
            let rest: Vec<u64> = faults.iter().enumerate().filter(|&(j, _)| j != i).flat_map(|(_, g)| g.keys.clone()).collect();
            let p = replay(w, judge, &case, &rest, false);
            !cured(judge, &mut case, &p, &mut value)
        });
        let say = |x: Option<bool>| x.map_or("-".to_string(), |x| (x as u8).to_string());
        println!("F\t{id}\t{phase}\t{gap}\t{}\t{}\t{}\t{}", alone as u8, say(sham), say(needed), f.text);
    }
}

/// What the plain searches did, for the table of the draft's shape.
fn shape(searched: u64) {
    let s = all();
    println!("N\t{searched}");
    for deep in 0..DEEP {
        if s.entered[0][deep] + s.entered[1][deep] > 0 {
            println!("SE\t{deep}\t{}\t{}\t{}", s.entered[0][deep], s.entered[1][deep], s.shorter[deep]);
        }
        for why in 0..WHYS {
            if s.exits[why][deep] > 0 {
                println!("SX\t{deep}\t{}\t{}\t{}", name(why as u8), s.exits[why][deep], s.noted[why][deep]);
            }
        }
        for (look, x) in ["First", "Late", "Again", "Open"].iter().zip(s.looks.iter().map(|r| r[deep])) {
            if x.n > 0 {
                println!("SL\t{deep}\t{look}\t{}\t{}\t{}\t{}\t{}\t{}", x.n, x.full, x.given, x.passed, x.nodes, x.lost);
            }
        }
        for place in 1..PLACES {
            let x = s.places[place][deep];
            if x.n > 0 {
                println!("SP\t{deep}\t{place}\t{}\t{}\t{}\t{}\t{}\t{}", x.n, x.full, x.given, x.passed, x.nodes, x.lost);
            }
        }
        for why in 0..=WHYS {
            let why_name = if why == WHYS { "Late".into() } else { name(why as u8) };
            for l in &s.lots[why][deep].1 {
                println!("L\t{why_name}\t{deep}\t{}\t{l}", s.lots[why][deep].0);
            }
        }
    }
}

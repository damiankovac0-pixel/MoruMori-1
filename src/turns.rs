//! Throwaway: several forms of the same search change places every 1,024 nodes, in one
//! program (`turns FILE GAME NODES SECONDS`). All leave the same tree, so with as many engines as forms,
//! each one place further in the round, every stretch of 1,024 nodes is searched once by each form.
//! The engines think in turns before each move of one side of a recorded game, each with tables of its own.

use crate::search::{Instant, Limits};
use crate::uci::Engine;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

/// Name and what is on. The first two are the same: the control.
pub const FORMS: &[(&str, u8)] = &[("off", 0), ("off=2", 0), ("pins", PINS), ("idle", IDLE), ("lent", LENT), ("all", PINS | IDLE | LENT)];
/// Exchanges look for pins only once somebody stands ready to take (speed/pins-late).
pub const PINS: u8 = 1;
/// Quiescence asks no exchange about captures that change nothing (speed/idle-captures).
pub const IDLE: u8 = 2;
/// The test of the hash move takes over what its node has looked up (speed/lent-lookup).
pub const LENT: u8 = 4;

/// What is on in this stretch of nodes. Everything, where nobody takes turns.
pub static FORM: AtomicU8 = AtomicU8::new(u8::MAX);

#[inline(always)]
pub fn on(form: u8) -> bool {
    FORM.load(Ordering::Relaxed) & form != 0
}

/// Where a thread stands in the round, and how long each stretch took it, in ns.
pub struct Turns {
    shift: usize,
    at: usize,
    last: Instant,
    took: Vec<u32>,
}

pub static TURNS: Mutex<Option<Turns>> = Mutex::new(None);

/// The form of stretch `at`: each round in an order of its own, so that no form always follows the same one.
fn form(at: usize, shift: usize) -> usize {
    let n = FORMS.len();
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut s = (at / n) as u64 ^ 0x5EED;
    for i in (1..n).rev() {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        s ^= s >> 29;
        order.swap(i, (s % (i as u64 + 1)) as usize);
    }
    order[(at % n + shift) % n]
}

impl Turns {
    /// A search begins: its first stretch.
    pub fn begin(&mut self) -> u8 {
        self.last = Instant::now();
        FORMS[form(self.at, self.shift)].1
    }

    /// A stretch is over; the form of the next.
    pub fn next(&mut self) -> u8 {
        let now = Instant::now();
        self.took.push((now - self.last).as_nanos().min(u32::MAX as u128) as u32);
        self.last = now;
        self.at += 1;
        FORMS[form(self.at, self.shift)].1
    }
}

pub fn run(args: &[String]) {
    let n = FORMS.len();
    let game: usize = args[1].parse().unwrap();
    let nodes: u64 = args[2].parse().unwrap();
    let end = Instant::now() + std::time::Duration::from_secs(args[3].parse().unwrap());
    let file = std::fs::read_to_string(&args[0]).unwrap();
    let games: Vec<&str> = file.lines().filter(|l| !l.starts_with('#')).collect();
    let (fen, moves) = games[game % games.len()].split_once(" moves ").unwrap();
    let moves: Vec<&str> = moves.split_whitespace().collect();
    let mut engines: Vec<Engine> = (0..n).map(|_| Engine::new(256, 1)).collect();
    engines.iter_mut().for_each(Engine::new_game);
    let mut sums = vec![[0f64; 2]; n];
    let mut whole = sums.clone();
    let (mut total, mut cut, mut at, mut thought) = (0usize, 0usize, 0usize, 0usize);
    for ply in (game / games.len() % 2..moves.len()).step_by(2) {
        if Instant::now() > end {
            break;
        }
        // Who thinks first changes from move to move.
        let order: Vec<usize> = (0..n).map(|k| (k + thought) % n).collect();
        let (mut took, mut said) = (vec![Vec::new(); n], Vec::new());
        for &e in &order {
            *TURNS.lock().unwrap() = Some(Turns { shift: e, at, last: Instant::now(), took: Vec::new() });
            engines[e].set_position(fen, &moves[..ply]).unwrap();
            let r = engines[e].go_sync(Limits { nodes: Some(nodes), silent: true, ..Limits::default() });
            took[e] = TURNS.lock().unwrap().take().unwrap().took;
            said.push((r.nodes, r.score, r.depth, r.best.0, took[e].len()));
        }
        assert!(said.iter().all(|s| *s == said[0]), "the forms do not search the same tree: {said:?}");
        for i in 0..took[0].len() {
            let mut of = [0u32; 8];
            for (e, t) in took.iter().enumerate() {
                of[form(at + i, e)] = t[i];
            }
            // A stretch in which one of them was put aside counts for none.
            let (least, most) = (of[..n].iter().min().unwrap(), of[..n].iter().max().unwrap());
            total += 1;
            for (sum, &t) in whole.iter_mut().zip(&of) {
                sum[0] += 1024.0;
                sum[1] += t as f64 / 1e9;
            }
            if *most as u64 > *least as u64 * 2 {
                cut += 1;
                continue;
            }
            for (sum, &t) in sums.iter_mut().zip(&of) {
                sum[0] += 1024.0;
                sum[1] += t as f64 / 1e9;
            }
        }
        at += took[0].len();
        thought += 1;
    }
    let large = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let large = large.lines().find_map(|l| l.strip_prefix("AnonHugePages:")).and_then(|l| l.trim().strip_suffix(" kB")?.parse::<u64>().ok());
    let list = |sums: &[[f64; 2]]| {
        let each: Vec<String> = FORMS.iter().zip(sums).map(|((name, _), s)| format!("\"{name}\": [{}, {:.6}]", s[0], s[1])).collect();
        each.join(", ")
    };
    println!(
        "{{\"game\": {game}, \"moves\": {thought}, \"stretches\": {total}, \"cut\": {cut}, \"large\": {{\"all\": {}}}, \"sums\": {{{}}}, \"whole\": {{{}}}}}",
        large.unwrap_or(0) / 1024,
        list(&sums),
        list(&whole)
    );
}

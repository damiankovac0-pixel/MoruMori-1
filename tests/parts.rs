//! An engine in which fourteen parts of the search can each be taken from either of two
//! searches (`x_*` in src/params.rs): at 0 and at 1 it is exactly one of them, every part
//! changes something, and whatever is mixed finds its mates, knows a dead draw, comes to an
//! end and plays by the rules.
#![cfg(all(feature = "tune", not(single)))]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// Longer than any answer below takes, also on a busy machine.
const PATIENCE: Duration = Duration::from_secs(120);

/// Each part, and the nodes of `bench` with it alone at 1.
const PARTS: [(&str, u64); 14] = [
    ("x_null", 1288665),
    ("x_reverse", 1460258),
    ("x_probcut", 1385165),
    ("x_node", 1600513),
    ("x_test", 825260),
    ("x_count", 1440523),
    ("x_hope", 1398967),
    ("x_loss", 1316237),
    ("x_effort", 1636425),
    ("x_look", 1297966),
    ("x_hist", 1206896),
    ("x_corr", 1492752),
    ("x_quiesce", 1292957),
    ("x_root", 1316311),
];
/// All at 0, and all at 1.
const PARENTS: [u64; 2] = [1417921, 1103237];

/// Mixtures drawn by lot, with this seed.
const DRAWN: usize = 20;
const SEED: u64 = 20270102;

/// Boards, most of them from our own games played on, with a forced mate for the side to move (1) or against it (-1).
const MATES: &[(i32, &str)] = &[
    (1, "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1"),
    (1, "4k3/8/8/8/8/8/R7/1R4K1 w - - 0 1"),
    (-1, "8/8/8/8/8/4k3/4q3/6K1 w - - 0 1"),
    (1, "k7/8/2K5/8/8/8/8/7R w - - 0 1"),
    (1, "7k/8/5K2/6P1/8/8/8/8 w - - 0 1"),
    (-1, "8/8/8/4r2k/5Kn1/8/8/8 w - - 3 83"),
    (-1, "4q3/5R2/7k/3pBR1P/8/6K1/P7/8 b - - 17 75"),
    (1, "8/8/1PKQ4/4Nk2/1P6/8/8/8 w - - 1 90"),
    (-1, "8/6K1/1k6/8/2Q5/8/8/8 b - - 2 72"),
    (-1, "8/3nk3/1R6/1K4P1/4Q3/1Pp5/8/8 b - - 2 71"),
    (1, "8/8/8/3K4/8/5p2/4k3/6q1 b - - 1 87"),
    (-1, "8/8/2K5/1P1qk3/8/8/8/8 w - - 10 75"),
    (1, "7Q/8/6K1/5N2/8/8/8/4k3 w - - 1 76"),
    (-1, "8/8/8/3BK2R/8/3k4/8/8 b - - 4 127"),
    (-1, "8/8/8/8/5r2/2K1k3/4n3/8 w - - 5 96"),
];

/// Boards that nobody can win: every pawn is blocked, no king gets past them, and no
/// bishop can attack one.
const DEAD: &[&str] = &[
    "8/8/4k3/1p1p1p1p/1P1P1P1P/4K3/8/8 w - - 0 1",
    "4k3/4b3/1p1p1p1p/1P1P1P1P/8/8/4B3/4K3 w - - 0 1",
    "4k3/4b3/1p1p1p1p/1P1P1P1P/8/8/4B3/4K3 b - - 0 1",
];

/// Endings of our own games that either parent holds level, as far as it sees.
const LEVEL: &[&str] = &[
    "8/3R4/6pk/6N1/2P2r1p/8/7P/6K1 b - - 0 55",
    "8/4k3/8/4K3/2P2p2/5B1P/5b2/8 b - - 4 71",
    "8/4k3/8/8/1r6/3B1N1P/5K2/8 b - - 2 61",
    "8/8/6p1/3k2P1/1P1B4/4K3/5P2/3b4 b - - 0 58",
];

/// Boards of our own games with everything still to play for.
const OPEN: &[&str] = &[
    "r1bqk2r/p1pp1nbp/1p2ppp1/n7/3PPN2/N4Q2/PPPB1PPP/1K1R1B1R b kq - 3 6",
    "5r2/1prQn2k/6pb/3pP2p/1R1P1n2/2PB4/3B3P/1N1K1R2 b - - 0 30",
    "7r/1p3k1p/5p1b/p2rPp2/8/2P2N2/PP4PP/R3K2R w KQ - 0 15",
    "1r1q1k2/p2p2p1/1p2p3/2p5/2P1PP2/1P1P4/PR5P/5Q1K b - - 0 28",
    "r7/3kbp1p/2bp1npB/1p2p3/1P2P3/n1NB1NPP/2P2P2/R5K1 b - - 5 23",
    "6r1/pkp5/1pnb1p2/4p1pr/1P2P2P/P2RPN2/2P3R1/2K1B3 b - - 4 24",
];

struct Engine {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Engine {
    /// Bit i of `on` is the switch of part i.
    fn with(on: u32) -> Engine {
        let mut child = Command::new(env!("CARGO_BIN_EXE_MoruMori-1"))
            .env_remove("MORUMORI_NET")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (stdin, stdout) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let (tx, lines) = channel();
        std::thread::spawn(move || BufReader::new(stdout).lines().map_while(Result::ok).all(|l| tx.send(l).is_ok()));
        let mut engine = Engine { child, stdin, lines };
        engine.send("setoption name Hash value 16");
        for (i, (name, _)) in PARTS.iter().enumerate() {
            engine.send(&format!("setoption name {name} value {}", on >> i & 1));
        }
        engine
    }

    fn send(&mut self, text: &str) {
        writeln!(self.stdin, "{text}").unwrap();
    }

    /// Everything up to the first line that `last` takes.
    fn until(&mut self, last: impl Fn(&str) -> bool) -> Vec<String> {
        let mut heard: Vec<String> = Vec::new();
        while !heard.last().is_some_and(|l| last(l)) {
            heard.push(self.lines.recv_timeout(PATIENCE).unwrap_or_else(|_| panic!("no answer after {:?}", heard.last())));
        }
        heard
    }

    fn bench(&mut self) -> u64 {
        self.send("bench");
        let heard = self.until(|l| l.ends_with(" nps"));
        heard.last().unwrap().split(' ').next().unwrap().parse().unwrap()
    }

    /// Searches `position`; the lines with a whole score, and the move.
    fn go(&mut self, position: &str, limits: &str) -> (Vec<String>, String) {
        self.send(&format!("position {position}"));
        self.send(&format!("go {limits}"));
        let heard = self.until(|l| l.starts_with("bestmove"));
        assert!(!heard.iter().any(|l| l.contains("illegal")), "{position}: {heard:?}");
        let best = heard.last().unwrap().split(' ').nth(1).unwrap().to_string();
        (heard.into_iter().filter(|l| l.contains(" score ") && !l.contains("bound")).collect(), best)
    }

    /// The kind of the last score ("cp" or "mate") and its number.
    fn score(&mut self, fen: &str, limits: &str) -> (String, i32) {
        self.send("ucinewgame");
        let (lines, _) = self.go(&format!("fen {fen}"), limits);
        let line = lines.last().unwrap();
        (after(line, "score").into(), after(line, after(line, "score")).parse().unwrap())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn after<'a>(line: &'a str, word: &str) -> &'a str {
    line.split(' ').skip_while(|&w| w != word).nth(1).unwrap()
}

/// As many at a time as there are processors.
fn each(mixtures: &[u32], check: impl Fn(u32) + Sync) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).min(mixtures.len()) {
            scope.spawn(|| {
                while let Some(&on) = mixtures.get(next.fetch_add(1, Relaxed)) {
                    check(on);
                }
            });
        }
    });
}

#[test]
fn both_parents_are_whole_and_every_part_counts() {
    let all = (1 << PARTS.len()) - 1;
    let mut wanted = vec![(0, PARENTS[0]), (all, PARENTS[1])];
    wanted.extend(PARTS.iter().enumerate().map(|(i, &(_, nodes))| (1 << i, nodes)));
    each(&wanted.iter().map(|w| w.0).collect::<Vec<_>>(), |on| {
        let nodes = wanted.iter().find(|w| w.0 == on).unwrap().1;
        assert_eq!(Engine::with(on).bench(), nodes, "switches {on:014b}");
    });
}

#[test]
fn any_mixture_is_a_sound_engine() {
    let all = (1 << PARTS.len()) - 1;
    let mut mixtures = vec![0, all];
    mixtures.extend((0..PARTS.len()).map(|i| 1 << i));
    let mut lot = SEED;
    for _ in 0..DRAWN {
        lot ^= lot << 13;
        lot ^= lot >> 7;
        lot ^= lot << 17;
        mixtures.push((lot >> 20) as u32 & all);
    }
    each(&mixtures, |on| {
        let mut engine = Engine::with(on);
        for &(side, fen) in MATES {
            let (kind, n) = engine.score(fen, "mate 20 nodes 4000000");
            assert!(kind == "mate" && n.signum() == side, "{on:014b}: {kind} {n} for {fen}");
        }
        for fen in DEAD {
            let (kind, n) = engine.score(fen, "nodes 200000");
            assert!(kind == "cp" && n.abs() <= 5, "{on:014b}: {kind} {n} for {fen}");
        }
        for fen in LEVEL {
            let (kind, n) = engine.score(fen, "nodes 200000");
            assert!(kind == "cp" && n.abs() <= 30, "{on:014b}: {kind} {n} for {fen}");
        }
        for fen in OPEN {
            // An iteration ends, and no line in it runs away.
            engine.send("ucinewgame");
            let (lines, _) = engine.go(&format!("fen {fen}"), "depth 14");
            let line = lines.last().unwrap();
            let [depth, seldepth, nodes] = ["depth", "seldepth", "nodes"].map(|w| after(line, w).parse::<u64>().unwrap());
            assert!(depth == 14 && seldepth <= 14 * 4 && nodes < 20_000_000, "{on:014b}: {line} for {fen}");
            // A game from there: the engine itself refuses a move that is not legal.
            engine.send("ucinewgame");
            let mut moves = String::new();
            for _ in 0..60 {
                let (_, best) = engine.go(&format!("fen {fen} moves{moves}"), "nodes 2000");
                if best == "0000" || best == "(none)" {
                    break;
                }
                moves += &format!(" {best}");
            }
            engine.send(&format!("position fen {fen} moves{moves}"));
            engine.send("isready");
            assert!(!engine.until(|l| l == "readyok").iter().any(|l| l.contains("illegal")), "{on:014b}: {fen}{moves}");
        }
    });
}

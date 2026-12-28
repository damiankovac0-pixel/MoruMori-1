//! Throwaway: how long each stretch of 1,024 nodes takes (`turns FILE GAME NODES`). turns/turns.py lets programs
//! built from different trees think in turns before the same moves of a recorded game: it writes the ply, this answers.

use crate::search::{Instant, Limits};
use crate::uci::Engine;
use std::sync::Mutex;

/// The stretches of the search that runs, in ns.
pub struct Turns {
    last: Instant,
    took: Vec<u32>,
}

pub static TURNS: Mutex<Option<Turns>> = Mutex::new(None);

impl Turns {
    pub fn begin(&mut self) {
        self.last = Instant::now();
    }

    /// A stretch is over.
    pub fn over(&mut self) {
        let now = Instant::now();
        self.took.push((now - self.last).as_nanos().min(u32::MAX as u128) as u32);
        self.last = now;
    }
}

pub fn run(args: &[String]) {
    let game: usize = args[1].parse().unwrap();
    let nodes: u64 = args[2].parse().unwrap();
    let file = std::fs::read_to_string(&args[0]).unwrap();
    let games: Vec<&str> = file.lines().filter(|l| !l.starts_with('#')).collect();
    let (fen, moves) = games[game % games.len()].split_once(" moves ").unwrap();
    let moves: Vec<&str> = moves.split_whitespace().collect();
    let mut engine = Engine::new(256, 1);
    engine.new_game();
    // The side to think for, and how many plies there are.
    println!("{} {}", game / games.len() % 2, moves.len());
    for line in std::io::stdin().lines() {
        let ply: usize = line.unwrap().trim().parse().unwrap();
        engine.set_position(fen, &moves[..ply]).unwrap();
        *TURNS.lock().unwrap() = Some(Turns { last: Instant::now(), took: Vec::new() });
        let r = engine.go_sync(Limits { nodes: Some(nodes), silent: true, ..Limits::default() });
        let took = TURNS.lock().unwrap().take().unwrap().took;
        let took: Vec<String> = took.iter().map(u32::to_string).collect();
        println!("{} {} {} {} {}|{}", r.nodes, r.score, r.depth, r.best.0, took.len(), took.join(" "));
    }
    let large = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let large = large.lines().find_map(|l| l.strip_prefix("AnonHugePages:")).and_then(|l| l.trim().strip_suffix(" kB")?.parse::<u64>().ok());
    println!("{}", large.unwrap_or(0) / 1024);
}

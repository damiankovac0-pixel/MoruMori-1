//! Throwaway: what a node costs by its kind and by how it ended, and the work done in it (`kinds FILE GAME [NODES MODE HASH]`).
//! Instructions of this thread on macOS, the time stamp counter on x86-64. One thread. It changes no move.
#![allow(static_mut_refs)]
use crate::search::Limits;
use crate::uci::Engine;

/// 0 the node itself, 1 network, 2 picker, 3 exchanges, 4 lookup, 5 play, 6 lessons, 7 corrections, 8 looks into the table, 9 stores.
pub const SECTIONS: usize = 10;
pub const UNITS: usize = 24;
const CLASSES: usize = 2048; // label, depth * 16, testing * 128, check * 256, quiescence * 512, asked the network itself * 1024
#[derive(Clone, Copy)]
struct Frame { s: [u64; SECTIONS], u: [u32; UNITS], class: u16, cur: u8 }
struct Lab {
    f: [Frame; 600], top: usize, cur: u8, last: u64, empty: u64, mode: u8, hurt: u64, own: [u64; 2],
    n: [u64; CLASSES], s: [[u64; SECTIONS]; CLASSES], u: [[u64; UNITS]; CLASSES],
}
const NEW: Frame = Frame { s: [0; SECTIONS], u: [0; UNITS], class: 0, cur: 0 };
static mut L: Lab = Lab { f: [NEW; 600], top: 0, cur: 0, last: 0, empty: 0, mode: 0, hurt: 0, own: [0; 2], n: [0; CLASSES], s: [[0; SECTIONS]; CLASSES], u: [[0; UNITS]; CLASSES] };
/// A stretch between two readings longer than this was not ours alone (cycles; instructions never are).
const LONG: u64 = if cfg!(target_arch = "x86_64") { 400_000 } else { u64::MAX };

#[cfg(target_os = "macos")]
unsafe extern "C" { fn thread_selfcounts(kind: i32, to: *mut u64, size: usize) -> i32; }
#[inline(always)]
fn now() -> u64 {
    #[cfg(target_os = "macos")]
    unsafe { let mut a = [0u64; 2]; thread_selfcounts(1, a.as_mut_ptr(), 16); a[0] }
    #[cfg(target_arch = "x86_64")]
    unsafe { core::arch::x86_64::_rdtsc() }
    #[cfg(not(any(target_os = "macos", target_arch = "x86_64")))]
    0
}
/// Charge what ran since the last reading to the open section.
#[inline(always)]
fn read() {
    unsafe {
        if L.mode == 0 { return; }
        let t = now();
        let took = t.wrapping_sub(L.last).saturating_sub(L.empty);
        if took < LONG { L.f[L.top].s[L.cur as usize] += took } else { L.hurt += 1 }
        L.last = t;
    }
}
/// What follows belongs to section `to`; the section before is given back. In mode 1 only the network is a section.
#[inline(always)]
pub fn sec(to: u8) -> u8 {
    unsafe {
        let old = L.cur;
        if to != old && !(L.mode == 1 && to > 1) {
            read();
            L.cur = to;
        }
        old
    }
}
#[inline(always)]
pub fn enter(class: u16) {
    unsafe {
        read();
        L.f[L.top].cur = L.cur;
        L.f[L.top].u[22] += 1;
        L.cur = 0;
        L.top += 1;
        L.f[L.top] = Frame { class, ..NEW };
    }
}
#[inline(always)]
pub fn leave() {
    unsafe {
        read();
        let f = &L.f[L.top];
        let c = f.class as usize;
        L.n[c] += 1;
        for i in 0..SECTIONS { L.s[c][i] += f.s[i]; }
        for i in 0..UNITS { L.u[c][i] += f.u[i] as u64; }
        L.top -= 1;
        L.cur = L.f[L.top].cur;
    }
}
#[inline(always)]
pub fn at(label: u16) { unsafe { let c = &mut L.f[L.top].class; *c = *c & !15 | label } }
#[inline(always)]
pub fn flag(bit: u16, on: bool) { if on { unsafe { L.f[L.top].class |= bit } } }
/// The network is asked: by the node itself (where it stands, label 2), or for a child ahead of time.
#[inline(always)]
pub fn asks() { unsafe { let c = &mut L.f[L.top].class; if *c & 15 == 2 { *c |= 1024 } } }
#[inline(always)]
pub fn add(unit: usize, n: usize) { unsafe { L.f[L.top].u[unit] += n as u32 } }
pub fn depth(d: i32) -> u16 { (match d { ..=1 => 0, 2 => 1, 3 => 2, 4..=5 => 3, 6..=8 => 4, _ => 5 }) * 16 }

/// One side of a recorded game with one table; the plies come as lines, or all of them one after the other (`all`).
pub fn run(args: &[String]) {
    let word = |i: usize, or: &str| args.get(i).cloned().unwrap_or(or.to_string());
    let game: usize = args[1].parse().unwrap();
    let nodes: u64 = word(2, "100000").parse().unwrap();
    let mode: u8 = word(3, "2").parse().unwrap();
    let hash: usize = word(4, "64").parse().unwrap();
    let all = word(5, "all") == "all";
    let file = std::fs::read_to_string(&args[0]).unwrap();
    let games: Vec<&str> = file.lines().filter(|l| !l.starts_with('#')).collect();
    let (fen, moves) = games[game % games.len()].split_once(" moves ").unwrap();
    let moves: Vec<&str> = moves.split_whitespace().collect();
    let mut engine = Engine::new(hash, 1);
    engine.new_game();
    let (mut total, mut asked, mut depths) = (0, 0, 0);
    let mut think = |ply: usize| {
        engine.set_position(fen, &moves[..ply]).unwrap();
        unsafe { L.mode = mode; }
        let r = engine.go_sync(Limits { nodes: Some(nodes), silent: true, ..Limits::default() });
        total += r.nodes; asked += 1; depths += r.depth;
        r.nodes
    };
    let first = game / games.len() % 2;
    if all {
        for ply in (first..moves.len()).step_by(2) { think(ply); }
    } else {
        println!("{first} {}", moves.len());
        for line in std::io::stdin().lines() { println!("{}", think(line.unwrap().trim().parse().unwrap())); }
    }
    let mut s = format!("{{\"game\":{game},\"moves\":{asked},\"nodes\":{total},\"depths\":{depths},\"mode\":{mode}");
    unsafe {
        s += &format!(",\"hurt\":{},\"own\":{:?},\"classes\":{{", L.hurt, L.own);
        let mut comma = "";
        for c in 0..CLASSES {
            if L.n[c] == 0 { continue; }
            s += &format!("{comma}\"{c}\":[{},{:?},{:?}]", L.n[c], L.s[c], L.u[c]);
            comma = ",";
        }
    }
    println!("{s}}}}}");
}
/// Called by the thread that searches, before its first node: what a reading costs, and what an empty node costs itself and the one above it.
#[inline(never)]
pub fn begin() {
    unsafe {
        L.top = 0;
        L.cur = 0;
        if L.mode == 0 { return; }
        let mut least = u64::MAX;
        for _ in 0..200 { let a = now(); let b = now(); least = least.min(b - a); }
        L.empty = least;
        // An empty node, a thousand times; its class is taken out of the sums again.
        let c = 15;
        let kept = (L.n[c], L.s[c], L.u[c]);
        L.f[0] = NEW;
        L.last = now();
        for _ in 0..1000 { enter(c as u16); std::hint::black_box(&raw mut L); leave(); }
        read();
        L.own = [(L.s[c][0] - kept.1[0]) / 1000, L.f[0].s[0] / 1000];
        (L.n[c], L.s[c], L.u[c]) = kept;
        L.f[0] = NEW;
        L.last = now();
    }
}

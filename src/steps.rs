//! How much of a search is decided differently when one constant moves?
//!
//! Only in builds with `--features steps`; `scripts/steps.py` drives it and explains the figures.
//!
//! After two different trees have parted, everything in them differs, whatever the
//! size of the change that parted them. So whole searches cannot tell a large step
//! from a small one. This looks at the parting itself: a search is noted node by node
//! and then repeated; at chosen nodes the process forks, the copy changes one constant
//! and goes on until it visits a node that the noted search did not visit there. It
//! reports how many nodes the two had in common, and how many hang below the first
//! that differs, in either search.
//!
//! The search only calls `node`, where it counts one.

use std::io::BufRead;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use crate::params;
use crate::search::{self, Limits};
use crate::uci::Engine;

mod sys {
    use std::ffi::{c_int, c_void};
    unsafe extern "C" {
        pub fn fork() -> c_int;
        pub fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
        pub fn _exit(status: c_int) -> !;
        pub fn alarm(seconds: u32) -> u32;
        pub fn mmap(at: *mut c_void, len: usize, prot: c_int, flags: c_int, fd: c_int, offset: i64) -> *mut c_void;
    }
    /// MAP_SHARED | MAP_ANONYMOUS.
    pub const SHARED: c_int = 1 | if cfg!(target_os = "macos") { 0x1000 } else { 0x20 };
}

const OFF: u8 = 0;
const NOTE: u8 = 1; // write the search down
const REPEAT: u8 = 2; // search again, and fork at the chosen nodes
const COPY: u8 = 3; // a copy that has not parted yet
const PARTED: u8 = 4; // a copy below its first node of its own

static MODE: AtomicU8 = AtomicU8::new(OFF);

struct State {
    trace: Vec<(u64, u16)>,
    /// The node to start from, and whether the next one is a root's and only that one is asked about.
    starts: Vec<(usize, bool)>,
    /// Root nodes and all nodes in the part of the search that the starts come from.
    roots: usize,
    range: usize,
    next: usize,
    window: usize,
    changes: Vec<(String, i32)>,
    current: usize,
    end: usize,
    parted: usize,
    ply: u16,
    /// What a copy tells: 0 nothing, 1 no parting up to the end, 2 parted; the node; its ply; its nodes.
    report: *mut u64,
    position: usize,
}

// One thread searches, and the main thread waits for it.
static mut STATE: *mut State = std::ptr::null_mut();

/// Called by the search for every node it counts, the first being number 1.
#[inline(always)]
pub fn node(n: u64, hash: u64, depth: i32, ply: usize) {
    if MODE.load(Relaxed) != OFF {
        // Not the window: a test asked with another margin is no other decision as long
        // as its answer is the same.
        let mark = hash ^ (depth as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        look(n as usize, mark, ply as u16);
    }
}

#[inline(never)]
fn look(n: usize, mark: u64, ply: u16) {
    let s = unsafe { &mut *STATE };
    match MODE.load(Relaxed) {
        NOTE => {
            s.trace.push((mark, ply));
            assert!(s.trace.len() == n, "node {n} is the {}th told: some place counts a node and does not tell", s.trace.len());
        }
        REPEAT => {
            assert!(s.trace.get(n - 1) == Some(&(mark, ply)), "the search did not repeat itself at node {n}");
            // A copy comes back from `copies` too, and has no starts of its own.
            while MODE.load(Relaxed) == REPEAT && s.next < s.starts.len() && s.starts[s.next].0 == n {
                let root = s.starts[s.next].1;
                s.next += 1;
                copies(s, n, root);
            }
        }
        COPY => {
            if n > s.end || n > s.trace.len() {
                tell(s, 1, n, 0, 0);
            } else if s.trace[n - 1] != (mark, ply) {
                (s.parted, s.ply) = (n, ply);
                MODE.store(PARTED, Relaxed);
            }
        }
        PARTED if ply <= s.ply || n - s.parted >= s.window => tell(s, 2, s.parted, s.ply, n - s.parted),
        _ => {}
    }
}

fn tell(s: &State, what: u64, n: usize, ply: u16, size: usize) -> ! {
    unsafe {
        s.report.add(1).write_volatile(n as u64);
        s.report.add(2).write_volatile(ply as u64);
        s.report.add(3).write_volatile(size as u64);
        s.report.write_volatile(what);
        sys::_exit(0)
    }
}

/// One copy after the other for all changes, from node `n` on.
fn copies(s: &mut State, n: usize, root: bool) {
    for i in 0..s.changes.len() {
        unsafe { s.report.write_volatile(0) };
        match unsafe { sys::fork() } {
            0 => {
                // Should a value ever make a search that never ends, only its copy is lost.
                unsafe { sys::alarm(20) };
                s.end = n + if root { 1 } else { s.window };
                s.current = i;
                params::set(&s.changes[i].0, s.changes[i].1);
                search::init_tables();
                MODE.store(COPY, Relaxed);
                return;
            }
            -1 => panic!("no copy of the process: {}", std::io::Error::last_os_error()),
            child => {
                let mut status = 0;
                unsafe { sys::waitpid(child, &mut status, 0) };
            }
        }
        let [what, at, ply, size] = std::array::from_fn(|k| unsafe { s.report.add(k).read_volatile() } as usize);
        let (name, value) = &s.changes[i];
        match what {
            1 if root => println!("still {} {n} {name} {value} {} {}", s.position, s.roots, s.range),
            1 => println!("same {} {n} {name} {value} {}", s.position, s.window),
            2 => {
                // The nodes of the noted search below the same place.
                let (_, noted) = s.trace[at - 1];
                let below = s.trace[at..].iter().take(s.window * 20).take_while(|t| t.1 > noted).count() + 1;
                if root {
                    println!("root {} {n} {name} {value} {} {} {size} {below}", s.position, s.roots, s.range);
                } else {
                    println!("part {} {n} {name} {value} {} {ply} {size} {noted} {below}", s.position, at - n);
                }
            }
            _ => println!("lost {} {n} {name} {value} 0", s.position),
        }
    }
}

/// `steps NODES STARTS WINDOW SEED < input`: lines `change NAME VALUE`, then `position FEN | moves`.
/// Every position is thought about for NODES after a shorter thought two plies earlier, as in a game.
pub fn run(args: &[String]) {
    let number = |i: usize, or: u64| args.get(i).map_or(or, |s| s.parse().unwrap_or_else(|_| panic!("not a number: {s}")));
    let (nodes, starts, window, mut seed) = (number(0, 1_000_000), number(1, 4), number(2, 20_000) as usize, number(3, 1));
    let report = unsafe { sys::mmap(std::ptr::null_mut(), 4096, 3, sys::SHARED, -1, 0) } as *mut u64;
    assert!(report as isize != -1, "no shared memory");
    let mut state = Box::new(State {
        trace: Vec::with_capacity(nodes as usize + 1024),
        starts: Vec::new(),
        roots: 0,
        range: 1,
        next: 0,
        window,
        changes: Vec::new(),
        current: 0,
        end: 0,
        parted: 0,
        ply: 0,
        report,
        position: 0,
    });
    unsafe { STATE = &mut *state };
    let mut engine = Engine::new(16, 1);
    for line in std::io::stdin().lock().lines().map(|l| l.unwrap()) {
        if let Some(c) = line.strip_prefix("change ") {
            let (name, value) = c.split_once(' ').expect("change NAME VALUE");
            state.changes.push((name.to_string(), value.trim().parse().expect("a whole number")));
            continue;
        }
        let Some(p) = line.strip_prefix("position ") else { continue };
        let (fen, moves) = p.split_once('|').unwrap_or((p, ""));
        let moves: Vec<&str> = moves.split_whitespace().collect();
        let mut think = |mode: u8| {
            engine.new_game();
            MODE.store(OFF, Relaxed);
            if moves.len() >= 2 {
                engine.set_position(fen.trim(), &moves[..moves.len() - 2]).expect("a position");
                engine.go_sync(Limits { nodes: Some(nodes / 4), silent: true, ..Limits::default() });
            }
            engine.set_position(fen.trim(), &moves).expect("a position");
            MODE.store(mode, Relaxed);
            // Room behind the last start for a copy and what hangs below its parting.
            engine.go_sync(Limits { nodes: Some(nodes + 2 * window as u64 + 2), silent: true, ..Limits::default() });
            MODE.store(OFF, Relaxed);
        };
        state.trace.clear();
        think(NOTE);
        // Starts by lot in the part of the search that has its depth, from a twentieth of
        // the nodes on; and half as many right before a root node, for the constants
        // that act where a new look at the root begins.
        let (from, to) = (nodes as usize / 20, state.trace.len().saturating_sub(2 * window + 2));
        state.starts.clear();
        if to > from {
            let roots: Vec<usize> = (from..to).filter(|&i| state.trace[i].1 == 0).collect();
            (state.roots, state.range) = (roots.len(), to - from);
            let mut lot = |below: usize| {
                seed = seed.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
                (seed >> 20) as usize % below
            };
            for i in 0..starts {
                state.starts.push((from + lot(to - from), false));
                if i % 2 == 0 && !roots.is_empty() {
                    // trace[i] is node i + 1, so node i is the one before it.
                    state.starts.push((roots[lot(roots.len())], true));
                }
            }
        }
        state.starts.sort_unstable();
        state.starts.dedup();
        state.next = 0;
        think(REPEAT);
        println!("done {} {} {}", state.position, state.trace.len(), state.roots);
        state.position += 1;
    }
}

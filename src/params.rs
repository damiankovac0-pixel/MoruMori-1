//! Search constants.
//!
//! In a normal build each is a compile-time constant. Built with
//! `--features tune` they become UCI options, so that an automatic tuner
//! (scripts/spsa.py) can vary them between games.
//!
//! Each entry is `name = default, min, max[, step];`. The optional step is
//! the tuner's final perturbation (SPSA's c_end): a change that should be
//! worth a few Elo, about a twentieth of the sensible range. Ranges are wide
//! on purpose: the tuner clips at them. Entries without a step, like the
//! `f_*` switches, are not tuned.

#[cfg(feature = "tune")]
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

#[cfg(feature = "tune")]
pub struct Param {
    pub name: &'static str,
    pub value: &'static AtomicI32,
    pub default: i32,
    pub min: i32,
    pub max: i32,
    pub step: f64,
}

macro_rules! params {
    ($($name:ident = $default:expr, $min:expr, $max:expr $(, $step:expr)?;)*) => {
        $(
            #[cfg(not(feature = "tune"))]
            #[inline(always)]
            pub fn $name() -> i32 {
                $default
            }
            #[cfg(feature = "tune")]
            #[inline(always)]
            pub fn $name() -> i32 {
                store::$name.load(Relaxed)
            }
        )*

        #[cfg(feature = "tune")]
        #[allow(non_upper_case_globals)]
        mod store {
            use std::sync::atomic::AtomicI32;
            $(pub static $name: AtomicI32 = AtomicI32::new($default);)*
        }

        #[cfg(feature = "tune")]
        pub static LIST: &[Param] = &[
            $(Param { name: stringify!($name), value: &store::$name, default: $default, min: $min, max: $max, step: 0.0 $(+ $step)? },)*
        ];
    };
}

params! {
    // ----- The window at the root (as it was) -----
    // Aspiration half-width at the start of an iteration.
    asp_delta = 6, 3, 40, 1.2;
    // Wider by the square of the score over this, and by this share (1/128) of
    // itself after every miss.
    asp_score = 16000, 3000, 100000, 1500.0;
    asp_grow = 74, 16, 256, 7.0;
    // What a draw costs the side that is better at the root, and gives the
    // other: this share (1/128) of the root score, up to a limit.
    draw_share = 14, 0, 128, 3.0;
    draw_most = 14, 0, 60, 2.5;

    // ----- The curve: what a search of a depth can still move -----
    // Centipawns a ply at first, and the plies at which half of that is left.
    curve_rise = 82, 20, 240, 5.0;
    curve_bend = 30, 4, 240, 4.0;
    // Wider by the size of the correction, in 1/64.
    curve_doubt = 64, 0, 320, 12.0;
    // Trend: centipawns in two plies that count half of the most.
    trend_half = 60, 8, 400, 10.0;
    // A result of captures alone moves the estimate by this share (1/128).
    heard_captures = 64, 0, 128, 7.0;
    // A score beyond beta keeps depth + least over depth + least + half of it (1/64 ply).
    temper_least = 128, 0, 1024, 16.0;
    temper_half = 128, 0, 1024, 16.0;
    // Less than this is no ply any more, but quiescence (1/1024 ply).
    leaf = 512, 1, 1024, 60.0;

    // The lead that ends a node: so much a ply and so much (1/16) for its square, less a
    // sum for an evaluation that rises (all of it at the steepest), and so much a ply at least.
    end_rise = 36, 5, 200, 5.0;
    end_bow = 40, 0, 160, 5.0;
    end_trend = 100, 0, 400, 10.0;
    end_least = 4, 0, 60, 2.0;

    // ----- 4. Null move -----
    null_from = 3072, 1024, 8192, 300.0;
    // The lead the evaluation needs: centipawns, less so many sixteenths a ply.
    null_lead = 120, -100, 500, 14.0;
    null_ease = 190, 0, 640, 22.0;
    // What a pass is spared: plies (1/1024), a share of the depth, and more by the lead.
    null_base = 4096, 1024, 8192, 250.0;
    null_slope = 341, 0, 800, 20.0;
    null_gain = 2560, 0, 6144, 250.0;
    null_half = 220, 20, 1000, 25.0;
    // Which boards are asked about a squeeze, how deep a move is asked there, and what
    // the table is told of the way from the depth of the test to the node's own (1/128).
    null_few = 12, 0, 40;
    null_look = 768, 128, 1024, 40.0;
    null_told = 64, 0, 128, 7.0;

    // ----- 5. ProbCut -----
    proof_from = 5120, 2048, 12288, 300.0;
    proof_lead = 200, 40, 600, 12.0;
    proof_trend = 250, 0, 900, 40.0;
    proof_less = 4096, 2048, 8192, 200.0;

    // ----- 6. The exam of the hash move -----
    exam_from = 6144, 3072, 12288, 250.0;
    exam_from_mark = 1024, 0, 4096, 150.0;
    // How much shallower than the node the hash score may be.
    exam_known = 3584, 1024, 8192, 250.0;
    // Bar below the hash score: 1/256 centipawn a ply, and more where a main line was.
    exam_bar = 300, 0, 1536, 30.0;
    exam_bar_mark = 200, 0, 1536, 30.0;
    // Depth of the exam, share (1/1024) of the node's.
    exam_share = 512, 256, 768, 16.0;
    // Alone: this at once, so much more at most, half of it at so many centipawns.
    exam_first = 900, 0, 2048, 60.0;
    exam_more = 2200, 0, 6144, 160.0;
    exam_half = 45, 4, 400, 6.0;
    exam_pv = 20, 0, 200, 5.0;
    // The path may be given so much beyond one ply a move.
    exam_room = 12288, 1024, 49152, 1200.0;
    // Not alone.
    exam_less_beta = 2048, 0, 5120, 170.0;
    exam_less_cut = 1536, 0, 5120, 170.0;

    // ----- 7. The queue (places in 1/1024 doublings) -----
    // Price of a doubling (1/1024 ply), times the logarithm of depth + 1.
    place_price = 300, 100, 700, 14.0;
    // What is known of the node.
    place_cut = 700, -1024, 4096, 120.0;
    place_mark = 900, -1024, 4096, 120.0;
    place_pv = 700, -1024, 4096, 120.0;
    place_check = 300, -1024, 4096, 120.0;
    place_trend = 600, 0, 3072, 90.0;
    place_doubt = 96, 0, 640, 24.0;
    place_behind = 700, 0, 4096, 120.0;
    place_behind_half = 150, 16, 1000, 20.0;
    // What is known of the move.
    place_quiet = 0, -4096, 4096, 120.0;
    place_noisy = 0, -4096, 4096, 120.0;
    place_history = 126, 0, 512, 10.0;
    place_capture = 126, 0, 512, 12.0;
    place_after = 1200, 0, 6144, 140.0;
    place_after_half = 150, 16, 1000, 20.0;
    after_usual = 60, -200, 400, 14.0;
    // What the broken promise of the evaluation gives back where moves are left out.
    place_promise = 2500, 0, 8192, 200.0;
    place_promise_half = 80, 8, 600, 12.0;
    // What an exchange may lose: a quiet so much (1/16 centipawn) for the square of the plies
    // ahead and this share (1/1024) of a piece already attacked by a cheaper one, a capture so
    // much a ply and this share (1/1024) of its history.
    risk_bow = 0, 0, 1200, 25.0;
    risk_stake = 0, 0, 1536, 60.0;
    risk_line = 0, 0, 300, 9.0;
    risk_history = 0, 0, 64, 3.0;
    // Doublings (1/1024) for a quiet that leaves a piece hanging, asked below so much depth left.
    place_hang = 0, 0, 8192, 250.0;
    hang_to = 4096, 0, 12288, 400.0;
    // Cuts seen below (the most, half of it at three), the child's table entry (either way),
    // and what a node without a hash move loses from so many plies on (1/1024).
    place_below = 0, 0, 6144, 150.0;
    place_child = 0, 0, 4096, 110.0;
    blind_less = 0, 0, 1536, 60.0;
    blind_from = 3072, 1024, 8192, 250.0;
    // How many quiets: doublings (1/1024) at depth 0, more for each doubling of depth + 1;
    // what a full trend and a mark of the main line add, and the share (1/128) of history.
    many_on = 0, 0, 1, 0.5;
    many_base = 450, -2048, 6144, 90.0;
    many_rise = 1670, 0, 4096, 70.0;
    many_trend = 540, 0, 3072, 60.0;
    many_mark = 0, -2048, 3072, 80.0;
    many_history = 64, 0, 256, 10.0;
    // No look with less left than this share of the depth (1/1024), less a floor (1/1024 ply).
    place_least = 340, 0, 900, 30.0;
    place_floor = 700, -1024, 3072, 70.0;
    // A first look is so deep at least, and at most so much deeper than the first move's.
    look_least = 1024, 1, 2048, 60.0;
    look_more = 0, 0, 2048, 60.0;

    // ----- 8. Reach and exchange -----
    // Centipawns a move can gain beside what its look can still find.
    reach_quiet = 100, -100, 500, 12.0;
    reach_noisy = 180, -100, 800, 16.0;
    // Share (1/1024) by which a full trend widens that.
    reach_trend = 250, 0, 900, 40.0;
    // What an exchange may lose: share (1/256) of the curve at the depth left.
    risk_quiet = 230, 0, 1024, 18.0;
    risk_noisy = 256, 0, 1024, 18.0;

    // ----- 9. The second look -----
    again_middle = 32, -50, 300, 5.0;
    again_half = 40, 4, 400, 6.0;
    again_most = 1024, 0, 3072, 90.0;

    // ----- 10. The histories -----
    // Weight of each table in a quiet move's place, in 1/128 (as it was).
    hist_w_main = 88, 32, 256, 10.0;
    hist_w_pawn = 70, 0, 256, 10.0;
    hist_w_one = 134, 32, 256, 10.0;
    hist_w_two = 125, 32, 256, 10.0;
    hist_w_four = 93, 0, 256, 10.0;
    // Safe checks, value under attack and attacks on dearer pieces beside them (as it was).
    order_check = 9525, 0, 24000, 800.0;
    order_threat = 992, 0, 2400, 90.0;
    order_attack = 3635, 0, 16000, 600.0;
    // Captures: what is taken (1/16), and what one may lose for its place (1/1024) (as it was).
    order_victim = 252, 100, 600, 22.0;
    order_good = 22, 0, 60, 2.5;
    // Order of promotions beside it.
    order_queen = 16000, 0, 40000;
    order_minor = 30000, 0, 60000;
    // A lesson: the most, and the depth that teaches half of it.
    learn_most = 6000, 1000, 16000, 350.0;
    learn_half = 10240, 1024, 40960, 700.0;
    // Shares of it (1/128): the moves tried in vain, captures, a move nothing answers,
    // the moves-after-moves tables, the pawn table.
    learn_blame = 128, 0, 384, 8.0;
    learn_capture = 128, 0, 384, 8.0;
    learn_upset = 40, 0, 256, 7.0;
    learn_cont = 99, 12, 256, 7.0;
    learn_pawn = 128, 12, 256, 7.0;
    // Percent of the from-to table that stay for the next search.
    hist_keep = 86, 40, 100, 3.0;

    // ----- 11. The corrections (as they were) -----
    // Weight of each table, in 1/256.
    corr_pawn = 192, 0, 600, 24.0;
    corr_nonpawn = 275, 0, 600, 24.0;
    corr_minor = 86, 0, 400, 20.0;
    corr_moves = 190, 0, 400, 20.0;
    corr_moves4 = 94, 0, 400, 20.0;
    // Share of an error an entry takes in: by depth, and at most (1/256).
    corr_sum_gain = 46, 8, 160, 5.0;
    corr_sum_rate = 64, 8, 128, 5.0;
    // Bounds of an entry and of one lesson, in centipawns; slots used, as a power of two.
    corr_limit = 48, 12, 127, 4.0;
    corr_clip = 114, 32, 512, 10.0;
    corr_bits = 16, 12, 16;

    // ----- 12. Quiescence -----
    // Centipawns a capture can gain beside its victim, and the share of that (1/128).
    qs_reach = 120, -50, 600, 12.0;
    qs_victim = 128, 64, 256, 7.0;
    // What an exchange must win.
    qs_exchange = 0, -200, 200, 10.0;
    // A result so deep, so close to the window, is an answer.
    qs_near_depth = 3, 1, 12, 0.5;
    qs_near_beta = 11, 0, 100, 2.5;
    qs_near_alpha = 13, 0, 100, 2.5;
    // Evasions tried before quiet ones are left out.
    qs_evasions = 1, 1, 8;

    // ----- The evaluation (as it was) -----
    men_share = 143, 0, 512, 16.0;
    worth_seventh = 885, 400, 1300, 20.0;
    fade = 513, 0, 2048, 90.0;

    // Time: soft limit as a percentage of the per-move budget. It is scaled by
    // tm_share percent less the best move's share of the nodes, and by the
    // root of the distance the expected score covered lately, in thousandths;
    // tm_travel / 1000 brings the average back to one.
    tm_soft = 82, 30, 120, 4.0;
    tm_share = 110, 101, 160, 3.0;
    tm_travel = 740, 150, 1500, 25.0;
    // The clock is planned over the moves that will probably come (`planned` and
    // `portion` in search.rs). These numbers are counts from our own games.
    // A search takes (men + tm_taken_men) / tm_taken_div of its target.
    tm_taken_men = 14, 0, 40, 2.0;
    tm_taken_div = 41, 28, 80, 2.0;
    // Of a thousand men so many are left after a move; and with fewer than
    // tm_end_men it is the last with a chance of 1 / tm_end_div for each missing.
    tm_men_kept = 975, 950, 995, 2.5;
    tm_end_men = 24, 8, 32, 1.5;
    tm_end_div = 440, 150, 2000, 40.0;
    // The plan may ask for so many percent of the usual target: at least, at
    // most, and at most where there is no increment of tm_plan_inc milliseconds.
    tm_plan_least = 70, 40, 100, 3.0;
    tm_plan_most = 150, 100, 250, 6.0;
    tm_plan_bare = 110, 100, 130, 2.0;
    tm_plan_inc = 50, 0, 1000;
    // It looks at most so many moves ahead.
    tm_horizon = 200, 40, 400;
    // With moves to go: percent of what the later moves will leave of their
    // targets that this one may ask for.
    tm_ahead = 50, 0, 100, 5.0;

    // Tests only: the first helper overlooks a stop for this many milliseconds.
    smp_late = 0, 0, 10000;
}

#[cfg(feature = "tune")]
pub fn set(name: &str, value: i32) -> bool {
    match LIST.iter().find(|p| p.name.eq_ignore_ascii_case(name)) {
        Some(p) => {
            p.value.store(value.clamp(p.min, p.max), Relaxed);
            true
        }
        None => false,
    }
}

#[cfg(feature = "tune")]
pub fn print_uci_options() {
    for p in LIST {
        println!("option name {} type spin default {} min {} max {}", p.name, p.default, p.min, p.max);
    }
    // For scripts/spsa.py: each tunable constant's final perturbation.
    for p in LIST.iter().filter(|p| p.step > 0.0) {
        println!("info string spsa {} step {}", p.name, p.step);
    }
}

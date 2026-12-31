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
    // ----- The window at the root -----
    // Aspiration half-width at the start of an iteration.
    asp_delta = 6, 3, 40, 1.2;
    // Wider by the square of the score over this, and by this share (1/128) of
    // itself after every miss.
    asp_score = 15566, 3000, 100000, 1500.0;
    asp_grow = 76, 16, 256, 7.0;
    // What a draw costs the side that is better at the root, and gives the
    // other: this share (1/128) of the root score, up to a limit.
    draw_share = 16, 0, 128, 3.0;
    draw_most = 14, 0, 60, 2.5;
    // The plan: how many moves of the last main line count, and the first
    // iteration that writes it.
    plan_moves = 4, 0, 16, 0.7;
    plan_from = 8, 1, 24, 1.0;

    // ----- What a move's history says -----
    // Weight of each table in a quiet move's history, in 1/128ths.
    hist_w_main = 94, 32, 256, 10.0;
    hist_w_pawn = 70, 0, 256, 10.0;
    hist_w_one = 137, 32, 256, 10.0;
    hist_w_two = 126, 32, 256, 10.0;
    hist_w_four = 83, 0, 256, 10.0;
    // The first plies of the tree have a table of their own (ordering only).
    hist_w_low = 139, 0, 512, 20.0;
    // Learning from a cutoff: min(mult * depth - sub, max), for the quiet
    // that cut, for the quiets tried before it, and for captures.
    hist_mult = 343, 100, 900, 25.0;
    hist_sub = 196, -200, 700, 30.0;
    hist_max = 2833, 1000, 5000, 160.0;
    malus_mult = 433, 100, 900, 25.0;
    malus_sub = 150, -200, 700, 30.0;
    malus_max = 2064, 800, 5000, 160.0;
    // Share (1/128) of it for a quiet that took more nodes than the move that
    // cut, and for one that took fewer.
    malus_dear = 218, 32, 512, 14.0;
    malus_cheap = 131, 0, 256, 7.0;
    capt_mult = 350, 100, 900, 25.0;
    capt_sub = 163, -200, 700, 30.0;
    capt_max = 2448, 800, 5000, 160.0;
    // Share (1/128) of a lesson the continuation and pawn histories take.
    cont_rate = 96, 12, 128, 7.0;
    pawn_rate = 128, 12, 128, 7.0;
    // Plies of depth added to a cutoff's lesson when the evaluation stood at
    // or below alpha.
    hist_surprise = 2, 0, 4, 0.4;
    // Past the caps above each further ply of depth from the eighth adds this.
    learn_deep = 74, 0, 400, 20.0;
    // Percent of the from-to history kept from one search to the next.
    hist_keep = 86, 40, 100, 3.0;
    // The swing of the evaluation at which a quiet move earns by itself.
    hist_swing = 12, 0, 24, 1.0;
    swing_most = 1329, 200, 5000, 110.0;

    // A quiet move that no reply answers, where one was expected to, earns
    // this much for each place it stood back in its list, from the given
    // place on and up to a limit.
    upset_step = 125, 0, 400, 15.0;
    upset_max = 1912, 0, 8000, 200.0;
    upset_from = 4, 1, 20, 1.0;

    // ----- Order of moves -----
    // Bonus for a direct check, and for taking a piece out of reach of a
    // cheaper attacker (malus for moving into one), piece value * w / 32.
    order_check = 9174, 0, 24000, 800.0;
    order_threat = 979, 0, 2400, 90.0;
    // Bonus for attacking a dearer piece from a square no cheaper one attacks.
    order_attack = 3859, 0, 16000, 600.0;
    // Share (1/128) of that for a piece that the reply to an earlier move took.
    order_hit = 133, 0, 512, 14.0;
    // Captures: victim value * w / 16 beside the capture history; exchanges
    // may lose this share of the score (1/1024) and still count as good.
    order_victim = 256, 100, 600, 22.0;
    order_good = 22, 0, 60, 2.5;

    // ----- Static evaluation -----
    // How far (1/128) a hash score that only quiescence stands behind moves
    // the estimate.
    eval_shallow = 63, 0, 128, 7.0;
    // Weight of each correction table, in 1/256ths.
    corr_pawn = 194, 0, 600, 24.0;
    corr_nonpawn = 263, 0, 600, 24.0;
    corr_minor = 93, 0, 400, 20.0;
    corr_moves = 205, 0, 400, 20.0;
    corr_moves4 = 99, 0, 400, 20.0;
    // One result moves a table by (depth + 1) * gain / 16, at most rate, in
    // 1/256ths of the error left. No entry passes limit centipawns, and it
    // leaks in proportion to each step.
    corr_sum_gain = 48, 8, 160, 5.0;
    // The corrections add up, so they are a loop: its gain is
    // (corr_pawn + 2 corr_nonpawn + corr_minor + corr_moves + corr_moves4)
    // * corr_sum_rate / 65536, and must stay at or below 1.25, or an update
    // overshoots the error it answers (scripts/put_params.py holds it).
    corr_sum_rate = 62, 8, 128, 5.0;
    corr_limit = 52, 12, 127, 4.0;
    // An error counts up to this many centipawns.
    corr_clip = 104, 32, 512, 10.0;
    // The least share, in 1/256, that the first lesson of an empty slot moves it by; the
    // n-th after it 2 / (2 + n) of that.
    corr_first = 56, 0, 128, 6.0;
    // Doubt: how large an error the corrections leave, kept in the same slots. What is
    // taken for a place nobody knows, how fast a slot learns (1/256; the first lessons
    // as above), how loud all together speak (1/128), and the least, in centipawns.
    doubt_unknown = 31, 5, 120, 4.0;
    doubt_rate = 45, 4, 160, 6.0;
    doubt_first = 124, 0, 256, 12.0;
    doubt_loud = 137, 0, 400, 12.0;
    doubt_least = 7, 1, 40, 1.0;
    // An error counts up to this many centipawns.
    doubt_clip = 135, 32, 160, 8.0;
    // A part of every margin that no doubt moves: the larger, the more all places are
    // alike (at the upper end nearly the same centipawns everywhere).
    doubt_rest = 7, 0, 2000, 2.0;
    // The mean doubt, by which the margins below are given. (Counted. It is no knob:
    // all margins together do the same.)
    doubt_mean = 34, 5, 120;
    // Slots a side of each table, as a power of two.
    corr_bits = 16, 12, 16;
    // What the network's score is worth by the men on the board (search.rs), and
    // with a pawn of either side a step from promotion, in 1/1024.
    men_share = 143, 0, 512, 16.0;
    worth_seventh = 904, 400, 1300, 20.0;
    // Fifty-move counter: the evaluation loses w / 2048 of itself by move fifty.
    fade = 596, 0, 2048, 90.0;

    // ----- Effort: how much less than a full ply-by-ply search a move gets -----
    // Everything here is in 1/1024 ply. Base: (base + ln(depth) * ln(moves) / div),
    // in hundredths.
    eff_quiet_base = 41, -120, 250, 9.0;
    eff_quiet_div = 262, 150, 400, 12.0;
    eff_noisy_base = 0, -150, 120, 9.0;
    eff_noisy_div = 317, 200, 550, 16.0;
    // Looks are shortened from this depth on.
    eff_from = 2, 1, 6;
    // Facts about the node. Positive terms take depth away.
    eff_cut = 2336, 0, 4096, 130.0;
    eff_cut_blind = 487, 0, 3072, 110.0;
    eff_all = -225, -1024, 2048, 100.0;
    eff_in_check = 450, -1000, 2048, 100.0;
    eff_pv = 951, 0, 6000, 160.0;
    eff_ttpv = 848, 0, 5000, 140.0;
    eff_ttpv_score = 513, -500, 4000, 100.0;
    eff_ttpv_depth = 313, -500, 4000, 100.0;
    eff_worse = 1234, 0, 3072, 110.0;
    // Given back where the doubt is twice that of a mean place; taken where it is less.
    eff_doubt = 330, -1000, 2000, 60.0;
    // How far the others fell short when the hash move was tested alone, per
    // 128 centipawns.
    eff_gap = 343, -300, 2000, 80.0;
    eff_gap_most = 384, 128, 2000;
    // Facts about the move: its history (divisor), a hash move that is a
    // capture, a direct check, an attack on a dearer piece; for a capture that it takes
    // back; and a move of the plan.
    eff_hist_quiet = 11651, 3000, 20000, 600.0;
    eff_hist_noisy = 6671, 2500, 14000, 550.0;
    eff_tt_noisy = 890, 0, 3072, 110.0;
    eff_check = 901, 0, 3072, 110.0;
    eff_attack = 477, -500, 2048, 90.0;
    eff_recapture = 548, -500, 2500, 100.0;
    eff_plan = 354, -500, 2048, 90.0;
    // Facts seen once it is made: the evaluation after it against alpha (each of the
    // first centipawns of a mean place counts this / 128, further ones less: `bent`),
    // counted from that of the mean late move; cutoffs below (per cutoff past the
    // first); and what the hash table knows of the position it leads to.
    eff_after = 2741, 0, 6000, 130.0;
    after_bend = 137, 40, 2000, 25.0;
    after_mean = -104, -400, 0;
    eff_cutoffs = 432, 0, 900, 40.0;
    eff_cutoffs_most = 4, 1, 20;
    eff_child_good = 960, -500, 3072, 110.0;
    eff_child_bad = 788, -500, 3072, 110.0;
    // Given back by how far the best move so far lies below alpha (per 128 centipawns,
    // from the mean on), and taken for moves that already raised it.
    eff_short = 662, -2000, 2000, 140.0;
    short_mean = 32, 0, 200;
    short_most = 256, 64, 1000;
    eff_raised = 312, -500, 2048, 90.0;
    // Among the first replies to the move we are about to play.
    eff_refute = 950, -500, 3072, 180.0;
    refute_moves = 8, 1, 40, 1.2;
    // Share (1/128) of the effort spared that late moves get back at a node of
    // the principal variation, and at one that once was.
    eff_pv_share = 40, 0, 128, 8.0;
    eff_ttpv_share = 37, 0, 128, 8.0;
    // Added to the first look at a PV node after all limits: to every move,
    // and to the second to fifth once more.
    eff_pv_first = 140, 0, 512, 40.0;
    eff_pv_after = 533, 0, 1024, 60.0;
    // The last of these first moves.
    pv_first = 5, 1, 20;
    // The first move of an expected cut node, from this depth on, loses this
    // much for each 128 centipawns the evaluation lies above beta.
    lead_depth = 5, 2, 14, 0.6;
    lead_high = 325, 0, 1024, 40.0;
    lead_most = 384, 64, 2000;
    // The first move of a node whose evaluation lies at most so far below beta gets a ply
    // more, with so many plies to go.
    close_call = 52, 0, 200, 6.0;
    close_from = 2, 1, 8, 0.4;
    close_to = 4, 1, 12, 0.5;
    // After a reduced search beats alpha: a ply less where it beats the best before by less
    // than this, or where the evaluation after the move had stood this far above alpha.
    again_shallower = 19, 0, 60, 3.0;
    again_expected = 61, -100, 400, 12.0;
    // Quiescence is not believed about a quiet move that beats alpha by no more than this.
    again_leaf = 18, 0, 150, 3.5;
    // No line grows past this many quarters of the iteration's depth by looks made deeper.
    longest = 8, 4, 16;
    // The table answers for a node only while the fifty-move counter stands below this.
    tt_counter = 90, 0, 100;

    // ----- Leaving moves out -----
    // Share of the node's facts (1/1024) in the effort used for it, and how much the
    // variation marks count there on top, against the move: at prune_node they do not
    // count, above it they leave more out.
    prune_node = 486, 0, 1200, 60.0;
    prune_mark = 459, -500, 2000, 60.0;
    // Quiets with alpha so far above the evaluation: base + mult per ply of effort.
    fut_base = 103, 0, 300, 12.0;
    fut_mult = 49, 5, 200, 6.0;
    // Captures: the same with the victim added.
    cfut_base = 253, 0, 600, 24.0;
    cfut_mult = 187, 30, 500, 18.0;
    // What the history of the capture adds to it (1/1024).
    cfut_hist = 125, 0, 512, 16.0;
    // Late moves: (base + depth^2) * mul / 100, less when not improving (percent).
    lmp_base = 5, 0, 12, 0.7;
    lmp_mul = 98, 30, 250, 6.0;
    lmp_worse = 48, 25, 100, 4.0;
    // Up to this multiple (1/128) of the count a quiet with a good history is
    // tried; and the first moves of a main-line node always are.
    lmp_praised = 267, 128, 1024, 20.0;
    lmp_rivals = 4, 1, 12, 0.6;
    // Where the best move so far falls short of the evaluation: as many quiets
    // again for each so many centipawns, at most so many times, and the history
    // a quiet is excused for each centipawn.
    promise_unit = 23, 5, 200, 2.5;
    promise_most = 9, 0, 40, 0.8;
    promise_spare = 254, 0, 1000, 20.0;
    // History below -(w per ply of effort + spare).
    hist_prune = 4997, 500, 10000, 350.0;
    hist_spare = 6405, 0, 20000, 700.0;
    // Exchanges: quiets may lose w * effort^2, captures w * depth.
    see_quiet = 17, 3, 60, 2.2;
    // More for a quiet move of a piece that something cheaper attacks.
    see_hung = 233, 0, 800, 25.0;
    see_noisy = 82, 15, 220, 8.0;
    see_hist = 17, 0, 64, 3.0;
    // A quiet that leaves a piece hanging, up to this effort (1/1024 ply).
    hang_reach = 4106, 0, 12000, 400.0;

    // ----- The hash move against the others -----
    se_depth = 7, 3, 10, 0.5;
    // How many plies less than the node the hash score may have been searched.
    se_known = 4, 1, 8, 0.4;
    // Depth of the test, percent of the depth left.
    se_share = 47, 30, 75, 2.5;
    // How far below the hash score the others are asked for, per ply in 1/16 centipawn,
    // and more at a node that once was on a principal variation.
    se_margin = 11, 2, 48, 1.5;
    se_former = 8, 0, 48, 2.5;
    // Extension: one ply, and up to two more as the gap grows to these.
    se_second = 17, 0, 120, 5.0;
    se_third = 145, 0, 600, 12.0;
    // The gap a PV node asks before the second ply.
    se_pv = 91, 0, 400, 16.0;
    // Longer extensions allowed on one path.
    se_most = 12, 4, 40, 2.0;
    // Taken off when the others hold as well.
    se_neg_beta = 2119, 0, 4096, 150.0;
    se_neg_cut = 2073, 0, 4096, 150.0;
    se_neg_alpha = 1048, 0, 3072, 120.0;
    // Share of the measured lead over beta several cutting moves return.
    se_multi = 63, 0, 100, 6.0;

    // Without a hash move a node that matters is searched a ply shallower from
    // this depth on.
    blind_from = 4, 2, 12, 0.4;
    // A cutoff's score is drawn towards beta, with this weight (1/128) against
    // one a ply for the score.
    beta_weight = 131, 0, 1024, 14.0;

    // ----- Leaving nodes early -----
    // Estimate above beta by mult * depth + curve * depth^2 / 16, less where the
    // evaluation rises, more where the hash move is quiet or a principal variation once
    // went through; at least so much a ply. And the share of the lead that is kept.
    // (The margin has to grow faster than depth: a wrong cut under a flat one comes back
    // in every iteration. With 20 and 8 the draft lost 30 +/- 16 at 200,000 nodes.)
    rfp_margin = 41, 5, 100, 4.0;
    rfp_curve = 32, 0, 80, 4.0;
    rfp_better = 77, 0, 160, 7.0;
    rfp_quiet = 28, 0, 120, 6.0;
    rfp_former = 294, 0, 1000, 40.0;
    rfp_least = 4, 0, 20, 0.7;
    rfp_keep = 50, 0, 100, 6.0;
    // From this depth on such a cut asks first whether the side may be in a squeeze.
    rfp_squeeze = 3, 1, 128;
    // Null move: base + depth * slope + lead / div plies, in 1/1024 ply.
    nmp_base = 5062, 2048, 9000, 250.0;
    // From this depth on.
    nmp_depth = 3, 1, 8;
    nmp_slope = 370, 100, 700, 25.0;
    nmp_lead_div = 121, 30, 600, 12.0;
    // Most that the lead may add.
    nmp_most = 3798, 512, 8192, 250.0;
    // The lead of the evaluation it asks for, and how much less for each ply.
    nmp_lead = 25, -50, 200, 6.0;
    nmp_deep = 5, 0, 40, 1.5;
    // Not trusted by itself where the side has one piece beside its pawns and
    // at most this many moves that lose nothing: then a move must beat beta
    // too, at this percentage of the depth.
    nmp_few = 12, 0, 30, 1.0;
    nmp_look = 72, 20, 100, 5.0;
    // Off, no null-move cut is checked at all.
    f_null_check = 1, 0, 1;
    // ProbCut: a capture that beats beta by this much at reduced depth.
    probcut_depth = 5, 1, 8, 0.5;
    // Plies its search is shallower than the node.
    probcut_less = 6, 1, 8, 0.4;
    probcut_margin = 148, 40, 400, 14.0;
    probcut_better = 41, 0, 150, 8.0;
    // At least so many centipawns, whatever the doubt.
    probcut_least = 20, 0, 100;

    // ----- Quiescence -----
    // A hash score of at least this depth that comes so near to beta, or to
    // alpha, is an answer.
    qs_near_depth = 3, 1, 8, 0.4;
    qs_near_beta = 10, 0, 80, 2.0;
    qs_near_alpha = 13, 0, 80, 2.0;
    // Evasions tried before the quiet ones are left out, off the main line.
    qs_evasions = 1, 1, 6, 0.3;
    // Unless the best is this far below what the evaluation before the check promised.
    promise_evade = 44, 0, 400, 6.0;
    // A capture must reach alpha with this much to spare.
    qs_fut = 177, 30, 450, 12.0;
    qs_victim = 96, 30, 140, 5.0;
    qs_see = -37, -150, 100, 9.0;
    // Captures tried before the rest, except recaptures, are left out.
    qs_moves = 3, 1, 12, 0.6;
    // Percent of a stand-pat lead over beta that is kept.
    qs_keep = 55, 0, 100, 6.0;

    // Time: soft limit as a percentage of the per-move budget. It is scaled by
    // tm_share percent less the best move's share of the nodes, and by the
    // root of the distance the expected score covered lately, in thousandths;
    // tm_travel / 1000 brings the average back to one.
    tm_soft = 82, 30, 120, 4.0;
    tm_share = 110, 101, 160, 3.0;
    tm_travel = 740, 150, 1500, 25.0;
    // A dead draw: the expected score of the last iterations within so many thousandths
    // of a half. Then an iteration ends at the latest at this percentage of the target.
    tm_dead = 3, 0, 50;
    tm_dead_most = 200, 100, 1000;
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

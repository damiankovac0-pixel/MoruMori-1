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
    // ----- Parts of two searches -----
    // At 0 each is as the search of the line of 0.3.5 has it, with the constants `m_*`; at 1
    // as draft C has it, with those of the same name without it.
    // The null move.
    x_null = 0, 0, 1;
    // Ending a node by its estimate, and how a cut is drawn towards beta.
    x_reverse = 0, 0, 1;
    // ProbCut.
    x_probcut = 0, 0, 1;
    // Plies the node itself gains or loses before its moves.
    x_node = 0, 0, 1;
    // The test of the hash move, and what it earns or costs.
    x_test = 0, 0, 1;
    // Quiets left out by their number.
    x_count = 0, 0, 1;
    // Quiets left out because the evaluation or their history speaks against them.
    x_hope = 0, 0, 1;
    // Moves left out for what an exchange loses, and captures for what they win.
    x_loss = 0, 0, 1;
    // How much effort a late move is spared.
    x_effort = 0, 0, 1;
    // The second look, and the depth of a first move.
    x_look = 0, 0, 1;
    // What histories learn and how they weigh.
    x_hist = 0, 0, 1;
    // What the evaluation is corrected by, and how it fades.
    x_corr = 0, 0, 1;
    // Quiescence.
    x_quiesce = 0, 0, 1;
    // The window at the root, the worth of a draw, the end of a dead one.
    x_root = 0, 0, 1;
    // Asked by nobody: what the deal reads for a switch that does nothing.
    empty_one = 0, 0, 1;
    empty_two = 0, 0, 1;

    // ----- Constants of the parts at 0 -----
    m_asp_score = 16000, 3000, 100000, 1500.0;
    m_asp_grow = 73, 16, 256, 7.0;
    m_draw_share = 14, 0, 128, 3.0;
    m_hist_w_main = 88, 32, 256, 10.0;
    m_hist_w_pawn = 70, 0, 256, 10.0;
    m_hist_w_one = 134, 32, 256, 10.0;
    m_hist_w_two = 125, 32, 256, 10.0;
    m_hist_w_four = 93, 0, 256, 10.0;
    m_hist_w_low = 151, 0, 512, 20.0;
    m_hist_mult = 330, 100, 900, 25.0;
    m_hist_sub = 180, -200, 700, 30.0;
    m_hist_max = 2864, 1000, 5000, 160.0;
    m_malus_mult = 505, 100, 900, 25.0;
    m_malus_sub = 155, -200, 700, 30.0;
    m_malus_max = 2033, 800, 5000, 160.0;
    m_malus_dear = 212, 32, 512, 14.0;
    m_malus_cheap = 124, 0, 256, 7.0;
    m_capt_mult = 342, 100, 900, 25.0;
    m_capt_sub = 175, -200, 700, 30.0;
    m_capt_max = 2421, 800, 5000, 160.0;
    m_cont_rate = 99, 12, 128, 7.0;
    m_learn_deep = 67, 0, 400, 20.0;
    m_hist_keep = 84, 40, 100, 3.0;
    m_hist_swing = 10, 0, 24, 1.0;
    m_swing_most = 1297, 200, 5000, 110.0;
    m_upset_step = 101, 0, 400, 15.0;
    m_upset_max = 1865, 0, 8000, 200.0;
    m_order_check = 9525, 0, 24000, 800.0;
    m_order_threat = 992, 0, 2400, 90.0;
    m_order_attack = 3635, 0, 16000, 600.0;
    m_order_hit = 136, 0, 512, 14.0;
    m_order_victim = 252, 100, 600, 22.0;
    m_eval_shallow = 62, 0, 128, 7.0;
    m_corr_pawn = 192, 0, 600, 24.0;
    m_corr_nonpawn = 275, 0, 600, 24.0;
    m_corr_minor = 86, 0, 400, 20.0;
    m_corr_moves = 190, 0, 400, 20.0;
    m_corr_moves4 = 94, 0, 400, 20.0;
    m_corr_sum_gain = 46, 8, 160, 5.0;
    m_corr_sum_rate = 64, 8, 128, 5.0;
    m_corr_limit = 48, 12, 127, 4.0;
    m_corr_clip = 114, 32, 512, 10.0;
    m_worth_seventh = 885, 400, 1300, 20.0;
    m_fade = 513, 0, 2048, 90.0;
    m_eff_quiet_base = 30, -120, 250, 9.0;
    m_eff_quiet_div = 227, 150, 400, 12.0;
    m_eff_noisy_base = -3, -150, 120, 9.0;
    m_eff_noisy_div = 317, 200, 550, 16.0;
    m_eff_cut = 2375, 0, 4096, 130.0;
    m_eff_cut_blind = 673, 0, 3072, 110.0;
    m_eff_all = -244, -1024, 2048, 100.0;
    m_eff_in_check = 468, -1000, 2048, 100.0;
    m_eff_pv = 994, 0, 6000, 160.0;
    m_eff_ttpv = 495, 0, 5000, 140.0;
    m_eff_ttpv_score = 276, -500, 4000, 100.0;
    m_eff_ttpv_depth = 309, -500, 4000, 100.0;
    m_eff_worse = 1308, 0, 3072, 110.0;
    m_eff_doubt = 525, -500, 2000, 90.0;
    m_eff_behind = 221, -500, 1500, 80.0;
    m_eff_hist_quiet = 11284, 3000, 20000, 600.0;
    m_eff_hist_noisy = 6478, 2500, 14000, 550.0;
    m_eff_tt_noisy = 905, 0, 3072, 110.0;
    m_eff_check = 1020, 0, 3072, 110.0;
    m_eff_danger = 20, -100, 400, 20.0;
    m_eff_attack = 457, -500, 2048, 90.0;
    m_eff_recapture = 612, -500, 2500, 100.0;
    m_eff_road = 845, -500, 3072, 200.0;
    m_eff_idle = 620, -500, 2048, 130.0;
    m_eff_plan = 410, -500, 2048, 90.0;
    m_eff_cutoffs = 404, 0, 900, 40.0;
    m_eff_after = 748, -300, 1500, 70.0;
    m_eff_child_good = 1132, -500, 3072, 110.0;
    m_eff_child_bad = 622, -500, 3072, 110.0;
    m_eff_threat = 512, -500, 2048, 90.0;
    m_threat_loss = 100, 0, 400, 14.0;
    m_eff_unseen = 459, -500, 2048, 90.0;
    m_eff_steps = 661, -500, 2048, 110.0;
    m_steps_late = 1950, 0, 6000, 180.0;
    m_eff_back = 988, -500, 3072, 150.0;
    m_eff_refute = 1001, -500, 3072, 180.0;
    m_refute_moves = 8, 1, 40, 1.2;
    m_eff_gap = 262, -300, 2000, 80.0;
    m_eff_alone = -1, -1024, 2048, 100.0;
    m_eff_raised = 295, -500, 2048, 90.0;
    m_eff_over = 299, 0, 960, 100.0;
    m_eff_pv_share = 43, 0, 128, 8.0;
    m_eff_ttpv_share = 31, 0, 128, 8.0;
    m_eff_pv_first = 163, 0, 512, 40.0;
    m_eff_pv_after = 516, 0, 1024, 60.0;
    m_eff_first = 3211, 1500, 6000, 200.0;
    m_lead_depth = 5, 2, 14, 0.6;
    m_lead_high = 336, 0, 1024, 40.0;
    m_again_deeper = 43, 5, 150, 6.0;
    m_again_shallower = 17, 0, 60, 3.0;
    m_again_expected = 45, -100, 400, 12.0;
    m_again_leaf = 16, 0, 150, 3.5;
    m_again_back = 2933, 1024, 8000, 300.0;
    m_again_drop = 122, 20, 500, 25.0;
    m_prune_depth = 60, 5, 60, 1.0;
    m_prune_node = 491, 0, 1200, 60.0;
    m_prune_mark = 444, -500, 2000, 60.0;
    m_fut_base = 84, 0, 250, 12.0;
    m_fut_mult = 60, 15, 200, 6.0;
    m_fut_doubt = 122, 0, 512, 24.0;
    m_cfut_base = 251, 0, 600, 24.0;
    m_cfut_mult = 200, 30, 500, 18.0;
    m_lmp_base = 5, 0, 12, 0.7;
    m_lmp_mul = 136, 40, 250, 8.0;
    m_lmp_worse = 48, 25, 100, 4.0;
    m_lmp_few = 96, 32, 256, 5.0;
    m_lmp_praised = 267, 128, 1024, 20.0;
    m_promise_unit = 24, 5, 200, 2.5;
    m_promise_most = 8, 0, 40, 0.8;
    m_promise_spare = 249, 0, 1000, 20.0;
    m_hist_prune = 4706, 500, 10000, 350.0;
    m_hist_spare = 5298, 0, 20000, 700.0;
    m_see_quiet = 18, 3, 60, 2.2;
    m_see_hung = 216, 0, 800, 25.0;
    m_see_noisy = 86, 15, 220, 8.0;
    m_see_hist = 16, 0, 64, 3.0;
    m_se_depth = 5, 3, 10, 0.5;
    m_se_known = 6, 1, 8, 0.4;
    m_se_share = 50, 30, 75, 2.5;
    m_se_margin = 3, 2, 48, 1.5;
    m_se_former = 8, 0, 48, 2.5;
    m_se_second = 16, 0, 120, 5.0;
    m_se_third = 147, 0, 600, 12.0;
    m_se_pv = 174, 0, 400, 16.0;
    m_se_doubt = 79, 0, 256, 12.0;
    m_se_most = 10, 4, 40, 2.0;
    m_se_neg_beta = 1985, 0, 4096, 150.0;
    m_se_neg_cut = 2073, 0, 4096, 150.0;
    m_se_neg_alpha = 1048, 0, 3072, 120.0;
    m_se_multi = 61, 0, 100, 6.0;
    m_blind_from = 5, 2, 12, 0.4;
    m_beta_weight = 139, 0, 1024, 14.0;
    m_rfp_margin = 31, 8, 150, 5.0;
    m_rfp_curve = 40, 0, 80, 4.0;
    m_rfp_better = 79, 0, 150, 7.0;
    m_rfp_swing = 29, 0, 100, 5.0;
    m_rfp_doubt = 84, 0, 512, 24.0;
    m_rfp_quiet = 29, 0, 120, 6.0;
    m_rfp_keep = 52, 0, 100, 6.0;
    m_nmp_base = 5663, 2048, 8192, 250.0;
    m_nmp_slope = 377, 100, 700, 25.0;
    m_nmp_eval_div = 184, 80, 500, 16.0;
    m_nmp_most = 3072, 512, 8192, 250.0;
    m_nmp_margin_base = 100, 0, 400, 20.0;
    m_nmp_margin_depth = 29, 0, 60, 2.5;
    m_null_told = 66, 0, 128, 7.0;
    m_calm_depth = 6, 2, 16, 0.5;
    m_calm_lead = 17, -100, 300, 4.0;
    m_nmp_look = 75, 20, 100, 5.0;
    m_probcut_depth = 5, 1, 8, 0.5;
    m_probcut_less = 6, 1, 8, 0.4;
    m_probcut_margin = 153, 40, 400, 14.0;
    m_probcut_better = 36, 0, 150, 8.0;
    m_qs_near_depth = 3, 1, 8, 0.4;
    m_qs_near_beta = 11, 0, 80, 2.0;
    m_qs_near_alpha = 13, 0, 80, 2.0;
    m_qs_evasions = 1, 1, 6, 0.3;
    m_promise_evade = 46, 0, 400, 6.0;
    m_qs_fut = 173, 30, 450, 12.0;
    m_qs_victim = 96, 30, 140, 5.0;
    m_qs_see = -36, -150, 100, 9.0;
    m_qs_moves = 3, 1, 12, 0.6;
    m_qs_keep = 58, 0, 100, 6.0;
    m_path_one = 3, -64, 96, 16.0;
    m_path_two = -1, -64, 96, 16.0;
    m_eff_swing = 108, -2000, 2000, 140.0;
    m_eff_men = 41, -480, 640, 80.0;
    m_eff_ply = -47, -1000, 1000, 100.0;
    m_eff_place = 183, -1500, 1500, 150.0;
    m_eff_short = -618, -2000, 2000, 140.0;
    m_eff_settled = 58, -1500, 1500, 70.0;
    m_lmp_trend = -9, -100, 100, 6.0;
    m_fut_trend = 170, -300, 300, 30.0;
    m_fut_men = -16, -140, 200, 20.0;
    m_see_behind = -7, -128, 256, 20.0;
    m_rfp_trend = 7, -200, 200, 20.0;
    m_rfp_men = -15, -150, 150, 30.0;
    m_rfp_place = -5, -160, 160, 16.0;
    m_rfp_hung = 20, -150, 200, 20.0;
    m_nmp_trend = -14, -200, 200, 20.0;
    m_nmp_doubt = 24, -200, 256, 16.0;
    m_nmp_men = -11, -900, 900, 90.0;
    m_probcut_doubt = -10, -200, 256, 16.0;
    m_se_trust = -28, -100, 100, 14.0;
    m_se_lead = -6, -200, 200, 30.0;
    m_se_over = 191, -2000, 2000, 200.0;
    m_qs_doubt = 35, -300, 400, 30.0;
    m_qs_men = 2, -120, 120, 10.0;
    // What a helper does otherwise than the first thread (added or taken off).
    aid_effort = 17, -1024, 1024;
    aid_ply = 8, -800, 800;
    aid_count = 21, -100, 40;
    aid_history = -238, -8000, 5930;
    aid_futility = -1, -160, 160;
    aid_reverse = -6, -40, 8;
    aid_null = -144, -3000, 3000;
    aid_test = -2, -20, 15;
    aid_second = -5, -17, 60;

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
    eff_quiet_base = 49, -120, 250, 9.0;
    eff_quiet_div = 262, 150, 400, 12.0;
    eff_noisy_base = 8, -150, 120, 9.0;
    eff_noisy_div = 317, 200, 550, 16.0;
    // Looks are shortened from this depth on.
    eff_from = 2, 1, 6;
    // Facts about the node. Positive terms take depth away.
    eff_cut = 2336, 0, 4096, 130.0;
    eff_cut_blind = 487, 0, 3072, 110.0;
    eff_all = -225, -1024, 2048, 100.0;
    eff_in_check = 532, -1000, 2048, 100.0;
    eff_pv = 951, 0, 6000, 160.0;
    eff_ttpv = 848, 0, 5000, 140.0;
    eff_ttpv_score = 513, -500, 4000, 100.0;
    eff_ttpv_depth = 313, -500, 4000, 100.0;
    eff_worse = 1234, 0, 3072, 110.0;
    // How far the others fell short when the hash move was tested alone, per
    // 128 centipawns.
    eff_gap = 466, -300, 2000, 80.0;
    eff_gap_most = 283, 128, 2000;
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
    // first centipawns counts this / 128, further ones less: `bent`),
    // counted from that of the mean late move; cutoffs below (per cutoff past the
    // first); and what the hash table knows of the position it leads to.
    eff_after = 4120, 0, 6000, 130.0;
    after_bend = 91, 40, 2000, 25.0;
    after_mean = -69, -400, 0;
    eff_cutoffs = 432, 0, 900, 40.0;
    eff_cutoffs_most = 4, 1, 20;
    eff_child_good = 960, -500, 3072, 110.0;
    eff_child_bad = 788, -500, 3072, 110.0;
    // Given back by how far the best move so far lies below alpha (per 128 centipawns,
    // from the mean on), and taken for moves that already raised it.
    eff_short = 869, -2000, 2000, 140.0;
    short_mean = 24, 0, 200;
    short_most = 195, 64, 1000;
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
    lead_high = 479, 0, 1024, 40.0;
    lead_most = 261, 64, 2000;
    // The first move of a node whose evaluation lies at most so far below beta gets a ply
    // more, with so many plies to go.
    close_call = 38, 0, 200, 6.0;
    close_from = 2, 1, 8, 0.4;
    close_to = 4, 1, 12, 0.5;
    // After a reduced search beats alpha: a ply less where it beats the best before by less
    // than this, or where the evaluation after the move had stood this far above alpha.
    again_shallower = 19, 0, 60, 3.0;
    again_expected = 41, -100, 400, 12.0;
    // Quiescence is not believed about a quiet move that beats alpha by no more than this.
    again_leaf = 13, 0, 150, 3.5;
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
    fut_base = 98, 0, 300, 12.0;
    fut_mult = 47, 5, 200, 6.0;
    // Captures: the same with the victim added.
    cfut_base = 235, 0, 600, 24.0;
    cfut_mult = 173, 30, 500, 18.0;
    // What the history of the capture adds to it (1/1024).
    cfut_hist = 116, 0, 512, 16.0;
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
    promise_unit = 16, 5, 200, 2.5;
    promise_most = 9, 0, 40, 0.8;
    promise_spare = 369, 0, 1000, 20.0;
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
    se_margin = 8, 2, 48, 1.5;
    se_former = 6, 0, 48, 2.5;
    // Extension: one ply, and up to two more as the gap grows to these.
    se_second = 12, 0, 120, 5.0;
    se_third = 106, 0, 600, 12.0;
    // The gap a PV node asks before the second ply.
    se_pv = 67, 0, 400, 16.0;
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
    // in every iteration. With half of these two the draft lost 30 +/- 16 at 200,000 nodes.)
    rfp_margin = 31, 5, 100, 4.0;
    rfp_curve = 24, 0, 80, 4.0;
    rfp_better = 57, 0, 160, 7.0;
    rfp_quiet = 21, 0, 120, 6.0;
    rfp_former = 219, 0, 1000, 40.0;
    rfp_least = 3, 0, 20, 0.7;
    rfp_keep = 50, 0, 100, 6.0;
    // From this depth on such a cut asks first whether the side may be in a squeeze.
    rfp_squeeze = 3, 1, 128;
    // Null move: base + depth * slope + lead / div plies, in 1/1024 ply.
    nmp_base = 5062, 2048, 9000, 250.0;
    // From this depth on.
    nmp_depth = 3, 1, 8;
    nmp_slope = 370, 100, 700, 25.0;
    nmp_lead_div = 86, 30, 600, 12.0;
    // Most that the lead may add.
    nmp_most = 3798, 512, 8192, 250.0;
    // The lead of the evaluation it asks for, and how much less for each ply.
    nmp_lead = 18, -50, 200, 6.0;
    nmp_deep = 4, 0, 40, 1.5;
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
    probcut_margin = 116, 40, 400, 14.0;
    probcut_better = 32, 0, 150, 8.0;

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
    qs_fut = 171, 30, 450, 12.0;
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

const _: [fn() -> i32; 2] = [empty_one, empty_two];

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

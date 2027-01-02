"""patch.py TREE: put the counter (kinds.rs) into a tree of the engine; every anchor has to be there as often as said."""
import os, re, shutil, sys
T = sys.argv[1]; H = os.path.dirname(os.path.abspath(__file__))
shutil.copy(f"{H}/kinds.rs", f"{T}/src/kinds.rs")
K = "crate::kinds::"
class File:
    def __init__(s, p): s.p = f"{T}/{p}"; s.t = open(s.p).read()
    def put(s, old, new, n=1, lo="", hi=""):
        a = s.t.index(lo) if lo else 0; b = s.t.index(hi, a + 1) if hi else len(s.t)
        part = s.t[a:b]; assert part.count(old) == n, (s.p, old, part.count(old)); s.t = s.t[:a] + part.replace(old, new) + s.t[b:]
    def save(s): open(s.p, "w").write(s.t)
# units: 0 evaluations 1 early ones 2 plies stepped 3 views built anew 4 piece rows 5 threat rows 6 looks into the table 7 noisy lists
# 8 noisy moves 9 quiet lists 10 quiet moves 11 questions to an exchange 12 exchanges walked 13 captures in them 14 moves played 15 moves handed out
# 16 lookups 17 corrections 18 stores 19 recaptures in one step 20 histories read 21 looks that found nothing 22 nodes below 23 dangers outside a lookup
m = File("src/main.rs"); m.put("mod machine;\n", "mod kinds;\nmod machine;\n"); m.put('        Some("perft")', '        Some("kinds") => kinds::run(&args[1..]),\n        Some("perft")'); m.save()
s = File("src/search.rs")
Q, S = "    fn qsearch(", "    fn search_on("
s.put("    fn qsearch(&mut self, pos: &Position, mut alpha: i32, beta: i32, ply: usize) -> i32 {\n",
      f"""    fn qsearch(&mut self, pos: &Position, alpha: i32, beta: i32, ply: usize) -> i32 {{
        {K}enter(512 + 256 * pos.in_check() as u16);
        let v = self.qsearch_in(pos, alpha, beta, ply);
        {K}leave();
        v
    }}
    #[inline(always)]
    fn qsearch_in(&mut self, pos: &Position, mut alpha: i32, beta: i32, ply: usize) -> i32 {{
""")
Q = "    fn qsearch_in("; QE = "    /// The hash move against all others"
s.put("        let entry = self.probe(pos, ply);\n", f"        {K}at(1);\n        let entry = self.probe(pos, ply);\n", 1, Q, QE)
s.put("        let (raw_eval, static_eval);\n", f"        {K}at(2);\n        let (raw_eval, static_eval);\n", 1, Q, QE)
s.put("        if !in_check && !tt_move.is_noisy() {\n", f"        {K}at(4);\n        if !in_check && !tt_move.is_noisy() {{\n", 1, Q, QE)
s.put("        let bound = if best >= beta {", f"        {K}at(if best >= beta {{ 5 }} else if tried == 0 {{ 6 }} else {{ 7 }});\n        let bound = if best >= beta {{", 1, Q, QE)
# the node with depth
i = s.t.index(S); j = s.t.index("    ) -> i32 {\n", i); head = s.t[i:j + len("    ) -> i32 {\n")]
outer = head.replace("mut alpha", "alpha").replace("mut beta", "beta").replace("mut depth", "depth")
s.t = s.t.replace(head, outer + f"        {K}enter({K}depth(depth) + 256 * pos.in_check() as u16);\n        let v = self.search_in(pos, alpha, beta, depth, ply, cut_node);\n        {K}leave();\n        v\n    }}\n    #[allow(clippy::too_many_arguments)]\n    #[inline(always)]\n" + head.replace("fn search_on(", "fn search_in("))
S = "    fn search_in("; SE = "    /// One iteration at the root, in a window"
s.put("        let entry = if testing { None }", f"        {K}at(1);\n        {K}flag(128, testing);\n        let entry = if testing {{ None }}", 1, S, SE)
for label, text in [(2, "        // ----- Where the node stands -----\n"), (3, "        // What the opponent would do if we passed.\n"), (4, "            // ProbCut: a capture that beats beta by a margin"), (5, "        // ----- The hash move against the others -----\n"), (6, "        // ----- The facts of the node, as effort spared")]:
    s.put(text, f"        {K}at({label});\n" + text, 1, S, SE)
s.put("        // ----- What the tables learn from it -----\n", f"        {K}at(if best_score >= beta {{ 8 - (tried == 1) as u16 }} else {{ 9 }});\n        let section = {K}sec(6);\n        // ----- What the tables learn from it -----\n", 1, S, SE)
s.put("        if root || testing { best_score } else { self.no_less(pos, ply, best_score) }\n", f"        {K}sec(section);\n        if root || testing {{ best_score }} else {{ self.no_less(pos, ply, best_score) }}\n", 1, S, SE)
# sections
def wrap(f, name, sig, call, section, unit=None, before="", attr="    #[inline(always)]\n"):
    """sig: the whole head line of the function; it becomes name_in, and a new one of the old name counts."""
    new = sig.replace(f"fn {name}", f"fn {name}_in", 1)
    plain = sig.replace("mut depth", "depth")
    f.put(sig, plain + f"        let old = {K}sec({section});\n" + (f"        {K}add({unit}, 1);\n" if unit is not None else "") + f"        let v = {call};\n        {K}sec(old);\n        v\n    }}\n" + attr + new)
wrap(s, "evaluate", "    fn evaluate(&mut self, pos: &Position, ply: usize) -> i32 {\n", "self.evaluate_in(pos, ply)", 1, 0)
wrap(s, "correction", "    fn correction(&self, pos: &Position, ply: usize) -> i32 {\n", "self.correction_in(pos, ply)", 7, 17)
wrap(s, "next", "    fn next(&mut self, pos: &Position, w: &Worker, at: Option<&Lookup>) -> Option<Move> {\n", "self.next_in(pos, w, at)", 2, 15, attr="")
wrap(s, "play", "    fn play(&mut self, pos: &Position, next: &mut Position, mv: Move, ply: usize) {\n", "self.play_in(pos, next, mv, ply)", 5, 14)
wrap(s, "lookup", "    fn lookup<'a>(&self, pos: &Position, ply: usize, room: &'a mut MaybeUninit<Lookup>) -> &'a Lookup {\n", "self.lookup_in(pos, ply, room)", 4, 16)
s.put("        let v = self.evaluate_in(pos, ply);\n", f"        {K}asks();\n        let v = self.evaluate_in(pos, ply);\n")
s.put("                let raw = self.evaluate(next, ply + 1);\n", f"                {K}add(1, 1);\n                let raw = self.evaluate(next, ply + 1);\n")
wrap(s, "probe", "    fn probe(&self, pos: &Position, ply: usize) -> Option<TTEntry> {\n", "self.probe_in(pos, ply)", 8, 6)
s.put("        let v = self.probe_in(pos, ply);\n", f"        let v = self.probe_in(pos, ply);\n        {K}add(21, v.is_none() as usize);\n")
for d in ("                            && beats(rfp_hung() * Danger::new(pos)", "            && Danger::new(pos).threatened == 0\n"):
    s.put(d, d.replace("Danger::new(pos)", f"{{ {K}add(23, 1); Danger::new(pos) }}"), 1, S, SE)
s.put("        pos.gen_moves(&mut self.list, true, false);\n", f"        pos.gen_moves(&mut self.list, true, false);\n        {K}add(7, 1);\n        {K}add(8, self.list.len);\n", 1, "    fn generate_noisy(", "    fn generate_quiets(")
s.put("            pos.gen_moves(&mut self.list, false, true);\n", f"            pos.gen_moves(&mut self.list, false, true);\n            {K}add(9, 1);\n            {K}add(10, self.list.len - start);\n", 1, "    fn generate_quiets(")
s.put("    fn quiet_history(&self, pos: &Position, mv: Move, at: &Lookup) -> i32 {\n", f"    fn quiet_history(&self, pos: &Position, mv: Move, at: &Lookup) -> i32 {{\n        {K}add(20, 1);\n")
i = s.t.index("    pub fn iterate("); j = s.t.index("{\n", i) + 2; s.t = s.t[:j] + f"        {K}begin();\n" + s.t[j:]
s.save()
p = File("src/position.rs")
wrap(p, "see_ge", "    pub fn see_ge(&self, mv: Move, threshold: i32) -> bool {\n", "self.see_ge_in(mv, threshold)", 3, 11)
i = p.t.index("    fn outlasts_exchange"); j = p.t.index("{\n", i) + 2; p.t = p.t[:j] + f"        {K}add(12, 1);\n" + p.t[j:]
i = p.t.index("let (taker, square) = self.cheapest(foes);", i); p.t = p.t[:i] + f"{K}add(13, 1);\n            " + p.t[i:]
p.save()
n = File("src/nnue_threats.rs")
names = dict(PLIES=2, REFRESHES=3, PIECE_ROWS=4, THREAT_ROWS=5)
i = n.t.index("macro_rules! count {"); j = n.t.index("\n}\n", i) + 3
n.t = n.t[:i] + "macro_rules! count {\n" + "".join(f"    ({k}, $n:expr) => {{ {K}add({v}, $n as usize) }};\n" for k, v in names.items()) + "    ($c:ident, $n:expr) => {};\n}\n" + n.t[j:]
if "    fn recapture(" in n.t:
    i = n.t.index("    fn recapture("); j = n.t.index("{\n", i) + 2; n.t = n.t[:j] + f"        {K}add(19, 1);\n" + n.t[j:]
n.save()
t = File("src/tt.rs")
i = t.t.index("    pub fn store("); j = t.t.index(") {\n", i) + 4; head = t.t[i:j]
import re as _re
names = [n for n in _re.findall(r"(?:mut )?(\w+): ", head)]
outer = head.replace("mut ", "").replace("&self", "&self")
t.t = t.t[:i] + outer + f"        let old = {K}sec(9);\n        {K}add(18, 1);\n        self.store_in({', '.join(names)});\n        {K}sec(old);\n    }}\n    #[allow(clippy::too_many_arguments)]\n" + head.replace("fn store(", "fn store_in(").replace("pub ", "") + t.t[j:]
t.save()

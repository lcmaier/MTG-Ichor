"""Throwaway: the event pipeline in procedure form on stable Rust.

Three stages over a scratch clone, never the working tree:
  1. every pipeline function that can lead to a question becomes `async`,
     its calls awaited, and each entry point renamed `<name>_proc`;
  2. the three closures that held an await are written out, the entry
     points get blocking wrappers under their old names, and the context
     parameter gets its lifetime;
  3. the recursive calls are boxed.

    python -I async_pipeline.py <path to a scratch clone>

Stage 2 matches text of the tree at #333 exactly and fails on any other.
"""

# ---- stage 1 ----
import re, sys, pathlib
root = pathlib.Path(sys.argv[1]) / "mtgsim/src/engine"
INTERNAL = ["execute_batch", "execute_actions_decomposing", "decide_just_before_entry", "perform_just_before_entry",
            "execute_batch_inner", "decide_members", "perform_members", "execute_riders", "decide_destruction_moves",
            "resolve_riders", "perform_action", "decide_entry_attacks", "create_tokens",
            "apply_replacements", "next_damage_shares", "apply_rewrite", "entry_counter_choices",
            "pays_as_object_enters", "entering_controller", "entry_copy_donor", "apply_auxiliary_move"]
ENTRY = ["execute_action", "execute_actions", "execute_caused_actions", "change_zone", "propose_entry"]

def split_tests(text):
    i = text.find("\n#[cfg(test)]")
    return (text, "") if i < 0 else (text[:i], text[i:])

def match_paren(s, i):
    depth = 0
    while True:
        c = s[i]
        if c == "(": depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0: return i
        i += 1

def add_awaits(body, names, proc_suffix=""):
    """After every call of a name (not its definition), add `.await`."""
    out, pos = [], 0
    pat = re.compile(r"(?<![A-Za-z0-9_])(" + "|".join(names) + r")\(")
    while True:
        m = pat.search(body, pos)
        if not m: out.append(body[pos:]); break
        start = m.start(1)
        before = body[max(0, start - 3):start]
        line_start = body.rfind("\n", 0, start) + 1
        line = body[line_start:start]
        if before.endswith("fn ") or line.strip().startswith("//"):
            out.append(body[pos:m.end()]); pos = m.end(); continue
        close = match_paren(body, m.end() - 1)
        out.append(body[pos:start] + m.group(1) + proc_suffix + body[m.end(1):close + 1] + ".await")
        pos = close + 1
    return "".join(out)

for rel in ["actions.rs", "replacement/pipeline.rs"]:
    p = root / rel
    code, tests = split_tests(p.read_text(encoding="utf-8"))
    # definitions
    for n in INTERNAL:
        code, k = re.subn(r"(\n\s*(?:pub(?:\([a-z]+\))? )?)fn " + n + r"(\(|<)", r"\1async fn " + n + r"\2", code)
    for n in ENTRY:
        code, k = re.subn(r"(\n\s*(?:pub(?:\([a-z]+\))? )?)fn " + n + r"\(", r"\1async fn " + n + r"_proc(", code)
    # calls
    code = add_awaits(code, INTERNAL)
    code = add_awaits(code, ENTRY, "_proc")
    p.write_text(code + tests, encoding="utf-8")
print("transformed")

# ---- stage 2 ----
import sys, pathlib, re
root = pathlib.Path(sys.argv[1]) / "mtgsim/src/engine"
p = root / "actions.rs"; t = p.read_text(encoding="utf-8")
def sub1(t, a, b):
    assert t.count(a) == 1, (t.count(a), a[:60])
    return t.replace(a, b)
t = sub1(t, """        let result = self
            .execute_batch_inner(proposals, ctx, inherited).await
            .and_then(|(performed, riders)| self.resolve_riders(riders, ctx).await.map(|()| performed));
""", """        let result = match self.execute_batch_inner(proposals, ctx, inherited).await {
            Ok((performed, riders)) => self.resolve_riders(riders, ctx).await.map(|()| performed),
            Err(e) => Err(e),
        };
""")
t = sub1(t, """            let decided = apply_replacements(self, group, later, &group_ctx, inherited, &mut riders).await
                .and_then(|()| self.decide_destruction_moves(group, later, ctx, &mut riders).await)
                .map(|()| self.decide_entry_attacks(group, ctx).await);
""", """            let mut decided = apply_replacements(self, group, later, &group_ctx, inherited, &mut riders).await;
            if decided.is_ok() {
                decided = self.decide_destruction_moves(group, later, ctx, &mut riders).await;
            }
            if decided.is_ok() {
                self.decide_entry_attacks(group, ctx).await;
            }
""")
# blocking wrappers under the old names, for every caller outside the pipeline
wrappers = '''
    // ---- PROBE: the old names, driving the procedures to their end ----
    pub fn execute_action(&mut self, action: GameAction, ctx: &ActionContext<'_>) -> Result<(), String> {
        block_on(self.execute_action_proc(action, ctx))
    }
    pub fn execute_actions(&mut self, batch: Vec<GameAction>, ctx: &ActionContext<'_>) -> Result<Vec<GameAction>, String> {
        block_on(self.execute_actions_proc(batch, ctx))
    }
    pub(crate) fn execute_caused_actions(&mut self, members: Vec<(GameAction, EventCause)>, ctx: &ActionContext<'_>) -> Result<Vec<GameAction>, String> {
        block_on(self.execute_caused_actions_proc(members, ctx))
    }
    pub fn change_zone(&mut self, object: ObjectId, to: Zone, act: ZoneChangeAct, ctx: &ActionContext<'_>) -> Result<(), String> {
        block_on(self.change_zone_proc(object, to, act, ctx))
    }
    pub(crate) fn propose_entry(&mut self, object: ObjectId, from: Option<Zone>, controller: PlayerId, act: Option<ZoneChangeAct>, instructed: EnterMods, ctx: &ActionContext<'_>) -> Result<bool, String> {
        block_on(self.propose_entry_proc(object, from, controller, act, instructed, ctx))
    }

'''
anchor = "    pub async fn execute_action_proc("
# put the wrappers just before the doc comment of execute_action_proc: find the start of its doc block
i = t.index(anchor)
j = t.rfind("\n\n", 0, i) + 2
t = t[:j] + wrappers.lstrip("\n") + "\n" + t[j:]
t += '''
/// PROBE: drive a procedure that the engine's own provider answers, so it never pauses.
pub(crate) fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    let mut fut = std::pin::pin!(fut);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        std::task::Poll::Ready(v) => v,
        std::task::Poll::Pending => unreachable!("an engine-driven procedure paused"),
    }
}
'''
p.write_text(t, encoding="utf-8")
# explicit lifetimes on the context in async signatures
for rel in ["actions.rs", "replacement/pipeline.rs"]:
    p = root / rel; t = p.read_text(encoding="utf-8")
    i = t.find("\n#[cfg(test)]"); code, tests = (t, "") if i < 0 else (t[:i], t[i:])
    code = re.sub(r"&ActionContext(?![<A-Za-z_])", "&ActionContext<'_>", code)
    p.write_text(code + tests, encoding="utf-8")
print("fixed")

# ---- stage 2, continued: the wrappers belong in an impl block ----
p = root / "actions.rs"; t = p.read_text(encoding="utf-8")
a = t.index("    // ---- PROBE: the old names, driving the procedures to their end ----")
b = t.index("    pub(crate) fn propose_entry(&mut self", a)
b = t.index("    }\n", b) + len("    }\n")
block = t[a:b]
t = t[:a] + t[b:]
t += "\nimpl GameState {\n" + block + "}\n"
p.write_text(t, encoding="utf-8")

# ---- stage 3 ----
import sys, re, pathlib
root = pathlib.Path(sys.argv[1]) / "mtgsim/src/engine"
EDGES = {  # file -> [(inside this fn, calls of this fn get boxed)]
  "replacement/pipeline.rs": [("apply_replacements", "apply_replacements"), ("pays_as_object_enters", "decide_just_before_entry"), ("apply_auxiliary_move", "decide_just_before_entry")],
  "actions.rs": [("perform_members", "execute_action_proc"), ("perform_action", "execute_action_proc"), ("perform_action", "execute_actions_decomposing"), ("perform_action", "create_tokens")],
}
def match_paren(s, i):
    d = 0
    while True:
        if s[i] == "(": d += 1
        elif s[i] == ")":
            d -= 1
            if d == 0: return i
        i += 1
for rel, edges in EDGES.items():
    p = root / rel; t = p.read_text(encoding="utf-8")
    for outer, callee in edges:
        m = re.search(r"\n\s*(?:pub(?:\([a-z]+\))? )?async fn " + outer + r"(\(|<)", t)
        start = m.end()
        nxt = re.search(r"\n    (?:pub(?:\([a-z]+\))? )?(?:async )?fn |\n(?:pub(?:\([a-z]+\))? )?(?:async )?fn ", t[start:])
        end = start + (nxt.start() if nxt else len(t) - start)
        body = t[start:end]; out = []; pos = 0; n = 0
        pat = re.compile(r"((?:self|game)\.)?(?<![A-Za-z0-9_])" + callee + r"\(")
        while True:
            mm = pat.search(body, pos)
            if not mm: out.append(body[pos:]); break
            close = match_paren(body, mm.end() - 1)
            assert body[close + 1: close + 7] == ".await", body[mm.start(): close + 12]
            out.append(body[pos:mm.start()] + "Box::pin(" + body[mm.start(): close + 1] + ")")
            pos = close + 1; n += 1
        t = t[:start] + "".join(out) + t[end:]
        print(rel, outer, "->", callee, "boxed", n)
    p.write_text(t, encoding="utf-8")

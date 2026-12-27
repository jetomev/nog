#!/usr/bin/env python3
"""F-42 (#77): switch one part of the rule off at a time, in a scratch copy, and count the
tests that fail. A part with no failing test has no guard. The repository is not touched.

  scripts/guard-check-f42.py     logs to logs/guard-check-f42-latest.log; last line OK
"""
import pathlib, re, shutil, subprocess, sys, tempfile
ROOT = pathlib.Path(__file__).resolve().parent.parent
A = "src/conflicts.rs"
CASES = [
    ("the whole rule off", A, "    if ready.is_empty() || data", "    if true || ready.is_empty() || data"),
    ("not in the chain of rules", "src/holds.rs", "        .chain(crate::conflicts::conflict_demotions(ready, held, soname))\n", ""),
    ("the update's own conflicts not read", A, "data.new_conflicts.get(&cand.name).into_iter().flatten()", "Vec::<String>::new().iter()"),
    ("the staying package's conflicts not read", A, "refused.entry(dep_name(c)).or_default().push((p, c));", "let _ = (p, c, &mut refused);"),
    ("counts a package that moves too", A, "!moving.contains_key(p) && !leaves(p)", "!leaves(p)"),
    ("clashes with itself", A, "*p != cand.name && stays(p)", "(*p == cand.name || stays(p))"),
    ("a replaced package still blocks", A, "!moving.contains_key(p) && !leaves(p)", "!moving.contains_key(p)"),
    ("a held package counts as replaced", A, "!on_hold.contains(p)\n            && ", ""),
    ("judges AUR updates", A, "data.new_built.contains_key(&p.name) && ", ""),
]
log = open(ROOT / "logs/guard-check-f42-latest.log", "w")
def say(s): print(s, flush=True); print(s, file=log, flush=True)
with tempfile.TemporaryDirectory(prefix="nog-guard-") as t:
    w = pathlib.Path(t) / "nog"
    shutil.copytree(ROOT, w, ignore=shutil.ignore_patterns("target", ".git", "dist-rc", "logs"))
    def run():
        r = subprocess.run(["cargo", "test", "--locked", "--bin", "nog"], cwd=w, capture_output=True, text=True)
        m = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed", r.stdout)
        if not m: sys.exit("did not build:\n" + r.stderr[-1500:])
        return int(m[1]), int(m[2]), re.findall(r"^test (\S+) \.\.\. FAILED", r.stdout, re.M)
    p, f, _ = run(); say(f"as it is: {p} passed, {f} failed"); bad = f > 0
    for what, path, old, new in CASES:
        src = (w / path).read_text()
        if src.count(old) != 1: sys.exit(f"{what}: found {src.count(old)} times in {path}")
        (w / path).write_text(src.replace(old, new))
        p, f, names = run(); (w / path).write_text(src)
        say(f"{what}: {f} failed  {', '.join(names)}"); bad |= f == 0
say("FAILED: a part has no guard" if bad else "OK")
sys.exit(bad)

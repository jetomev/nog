#!/usr/bin/env python3
"""F-41 (#76): switch one part of the rule off at a time, in a scratch copy, and count the
tests that fail. A part with no failing test has no guard. The repository is not touched.

  scripts/guard-check-f41.py     logs to logs/guard-check-f41-latest.log; last line OK
"""
import pathlib, re, shutil, subprocess, sys, tempfile
ROOT = pathlib.Path(__file__).resolve().parent.parent
A = "src/arrivals.rs"
CASES = [
    ("the whole rule off", A, "    if ready.is_empty() || data.installed_provides.is_empty() {\n        return Vec::new();",
     "    if true || ready.is_empty() || data.installed_provides.is_empty() {\n        return Vec::new();"),
    ("not in the chain of rules", "src/holds.rs", "        .chain(crate::arrivals::lost_name_demotions(ready, held, soname))\n", ""),
    ("picks one of two candidates itself", A, "([one], _) =>", "([one, ..], _) =>"),
    ("ignores ties to held packages", A, "ties.extend(self.held_ties(n));", ""),
    ("ignores held packages that move on", A, "if leaving.len() == needed_by.len() {", "if false {"),
    ("ignores other packages that still provide it", A, "                && !after.provides(need)\n", ""),
    ("takes an exact pin for a lost name", A, "if *who == cand.name || pin {", "if *who == cand.name {"),
]
log = open(ROOT / "logs/guard-check-f41-latest.log", "w")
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

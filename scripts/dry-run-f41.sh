#!/usr/bin/env bash
# Dry run of nog F-41 (#76) on THIS desktop, read only: the installed nog and the fresh build each
# print their plan from the same copy of the hold record, in a throwaway HOME, with a sudo that
# refuses at once. Nothing is installed.
#
#   P1  nothing is Ready that was not; anything newly held waits because of a name somebody needs
#   P2  `arrivals` is there, and each one is not installed, and is in a repository
#   P3  no build path in the binary
#
# Logs to logs/dry-run-f41-<time>.log (+ -latest); the last line says OK.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/dry-run-f41-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/dry-run-f41-latest.log
exec > >(tee "$log") 2>&1
NEW="${NOG_NEW:-$PWD/target/release/nog}"; OLD="${NOG_OLD:-/usr/bin/nog}"
REAL_STATE="$HOME/.local/state/nog"
T="$(mktemp -d)"; trap 'rm -rf --one-file-system "$T"' EXIT
mkdir -p "$T/stub"
printf '#!/bin/sh\necho "sudo: refused (a dry run: nothing may change)" >&2\nexit 1\n' > "$T/stub/sudo"
chmod 755 "$T/stub/sudo"
run() {  # $1 name, $2 binary: each in its own home
  mkdir -p "$T/$1/.local/state"; cp -r "$REAL_STATE" "$T/$1/.local/state/nog"
  HOME="$T/$1" PATH="$T/stub:$PATH" "$2" update --json </dev/null >"$T/$1.json" 2>"$T/$1.err"
}
# One after the other: checkupdates keeps one package list per user, and two at once spoil it.
run old "$OLD"; run new "$NEW"
for w in old new; do [ -s "$T/$w.json" ] || { echo "the $w nog printed no plan:"; tail -8 "$T/$w.err"; }; done
fail=0
python3 -I - "$T/old.json" "$T/new.json" <<'PY' || fail=1
import json, subprocess, sys
old, new = (json.load(open(f)) for f in sys.argv[1:3])
R = lambda d: {e["name"] for e in d["ready"]}
H = {e["name"]: e for e in new["held"]}
for b in ("ready", "held", "unknown"): print(f"  {b:8} {len(old[b]):4} -> {len(new[b]):4}")
bad = 0
for n in sorted(R(new) - R(old)): print("  FAIL newly ready", n); bad = 1
for n in sorted(R(old) - R(new)): print("  newly held", n, "-", H.get(n, {}).get("note")); bad |= n not in H
has = lambda *a: subprocess.run(["pacman", *a], capture_output=True).returncode == 0
names = subprocess.run(["pacman", "-Qq"], capture_output=True, text=True).stdout.split()
print("  arrivals:", new["arrivals"])
for a in new["arrivals"]: bad |= a["name"] in names or not has("-Si", a["name"])
sys.exit(bad)
PY
n="$(strings "$NEW" | grep -c CARGO_MANIFEST_DIR)"; echo "  build path mentions: $n"; [ "$n" = 0 ] || fail=1
echo; [ "$fail" = 0 ] && echo OK || { echo FAILED; exit 1; }

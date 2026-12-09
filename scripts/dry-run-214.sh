#!/usr/bin/env bash
# Dry run of nog 2.1.4 (F-35 #72) on THIS desktop, read only. 2.1.4 changes how the AUR step reaches
# the screen, not what nog decides, so the installed nog and the freshly built one must make the same
# plan: each prints `nog update --json` (stops before any question) from the same copy of the hold
# record in a throwaway HOME; sudo is a stand-in that refuses at once. Nothing is installed.
#
#   P1  the same Ready, Held and Unknown names, with the same coupling, in both
#   P2  the new binary says 2.1.4 and carries no build path
#
#   scripts/dry-run-214.sh                                       (the build vs the installed nog)
#   NOG_NEW=/usr/bin/nog NOG_OLD=<2.1.3> scripts/dry-run-214.sh  (after installing 2.1.4)
#
# Logs to logs/dry-run-214-<time>.log (+ -latest link); the last line says OK.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/dry-run-214-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/dry-run-214-latest.log
exec > >(tee "$log") 2>&1

NEW="${NOG_NEW:-$PWD/target/release/nog}"
OLD="${NOG_OLD:-/usr/bin/nog}"
REAL_STATE="$HOME/.local/state/nog"
export HOME="$(mktemp -d)"          # nog's own records stay out of the real home
mkdir -p "$HOME/stub" "$HOME/.local/state"
printf '#!/bin/sh\necho "sudo: refused (a dry run: nothing may change)" >&2\nexit 1\n' > "$HOME/stub/sudo"
chmod 755 "$HOME/stub/sudo"
export PATH="$HOME/stub:$PATH"
trap 'rm -rf --one-file-system "$HOME"' EXIT

run() {  # $1 binary, $2 out file: a fresh copy of the real hold record each time
  rm -rf "$HOME/.local/state/nog"; cp -r "$REAL_STATE" "$HOME/.local/state/nog" 2>/dev/null
  "$1" update --json </dev/null >"$2" 2>"$2.err"
}
"$OLD" --version; "$NEW" --version
run "$OLD" "$HOME/old.json"; run "$NEW" "$HOME/new.json"

fail=0
python3 -I - "$HOME/old.json" "$HOME/new.json" <<'PY' || fail=1
import json, sys
old, new = (json.load(open(f)) for f in sys.argv[1:3])
def plan(d):
    return {b: sorted((e["name"], e.get("coupled_to") or "") for e in d[b]) for b in ("ready", "held", "unknown")}
po, pn = plan(old), plan(new)
print("\n################ P1: the same plan")
bad = 0
for b in ("ready", "held", "unknown"):
    same = po[b] == pn[b]
    bad |= not same
    print(f"  {b:8} {len(po[b]):4} -> {len(pn[b]):4}  {'same' if same else 'DIFFERENT'}")
    if not same:
        for x in sorted(set(po[b]) ^ set(pn[b])):
            print(f"      {'old only' if x in po[b] else 'new only'}: {x[0]} {('coupled to ' + x[1]) if x[1] else ''}")
sys.exit(bad)
PY

echo; echo "################ P2: version and build path"
v="$("$NEW" --version)"; echo "  $v"
[ "$v" = "nog 2.1.4" ] || { echo "  FAIL: not 2.1.4"; fail=1; }
n="$(strings "$NEW" | grep -c CARGO_MANIFEST_DIR)"; echo "  build path mentions: $n"
[ "$n" = 0 ] || fail=1

echo
if [ "$fail" = 0 ]; then echo "OK"; else echo "FAILED"; exit 1; fi

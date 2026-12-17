#!/usr/bin/env bash
# Dry run of nog 2.1.6 (F-37 #73, F-38 #74, F-39 #75) on THIS desktop, read only. The installed nog and the
# freshly built one each print their plan (`nog update --json`, stops before any question) from the
# same copy of the hold record in a throwaway HOME; sudo is a stand-in that refuses at once.
# Nothing is installed. 2.1.6 holds more on purpose, so the plans differ: the difference is shown.
#
#   P1  nothing becomes Ready that was not, except the C and C++ runtimes (F-39); every newly held package names what it waits for, and
#       that package is itself held (F-37)
#   P2  `--promote` of a package that is past its own window but waits for a partner brings both to
#       Ready (F-38)
#   P3  one JSON document on stdout, every held row says `promoted` true or false
#   P4  the new binary says 2.1.6 and carries no build path
#
#   scripts/dry-run-216.sh                                       (the build vs the installed nog)
#   NOG_NEW=/usr/bin/nog NOG_OLD=<2.1.5> scripts/dry-run-216.sh  (after installing 2.1.6)
#
# Logs to logs/dry-run-216-<time>.log (+ -latest link); the last line says OK.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/dry-run-216-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/dry-run-216-latest.log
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

run() {  # $1 binary, $2 out file, rest: more arguments. A fresh copy of the real hold record each time
  local bin="$1" out="$2"; shift 2
  rm -rf "$HOME/.local/state/nog"; cp -r "$REAL_STATE" "$HOME/.local/state/nog" 2>/dev/null
  "$bin" update --json "$@" </dev/null >"$out" 2>"$out.err"
}
"$OLD" --version; "$NEW" --version
run "$OLD" "$HOME/old.json"; run "$NEW" "$HOME/new.json"

fail=0
python3 -I - "$HOME/old.json" "$HOME/new.json" "$HOME/pick" <<'PY' || fail=1
import json, sys
old, new = (json.load(open(f)) for f in sys.argv[1:3])
R = lambda d: {e["name"] for e in d["ready"]}
H = {e["name"]: e for e in new["held"]}
print("\n################ P1: what 2.1.6 holds that the old one did not")
for b in ("ready", "held", "unknown"): print(f"  {b:8} {len(old[b]):4} -> {len(new[b]):4}")
bad = 0
RUNTIMES = {p + n for p in ("", "lib32-") for n in ("glibc", "gcc-libs", "libgcc", "libstdc++")}
was = {e["name"]: e for e in old["held"]}
for n in sorted(R(new) - R(old)):
    ok = n in RUNTIMES and was.get(n, {}).get("coupled_to")
    print(f"  {'ok  ' if ok else 'FAIL'} newly ready {n}: was {was.get(n, {}).get('note')}"); bad |= not ok
more = sorted(R(old) - R(new))
for n in more:
    p = H.get(n, {}).get("coupled_to") or ""
    ok = p in H or "blocked by" in H.get(n, {}).get("note", "")
    print(f"  {'ok  ' if ok else 'FAIL'} {n}: {H.get(n, {}).get('note')}"); bad |= not ok
if not more: print("  nothing newly held")
pick = [n for n in more if H[n].get("coupled_to") and not H[H[n]["coupled_to"]].get("locked")]
open(sys.argv[3], "w").write(f"{pick[0]} {H[pick[0]]['coupled_to']}" if pick else "")
sys.exit(bad)
PY

echo; echo "################ P2: promoting a package that only waits for a partner"
read -r what partner < "$HOME/pick" || true
if [ -z "${what:-}" ]; then echo "  no such case today: this says nothing about F-38"
else
  run "$NEW" "$HOME/newp.json" --promote "$what"
  python3 -I - "$HOME/newp.json" "$what" "$partner" <<'PY' || fail=1
import json, sys
d = json.load(open(sys.argv[1])); ready = {e["name"] for e in d["ready"]}
bad = 0
for n in sys.argv[2:]:
    h = next((e for e in d["held"] if e["name"] == n), None)
    print(f"  --promote {sys.argv[2]}: {n} is {'Ready' if n in ready else 'held: ' + str(h and h['note'])}")
    bad |= n not in ready
sys.exit(bad)
PY
fi

echo; echo "################ P3: the JSON"
python3 -I - "$HOME/new.json" <<'PY' || fail=1
import json, sys
d = json.load(open(sys.argv[1]))
ok = all(isinstance(e.get("promoted"), bool) for e in d["held"])
print(f"  one document; promoted on all {len(d['held'])} held rows: {ok}")
sys.exit(not ok)
PY

echo; echo "################ P4: version and build path"
v="$("$NEW" --version)"; echo "  $v"
[ "$v" = "nog 2.1.6" ] || { echo "  FAIL: not 2.1.6"; fail=1; }
n="$(strings "$NEW" | grep -c CARGO_MANIFEST_DIR)"; echo "  build path mentions: $n"
[ "$n" = 0 ] || fail=1

echo
if [ "$fail" = 0 ]; then echo "OK"; else echo "FAILED"; exit 1; fi

#!/usr/bin/env bash
# F-29 (#65), look only: what nog does when one repository's package list comes
# back empty, the way a mirror served a 0-byte extra.db on 2026-10-29.
#
# A stand-in `checkupdates` first on PATH hands back today's real pending list
# but leaves [extra] empty in a throwaway copy of the lists. The installed nog
# and the test copy each make their plan from it (`update --json`: a plan only,
# never applied). sudo is refused at once by a stand-in; nog's own records go
# to a throwaway HOME. Nothing on the system is read for writing or changed.
#
#   scripts/dry-run-f29.sh [test-copy]     (default target/test-builds/nog-f29)
#
# Logs to logs/dry-run-f29-<time>.log (+ -latest link); the last line says OK.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/dry-run-f29-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/dry-run-f29-latest.log
exec > >(tee "$log") 2>&1

NEW="${1:-$PWD/target/test-builds/nog-f29}"
OLD="$(command -v nog)"
[ -x "$NEW" ] || { echo "No test copy at $NEW: build the branch and copy it there."; exit 1; }

export HOME="$(mktemp -d)"
work="$HOME/work"; mkdir -p "$work/stub" "$work/db/sync"
trap 'rm -rf --one-file-system "$HOME"' EXIT
printf '#!/bin/sh\necho "sudo: refused (a dry run: nothing may change)" >&2\nexit 1\n' > "$work/stub/sudo"

# Today's real pending list and lists, taken once with the real checkupdates.
CHECKUPDATES_DB="$work/db" checkupdates > "$work/pending.txt" 2>/dev/null
echo "Today's real pending list: $(wc -l < "$work/pending.txt") packages."

cat > "$work/stub/checkupdates" <<EOF
#!/bin/sh
: > "\$CHECKUPDATES_DB/sync/extra.db"
cat "$work/pending.txt"
EOF
chmod 755 "$work/stub/sudo" "$work/stub/checkupdates"
export PATH="$work/stub:$PATH"
export CHECKUPDATES_DB="$work/db"

plan() { # plan <label> <binary>
  local label="$1" bin="$2"
  echo; echo "################ $label ($("$bin" --version 2>/dev/null | head -1)), [extra] empty"
  "$bin" update --json > "$work/$label.json" 2> "$work/$label.err"
  local rc=$?
  cat "$work/$label.err"
  if [ -s "$work/$label.json" ]; then
    python3 -c "import json,sys; p=json.load(open(sys.argv[1])); print('  It made a plan anyway: %d ready, %d held, %d it could not place.' % (len(p['ready']), len(p['held']), len(p['unknown'])))" "$work/$label.json"
  else
    echo "  It made no plan."
  fi
  echo "  Exit status: $rc"
  echo "$rc" > "$work/$label.rc"
}

plan installed "$OLD"
plan test-copy "$NEW"

echo
if [ "$(cat "$work/test-copy.rc")" = 1 ] && [ ! -s "$work/test-copy.json" ] \
   && grep -q "Stopped: a package list came back empty" "$work/test-copy.err"; then
  echo "OK: the test copy stops on the empty list and names it; nothing was planned or changed."
else
  echo "NOT OK: the test copy did not stop as expected (see above)."
  exit 1
fi

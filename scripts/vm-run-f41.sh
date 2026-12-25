#!/usr/bin/env bash
# F-41 (#76) in the KognogOS VM (kognog-hypeforge): dotnet-runtime 11 drops the name pinta
# needs. Stand-ins with the real names and versions, in a package source of the VM's own:
#
#   A  nog 2.1.6 (this desktop's): pacman refuses, the bug as it happened on 2026-12-21
#   B  the new build, nothing brings the name back: it stops first and names pinta
#   C  the new build, dotnet-runtime-10.0 offered: it comes in, in the same pacman step
#
# The VM's own state is kept as `nog-217-before` and restored at the end. It is only ever
# asked to shut down, never cut off; if it does not, the script says so and stops.
#
#   scripts/vm-run-f41.sh      logs to logs/vm-run-f41-<time>.log (+ -latest)
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/vm-run-f41-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/vm-run-f41-latest.log
exec > >(tee "$log") 2>&1
VM=kognog-hypeforge; SNAP=nog-217-before
V() { virsh -c qemu:///system "$@"; }
off() { [ "$(V domstate "$VM" | head -1)" = "shut off" ]; }

off || { echo "$VM is running: somebody may be using it. Nothing done."; exit 1; }
if V snapshot-info "$VM" "$SNAP" >/dev/null 2>&1; then
  # REUSE=1: an earlier run of this script made it and put the VM back to it.
  [ "${REUSE:-}" = 1 ] || { echo "snapshot $SNAP exists already: look at it first (REUSE=1 to start from it)."; exit 1; }
else
  V snapshot-create-as "$VM" "$SNAP" "the VM as it was before nog F-41's case" || exit 1
fi
V start "$VM" || exit 1
for _ in $(seq 1 120); do
  V qemu-agent-command "$VM" '{"execute":"guest-ping"}' >/dev/null 2>&1 && break
  sleep 1
done
scripts/vm-exec.py -- 'for i in $(seq 1 30); do getent hosts archlinux.org >/dev/null && break; sleep 1; done; getent hosts archlinux.org >/dev/null && echo "network up"'
scripts/vm-put.py "$(command -v nog)" /tmp/nog-old
scripts/vm-put.py target/test-builds/nog-f41 /tmp/nog-new
scripts/vm-put.py scripts/vm-drive.py /tmp/vm-drive.py
scripts/vm-put.py scripts/vm-guest-f41.sh /tmp/vm-guest-f41.sh
scripts/vm-exec.py --timeout 1500 -- 'chmod 755 /tmp/nog-old /tmp/nog-new; chmod 644 /tmp/vm-drive.py; bash /tmp/vm-guest-f41.sh' | tee /dev/stderr | grep -q '^guest: 0 failed'
rc=$?

echo; echo "== VM back as it went in"
V shutdown "$VM"
for _ in $(seq 1 120); do off && break; sleep 1; done
if off; then
  V snapshot-revert "$VM" "$SNAP" && echo "restored to $SNAP"
else
  echo "the VM did not shut down: still running, NOT restored"; rc=1
fi
[ "$rc" = 0 ] && echo OK || echo "NOT OK ($rc)"
exit "$rc"

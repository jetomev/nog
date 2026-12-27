#!/usr/bin/env bash
# F-42 (#77) in the KognogOS VM (kognog-hypeforge): a new driver that cannot sit beside the
# server that is still on hold. Stand-ins shaped like xf86-input-libinput and xorg-server on
# 2026-12-25, in a package source of the VM's own:
#
#   A  the last release, 2.1.6 (its package): pacman refuses the run, nothing moves
#   B  the new build: the driver waits with the server, the rest goes in
#   C  the new build, the server's wait over: both go in, in the same pacman step
#
# The VM's own state is kept as `nog-217-before` and restored at the end. It is only ever
# asked to shut down, never cut off; if it does not, the script says so and stops.
#
#   scripts/vm-run-f42.sh      logs to logs/vm-run-f42-<time>.log (+ -latest)
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/vm-run-f42-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/vm-run-f42-latest.log
exec > >(tee "$log") 2>&1
VM=kognog-hypeforge; SNAP=nog-217-before
V() { virsh -c qemu:///system "$@"; }
off() { [ "$(V domstate "$VM" | head -1)" = "shut off" ]; }

off || { echo "$VM is running: somebody may be using it. Nothing done."; exit 1; }
if V snapshot-info "$VM" "$SNAP" >/dev/null 2>&1; then
  # REUSE=1: an earlier run of this script made it and put the VM back to it.
  [ "${REUSE:-}" = 1 ] || { echo "snapshot $SNAP exists already: look at it first (REUSE=1 to start from it)."; exit 1; }
else
  V snapshot-create-as "$VM" "$SNAP" "the VM as it was before nog F-42's case" || exit 1
fi
V start "$VM" || exit 1
for _ in $(seq 1 120); do
  V qemu-agent-command "$VM" '{"execute":"guest-ping"}' >/dev/null 2>&1 && break
  sleep 1
done
scripts/vm-exec.py -- 'for i in $(seq 1 30); do getent hosts archlinux.org >/dev/null && break; sleep 1; done; getent hosts archlinux.org >/dev/null && echo "network up"'
old="$(mktemp -d)"; trap 'rm -rf --one-file-system "$old"' EXIT
bsdtar -xf "${NOG_OLD_PKG:-$(ls ~/.cache/yay/nog/nog-2.1.6-*.pkg.tar.zst dist-rc/nog-2.1.6rc2-*.pkg.tar.zst 2>/dev/null | head -1)}" -C "$old" usr/bin/nog || exit 1
scripts/vm-put.py "$old/usr/bin/nog" /tmp/nog-old
scripts/vm-put.py target/test-builds/nog-f42 /tmp/nog-new
scripts/vm-put.py scripts/vm-drive.py /tmp/vm-drive.py
scripts/vm-put.py scripts/vm-guest-f42.sh /tmp/vm-guest-f42.sh
scripts/vm-exec.py --timeout 1500 -- 'chmod 755 /tmp/nog-old /tmp/nog-new; chmod 644 /tmp/vm-drive.py; bash /tmp/vm-guest-f42.sh' | tee /dev/stderr | grep -q '^guest: 0 failed'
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

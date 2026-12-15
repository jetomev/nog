#!/usr/bin/env bash
# v2.1.5: the same F-28 bench, run with the 2.1.5 build (all five fixes) as the new nog; its own snapshot name.
# F-28 (#64) in the KognogOS VM (kognog-hypeforge): a package held by another package's exact
# dependency. The VM's `sway-hypeforge` depends on `sway=1:1.12` on purpose (hypeForge D-128).
# A fake `sway 1:1.13` is offered two ways, and each case runs with the installed nog (old,
# copied from this desktop) and the branch's test copy (new):
#
#   U  `nog update --promote sway --json` (a plan, never applied): old puts sway in Ready, which
#      pacman would refuse; new holds it, "blocked by sway-hypeforge"
#   N  the same in words, answering n: new prints "Held on purpose by another package"
#   I  `nog install <the fake sway file>`: old says "you answered no, or it hit a problem";
#      new says sway is held at 1:1.12 by sway-hypeforge, on purpose
#
# Starts from the snapshot `sway-opt-tested` (2026-10-30, sway-hypeforge installed). The VM's
# own state is kept first as `nog-215-before` and restored at the end: it comes out as it went in.
#
#   scripts/vm-run-215.sh
#
# Logs to logs/vm-run-215-<time>.log (+ -latest).
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
log="logs/vm-run-215-$(date +%Y%m%d-%H%M%S).log"
ln -sfn "$(basename "$log")" logs/vm-run-215-latest.log
exec > >(tee "$log") 2>&1
VM=kognog-hypeforge
V() { virsh -c qemu:///system "$@"; }
X() { scripts/vm-exec.py --timeout "${T:-900}" -- "$@"; }
J() { scripts/vm-exec.py --timeout "${T:-1800}" -- "runuser -u javier -- env HOME=/home/javier bash -lc '$1'"; }
clean() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g'; }

echo "== VM: its own state kept as nog-215-before, then from sway-opt-tested"
V destroy "$VM" >/dev/null 2>&1 || true
if ! V snapshot-info "$VM" nog-215-before >/dev/null 2>&1; then
  V snapshot-create-as "$VM" nog-215-before "the VM as it was before nog 2.1.5 (2026-12-14)" || exit 1
fi
V snapshot-revert "$VM" sway-opt-tested || exit 1
V start "$VM" >/dev/null 2>&1 || true
for i in $(seq 1 60); do
  V qemu-agent-command "$VM" '{"execute":"guest-ping"}' >/dev/null 2>&1 && break
  sleep 5
done
sleep 10

echo "== the two nogs"
scripts/vm-put.py "$(command -v nog)" /tmp/nog-old
scripts/vm-put.py target/test-builds/nog-215 /tmp/nog-new
X '/tmp/nog-old --version; /tmp/nog-new --version; pacman -Q sway sway-hypeforge; pacman -Qi sway-hypeforge | grep -i "^depends"'

echo "== a fake sway 1:1.13, as a file and in a local package source listed first"
J 'rm -rf /tmp/fake && mkdir -p /tmp/fake && cd /tmp/fake && printf "pkgname=sway\nepoch=1\npkgver=1.13\npkgrel=1\npkgdesc=\"fake sway for nog F-28\"\narch=(any)\nlicense=(MIT)\npackage() { :; }\n" > PKGBUILD && makepkg -f --nodeps >/dev/null 2>&1; ls /tmp/fake/*.pkg.tar.*'
X 'mkdir -p /srv/fakerepo && cp /tmp/fake/sway-1:1.13-1-any.pkg.tar.* /srv/fakerepo/ && repo-add -q /srv/fakerepo/fake.db.tar.gz /srv/fakerepo/sway-1:1.13-1-any.pkg.tar.* && grep -q "^\[fake\]" /etc/pacman.conf || sed -i "/^\[core\]/i [fake]\nSigLevel = Optional TrustAll\nServer = file:///srv/fakerepo\n" /etc/pacman.conf; grep -n -A2 "^\[fake\]" /etc/pacman.conf'

for who in old new; do
  echo; echo "################ U-$who: nog update --promote sway --json (a plan only)"
  J "/tmp/nog-$who update --promote sway --json >/tmp/u-$who.json 2>/tmp/u-$who.err; echo EXIT=\$?" | grep EXIT
  X "python3 -c \"import json;p=json.load(open('/tmp/u-$who.json'));r=[x for x in p['ready'] if x['name']=='sway'];h=[x for x in p['held'] if x['name']=='sway'];print('sway: Ready now' if r else '', ('sway: On hold, '+str(h[0].get('note'))) if h else '')\""
done

echo; echo "################ N-new: the same in words, answering n"
J "printf \"n\\n\" | script -qec \"/tmp/nog-new update --promote sway\" /dev/null > /tmp/n-new.out 2>&1; echo EXIT=\$?" | grep EXIT
X "sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' /tmp/n-new.out | grep -E '^sway |Held on purpose|held at|on purpose|Cancelled' | head -20"

for who in old new; do
  echo; echo "################ I-$who: nog install <the fake sway file>, answering y"
  J "f=\$(ls /tmp/fake/sway-1:1.13-1-any.pkg.tar.*); printf \"y\\n\" | script -qec \"/tmp/nog-$who install \$f\" /dev/null > /tmp/i-$who.out 2>&1; echo EXIT=\$?" | grep EXIT
  X "sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' /tmp/i-$who.out | grep -E 'breaks dependency|Not installed|answered no|held at|on purpose|Nothing was changed|nog update' | head -12"
done

echo; echo "== nothing changed: sway is still the old one"
X 'pacman -Q sway'

echo; echo "== VM back as it went in (nog-215-before)"
V destroy "$VM" >/dev/null 2>&1 || true
V snapshot-revert "$VM" nog-215-before && echo "restored"

#!/usr/bin/env bash
# Runs INSIDE the test VM, as root (vm-run-f42.sh puts it there). See that file.
set -uo pipefail
systemd-detect-virt -q --vm || { echo "not a virtual machine: refusing"; exit 1; }
echo 'javier ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/zz-nog-f42
as() { runuser -u javier -- env HOME=/home/javier bash -lc "$1"; }
clean() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r'; }
fails=0
check() { if eval "$2"; then echo "PASS  $1"; else echo "FAIL  $1"; fails=$((fails+1)); fi; }

W=/tmp/f42; rm -rf $W; as "mkdir -p $W"
# Versions nobody else has: nog holds three or more packages that make the same version step
# together, and 1.5.0 -> 1.5.0 once tied the stand-in to flac.
# mk <dir> <days ago> <pkgname> <pkgver> <pkgrel> <provides> <conflicts>
mk() {
  as "mkdir -p $W/$1 && cd $W/$1 && cat > PKGBUILD <<P
pkgname=$3
pkgver=$4
pkgrel=$5
pkgdesc='stand-in for nog F-42'
arch=(any)
license=(MIT)
provides=($6)
conflicts=($7)
package() { install -Dm644 /dev/null \"\\\$pkgdir/usr/share/nog-f42/$3\"; }
P
SOURCE_DATE_EPOCH=\$(date -d '$2 days ago' +%s) makepkg -f --nodeps >build.log 2>&1 || tail -5 build.log"
}
mk s1 60 f42-server 7131.1.26 1 "F42-ABI=24.4" "" &
mk d1 60 f42-driver 7131.5.0 1 "" "'F42-ABI<24' 'F42-ABI>=25'" &
mk o1 60 f42-other 1.0 1 "" "" &
mk s2new 1 f42-server 7136.1.0 4 "F42-ABI=26.0" "" &
mk s2old 40 f42-server 7136.1.0 4 "F42-ABI=26.0" "" &
mk d2 40 f42-driver 7131.5.0 3 "" "'F42-ABI<26' 'F42-ABI>=27'" &
mk o2 40 f42-other 2.0 1 "" "" &
wait
pacman -U --noconfirm $W/{s1,d1,o1}/*.pkg.tar.* >/dev/null 2>&1
mkdir -p /srv/f42
grep -q '^\[f42\]' /etc/pacman.conf || sed -i '0,/^\[core\]/s//[f42]\nSigLevel = Optional TrustAll\nServer = file:\/\/\/srv\/f42\n\n[core]/' /etc/pacman.conf
offer() { rm -f /srv/f42/*; for d in "$@"; do cp $W/$d/*.pkg.tar.* /srv/f42/; done; rm -f /var/cache/pacman/pkg/f42-*; repo-add -q /srv/f42/f42.db.tar.gz /srv/f42/*.pkg.tar.* >/dev/null; }
have() { pacman -Q f42-server f42-driver f42-other | tr '\n' ' '; }
drive() { as "python3 /tmp/vm-drive.py --timeout 400 '$1' 'Begin the handoff' y 'are in conflict' n 'Proceed with installation' y" 2>&1 | clean > "$2"; tail -1 "$2"; }
# The real clash came from a plain `nog update`, so that is what runs here (naming a held
# package stops on purpose). Everything that is not a stand-in is kept back.
plain() { # plain <nog> <out>
  as "$1 update --json" 2>/dev/null > /tmp/plan.json
  others="$(python3 -c "
import json;p=json.load(open('/tmp/plan.json'))
print(','.join(x['name'] for b in ('ready','unknown') for x in p[b] if not x['name'].startswith('f42-')))")"
  drive "$1 update${others:+ --keep $others}" "$2"
}
show() { grep -vE '^\s*$|ignoring|Kept back' "$1" | cut -c1-160 | tail -45; }
START="f42-server 7131.1.26-1 f42-driver 7131.5.0-1 f42-other 1.0-1 "

echo "== start"; /tmp/nog-old --version; /tmp/nog-new --version; have; echo
[ "$(have)" = "$START" ] || { echo "the setup is not right: stopping"; exit 90; }

offer s2new d2 o2
echo; echo "== A: 2.1.6"
plain /tmp/nog-old /tmp/a.out
show /tmp/a.out; have; echo
check "2.1.6 shows the bug: pacman stops at the conflict" "grep -q 'are in conflict' /tmp/a.out"
check "nothing moved" "[ \"\$(have)\" = '$START' ]"

echo; echo "== B: the new build, the server still on hold"
as "/tmp/nog-new update --json" > /tmp/b.json 2>/tmp/b.err
check "the plan holds the driver with the server, and leaves the rest ready" "python3 -c \"
import json;p=json.load(open('/tmp/b.json'))
h={x['name']:x for x in p['held']};r=[x['name'] for x in p['ready']]
print(h.get('f42-driver'));assert h['f42-driver']['coupled_to']=='f42-server' and 'f42-server' in h and 'f42-other' in r\""
as "echo n | /tmp/nog-new update" 2>&1 | clean > /tmp/b0.out
grep -B2 -A5 'two packages clash' /tmp/b0.out
check "a plain update says why" "grep -q 'f42-driver waits: its new version cannot be installed beside the f42-server you have' /tmp/b0.out"
as "/tmp/nog-new update f42-driver" 2>&1 | clean > /tmp/b1.out
check "asking for the driver alone names the server" "grep -q 'f42-driver must go in together with f42-server' /tmp/b1.out"
plain /tmp/nog-new /tmp/b.out
show /tmp/b.out; have; echo
check "no conflict reaches pacman, the rest goes in" "! grep -q 'are in conflict' /tmp/b.out && [ \"\$(have)\" = 'f42-server 7131.1.26-1 f42-driver 7131.5.0-1 f42-other 2.0-1 ' ]"

echo; echo "== C: the new build, the server's wait over"
offer s2old d2 o2
plain /tmp/nog-new /tmp/c.out
have; echo
check "both go in together" "! grep -q 'are in conflict' /tmp/c.out && [ \"\$(have)\" = 'f42-server 7136.1.0-4 f42-driver 7131.5.0-3 f42-other 2.0-1 ' ]"
show /tmp/c.out
echo; echo "guest: $fails failed"; exit $fails

#!/usr/bin/env bash
# Runs INSIDE the test VM, as root (vm-run-f41.sh puts it there). See that file.
set -uo pipefail
systemd-detect-virt -q --vm || { echo "not a virtual machine: refusing"; exit 1; }
echo 'javier ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/zz-nog-f41
as() { runuser -u javier -- env HOME=/home/javier bash -lc "$1"; }
clean() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r'; }
fails=0
check() { if eval "$2"; then echo "PASS  $1"; else echo "FAIL  $1"; fails=$((fails+1)); fi; }

W=/tmp/f41; rm -rf $W; as "mkdir -p $W"
# mk <dir> <pkgname> <pkgver> <pkgrel> <provides> <depends>
mk() {
  as "mkdir -p $W/$1 && cd $W/$1 && cat > PKGBUILD <<P
pkgname=$2
pkgver=$3
pkgrel=$4
pkgdesc='stand-in for nog F-41'
arch=(any)
license=(MIT)
provides=($5)
depends=($6)
package() { install -Dm644 /dev/null \"\\\$pkgdir/usr/share/nog-f41/$2-$3\"; }
P
SOURCE_DATE_EPOCH=\$(date -d '40 days ago' +%s) makepkg -f --nodeps >build.log 2>&1 || tail -5 build.log"
}
mk rt10 dotnet-runtime 10.0.14.sdk114 2 "dotnet-runtime=10.0 dotnet-runtime-10.0" dotnet-host &
mk h10 dotnet-host 10.0.14.sdk114 2 "" "" &
mk pinta pinta 3.1.2 2 "" dotnet-runtime-10.0 &
mk rt11 dotnet-runtime 11.0.1.sdk101 1 "dotnet-runtime=11.0 dotnet-runtime-11.0" dotnet-host &
mk h11 dotnet-host 11.0.1.sdk101 1 "" "" &
mk o1 f41-runtime 10.0 1 f41-runtime-10 "" &
mk o2 f41-runtime 11.0 1 f41-runtime-11 "" &
mk oapp f41-app 1.0 1 "" f41-runtime-10 &
mk rt100 dotnet-runtime-10.0 10.0.16.sdk116 1 "dotnet-runtime=10.0" dotnet-host &
wait
echo "== the VM's own, before"; pacman -Qq | grep -E '^(dotnet|aspnet|pinta)' | xargs -r pacman -Q
# The VM may have the real ones, dotnet-runtime-10.0 included: then no name goes missing.
for p in pinta dotnet-runtime dotnet-runtime-10.0 dotnet-host; do pacman -Rdd --noconfirm $p >/dev/null 2>&1; done
pacman -U --noconfirm $W/rt10/*.pkg.tar.* $W/h10/*.pkg.tar.* $W/pinta/*.pkg.tar.* $W/o1/*.pkg.tar.* $W/oapp/*.pkg.tar.* >/dev/null 2>&1
mkdir -p /srv/f41; cp $W/{rt11,h11,rt100,o2}/*.pkg.tar.* /srv/f41/
grep -q '^\[f41\]' /etc/pacman.conf || sed -i '0,/^\[core\]/s//[f41]\nSigLevel = Optional TrustAll\nServer = file:\/\/\/srv\/f41\n\n[core]/' /etc/pacman.conf
offer() { rm -f /srv/f41/f41.*; repo-add -q /srv/f41/f41.db.tar.gz "$@" >/dev/null; }
# Exact names: `pacman -Q dotnet-runtime-10.0` also answers for a package that provides it.
installed() { pacman -Q | grep -E '^(dotnet-runtime|dotnet-host|dotnet-runtime-10\.0|pinta) '; }
drive() { as "python3 /tmp/vm-drive.py --timeout 400 '$1' 'Begin the handoff' y 'Proceed with installation' y" 2>&1 | clean > "$2"; tail -1 "$2"; }

echo "== start"; /tmp/nog-old --version; /tmp/nog-new --version; installed
[ "$(installed | sort | tr '\n' ' ')" = "dotnet-host 10.0.14.sdk114-2 dotnet-runtime 10.0.14.sdk114-2 pinta 3.1.2-2 " ] || { echo "the setup is not the one of 2026-12-21: stopping"; exit 90; }

echo; echo "== A: 2.1.6, everything offered"
offer /srv/f41/*.pkg.tar.*
drive "/tmp/nog-old update dotnet-runtime dotnet-host" /tmp/a.out
grep -E 'breaks dependency' /tmp/a.out
check "2.1.6 shows the bug: pacman refuses" "grep -q \"breaks dependency 'dotnet-runtime-10.0' required by pinta\" /tmp/a.out"
check "nothing moved" "pacman -Q dotnet-runtime | grep -q ' 10.0.14'"

echo; echo "== B1: the new build, a made-up pair, and no package anywhere brings the name back"
offer /srv/f41/dotnet-*-11.0.*.pkg.tar.* /srv/f41/f41-runtime-11*.pkg.tar.*
drive "/tmp/nog-new update f41-runtime" /tmp/b.out
grep -vE '^\s*$' /tmp/b.out | grep -A4 'Not updating'
check "it stops before pacman and names f41-app" "grep -q \"f41-runtime can't go in yet: f41-app needs the version you have\" /tmp/b.out && ! grep -q 'breaks dependency' /tmp/b.out"
as "/tmp/nog-new update --json" > /tmp/b.json 2>/tmp/b.err
python3 -c "import json;p=json.load(open('/tmp/b.json'));print([x for x in p['held'] if x['name'] in ('f41-runtime','dotnet-runtime')], p['arrivals'])"
check "the plan holds f41-runtime for f41-app" "python3 -c \"import json;p=json.load(open('/tmp/b.json'));h=[x for x in p['held'] if x['name']=='f41-runtime'];assert h and h[0]['coupled_to']=='f41-app'\""

echo; echo "== B2: dotnet, where only the real repository's dotnet-runtime-10.0 could bring it back"
pacman -Si dotnet-runtime-10.0 | grep -E 'Repository|Version|Depends'; pacman -Q openssl
drive "/tmp/nog-new update dotnet-runtime dotnet-host" /tmp/b2.out
grep -vE '^\s*$' /tmp/b2.out | grep -A4 'Not updating'
check "it waits with openssl, which that package needs new" "grep -q 'dotnet-runtime must go in together with openssl' /tmp/b2.out && ! grep -q 'breaks dependency' /tmp/b2.out"

echo; echo "== C: the new build, everything offered"
offer /srv/f41/*.pkg.tar.*
as "/tmp/nog-new update --json" > /tmp/c.json 2>/tmp/c.err
python3 -c "import json;print('arrivals:', json.load(open('/tmp/c.json'))['arrivals'])"
check "the plan brings in dotnet-runtime-10.0 for pinta" "python3 -c \"import json;a=json.load(open('/tmp/c.json'))['arrivals'];assert [(x['name'],x['needed_by']) for x in a]==[('dotnet-runtime-10.0',['pinta'])]\""
drive "/tmp/nog-new update dotnet-runtime dotnet-host" /tmp/c.out
tr '\r' '\n' < /tmp/c.out | grep -vE '^\s*$|ignoring package|\[[-Cco ]+' | tail -45
grep -B1 -A6 'New with this update' /tmp/c.out
installed
check "all of it went in" "pacman -Q dotnet-runtime | grep -q ' 11.0.1' && pacman -Q dotnet-host | grep -q ' 11.0.1' && installed | grep -q '^dotnet-runtime-10.0 10.0.16' && installed | grep -q '^pinta '"
check "dotnet-runtime-10.0 counts as a dependency" "grep -A1 '%REASON%' /var/lib/pacman/local/dotnet-runtime-10.0-10.0.16*/desc | grep -qx 1"
check "dotnet-runtime still counts as asked for" "! grep -q '%REASON%' /var/lib/pacman/local/dotnet-runtime-11*/desc"
check "pacman finds nothing missing for the four" "! pacman -Dk 2>&1 | grep -E 'pinta|dotnet'"
as "/tmp/nog-new update --json" > /tmp/d.json 2>/dev/null
check "a second look brings in nothing" "python3 -c \"import json;assert json.load(open('/tmp/d.json'))['arrivals']==[]\""
echo; echo "guest: $fails failed"; exit $fails

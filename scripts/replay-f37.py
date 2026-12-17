#!/usr/bin/env python3
"""Replay of the F-37 rule (#73) over every real `nog update` in the logs, read only.

For each run: the repository packages that went in (Ready), the ones that stayed
(Held), and, from pacman's cache, what each Ready package was BUILT with (its
.BUILDINFO lists every package and version in the build room). The rule under
test: a Ready package that links a library of a held package, and was built with
that package's newer upstream version, waits with it. Only libraries the held
package does not declare count: a declared one that changes is seen by nog's
other rules. (Without that limit: 370 of 1,803 held, the same 55 real.)

Then the truth, per package the rule would have held: does a library file it asks
for, or a function it calls, exist only in the newer version? REAL = it would have
broken (or did). The older library comes from the cache; the newer one from the
cache or the Arch Linux Archive (kept in WORK).

WORK must be on a real disk, never /tmp (memory-backed, with a quota).

  python3 -I scripts/replay-f37.py WORK [minimum Ready packages, default 20]
"""
import collections, csv, functools, glob, os, pickle, re, shutil, subprocess, sys, urllib.parse
from concurrent.futures import ThreadPoolExecutor

WORK, MIN = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 20
if os.path.realpath(WORK).startswith("/tmp"): sys.exit("WORK is on /tmp: use a folder on a real disk")
CACHE, LOCAL = "/var/cache/pacman/pkg", "/var/lib/pacman/local"
LINCHPINS = {"glibc", "lib32-glibc", "gcc-libs", "lib32-gcc-libs", "libgcc", "libstdc++", "lib32-libgcc", "lib32-libstdc++"}
run = lambda *a: subprocess.run(a, capture_output=True, text=True, errors="replace").stdout
upstream = lambda v: v.rsplit("-", 1)[0]
cached = os.listdir(CACHE)

@functools.lru_cache(None)
def vercmp(a, b): return int(run("vercmp", a, b) or 0)

def pkgfile(name, ver, fetch=False):
    for arch in ("x86_64", "any"):
        f = f"{CACHE}/{name}-{ver}-{arch}.pkg.tar.zst"
        if os.path.exists(f): return f
        g = f"{WORK}/dl/{name}-{ver}-{arch}.pkg.tar.zst"
        if os.path.exists(g): return g
        if fetch:
            os.makedirs(f"{WORK}/dl", exist_ok=True)
            u = f"https://archive.archlinux.org/packages/{name[0]}/{name}/" + urllib.parse.quote(f"{name}-{ver}-{arch}.pkg.tar.zst")
            if subprocess.run(["curl", "-sfL", "--max-time", "120", "-o", g, u]).returncode == 0: return g
            if os.path.exists(g): os.remove(g)

def unpack(f):
    d = f"{WORK}/x/{os.path.basename(f)}"
    if os.path.isdir(d):  # left by a run that was cut short: never trust it
        subprocess.run(["chmod", "-R", "u+rwX", d])
        shutil.rmtree(d)
    os.makedirs(d)
    r = subprocess.run(["bsdtar", "-xf", f, "-C", d, "--exclude", "usr/share/*", "--no-same-permissions"], capture_output=True, text=True)
    if r.returncode: sys.exit(f"could not unpack {f}: {r.stderr.strip()[-300:]}")
    return d

@functools.lru_cache(None)
def facts(f):
    """(built with {pkg: ver}, NEEDED names, strong undefined symbols, exported symbols, library files)
    Read once, kept as a small file; the unpacked package is deleted right after."""
    keep = f"{WORK}/facts/{os.path.basename(f)}.pickle"
    if os.path.exists(keep): return pickle.load(open(keep, "rb"))
    d = unpack(f)
    info = open(f"{d}/.BUILDINFO", errors="replace").read() if os.path.exists(f"{d}/.BUILDINFO") else ""
    built = {}
    for l in info.splitlines():
        if l.startswith("installed = "):
            n = l[12:].rsplit("-", 3)
            if len(n) == 4: built[n[0]] = f"{n[1]}-{n[2]}"
    need, undef, exp, libs = set(), set(), set(), set()
    for root, _, files in os.walk(d):
        for x in files:
            p = f"{root}/{x}"
            if re.search(r"\.so\.[\d.]+$", x) and re.fullmatch(r".*/usr/lib(32)?", root): libs.add(x)
            if os.path.islink(p): continue
            try:
                with open(p, "rb") as h:
                    if h.read(4) != b"\x7fELF": continue
            except OSError: continue
            need.update(re.findall(r"\(NEEDED\)\s+Shared library: \[([^\]]+)\]", run("readelf", "-dW", p)))
            for l in run("nm", "-D", p).splitlines():
                q = l.split()
                if len(q) == 2 and q[0] == "U": undef.add(q[1].replace("@@", "@"))
                elif len(q) == 3 and q[1] not in "wv": exp.add(q[2].replace("@@", "@"))
                elif len(q) == 3: exp.add(q[2].replace("@@", "@"))
    got = (built, need, undef, exp, libs)
    os.makedirs(os.path.dirname(keep), exist_ok=True)
    pickle.dump(got, open(keep, "wb"))
    subprocess.run(["chmod", "-R", "u+rwX", d])
    shutil.rmtree(d, ignore_errors=True)
    return got

stem = lambda s: s.split(".so")[0]
@functools.lru_cache(None)
def declared(name, ver):
    """The library names a package declares (`provides = libz.so=1-64`): those have their own rules."""
    f = pkgfile(name, ver, True)
    t = run("bsdtar", "-xOqf", f, ".PKGINFO") if f else ""
    return frozenset(re.findall(r"^provides = (\S+?)\.so=", t, re.M))

LOCALDIR = {x.rsplit("-", 2)[0]: x for x in os.listdir(LOCAL)}
@functools.lru_cache(None)
def stems(name):
    try: t = open(f"{LOCAL}/{LOCALDIR[name]}/files").read()
    except (KeyError, OSError): return frozenset()
    return frozenset(stem(m) for m in re.findall(r"^usr/lib(?:32)?/([^/\n]+\.so\.[\d.]+)$", t, re.M))

runs = collections.OrderedDict()
for f in sorted(glob.glob(os.path.expanduser("~/.local/share/nog/logs/*nog-update.csv"))):
    for r in csv.DictReader(open(f)):
        if r.get("source", "pacman") not in ("pacman", "") : continue
        a, b = runs.setdefault((os.path.basename(f)[:8], r["time"]), ({}, {}))
        if r["bucket"] == "ready" and r["outcome"] == "installed": a[r["package"]] = (r["old_version"], r["new_version"])
        if r["bucket"] == "held": b[r["package"]] = (r["old_version"], r["new_version"])

tot = collections.Counter()
for (day, time), (ready, held) in runs.items():
    if len(ready) < MIN: continue
    have = {n: f for n, (o, v) in ready.items() if (f := pkgfile(n, v))}
    with ThreadPoolExecutor(12) as ex: fx = dict(zip(have, ex.map(facts, have.values())))
    out, waiting = {}, dict(held)
    while True:
        new = {}
        for n, (built, need, *_ ) in fx.items():
            if n in out: continue
            s = {stem(x) for x in need}
            for l, (old, nv) in waiting.items():
                if l == n or l in LINCHPINS or l not in built or upstream(old) == upstream(nv): continue
                if upstream(built[l]) == upstream(old) or vercmp(built[l], old) <= 0: continue
                if s & (stems(l) - declared(l, old)): new.setdefault(n, []).append(l)
        if not new: break
        out.update(new)
        waiting.update({n: ready[n] for n in new})
    real = []
    for n, ls in out.items():
        built, need, undef, *_ = fx[n]
        for l in ls:
            old = held.get(l, ready.get(l))[0]
            fo, fn = pkgfile(l, old, True), pkgfile(l, built[l], True)
            if not fo or not fn: tot["unknown"] += 1; print(f"    ? {n} / {l} {old} -> {built[l]}: no package to compare"); continue
            o, w = facts(fo), facts(fn)
            files = sorted((need & w[4]) - o[4]); syms = sorted((undef & w[3]) - o[3])
            if files or syms: real.append((n, l, (files or syms)[:2]))
    names = {r[0] for r in real}
    tot["ready"] += len(ready); tot["checked"] += len(have); tot["held"] += len(out); tot["real"] += len(names); tot["runs"] += 1
    print(f"{day} {time}: Ready {len(ready)} (in cache {len(have)}) · would hold {len(out)} · REAL {len(names)}")
    by = collections.Counter(l for n, ls in out.items() for l in ls)
    print("    waits on: " + ", ".join(f"{l} ×{c}" for l, c in by.most_common(12)))
    tot.update({f"needless {l}": 1 for l in {l for n, ls in out.items() if n not in names for l in ls}})
    for r in real: print(f"    REAL {r[0]} needs {r[2]} of {r[1]}")
    sys.stdout.flush()
print(dict(tot))

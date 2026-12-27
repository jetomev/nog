# nog — full roadmap history

*The README carries the upcoming work and the two most recent releases; everything older lives here, newest-first (the [locked convention](../README.md#roadmap)).*

### v2.1.7 — names an update takes away, and packages that cannot sit together (F-41 [#76](https://github.com/jetomev/nog/issues/76), F-42 [#77](https://github.com/jetomev/nog/issues/77))

- [x] An update that takes away a name an installed package needs brings in the one new package that gives it back, in the same pacman step, or waits and says why (F-41)
- [x] A new version that cannot be installed beside something that stays waits with it, and nog names both (F-42)
- [x] Replayed over 28 real updates: only the two runs that really failed are caught; both cases run for real in the test machine with stand-in packages, where 2.1.6 is refused and 2.1.7 goes through
- [x] 361 → 388 tests, plus the 5 version checks; warnings 6
- [x] The test list: 28 of 28 checks pass, the maintainer's own on two release candidates

### v2.1.6 — programs built with a newer library, promotes that say what happened, and glibc's wait (F-37 [#73](https://github.com/jetomev/nog/issues/73), F-38 [#74](https://github.com/jetomev/nog/issues/74), F-39 [#75](https://github.com/jetomev/nog/issues/75))

- [x] A Ready program built after a held library's new version waits with it, when the library does not declare its versions (F-37); replayed over 18 real updates (`scripts/replay-f37.py`): 294 of 1,803 would have waited, 49 of them real breaks
- [x] A promoted package that was already Ready brings its partners, and nog names any promoted package that stays on hold, with the reason (F-38); a promote that cannot happen moves nothing else
- [x] glibc and the other C and C++ runtimes no longer wait for every held package that uses them (F-39)
- [x] 349 → 361 tests, plus the 5 version checks; warnings 6
- [x] The maintainer ran the test list on two release candidates: 19 of 19 checks pass

### v2.1.5 — five fixes from real updates (F-28 [#64](https://github.com/jetomev/nog/issues/64), F-29 [#65](https://github.com/jetomev/nog/issues/65), F-33 [#70](https://github.com/jetomev/nog/issues/70), F-34 [#71](https://github.com/jetomev/nog/issues/71), F-36 [#66](https://github.com/jetomev/nog/issues/66)) — released 2026-12-15, on GitHub and the AUR

- [x] Each fix built and tested on its own (2026-12-02, Javier's run 2026-12-04), then combined (2026-12-14)
- [x] An empty or missing package list stops the plan (F-29); a pinned package waits for the one that pins it and says why (F-28); an unused blocker is named with the way to free it (F-33); promote pulls only partners held by time, and the guard names what kept moving (F-34); nog's own parked settings are pointed out (F-36)
- [x] 329 → 349 tests, plus the 5 version checks; warnings 6
- [x] The release candidate installed and the test list run by the maintainer; then GitHub, the locally built package, and the AUR push

### v2.1.4 — the AUR step's question in its place (F-35 [#72](https://github.com/jetomev/nog/issues/72)) — released 2026-12-08, on the AUR the same night

- [x] The AUR helper's step runs straight on the terminal, like pacman's own step since v1.5.8, so pacman's `Proceed with installation?` sits under its package table instead of in the middle of it
- [x] A failed step's reason (a password not typed in time, the last `error:` line) is read from the run's own `.log`, so the AUR step keeps it, and pacman's step gets it back
- [x] 327 → 329 tests (the guard seen failing on 2.1.3's code), warnings 6
- [ ] Javier installs the locally built package; the next update with an AUR package ready shows the question in place; then the AUR push

### v2.1.3 — libraries a package does not declare (F-32 [#69](https://github.com/jetomev/nog/issues/69)) — released 2026-11-11 (GitHub + AUR, after Javier's run)

- [x] For every pending update whose upstream version changes, the library files it ships today join the linkage scan; a Ready one shipping an undeclared library waits for a held package that links it and was rebuilt after it
- [x] 319 → 327 tests (the end-to-end one seen failing with the rule off), warnings 6; replayed over Javier's real 20:34 run (`scripts/replay-f32.py`): 7 of 180 Ready held, both real breaks among them (simdjson → nodejs, libmupdf → zathura-pdf-mupdf), 5 that kept their number would have waited needlessly
- [x] Javier installed the locally built package and retried ([testing/](testing/20261111%20-%20Test%20Matrix%20for%20nog%20v2-1-3.md), 2026-11-11 21:11–21:50: 18 PASS, 1 deferred to the monthly round); **AUR 2.1.3-1 pushed 21:55**; #67, #68, #69 closed ([#70](https://github.com/jetomev/nog/issues/70), F-33, open for a later version)

### v2.1.2 — new packages that take a held package's files (F-31 [#68](https://github.com/jetomev/nog/issues/68)) — tagged 2026-11-11; never on the AUR: Javier's run found F-32, shipped in 2.1.3

- [x] A Ready package whose new version brings in a package not installed yet, one providing a library version a held package owns today and drops, waits with the held package; its pkgbase siblings follow
- [x] 313 → 319 tests (the end-to-end one seen failing with the rule off), warnings 6; the desktop, read only: `scripts/dry-run-212.sh` OK (dotnet-runtime and dotnet-host Ready → Held; 2 moved, none the other way; pacman's view worked out from the databases: nothing new for the Ready set takes a held package's files, while the old list pulls `openssl-3` in)
- [x] Javier installed the locally built package and ran it (2026-11-11 20:34): no conflicting files, the update finished; but simdjson and libmupdf, which declare no library versions, left node and zathura's PDF plugin without theirs (F-32) → 2.1.3; 2.1.2 never goes to the AUR

### v2.1.1 — the reverse soname rule (F-30 [#67](https://github.com/jetomev/nog/issues/67)) — tagged 2026-11-10; never on the AUR: Javier's test found F-31, shipped in 2.1.2

- [x] A Ready package whose new version needs a library (or an exact versioned provide) that only a held package will bring waits with it, coupled and on the same countdown; the declared need from the package data, the undeclared one from a held library's version bump plus who uses the old one and was built after the new
- [x] nog reads the package databases' `%DEPENDS%` (it read only `%PROVIDES%`)
- [x] 304 → 313 tests (each new end-to-end one seen failing with the rule off), warnings 6; the desktop, read only: `scripts/dry-run-211.sh` OK (curl, git, krb5, libssh2, openssh, sudo, qca-qt6 Ready → Held, coupled to openssl; 62 moved in all, none the other way)
- [x] Javier installed the locally built package and ran it (2026-11-11 20:02): the openssl clash gone, but pacman refused on `openssl-3`'s files (F-31) → 2.1.2; 2.1.1 never goes to the AUR

### v2.1.0 — unattended updates ([#56](https://github.com/jetomev/nog/issues/56), [#57](https://github.com/jetomev/nog/issues/57), [#58](https://github.com/jetomev/nog/issues/58), [#59](https://github.com/jetomev/nog/issues/59), [#60](https://github.com/jetomev/nog/issues/60), [#61](https://github.com/jetomev/nog/issues/61), [#62](https://github.com/jetomev/nog/issues/62), [#63](https://github.com/jetomev/nog/issues/63)) — released 2026-10-23 (Javier's run: 34 checks; F-27 fixed in rc2)

- [x] `nog update --yes` (F-20 #56): the handoff answered, pacman's question too; Unknown packages kept back and listed, never decided; with nobody at the keyboard the AUR's build review waits for a person; a failed later step takes the default and stops
- [x] Nobody at the keyboard and no `--yes`: the cause said before anything changes (was "Cancelled")
- [x] Long AUR builds keep sudo awake (`--sudoloop`); a password nobody typed in time is named as the cause (F-21 #57, from a real update on 2026-10-22)
- [x] An update that leaves a step incomplete exits **3** and its runs line says **incomplete** (F-22 #58); the man page gains EXIT STATUS
- [x] `--yes` with nobody at the keyboard asks sudo up front, and says how to set it up if a password would be needed (F-23 #59)
- [x] Error messages say the exit status once (F-24 [#60](https://github.com/jetomev/nog/issues/60)): "exited with status 1", not "exited with status exit status: 1"
- [x] 285 → 304 tests (each new one seen failing, but one written with its code: the folder reader, proven on the live machine instead), warnings 6; the KognogOS VM: `scripts/vm-run-210.sh` 4/4 PASS on 2026-10-23 (Y1 nobody at the keyboard → Not updating, 147 pending unchanged; Y2 sudo would ask → Not updating, unchanged; Y3 a pacman-only sudo rule → 41 updated, the AUR kept back with a hint, exit 0; Y4 a failing flatpak step → "no (--yes takes the default)", exit 3, runs line incomplete); the desktop: `scripts/dry-run-210.sh` OK
- [x] **From Javier's run of rc1** (2026-10-23, 25/25): perl moved to a new version while apparmor and subversion, rebuilt for it, were still held — **interpreters now wait for the packages using their old module folder** (F-25 [#61](https://github.com/jetomev/nog/issues/61)); `nog history` printed a run's reboot advice upside down (F-26 [#62](https://github.com/jetomev/nog/issues/62))
- [x] From the VM, proving `--sudoloop`: when sudo had forgotten the password, yay's keep-awake loop asked for it in the middle of yay's own menu — **nog now asks sudo itself, alone, right before the helper starts** (F-27 [#63](https://github.com/jetomev/nog/issues/63))
- [x] Javier's answers: the record of the last completed update is **one for the whole computer** (`/var/lib/nog/last-update`); nog's own tier list **trimmed to generic packages** (PipeWire, WirePlumber, NetworkManager), the desktop and its apps being a distribution's choice
- [x] Javier's run of rc1: 25/25 ([testing/](testing/20261023%20-%20Test%20Matrix%20for%20nog%20v2-1-0.md))
- [x] Javier's re-run on rc2: §5 4/4; tag `v2.1.0` (signed) and the GitHub Release, 23 Oct
- [x] AUR 2.1.0-1 (`d522a38`), after his install of the locally built package; #56–#63 closed

### v2.0.0 — the crown release: one tool for every source (C4 + C5 + C7: [#7](https://github.com/jetomev/nog/issues/7); [#5](https://github.com/jetomev/nog/issues/5)) — released 2026-10-16 (GitHub + AUR, after Javier's bench: 54/54)

- [x] `nog search` across every source (Flatpak and Snap rows, `--json` with `install_as`)
- [x] `nog list` with the installed Flatpak apps and snaps beside the packages (`remove_as`)
- [x] `info`, `reinstall`, `tier`, `lock`/`unlock`, `status`, `history`, each with `--json`
- [x] `nog clean` across every source: pacman's cache and orphans, the helper's build trees, unused Flatpak runtimes, old snap revisions; each category picked on its own; `--json`, `--only`, `--yes`
- [x] Tier ABI skew ([#5](https://github.com/jetomev/nog/issues/5)): the linchpin rule, keyed on a glibc or gcc-libs series change
- [x] Desktop dry runs (`scripts/dry-run-200.sh`, 41 cases), the KognogOS VM (`scripts/vm-run-200.sh`, `vm-run-200b.sh`); 259 → 284 tests, warnings 6
- [ ] Javier's run ([testing/](testing/20261015%20-%20Test%20Matrix%20for%20nog%20v2-0-0.md)); tag, GitHub Release, AUR after it

### v1.9.0 — Released 2026-10-14 (C3 complete: #7; F-13 #49; #32; F-15 #51; F-16 #52)
- [x] `nog install`: the repositories, then the AUR, then Flatpak, then Snap; the source in the table; `flatpak/x` and `snap/x`; a backend offered once when the chain reaches it (flatpak from extra; snapd from the AUR + socket + `/snap`)
- [x] One transaction per source in the chain's order; nog's own question for Snap (it never asks) as for the AUR; classic snaps said and installed as such; a stopped step names what already went in
- [x] `nog remove` for Flatpaks and snaps; F-13: what goes along and who still uses it, Keep per package (default yes); `nog keep <pkg>` (= `pacman -D --asexplicit`)
- [x] `--yes` on install and remove (never the AUR); "nothing is at the keyboard" said as the cause
- [x] Desktop dry runs (`scripts/dry-run-190.sh`), KognogOS VM from a clean install; 242 → 259 tests, warnings 6
- [x] Javier's run (14 Oct, 20 steps): F-15 #51 (several Flatpak answers are numbered and asked, a snap of that name on the list) and F-16 #52 (the snap removal question defaults to yes) fixed the same day → rc3
- [x] His rc3 check of those two steps (21:19–21:49); tag `v1.9.0` signed, GitHub Release, AUR 1.9.0-1 the same night

### v1.8.0 — Released (C3 part 1: #47)
- [x] `nog install`: version, source (pacman's order, providers said plainly, then the AUR) and tier before anything is downloaded
- [x] "Install these? [Y/n]" only when the AUR is involved (Javier's option A); "Handing off to pacman/yay: …"
- [x] A name found nowhere stops first; `options=('!debug')` in the AUR recipe
- [x] Javier on the desktop with rc.1: repository, provider, not-found and AUR installs
- [x] Still in C3 (v1.9.0): Flatpak and Snap in the install chain — done in v1.9.0

### v1.7.0 — Released (for nogForge 1.1: #45 NOG_EVENTS + F-11, #46 F-12)
- [x] `NOG_EVENTS`: steps, starts and ends, nog's questions, the end status, as JSON lines
- [x] `aur/x` and `repo/x` install from that source only (F-11)
- [x] Banner rules capped at 80 columns (F-12)
- [x] Proven through nogForge in the KognogOS VM (tty3) and by Javier (desktop + tty3)
- [x] v2 arc renumbered again: C3 → v1.8.0, C4 → v1.9.0, C5 → v1.10.0

### v1.6.1 — Released (from Javier's nogForge Update test: F-10 #44, F-9 #43)
- [x] `nog update a b c`: only the named, one table; everything else kept back this time (coupling + handoff unchanged)
- [x] A named package held and not promoted, waiting on a partner, not pending, or also kept back: the run stops before any question, one line each
- [x] One line before pacman's own "ignoring package upgrade" list (Javier's option b)
- [x] F-9 #43: a name found nowhere is said plainly; the stop names the tool
- [x] Javier through nogForge with rc.1 and rc.2 (vde2 + wolfssl; freerdp + git promoted)

### v1.6.0 — Released (nog for programs and for nogForge: #7's --json half, #41, #42)
- [x] `nog list --json`, `nog search --json`, `nog update --json` (the plan, same code, stops before any question; stdout one JSON document)
- [x] `nog update --keep a,b` (partners stay back with them) and `--promote a,b` (partners promoted with them; keep wins)
- [x] `NOG_ASKPASS=1` → `sudo -A` everywhere, helper `--sudoflags -A`
- [x] F-8 #41: `nog install` installs only what was asked; the update-before-install path removed
- [x] #42: every run from a terminal kept whole as `YYYYMMDD-HHMMSS <command>.log`, 30 days; the closing note names only the `.log`
- [x] Javier's desktop runs through nogForge (rc.1–rc.5)

### v1.5.8 — Released (from Javier's v1.5.7 run: F-5 #37, F-6 #38, F-7 #39, F-8 #40, the run frame)
- [x] `nog install` updating first: a notice, the READY TO INSTALL table, the holds as one line; pacman given `-Sy --needed <ready> --ignore <held>`
- [x] `pacman -S`, `-U` and `-Rs` without `--noconfirm`
- [x] `notice()` / `enotice()`: one blank line around, `==>` heading
- [x] Steps that ask leave stderr on the terminal (`handoff::run_on_screen`)
- [x] `begin()` banner and `end()` closing on every user command; `YYYYMMDD nog-runs.csv`
- [x] Claude in the VM (§2), Javier in the VM (§3)
- [ ] Follow-up: the AUR helper / Flatpak / Snap steps still relay stderr (#40)

### v1.5.7 — Released (what the VM test found: F-2 #34, F-3 #35, F-4 #36)
- [x] `fakeroot` in `depends=`; a checkupdates failure for want of it names the fix
- [x] Record of the last completed update (`~/.local/share/nog/last-update`); `nog install` updates first when it is missing, over a day old, or older than the lists
- [x] Failures inside the update return to the caller, so `nog install` always says it is not installing
- [x] Tried in the VM before release (tests A–C)
- [x] Javier's own VM run (§3: 3.1, 3.3, 3.4, 3.5 PASS; raised F-5 to F-7)
- [x] F-1 (#33): the key is fetched from GitHub (`github.com/jetomev.gpg`) in every instruction, no key server — Javier's ruling 2026-10-02
- [ ] KognogOS ships the key in its pacman keyring (KognogOS#9)

### v1.5.6 — Released (stale lists before an install, #30; keys first, #31)
- [x] `nog install`: lists missing or older than a day (local ctime) → tier-aware update first, `pacman -Sy` when nothing may install, then the install; a stopped update stops the install
- [x] `archlinux-keyring` / `chaotic-keyring` never held (date, sign-off, coupling) and installed in their own step first — the README's "zero-day lane for the keyring" item
- [x] Key store set up (`pacman-key --init`, `--populate`) when it never was
- [x] Proven in the KognogOS VM — Claude's run 2026-10-02: 6 PASS, 2.3 did not occur; found F-1 to F-4 (#33–#36)

### v1.5.5 — Released (nog clean, #15 — the first piece of C5, shipped early)
- [x] `cache` module: pacman's `alpm_pkg_vercmp` ported; checked against `vercmp` over every pair in a real cache
- [x] Retention per tier: 3 / 2 / 1 versions (`[clean]` in nog.conf); installed never removed; newer downloads kept; uninstalled cleared; `.sig` with its package
- [x] Stale `download-XXXXXX` folders (a day old) cleared; refuses while pacman's lock exists
- [x] Report per tier with sizes, then `[y/N]`; deletion via `sudo rm` only inside configured cache dirs
- [x] Test tally reads only the Result column (T-1); v1.5.0 record corrected (4 FAIL → 3)
- [ ] Still in C5: orphans, AUR helper build caches, unused Flatpak runtimes, old Snap revisions, `--json`

### v1.5.4 — Released (summary table + Source column, #28; could not check, #25; no-keyboard AUR install, #26)
- [x] `PackageDesc.repo`: the repository each sync-DB entry came from, first enabled repo wins
- [x] SUMMARY table replaces the four "reported by" lines; `could not check` / `off` / no row for an absent source; "Ask you" column only when needed
- [x] Source column on every table, coloured per non-official source; Note back to hold information only
- [x] `aur::interpret_qua`: empty stdout + an error on stderr is a failure (yay `->` notices and `warning:` lines are not)
- [x] `nog install`: AUR names with no terminal on stdin refused before the handoff, with a plain reason

### v1.5.3 — Released (warnings one per line, F-1 / #29)
- [x] The stderr relay sends a bare LF as CR LF when writing to a terminal — sudo's `use_pty` leaves it in raw mode
- [x] v1.5.2 verified in the field: linux-zen 7.0.5 → 7.2.7 and mesa released, NVIDIA DKMS rebuilt

### v1.5.2 — Released (a hold always ends, #27)
- [x] New `sightings` module: the hold record, `~/.local/state/nog/holds.tsv` — first sighting per installed version, every version seen since
- [x] Hold window clocked from the first sighting; a newer build no longer restarts it
- [x] Safety wait on the candidate: Tier 1 7 days, Tier 2 3, Tier 3 1 (`tierN_safety_days`)
- [x] Holds already running dated from the run logs (both CSV layouts); unanswered sources keep their clocks
- [x] Tables and run log: `waiting since <date> · N newer versions skipped`, `newest build too new`

### v1.5.1 — Released (clean build log, F-1 / #24)
- [x] The relay test's fake `error: no space left` goes to a sink, not the real stderr
- [x] v1.5.0 verified through a fresh yay install from the AUR

### v1.5.0 — Released (install a package file, #17; carries v1.4.2 and v1.4.3)
- [x] `nog install` recognises an argument containing `.pkg.tar` as a file and hands it to `pacman -U`
- [x] Name, version and tier read from the file itself (`pacman -Qip`, `LC_ALL=C`)
- [x] Names and files in one command refused; a mistyped path reported as a missing file
- [x] No signature gate: an explicit command does what was asked; pacman's `LocalFileSigLevel` still applies
- [x] Relay timing test: a question with no newline reaches the user at once — proven against a sabotaged relay
- [x] Man page: column list no longer an unbreakable line (M-1); privilege sections corrected — `update` always uses `sudo pacman` for the official repos since v1.3.0 (M-2)
- [x] v2 arc renumbered: C3 → v1.6.0, C4 → v1.7.0, C5 → v1.8.0

### v1.4.3 — Tagged (the run log tells the truth, #19–#22)
- [x] `outcome` per package, from its own source's step: `held`, `skipped`, `installed`, `did not complete (status N)`, `cancelled`, `not run` (#19)
- [x] `source` column, carried on `PendingUpdate` itself; the report tables use it too (#20)
- [x] New `handoff` module relays each tool's stderr live, byte by byte, and keeps an 8 KB tail; `detail` column records the reason (#21)
- [x] Reboot advice written to `YYYYMMDD nog-reboot.csv` after the run log is on disk; pruned with it (#22)
- [x] One header change for all four; the upgrade day gets a blank line and the new header, old rows untouched

### v1.4.2 — Tagged (undeclared library links, #16; prompt line, #14)
- [x] New `elf` module: a minimal little-endian ELF32/ELF64 reader for `DT_NEEDED`, no new dependency
- [x] `local_db::scan_linkage` walks every package's `%FILES%` for real linkers of a dropped soname
- [x] Plain data extensions skipped: 143,000 candidate files → 46,000 opened
- [x] A package bundling its own copy is not a linker; a package shipping the file on the loader path keeps it alive
- [x] `dropped_sonames` is the trigger, computed once over Ready and Held; an unknown future is not a drop
- [x] The August 29 break replayed in both directions: declarations alone miss it, the scan catches it
- [x] The "continue?" prompt ends its own line when stdin is not a terminal (#14)

### v1.4.1 — Released (snap holds enforced in snapd, #18)
- [x] Tier windows placed with `snap refresh --hold=<hours>`, grouped so one call covers every snap sharing a window
- [x] Durations in hours — `d` is not a unit snapd parses — clamped to snapd's own 90-day ceiling for a named hold
- [x] A zero-day window (Tier 1 awaiting manual signoff) takes the ceiling; plain arithmetic gave it a one-hour hold
- [x] A hold that fails to land prints `NOT HELD` rather than being reported as a hold
- [x] No unhold needed: snapd leaves a specifically named refresh unblocked, and nog always names what it refreshes
- [x] `held_snap_windows` split out so the selection is testable without running a transaction
- [x] Test renamed `held_snaps_can_never_be_refreshed` → `nog_itself_never_refreshes_a_held_snap` — the old name claimed what it never checked
- [x] Man page corrected: the false "same way as flatpak" hold claim, and a PRIVILEGES section that undercounted escalations and denied editing `/etc/pacman.conf`

### v1.4.0 — Released (reboot advice, #9)
- [x] New `reboot` module: probe the running system *after* the handoff, so it reflects what pacman did rather than what nog asked for
- [x] Kernel checked by the presence of `/usr/lib/modules/<uname -r>` — no version string is parsed, because the running kernel and its package spell the same version differently
- [x] NVIDIA checked against `/proc/driver/nvidia/version` — the exact comparison that diagnosed the original incident in seconds
- [x] systemd checked against `systemctl --version`, with the distribution suffix dropped
- [x] Observations marked `verified` and carrying both versions; everything else named as advice, never warned anonymously
- [x] Session components (`mesa`, `xorg-server`, `wayland`, `dbus`) get a logout notice, not a reboot demand
- [x] `*-headers` excluded — never loaded into a running system, and present beside every kernel
- [x] A package nog cleared but pacman did not install produces no notice; installed versions are re-read after the handoff
- [x] Root `PKGBUILD` deleted — it had diverged from the AUR copy on `source`, `sha256sums` and `validpgpkeys` while reporting the same version

### v1.3.1 — Released (soname coupling, #13)
- [x] New `local_db` module reads `/var/lib/pacman/local` for `%PROVIDES%` and `%DEPENDS%` — nog's first look at the installed dependency graph
- [x] `sync_db` parses `%PROVIDES%`, its first multi-value field
- [x] Fourth coupling rule: hold a Ready package that would stop providing a soname something installed still requires
- [x] Sonames matched as whole strings, architecture suffix included — 11 same-arch coexistences and 118 `-32`/`-64` pairs must not couple
- [x] Dependents drawn from all installed packages, so a foreign/AUR package counts; such a row reads `blocked by <pkg>` rather than a false countdown
- [x] Unreadable local database leaves the rule inert — v1.3.0 behaviour exactly
- [x] Tests 86 -> 100

### v1.3.0 — Released (one package manager per source, #10)
- [x] Handoff split: pacman -> AUR helper -> flatpak -> snap, each run by the tool that owns the source
- [x] AUR step is handed cleared package names, not a filtered sysupgrade — same idiom as flatpak and snap
- [x] Foreign fence demoted to a second layer and relabelled; the omission bypass is now closed structurally
- [x] pacman failure cancels the run; later failures report and ask, defaulting to no
- [x] Run log records `installed with incomplete steps: ...` when a run is carried through
- [x] A non-zero handoff is reported as "did not complete", not "failed" — the exit status cannot distinguish a declined prompt from a real error
- [x] Review gate renamed `Begin the handoff?`, so it no longer echoes pacman's own prompt word for word
- [x] Tests 80 -> 86 (aur.rs gains its first test module)

### v1.2.1 — Released (hotfix: family coupling, #11)
- [x] `pkgbase_coupling_demotions()` — packages sharing a `%BASE%` release together
- [x] Demotion pass iterates to a fixpoint (capped at 16) so every rule is transitive
- [x] `cohort_coupling_demotions()` — holds a split `(pkgver -> pkgver)` group of 3+, for families with no metadata to couple on (the Qt6 case)
- [x] Validated by replaying the 08-25 run: 4 true positives, 0 false positives across 221 packages
- [x] Tests 69 -> 80

### v1.2.0 — Released (C2: Snap backend)
- [x] `snap` joins `sources.toml` with `nog activate|deactivate snap`
- [x] Snap updates in the same tables, `· snap` tag, tier windows clocked by the tracked channel's publish date (`snap info`)
- [x] Same naming-based hold enforcement as flatpak, with its own `apply_list()` tests
- [x] `snap refresh` escalates through sudo (snapd requires root) with snap's own progress shown
- [x] Dormant when snapd is absent — never an error (snapd is AUR-only on Arch)

### v1.1.0 — Released (C1: Flatpak backend)
- [x] `flatpak` joins `sources.toml` with `nog activate|deactivate flatpak`
- [x] Flatpak updates folded into `nog update`: own source count, rows in the Ready/Held/Unknown tables, `· flatpak` tag in the Note column
- [x] Tier hold windows applied to flatpak refs via the pending commit's publish date (`flatpak remote-info`)
- [x] Holds enforced by naming (flatpak has no `--ignore`) — pure `apply_list()` with tests proving held/skipped refs can never be applied
- [x] Fail-closed on an unreachable remote; dormant when the flatpak binary is absent
- [x] [#8](https://github.com/jetomev/nog/issues/8) the flatpak handoff shows its own transaction (dogfood finding — "show the work", now a rule for every backend)

### v1.0.9 — Released ("Ironhold" security cycle)

Built during the July–August 2026 AUR supply-chain attacks (malicious orphan adoptions, `-bin` typosquats with sudo-time malware; the AUR froze all pushes on Aug 2), as Phase A of the cross-project [Operation Ironhold](https://github.com/jetomev/KognogOS/blob/main/docs/operation-ironhold.md). Every item was field-verified live on the reference machine the day it was built.

- [x] **The foreign fence ([#2](https://github.com/jetomev/nog/issues/2))** — fixes a fail-open hole caught by nog's own CSV run logs: on 2026-08-01, with the AUR mid-lockdown, `yay -Qua` returned empty, two held AUR packages vanished from the report, and the handoff's own resolution upgraded them anyway. Now every installed foreign package is ignored at handoff unless nog explicitly cleared it **this run** (Ready, or a user-approved Unknown) — "couldn't check" and "all quiet" are treated identically, and holds survive an AUR blackout. The bypass is reproduced as a unit test.
- [x] **AUR kill switch ([#3](https://github.com/jetomev/nog/issues/3))** — `nog deactivate aur` / `nog activate aur`: persisted in the new nog-owned `/etc/nog/sources.toml`, gated upstream of helper detection (helper-agnostic), turns off every AUR-aware path at once; the handoff runs pacman-only. `nog.conf` is never rewritten — the configured helper resumes exactly on activation. Unreadable state fails closed.
- [x] **chaotic-aur kill switch ([#4](https://github.com/jetomev/nog/issues/4))** — `nog deactivate chaotic-aur` / `activate chaotic-aur`: nog comments the `[chaotic-aur]` section in/out of `/etc/pacman.conf` itself (`#nog# ` marker; timestamped backup first; user comments inside the section survive; restore is byte-exact — proven by unit test *and* a live `diff` against the pre-toggle backup), then refreshes the sync DBs. The repo definition is the gate: nothing on the system can resolve from a deactivated chaotic-aur, and installed chaotic packages sit frozen.
- [x] **Held table sorted by days remaining ([#6](https://github.com/jetomev/nog/issues/6))** — soonest-to-release first, ties alphabetical; the table now reads as a release calendar and visualizes the tier gradient (1-day Tier 3 movers on top, 23-day Tier 1 kernels at the bottom). The CSV run log mirrors the same order.
- [x] **Test surface** — 42 → 54 (three fence tests incl. the Aug-1 replay, four `sources` state tests, five pacman.conf toggle tests incl. the byte-exact roundtrip).
- [x] *AUR note: v1.0.9 was released **during** the AUR push freeze, so it shipped from source only. The freeze lifted on 2026-08-14 and the AUR caught up — `nog` is live there at v1.2.0.*

### v1.0.8 — Released
- [x] **CSV run logging** — every `nog update` run appends to a per-day CSV log (`YYYYMMDD nog-update.csv` under `[paths] run_logs`, default `~/.local/share/nog/logs`) mirroring the update-table columns (bucket / package / old / new / tier / note) plus the banner context (date / time / user) and the run's **outcome** (`installed` / `cancelled` / `all held` / `up to date` / `handoff failed`). Retention: logs older than 90 days pruned after each write. Logging soft-fails with a warning — it never blocks an update. New pure `runlog` module with unit tests; 35 → 42.
- [x] **Dogfooded on the AUR binary (2026-07-29)** — `makepkg -fsi` ran the suite (42/42) in `check()`, installed `1.0.7-1 → 1.0.8-1`; four runs accumulated in one day-file covering three outcome types (`cancelled` ×2 dev, `installed` — 76 rows, `all held` — 73 rows after the transaction: exactly the 3 Ready packages installed), header written once, appends clean across binaries; CSV imported cleanly into desktop apps — the `.csv`-extension fix (F-1) was made pre-ship at Javier's call. [Test Results](testing/20260729 - Test Results for nog v1-0-8.md).

### v1.0.7 — Released
- [x] **Reformatted `nog update` output** — a banner header (name / Date / Time / User), **per-source counts** (official via pacman + AUR via the helper), and the Ready / Held / Unknown buckets rendered as aligned **tables** (`Package (N) | Old Version | New Version | Tier | Note`; empty sections show `(none)`). Tier is a bare per-tier-colored digit; terminal width is intentionally ignored so long version strings just widen the columns. New pre-handoff **`Proceed? [Y/n]`** review gate (yay/pacman still confirms after — two deliberate layers). New pure `format_table()` with unit tests; 33 → 35.
- [x] **Dogfooded on the AUR binary (2026-07-18)** — `makepkg -si` ran the suite (35/35) in `check()`, installed `1.0.6-1 → 1.0.7-1`; live `nog update` rendered the full report on a real 201-package set (banner, per-source counts, the three aligned tables, `(none)` Unknown, the v1.0.6 coupled row, and the `Proceed?` gate). No findings. [Test Results](testing/20260718 - Test Results for nog v1-0-7.md).

### v1.0.6 — Released
- [x] **lib32/base hold coupling ([#1](https://github.com/jetomev/nog/issues/1))** — a `lib32-<X>` and its base `<X>` are version-locked, but their hold windows are dated independently, so one could land in **Ready** while the other stayed **Held** — leaving pacman unable to satisfy the exact-version dependency and aborting the *entire* transaction (hit live on the nvidia stack). `holds::lib32_coupling_demotions()` demotes the Ready member of any split pair into Held so the pair releases together; bidirectional, and the Held row now names the package it's waiting on. 29 → 33 tests.
- [x] **Dogfooded on the AUR binary (2026-07-16)** — verified on the same host that hit the original abort, with the exact split still pending: `lib32-nvidia-utils` moved from Ready into Held as `[Tier 3 · coupled to nvidia-utils · 3 days]`, landed in the pacman ignore list, and the transaction resolved and installed 16 packages with no abort — while non-split lib32 pairs (`fontconfig`/`libffi`/`libssh2`/`p11-kit`) correctly stayed together in Ready. [Test Results](testing/20260716 - Test Results for nog v1-0-6.md).

### v1.0.5 — Released
- [x] **Phase 8 — candidate-fresh hold evaluation** — `nog update` now dates hold windows from the **same DB snapshot that produced the candidate list**: the private dbpath `checkupdates` syncs on every run (`$CHECKUPDATES_DB`, default `${TMPDIR:-/tmp}/checkup-db-<uid>/`). Previously it read `/var/lib/pacman/sync`, which only refreshes when root syncs — i.e. during the handoff *after* the report — so every first-sighting update was dated from its *predecessor's* builddate and could skip its hold entirely (975 days "past window" in the worst observed case). Falls back to the system DB with a warning if the snapshot is missing.
- [x] **Candidate-version guard** — `sync_db.rs` now reads `%VERSION%`; the new `holds::evaluate_candidate()` refuses to date a hold from a DB entry that isn't the pending candidate's exact version — mismatches route to **Unknown** (per-package prompt) instead of borrowing a clock from a different build. Defense-in-depth behind the fresh-snapshot fix.
- [x] **Test surface** — 22 → 29 tests (4 new in `holds::tests` covering the guard, 3 new in `sync_db::tests` covering `%VERSION%` parsing); [Test Matrix](testing/20260707 - Test Matrix for nog v1-0-5.md) section 18 adds regression-guard checks for the fresh-snapshot path, the fallback warning, and the guard.
- [x] **Dogfooded on the AUR binary (2026-07-08)** — `yay -S nog` install of 1.0.5 reproduced the fix live: a morning v1.0.4 run marked 12 day-old packages "Ready" (up to *"317 days past window"*); the afternoon v1.0.5 run held all first-sighting updates with sane countdowns, matching an independent recomputation from the fresh DBs. [Test Results](testing/20260708 - Test Results for nog v1-0-5.md).

### v1.0.4 — Released
- [x] **Phase 7 — split-PKGBUILD pkgbase coupling** — generalizes v1.0.3's `*-headers` rule to all packages sharing a `pkgbase`. `sync_db.rs` now reads the `%BASE%` field from pacman's sync DBs; `TierManager` consults `PkgbaseIndex` to bucket siblings to the highest tier present in their group. Auto-handles pipewire, mesa, plasma, qt, kde-applications, and every other Arch split PKGBUILD where Arch enforces lockstep via `=` version deps. Closes the 2026-05-25 pipewire-family lockstep failure.
- [x] **Layer B — `lib32-<X>` auto-coupling** — multilib packages have their own pkgbase but are version-pinned to the main package by Arch convention. Stripping `lib32-` and inheriting the base's Tier 1 / Tier 2 tier covers cases like `mesa` ↔ `lib32-mesa` where pkgbase alone wouldn't bridge them. Composes with Layer A — `lib32-libpipewire` correctly resolves Tier 2 via its lib32-pipewire sibling.
- [x] **Layer D — `nog unlock --promote` for any tier** — v1.0.3 restricted unlock to Tier 1. v1.0.4 relaxes it: Tier 2 (15-day hold) and Tier 3 (7-day hold) packages can be promoted too. Necessary fallback if a tier-mismatched lockstep deadlock recurs in a configuration the auto-coupling doesn't catch.
- [x] **Test surface** — 14 → 22 tests (8 new in `tiers::tests`); [Test Matrix](testing/20260525 - Test Matrix for nog v1-0-4.md) section 17 adds 16 regression-guard checks across 17a (pkgbase coupling), 17b (lib32), 17c (live family-upgrade reproduction), 17d (Tier 2 unlock), 17e (no false positives).
- [x] **Dogfood (post-AUR)** — [v1.0.4 Test Results](testing/20260525 - Test Results for nog v1-0-4.md) captured on the AUR-delivered binary (no findings); pkgbase coupling, lib32- rule, and composed Layer A+B all verified live; 22/22 unit tests run in the AUR build's `check()` phase on every install.

### v1.0.3 — Released
- [x] **Phase 6 — tier coupling for headers + DKMS** — `<X>-headers` auto-inherits Tier 1 when `<X>` is Tier 1 (hardcoded, same PKGBUILD → same build date); new optional `[groups]` table in `tier-pins.toml` for non-standard kernel names or custom bundles; plan-time desync detector compares installed kernel vs. headers versions; `nog update --realign` recovers a system already in the desynced state by pulling held kernels forward to match the installed headers; 14/14 tests (8 new in `tiers::tests`); [Test Matrix](testing/20260513 - Test Matrix for nog v1-0-3.md) section 16 with 16 regression-guard checks across 16a/b/c/d
- [x] **`testing/` folder convention adopted** — per-release Test Matrix + Test Results + a nog-specific `RELEASE-CHECKLIST.md` matching the KognogOS ecosystem layout
- [x] **Dogfood (post-AUR)** — [v1.0.3 Test Results](testing/20260513 - Test Results for nog v1-0-3.md) captured on the AUR-delivered binary (no findings); coupling assertions verified live, `cargo test --release --locked` runs 14/14 green on every machine via the PKGBUILD `check()` step

### v1.0 release kit — ✅ Shipped
- [x] **PKGBUILD in tree** at repo root, kept in lockstep with the latest tag
- [x] **AUR submission** — [`ssh://aur@aur.archlinux.org/nog.git`](https://aur.archlinux.org/packages/nog) tracks releases; maintained via `~/Programs/aur-nog-remote/`
- [x] **Dogfood** — full [`Test Matrix`](testing/20260513 - Test Matrix for nog v1-0-3.md) run captured in [`v1.0 Test Results`](testing/20260419 - Test Results for nog v1-0-0.md); the dogfood surfaced the v1.0.1 zstd fix and the v1.0.2 polish batch, both validated on the AUR-delivered binary
- [x] **Release discipline** — every release now runs through local `makepkg -si` test → AUR push → uninstall + fresh AUR install verification

### v1.0 — All phases shipped
- [x] ~~Phase 1 — sync DB reader with gzip + zstd support~~ ✅
- [x] ~~Phase 2 — hold evaluation logic~~ ✅
- [x] ~~Phase 3 — wire into `nog update`~~ ✅
- [x] ~~Phase 4 — AUR helper detection~~ ✅
- [x] ~~Phase 5a — AUR build-date resolution~~ ✅
- [x] ~~Phase 5b — documentation polish (man + help)~~ ✅

### v1.0.0 — Released
- [x] CLI skeleton with all subcommands
- [x] Three-tier classification engine
- [x] Real pacman subprocess integration
- [x] `nog search` with color-coded tier annotations
- [x] System-wide install at `/usr/bin/nog`
- [x] `nog pin` with persistent tier changes to `tier-pins.toml`
- [x] AUR package
- [x] Man page
- [x] **Phase 1 — sync DB reader** — reads every enabled pacman sync database (gzip + zstd), extracts build dates for all packages across all repos
- [x] **Phase 2 — hold evaluation logic** — pure function returning Expired / Holding / Unknown for any package; 6 unit tests; 30/15/7 day windows live in `nog.conf`
- [x] **Phase 3 — wired into `nog update`** — `checkupdates` integration, status-grouped output (Ready / Held / Unknown) with Catppuccin Mocha tier colors, interactive y/N prompt for Unknowns, `manual_signoff` honored as Tier 1 expert-mode toggle, Tier 1 install block removed
- [x] **Phase 4 — AUR helper detection** — auto-detects `yay` / `paru`; AUR pending upgrades fold into the status-grouped output; transactions hand off to the helper for combined `-Syu`; one consistent no-sudo rule; `nog pin` writes via `sudo tee`; root-guard catches `sudo nog` invocations when a helper is configured
- [x] **Phase 5a — AUR build-date resolution** — AUR pending upgrades now get real build dates via the helper's cached metadata (`<helper> -Sai`), parsed to Unix timestamps and fed into the hold evaluator; AUR packages bucket as Ready/Held based on actual dates instead of always Unknown; zero new dependencies, zero new network surface from nog itself
- [x] **Phase 5b — documentation polish (docs)** — full man page rewrite (COMMANDS, TIER SYSTEM, DESCRIPTION, FILES now accurate through v0.12.0 behavior and mention AUR integration); clap help-text refresh (top-level `long_about` + per-subcommand short + long descriptions)

---

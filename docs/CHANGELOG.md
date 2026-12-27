# nog — full changelog

*The README carries the two most recent entries; the complete history lives here, newest-first.*

### v2.1.7 — December 2026

**One package can no longer stop the whole update when it takes away a name another one needs, or when it cannot sit beside something you have installed** (F-41 [#76](https://github.com/jetomev/nog/issues/76), F-42 [#77](https://github.com/jetomev/nog/issues/77)). Both found in the maintainer's own updates in December 2026.

- **What broke, the first time** (F-41). On 2026-12-21 Arch moved .NET (what some apps run on) from version 10 to 11. The old `dotnet-runtime` also answered to the name `dotnet-runtime-10.0`, which the drawing program Pinta needs; the new one does not. Version 10 had become a new package of its own. nog marked the update Ready, and pacman refused the whole run.
- **What nog does now.** It looks for what brings the name back. When exactly one new repository package does, and it can go in now, it comes in during the same pacman step, marked as a dependency, and nog says so under *New with this update*. When the packages involved are still on hold, the update waits with them. Otherwise it reads `blocked by pinta`. When several packages could bring the name back, nog lists them and leaves the choice to you.
- **What broke, the second time** (F-42). On 2026-12-25 the mouse and keyboard driver `xf86-input-libinput`, rebuilt for the new X server (the program that draws the screen in an X11 session), was Ready while the X server itself was still on hold. The new driver says it cannot be installed beside the old server, so pacman refused all 86 packages.
- **What nog does now.** A Ready package whose new version cannot sit beside something that stays installed waits with it, and the same the other way round. nog names both under *Held because two packages clash*. A package the update itself replaces blocks nothing.
- **What it costs.** Replayed over 28 real updates, the two rules caught those two runs and nothing else.
- **For programs.** `nog update --json` has a new list, `arrivals`: the packages that come in to keep something working, empty when there are none.
- **Not covered yet.** A brand-new package pulled in as a dependency, which clashes with something that stays installed, is not checked; pacman still refuses it, so nothing breaks. Packages that come in are in the run's `.log`, not in the CSV history.

Tests: 361 → 388 (the new rules' tests seen failing with each part switched off), plus the 5 version checks. Warnings unchanged at 6.

### v2.1.6 — December 2026

**A program built with a newer library waits for that library, a promote does what you asked or says why not, and glibc's wait can end** (F-37 [#73](https://github.com/jetomev/nog/issues/73), F-38 [#74](https://github.com/jetomev/nog/issues/74), F-39 [#75](https://github.com/jetomev/nog/issues/75)). All found in the maintainer's own updates in December 2026.

- **What broke** (F-37). On 2026-12-08 nodejs went in while simdjson, the library it had just been rebuilt with, was still on hold: `node` would not start. On 2026-12-12 a KDE library built with Qt 6.12.1 went in while Qt itself stayed at 6.12.0, and KDE programs stopped starting. Neither package says which version it needs, so no rule saw it.
- **The new rule.** nog reads which installed programs use a held package's libraries. One that is Ready, and was built after the held library's new version came out, now waits with it (`coupled to simdjson`). It looks only at libraries the held package does not declare, because the older rules cover the declared ones.
- **What it costs.** More waiting, on purpose. Replayed over 18 real updates, 294 of 1,803 Ready packages would have waited: 49 of them would really have broken, the other 245 would have been fine (169 of those in two big Qt updates). `nog update --promote <library>` brings the library and what waits for it in together.
- **Promoting a package that was already Ready** (F-38). Such a package did not bring its partners along, so a coupling rule could put it back on hold without a word. Now it brings them. If it still has to stay, nog says so under the tables, with the reason: *Promoted, but still on hold*. Programs reading `nog update --json` get a new field on held packages, `promoted`.
- **A promote reaches further, or not at all.** Partners that only wait for each other now come along too, so one promote can bring many packages. When a promote cannot happen (a partner is locked or kept back, for example), nothing else moves because of it.
- **glibc's wait could start over forever** (F-39). glibc is the base library almost every program uses. The v2.1.3 rule made it wait for any held package that uses it and was built after it, and there is nearly always one: past its own 30 days, it still read `29 days · coupled to vulkan-icd-loader`. That rule now leaves the C and C++ runtimes alone, as the new rule above does. A newer glibc keeps running programs built for an older one.

Tests: 349 → 361 (the new rules' tests seen failing with each rule switched off), plus the 5 version checks. Warnings unchanged at 6.

### v2.1.5 — December 2026

**Five problems found in real updates, fixed together** (F-28 [#64](https://github.com/jetomev/nog/issues/64), F-29 [#65](https://github.com/jetomev/nog/issues/65), F-33 [#70](https://github.com/jetomev/nog/issues/70), F-34 [#71](https://github.com/jetomev/nog/issues/71), F-36 [#66](https://github.com/jetomev/nog/issues/66)). Each was built and tested on its own on 2026-12-02 and 2026-12-04, then combined for this release.

- **An empty package list stops the plan** (F-29). On 2026-10-29 a mirror served an empty list for [extra], and nog planned for two days from the other lists, calmly: every [extra] package was invisible, so none could be held. Now, when a repository's list is missing, empty or broken, nog stops before planning, names the repository and its first mirror, and changes nothing. It is almost always the mirror: try again later, or move that mirror lower in `/etc/pacman.d/mirrorlist`. With `--json`, no plan is printed and nog exits 1.
- **A package pinned by another one waits, and nog says why** (F-28). A package can need another at exactly one version, on purpose (a distribution's own build of a desktop, for example). A newer version of the pinned package made pacman refuse the whole update, and nog reported it as "you answered no, or it hit a problem". Now the pinned package waits until the package that pins it is rebuilt for the new version, and nog says so under the tables: *held on purpose by another package*.
- **A hold that will never lift by itself says so** (F-33). An update stayed "blocked by" a leftover package that nothing on the computer used (gumbo-parser waited 38 days on litehtml0.9). Now the note says the blocker is unused and names the command that frees the update. nog removes nothing by itself. Programs reading `nog update --json` get a new field, `blocker_unused`.
- **Promoting a package no longer sets off a loop** (F-34). A `--promote` run with a long chain printed "coupling did not converge after 16 passes" and named no package. The cause: promoting pulled along a partner that was itself waiting because of another partner, and the next pass sent it straight back. Now a promote pulls only partners held by time; a partner you locked, kept back or must sign off, or one held by a coupling rule, stays. If the guard ever trips again, the warning names the packages that kept moving.
- **nog's own new settings are pointed out** (F-36). When nog updates itself, pacman keeps your settings files and parks nog's new defaults beside them as `.pacnew`. Now, after an update and in `nog status`, nog says so, keeps yours in use, and for the tier list counts how many packages each one protects. If yours is on purpose, there is nothing to do.

Tests: 329 → 349 (each fix's tests seen failing with its fix switched off), plus the 5 version checks added on 2026-12-13. Warnings unchanged at 6.

### v2.1.4 — December 2026

**The AUR step's question sits where it belongs** (F-35 [#72](https://github.com/jetomev/nog/issues/72)). Found in the maintainer's own update on 2026-12-08, and not for the first time.

- **What it looked like.** At the end of an update, when the AUR helper handed its packages to pacman, `:: Proceed with installation? [Y/n]` came out in the middle of the package table, with text all around it and the cursor waiting further down.
- **Why.** pacman writes its table to one stream and its question to another. nog passed the question through itself on the way to the screen, while the table went straight there, and the two raced. v1.5.8 fixed exactly this for pacman's own step; the AUR step still went the old way.
- **The fix.** The AUR step runs straight on the terminal too, and a test keeps every step that asks questions that way.
- **Nothing lost.** nog used to read a failed step's reason (a password nobody typed in time, the last error line) on its way through. It now reads it from the run's own `.log` file, written as the screen fills, so the AUR step keeps its reason and pacman's step, which had none since v1.5.8, gets one back. A run that isn't recorded (no terminal) keeps the exit status, as before.

Tests: 327 → 329 (the guard seen failing on 2.1.3's code). Warnings unchanged at 6.

### v2.1.3 — November 2026

**A library that doesn't declare its versions now waits for the held program rebuilt for it** (F-32 [#69](https://github.com/jetomev/nog/issues/69)). Found in the maintainer's own run of the locally built 2.1.2 on 2026-11-11, before it went to the AUR.

- **What broke.** The run finished cleanly, but simdjson went from `libsimdjson.so.34` to `.so.36` while nodejs, rebuilt for the new one but held with openssl, still needed `.so.34`: `node` would not start. libmupdf did the same to zathura's PDF plugin. nog's soname rule (v1.3.1) exists for exactly this, but it reads the library versions a package declares, and these two declare none.
- **The new rule.** For every pending update whose upstream version changes, nog reads the library files the package ships today and which installed programs link them. A Ready package shipping a library it doesn't declare waits for a held program that links it and whose new version was built after the library's (`coupled to nodejs`). A rebuild of the same version, a program with no update pending, one built earlier, or one moving in the same run hold nothing.
- **What it costs.** It errs toward a wait. Replayed over that night's real run: 7 of 180 Ready packages would have waited, both real breaks among them; the other 5 kept their library number and would have waited for nothing until their users' holds ended.
- **Repairing a system hit before 2.1.3** is in the README's Troubleshooting: the old library back from pacman's cache, `nog lock` until the program's update arrives.

Tests: 319 → 327 (the end-to-end one seen failing with the rule switched off). Warnings unchanged at 6.

**2.1.1 and 2.1.2 never went to the AUR**: the AUR moves from 2.1.0 to 2.1.3 in one step, with all three fixes.

### v2.1.2 — November 2026

**A package that would bring in a new package taking over a held package's files now waits for it** (F-31 [#68](https://github.com/jetomev/nog/issues/68)). Found in the maintainer's own run of the locally built 2.1.1 on 2026-11-11, before it went to the AUR.

- **openssl's case, part two.** 2.1.1 held openssl 4.1.0 and everything rebuilt for it together, and that part worked. But Arch's move to OpenSSL 4 also added `openssl-3`, a new compat package carrying the OpenSSL 3 libraries for programs not rebuilt yet, and `dotnet-runtime` (Ready) now needs it by name. pacman installed it alongside the held openssl 3.6.5, which still owns `libcrypto.so.3` and `libssl.so.3`, and refused the whole update: *"conflicting files … exists in filesystem (owned by openssl)"*. Nothing installed.
- **The new rule.** For each Ready package, nog follows the dependencies nothing installed answers to the packages pacman would install new, and theirs in turn. If one of them provides a library version that a held package provides today and will drop, the files move only when the held package does, so the Ready package waits with it (`coupled to openssl`), and its siblings from the same recipe (`dotnet-host`) with it.
- **Its limit, said plainly.** The package databases don't list files, so nog compares library versions. A new package taking over files with no library version in common would still get through; the error and what to do are in Troubleshooting.

Tests: 313 → 319 (the end-to-end one seen failing with the rule switched off). Warnings unchanged at 6. On the test desktop that day: dotnet-runtime and dotnet-host move to Held, nothing else changes. The check, read only: [scripts/dry-run-212.sh](scripts/dry-run-212.sh), which also works out pacman's view from the databases on its own.

**2.1.1 never went to the AUR**: the AUR moves from 2.1.0 to 2.1.2 in one step, with both fixes.

### v2.1.1 — November 2026

**A package that needs a library only a held package brings now waits for it** (F-30 [#67](https://github.com/jetomev/nog/issues/67)). Found on the KognogOS test desktop on 2026-11-10, ahead of the monthly update round.

- **openssl's case.** openssl 4.1.0 was held: kmod, still inside its window, uses the OpenSSL 3 library, and the soname rule (v1.3.1) rightly keeps the two together. But Arch had rebuilt a large part of the repositories against OpenSSL 4, and those rebuilds had cleared their own windows. curl, sudo and openssh say outright that they need `libcrypto.so=4-64`, which only the held openssl brings, so pacman refused the whole update and nothing installed. The soname rule looked one way only, at a Ready package taking away a library something still needs. Now it looks the other way too: a Ready package whose new version needs a library only a held package will bring waits with that package (`18 days · coupled to openssl`), and they clear together.
- **The rebuilds that don't say so are caught too.** git, krb5 and libssh2 were rebuilt for OpenSSL 4 as well, but name only `openssl`. pacman would have let them through, and they would have landed needing a library that is not there: ssh and git broken, which is worse than a refused update. So when a held package moves a library to a new version (`libcrypto.so` 3 → 4), every Ready package that uses the old one today (declared, or read from its programs since v1.4.2) and was built after the new library existed waits with it. The linchpin rule's reasoning (v2.0.0): built after it, probably linked to it. It errs toward a few days' wait, never toward a broken system. On the test desktop that day: 62 packages wait with openssl (python, Qt, nodejs, ssh, git and the NVIDIA driver among them, the driver probably needlessly: it ships its own OpenSSL 3 plugin), 175 go in.
- The 32-bit side follows the same rules (`lib32-openssl`, `libcrypto.so=4-32`), and a package held this way can hold the next one in turn (the coupling rules repeat until nothing moves).

Tests: 304 → 313 (the new ones seen failing with the rule switched off). Warnings unchanged at 6. The check on the desktop, read only, the installed 2.1.0 beside the new build: [scripts/dry-run-211.sh](scripts/dry-run-211.sh).

### v2.1.0 — October 2026

**Unattended updates** ([#56](https://github.com/jetomev/nog/issues/56) · F-21 [#57](https://github.com/jetomev/nog/issues/57) · F-22 [#58](https://github.com/jetomev/nog/issues/58) · F-23 [#59](https://github.com/jetomev/nog/issues/59)). The KognogOS installer and welcome app, a timer or a script can now run an update with nobody at the keyboard, and know how it ended.

- **`nog update --yes`**: nog answers its own question and pacman's. The Ready packages go in. **Unknown** packages are kept back and listed: each has no usable build date, so updating it is a decision, and `--yes` never makes it (`yes | nog update` used to). With nobody at the keyboard, the AUR's build review waits for a person: those packages stay Ready, with a hint. When a later step fails, `--yes` takes the question's default and stops there.
- **Nobody at the keyboard, said as the cause**: without `--yes`, nog says so before anything changes, instead of reading end-of-input as "no" and printing "Cancelled". With `--yes`, nog first checks that sudo can run pacman without a password, and if not, says how to set that up.
- **Long AUR builds keep sudo awake** (`--sudoloop`, in yay and paru alike). On 2026-10-22 a seven-minute snapd build ended at a password prompt nobody was there to answer; now the password is asked once, when the step starts. When a password does time out, nog says that was the cause.
- **An unfinished update says so where programs read it**: exit status **3**, and **incomplete** in the day's runs log (it was 0 and "done", and nogForge showed a green "done"). The man page gains an EXIT STATUS section.

- **Error messages say the exit status once** (F-24 [#60](https://github.com/jetomev/nog/issues/60)): seven messages read "exited with status exit status: 1"; now "exited with status 1", or the signal that stopped the program.

- **perl and python wait for the packages built for their new version** (F-25 [#61](https://github.com/jetomev/nog/issues/61), found in Javier's run): on 2026-10-23 perl went 5.42 → 5.44 while apparmor and subversion, already rebuilt for 5.44, were held a day longer, so their perl modules sat where the new perl never looks. Arch says this only in the folder names, so nog now reads who has files in the interpreter's old folder, only when such a move is pending, and the interpreter waits with them (`coupled to apparmor`, or `blocked by` a package with no rebuild yet). A new rule in the coupling chain.
- **`nog history` keeps a run's lines in order** (F-26 [#62](https://github.com/jetomev/nog/issues/62)): newest run first, each run's own lines as written. A six-line reboot advice used to print upside down, and `nog status` showed its last line as the headline.
- **The password is asked alone, before an AUR build starts** (F-27 [#63](https://github.com/jetomev/nog/issues/63), found in the KognogOS VM): when a long pacman step outlasted sudo's memory of the password, yay's keep-awake loop asked for it in the middle of yay's own menu, two programs reading the keyboard at once. nog now runs `sudo -v` itself right before the helper: a fresh ticket asks nothing, an expired one asks on its own line, and the loop keeps it fresh after. If sudo is not given the password, the build does not start and nog says so.
- **One record of the last completed update for the whole computer**, `/var/lib/nog/last-update` (Javier's call): an update by any user, or through nogForge, counts for everyone. Written while sudo still remembers the password, so it never asks; where sudo may run pacman only (a timer's rule), the per-user record is the fallback.
- **nog's own tier list is generic** (Javier's call): Tier 2 holds PipeWire, WirePlumber and NetworkManager. The desktop and its apps (Plasma, SDDM, Firefox, Dolphin, Konsole, Kate, grubForge, Alacritty, fish, alacrittyForge) are a distribution's or your choice; KognogOS ships its own, fuller list. pacman keeps an edited `/etc/nog/tier-pins.toml` as it is.

Tests: 285 → 304 (each new one seen failing on purpose, except the folder reader's, written with its code and proven against this desktop's real file lists). Warnings unchanged at 6.

### v2.0.0 — October 2026

**The crown release: one tool for every source** ([#7](https://github.com/jetomev/nog/issues/7) C4 + C5 + C7 · [#5](https://github.com/jetomev/nog/issues/5)). Javier, 2026-10-14 night: *"I want all issues done, nothing open."* The v2 arc designed on 2026-08-10 is complete.

- **The command surface (C4)**: `nog search` looks in every source — the repositories, the AUR, Flatpak (`flatpak search`), Snap (`snap find`) — results per source with their tier, 30 per source on screen, all in `--json`, where a Flatpak or snap row carries `install_as`. `nog list` shows the installed Flatpak apps and snaps beside the packages (`remove_as`). **`nog info <name>`**: everything nog knows about one package, what is installed first. **`nog reinstall`**: pacman puts the files back, the helper rebuilds, `flatpak install --reinstall`; a snap cannot be reinstalled in place and nog says the way instead. **`nog tier <pkg>`** says the tier *and why* (pinned, the headers of a pinned kernel, the 32-bit half, a split-package sibling, a group member, the default); `--set` moves it. **`nog lock`/`nog unlock`**: a locked package is never updated until unlocked — held in the plan as *"locked by you"*, ignored by pacman, never promoted; `/etc/nog/locks.toml`, so every user and nogForge see the same locks. **`nog status`**: the dashboard. **`nog history`**: every run, every update decision, every reboot advice, from nog's own logs. Every query command has `--json`.
- **Maintenance across every source (C5)**: `nog clean` reports what each source leaves behind — pacman's old downloads (the v1.5.5 rule) *and its orphans*, the AUR helper's build trees, Flatpak runtimes no installed app uses (nog's estimate; flatpak decides the exact list), the old snap revisions snapd keeps — a numbered row per category with its size, then *"Clean up which? [all, numbers like 1 3, or n for none]"*. Each category is removed by the tool that owns it, in its own voice: pacman shows the orphans and asks, flatpak works out its exact list and removes it (your pick is the yes), nog removes the cache files (root) and the build trees (yours, no password), `snap remove --revision` one by one. `--only a,b` picks and still asks; `--yes` answers; `--json` is the report alone. The first report on the test desktop: 10 GB.
- **The linchpin rule (#5, from the 2026-08-04 spectacle breakage)**: when `glibc` or `gcc-libs` has a held update that changes its *series* (2.44 → 2.45, new `GLIBC_2.45` symbol versions; gcc-libs 15 → 16), every repository package in Ready that was built after the new build moves to Held with it — *"12 days · built after the new glibc, moves with it"* — because it was probably linked against it and would fail at runtime. A same-series rebuild (most months) moves nothing: measured on the test desktop on 2026-10-14, 0 of 160. The way out is to promote the linchpin, never to downgrade the fast lane. The ruling was Javier's to make; with *"nothing open"* it was made this way: the safe default, the promote as the door.
- **The man page is whole**: every command, every JSON document, the locks file, the linchpin rule, new examples.

Dry runs on the desktop ([scripts/dry-run-200.sh](scripts/dry-run-200.sh): 41 cases, every one stopping before a change — a read-only command, a refusal, an answer of no, sudo's window refused), then the KognogOS VM from the state the 1.9.0 run left ([scripts/vm-run-200.sh](scripts/vm-run-200.sh), [vm-run-200b.sh](scripts/vm-run-200b.sh): a lock seen by the plan and undone, a tier moved and back, reinstalls through pacman and flatpak, garbage made in every source and `nog clean` taking it). Javier's own run on the desktop (15–16 Oct, 22 steps, 54/54; three findings, fixed in rc2 before the release: F-17 [#53](https://github.com/jetomev/nog/issues/53) a lock with nothing pending now named below the tables, F-18 [#54](https://github.com/jetomev/nog/issues/54) flatpak does not ask for `uninstall --unused` and nog no longer says it does, F-19 [#55](https://github.com/jetomev/nog/issues/55) a *no* at pacman's question is a choice, not a failure): [testing/](testing/20261015%20-%20Test%20Matrix%20for%20nog%20v2-0-0.md).

Tests: 259 → 285. Warnings unchanged at 6.

### v1.9.0 — October 2026

**The install chain, whole; a removal that says what else goes; `--yes` for scripts** ([#7](https://github.com/jetomev/nog/issues/7) C3 · [#49](https://github.com/jetomev/nog/issues/49) F-13 · [#32](https://github.com/jetomev/nog/issues/32)). Javier, 2026-10-14: *"work on open issues first, then implement Flatpak and Snap."*

- **`nog install` looks in every source, in order**: the repositories (chaotic-aur included), then the AUR, then Flatpak, then Snap, each only when the one before doesn't have the name (the order locked in [docs/v2-design.md](v2-design.md)). The table says which source answered, before anything is downloaded or built: *"wonderpen · 3.4.0 · Flatpak — flathub, as com.tominlab.wonderpen · Tier 3"*, *"hello-world · 6.4 · Snap — sandboxed"*. A Flatpak is matched exactly — the app ID, its last word, or the app's name, case ignored — never fuzzily; when several apps answer to one name (*calculator*: five of them) nog says where it looked, numbers them and asks *"Which one? [1-5, or n for none]"* — a snap of that exact name is on the same list (F-15, Javier's run: it used to stop and make you retype). A script — no keyboard, or `--yes` — gets the list and the `flatpak/<app-id>` way out instead. `flatpak/<app-id>` and `snap/<name>` look in that source only.
- **A backend that isn't set up is offered, once**, to a person at the keyboard, default no: Flatpak is the `flatpak` package from extra (Flathub comes with it); Snap is snapd built from the AUR by the helper, its socket started, `/snap` linked. Without a person, or with `--yes`, the missing backend is only named in the not-found notice, which now says everywhere nog looked and why a source was skipped.
- **Each source makes its own transaction**, in the chain's order, and keeps its own voice: pacman (or the helper), then `flatpak install` (it shows the runtimes an app needs and asks), then `sudo snap install` — which never asks, so nog asks *"Install these? [Y/n]"* itself when a snap is involved, as for the AUR. A snap the store marks *classic* says so in the table and is installed as one. A step that stops ends the run, and the notice says what had already gone in.
- **What nog installs, nog removes**: `nog remove` recognises an installed Flatpak (by app ID, its last word, or the app's name) or snap and hands it to its own tool; flatpak asks, `snap remove` doesn't, so nog asks first — *"Remove hello-world? [Y/n]"*, Enter meaning yes like pacman's and flatpak's question in the same removal (F-16, Javier's run: the third Enter of three used to cancel).
- **A removal says what else goes, and who still uses it** (F-13, Javier 2026-10-08: removing Elisa would have taken `vlc-plugin-ffmpeg`, and VLC most of its video formats, silently). Before pacman runs, nog reads pacman's own dry run, names every package in it that another installed app lists as optional, with pacman's reason — *"ell goes too, but bluez-utils uses it (optional: for btpclient)"* — and asks *"Keep ell? [Y/n]"*, default yes. Kept means marked as installed on purpose. **`nog keep <pkg>`** does the same on its own (pacman's `-D --asexplicit`, without leaving nog).
- **`--yes` on `nog install` and `nog remove`** (#32, seen 2026-10-01 and again 2026-10-07): answers pacman's and flatpak's question and nog's own, keeps what another app still uses on a removal, and sends repository packages to pacman directly. **Never the AUR**: an AUR name with `--yes` stops before anything, because the helper's build review is the AUR's one safety. Without `--yes` and with no terminal, nog now stops first and says *"Nothing is at the keyboard to answer…"*, instead of *"you answered no"* to someone who was never asked. `nog install --help` lists it.

Dry runs on the desktop ([scripts/dry-run-190.sh](../scripts/dry-run-190.sh): every case stops before a password), then the KognogOS VM from a clean install with nothing set up: Flatpak set up on the offer and WonderPen installed and removed, snapd built from the AUR on the offer and hello-world installed and removed, `nog remove iwd` keeping `ell`, `--yes` with no terminal. Javier's own run on the desktop (14 Oct, 20 steps; two findings, fixed in this version before the release: F-15 [#51](https://github.com/jetomev/nog/issues/51), F-16 [#52](https://github.com/jetomev/nog/issues/52)): [testing/](../testing/20261014%20-%20Test%20Matrix%20for%20nog%20v1-9-0.md).

Tests: 242 → 259. Warnings unchanged at 6.

### v1.8.0 — October 4, 2026

**See where it comes from before installing** ([#47](https://github.com/jetomev/nog/issues/47)). Javier, installing nogForge from the AUR: *"why isn't nog doing the yay handoff (mention it) and then asking yes/no to install the packages?"* nog went straight into yay: nothing said yay had taken over, and the first yes/no came only after the download and the build. He chose how it should work (option A). The first part of C3.

- **A table before anything is downloaded or built**: each package's version, source and tier. The source follows pacman's own order: the exact name in a repository, then a repository package that provides the name, said plainly (*"neofetch · chaotic-aur — unifetch provides it"*), then a group, then the AUR (*"AUR — built by yay"*, with the AUR's version). `aur/x` and `repo/x` show that source only.
- **nog asks "Install these? [Y/n]" when the AUR is involved** (option A). For repository packages pacman's own question already comes before anything changes, so nog doesn't ask twice. nogForge shows the question with Yes/No buttons.
- **Who takes over is said**: *"Handing off to yay: it shows each build recipe to review, builds, then pacman asks once more before installing"*, or *"Handing off to pacman: it shows what comes with it and asks before anything changes"* (package files too).
- **A name found nowhere stops before anything happens** (it used to stop after the helper failed).
- The AUR recipe no longer makes an empty debug package for nog (makepkg printed "No debugging symbols" in Javier's build).

pacman and the helper still decide the transaction; the table only shows where each package comes from. Tested on Javier's desktop with 1.8.0-rc.1: `sl` (extra), `neofetch` (the table said unifetch provides it), `zzzz` (stopped first), `aur/neofetch` (the question, yay's build, pacman's conflict question) ([testing/](../testing/20261004%20-%20Test%20Results%20for%20nog%20v1-8-0.md)).

Tests: 240 → 242. Warnings unchanged at 6.

### v1.7.0 — October 4, 2026

**nog for nogForge's window: its steps, and installs from the source you name** ([#45](https://github.com/jetomev/nog/issues/45), [#46](https://github.com/jetomev/nog/issues/46)). Javier, about nogForge handing the terminal to nog: *"it is not beautiful, it is disrupting."* nogForge 1.1 now runs nog inside its own window; this is nog's half.

- **`NOG_EVENTS=<file>`**: nog appends one JSON line per event — the steps that will run, each step's start and end (checking for updates, new keys, official packages, AUR, Flatpak, Snap; install, remove, clean), nog's own questions, and the end status. nogForge shows them as a checklist with a progress bar. Best-effort; without it nothing changes.
- **`nog install aur/<name>` / `<repo>/<name>`** (F-11). Found in the KognogOS VM: neofetch picked from the AUR in nogForge became chaotic-aur's **unifetch**, which says it provides neofetch, so the review and the install disagreed. `aur/` always goes to the AUR helper (and says so plainly when there is none); `repo/` goes to pacman as is; tiers and messages use the plain name. nogForge names the source of the row you picked.
- **The banner never passes 80 columns** (F-12, #46). Installing four package files at once made its `=====` lines about 330 characters wide.

Tested in the KognogOS VM on a real text console, through nogForge (installs from the repositories and the AUR with yay's menus, an update with steps, a cancelled password, a removal), then by Javier on his desktop and tty3: *"wow! better than expected!"* ([testing/](../testing/20261004%20-%20Test%20Results%20for%20nog%20v1-7-0.md)).

Tests: 237 → 240. Warnings unchanged at 6.

### v1.6.1 — October 4, 2026

**Update only what you name** ([#44](https://github.com/jetomev/nog/issues/44), [#43](https://github.com/jetomev/nog/issues/43)). From Javier's test of nogForge's Update screen on the desktop: nogForge handed nog a choice, and nog answered with every pending update, 70 on hold among them. Javier: *"a specific list, it's intentional."*

- **`nog update a b c` updates only those** (F-10, #44). One table, **UPDATING ONLY WHAT YOU NAMED**: no summary, no on-hold list. Underneath, everything else that is ready is kept back this time, so the coupling rules still say what must move together and the handoff to pacman is the same as ever (the foreign fence still applies; only its note is left out). Plain `nog update` is unchanged.
- **A held package must be promoted first.** A named package that is on hold and not promoted, waits on a partner, has no update waiting, or is also `--keep`'d stops the whole run before any question or change, one line each saying what to do, for example *"git is on hold (1 day remaining) and was not promoted. To bring it in now: nog update git --promote git"*.
- **pacman's list of what it skips is announced** (Javier's choice). pacman still prints one "ignoring package upgrade" line per package it skips; those come straight from pacman (kept so since v1.5.8, so its question can't land above its table), so nog says first: *"pacman will first list the 68 packages it is skipping (they are on hold). That's normal; only what you named goes in."*
- **A name found nowhere is said plainly** (F-9, #43). `nog install nogforge`, before nogForge was on the AUR, ended with *"pacman stopped: you answered no"*: nobody was asked, and it wasn't pacman. After a failed install nog now checks each name with pacman (groups and provides included) and the AUR helper; one found nowhere gets *"… was not found in the repositories or the AUR. Nothing was asked and nothing was changed."* Otherwise the stop names the tool that stopped (yay, paru or pacman).

Tested on the desktop: the built program in a scratch home (a held name stops, a ready list shows only its packages, a misspelled name is caught, `base-devel` and an AUR name are found), then Javier through nogForge with 1.6.1-rc.1 and rc.2: `nog update vde2 wolfssl` and `nog update freerdp git --promote git` installed only those, and the note's count matched pacman's 68 lines ([testing/](../testing/20261004%20-%20Test%20Results%20for%20nog%20v1-6-1.md)).

Tests: 234 → 237. Warnings unchanged at 6.

### v1.6.0 — October 3, 2026

**nog for programs, and for nogForge** ([#7](https://github.com/jetomev/nog/issues/7), [#41](https://github.com/jetomev/nog/issues/41), [#42](https://github.com/jetomev/nog/issues/42)). Built with [nogForge](https://github.com/jetomev/nogforge), the Forge Suite's package app, and tested through Javier's two runs of it on the desktop (rc.1 to rc.5).

- **nog answers programs in JSON**: `nog list --json` (installed packages with tier, source and, for protected ones, the reason in words), `nog search --json` (repositories and the AUR), and `nog update --json`, nog's whole update plan from the same code as a real update, stopping before any question. One JSON document on stdout; everything else goes to stderr; no banner and no line in the run history. This is the `--json` half of C4, shipped early.
- **Choices in an update**: `--keep a,b` keeps updates back this time, and nog says what must stay back with them (ldb takes libwbclient and smbclient). `--promote a,b` makes held updates ready now, installed with the rest; a partner that must move with one is promoted too (linux-zen brings linux-zen-headers). Keep wins over promote.
- **`nog install` installs only what you asked** (F-8, #41). **A change from v1.5.6–v1.5.8**, which ran a full update first when the package lists were a day old: installing one package file pulled twenty updates with it. Javier: *"if I ask pacman to install a package, it just installs the package. nog has to do the same."* No update first and no list refresh on its own (that would be a partial upgrade). If an install fails and the lists are old, nog says so: `nog update`, then try again.
- **Every run kept whole** (#42, Javier's idea): what a run showed on screen (nog's tables, pacman's questions, an AUR build, any error) is kept as `YYYYMMDD-HHMMSS <command>.log`, for 30 days. Recorded with util-linux `script`: prompts work as usual and nothing typed (a password included) is kept. The closing note names the `.log`; the CSV logs stay as nog's own bookkeeping (the hold clock reads them).
- **`NOG_ASKPASS=1`**: every sudo nog runs uses the system's password window (`sudo -A`), the AUR helper too, so an app like nogForge never handles a password.

Tested on the desktop against its real plan (keep and promote with their partners), with print-only stand-ins (installs run exactly `yay -S <name>` / `pacman -U <file>`), recorded runs in a scratch home (a failing run keeps its status), and Javier's own installs of rc.3–rc.5 and forgekit 0.5.2 ([testing/](../testing/20261003%20-%20Test%20Results%20for%20nog%20v1-6-0.md)).

Tests: 224 → 234. Warnings unchanged at 6.

### v1.5.8 — October 2, 2026

**Installs that ask, a short install screen, and the same start and end on every run** ([#37](https://github.com/jetomev/nog/issues/37), [#38](https://github.com/jetomev/nog/issues/38), [#39](https://github.com/jetomev/nog/issues/39), [#40](https://github.com/jetomev/nog/issues/40)). From Javier's own test of v1.5.7 in the KognogOS VM, and his rulings the same day.

- **`nog install` and `nog remove` ask before they change anything** (F-6, #38). Since the very first version they told pacman to answer its own "Proceed?" (`--noconfirm`). A machine with an AUR helper never showed it, because installs went through the helper, which asks; a fresh KognogOS has no helper. pacman now shows exactly what will be installed or removed, dependencies included, and waits for your answer.
- **A one-package install no longer shows the hold list** (F-5, #37). When `nog install` has to update first, it used to print the entire `nog update` report: summary, every held package, every unknown, and pacman's warning line for each held package. Now it shows why it updates first, the updates that will install in a full table (source, versions, tier), and the holds as one line. pacman is given exactly the Ready packages, so it has no hold list to warn about. `nog update` itself keeps its full report.
- **Messages have a designed form** (F-7, #39). Javier's rule: exactly one blank line before and after, a coloured `==>` heading that stands out, the explanation indented under it. One helper prints them all, so the form can't drift.
- **pacman's question stays under its table** (F-8, #40). nog passed pacman's messages through itself to keep failure reasons (v1.4.3), while the table came through sudo. The two raced, and the question could land above the table and scroll out of sight. This is the likely cause of the missing prompt Javier saw on 1 October. The steps that ask now go straight to the terminal; their failure reason stays on screen rather than in the log.
- **Every run starts and ends the same way, whatever the command.** It starts with a banner: nog's version and the command, the run as typed, the date, time and user. It ends with "Done" or "Stopped", the logs this run wrote, and a thank-you, including every early stop. A new daily log, `YYYYMMDD nog-runs.csv`, records one line per run so the ending can always name one.

Tried by Claude in the VM with recorded screens, then by Javier: *"all looks much better, always room for improvement, but one step-at-a-time."* ([testing/](../testing/)).

Tests: 221 → 224. Warnings unchanged at 6.

### v1.5.7 — October 2, 2026

**What the KognogOS VM test of v1.5.6 found** ([#34](https://github.com/jetomev/nog/issues/34), [#35](https://github.com/jetomev/nog/issues/35), [#36](https://github.com/jetomev/nog/issues/36)). The test ran on a freshly installed KognogOS (build 3). Both v1.5.6 fixes work there. It also turned up four findings, and three of them are fixed here.

- **`fakeroot` is now required** (F-2, #34). nog's update check (`checkupdates`) needs it, but pacman-contrib lists it only as optional, and a fresh KognogOS did not have it: `nog update`, and the v1.5.6 refresh before an install, stopped with `Cannot find the fakeroot binary`. Machines with the developer tools installed never saw it. The package now depends on `fakeroot`, and if the check still fails for that reason nog names it and gives the command (`sudo pacman -Syu fakeroot`).
- **A declined pacman prompt no longer opens the door to a partial upgrade** (F-3, #35). pacman refreshes the package lists *before* it asks "Proceed?". Answering no left fresh lists and nothing installed, and for the next day `nog install` trusted those lists and installed without updating. nog now keeps a record of its last *completed* update (`~/.local/share/nog/last-update`, written only when the lists were refreshed and the repository step finished). `nog install` updates first when there is no record, the record is more than a day old, or the lists changed after it (a declined prompt, or `pacman -Sy` run outside nog). The first install after upgrading to this version updates once, because there is no record yet.
- **A failed update always says the install is off** (F-4, #36). Several failures inside the update (the key store, the update check, the key step, pacman's own step) ended nog on the spot, so `nog install` never got to say *"not installing …"*. They now report back; `nog update` still exits with the same status.

Still open: **F-1** ([#33](https://github.com/jetomev/nog/issues/33)) — nog's signing key cannot yet be fetched from a key server, so a downloaded nog package will not install on a fresh system without adding the key by hand. That is fixed by publishing the key (and by KognogOS shipping it, [KognogOS#9](https://github.com/jetomev/KognogOS/issues/9)), not by code.

Proven in the VM before release (tests A–C in [testing/](../testing/)); Javier's own run follows.

Tests: 219 → 221. Warnings unchanged at 6.

### v1.5.6 — September 30, 2026

**Never install from stale package lists, and never hold the keys** ([#30](https://github.com/jetomev/nog/issues/30), [#31](https://github.com/jetomev/nog/issues/31)). Found on the first freshly installed KognogOS: `nog install` failed until `pacman -Syu` was run by hand.

- **Why it failed.** The installer copies the live disc as it is, including pacman's package lists — as old as the disc. `nog install` never refreshed them, so it asked the mirrors for versions they had already replaced. (`nog update` always refreshed; only `install` trusted the lists on disk.)
- **The fix, the safe way.** Refreshing only the lists and installing one package is a partial upgrade, which Arch does not support. So when the lists are missing or more than a day old, `nog install` says so, runs the normal tier-aware update first — ready updates install, holds stay — and then installs. "How old" is measured from when the lists were refreshed on this computer, not from the date the server stamps on them.
- **Keys are never held.** `archlinux-keyring` and `chaotic-keyring` used to wait like any other package (the Arch keyring was Tier 3, seven days). But holding the keys back *is* the breakage: every later signature check fails until they land. They now skip the hold — no tier, no sign-off, no coupling rule — and install in their own step before everything else. A key store that was never set up is set up first, with an explanation.

Released at Javier's request so he can test it in the KognogOS VM through the AUR; the VM checks are recorded as pending in [testing/](../testing/).

Tests: 217 → 219. Warnings unchanged at 6.

### v1.5.5 — September 30, 2026

**`nog clean` — tier-aware cleanup of pacman's download cache** ([#15](https://github.com/jetomev/nog/issues/15)). pacman keeps every package it ever downloads and never removes one by itself; on the development machine the cache had grown to 28 GB by August and was back to 18.4 GB by the end of September. Tools like `paccache` keep the last N of everything. nog already knows how much each package matters, so it keeps more of what hurts to lose:

- **Tier 1 keeps 3 versions, Tier 2 keeps 2, Tier 3 keeps 1** — set under `[clean]` in `nog.conf`. Tier 1 is the rollback path: the August black-screen night needed a known-good package in the cache.
- **The installed version is never removed**, so a held package always has what it runs. A newer version already downloaded stays too.
- **Packages you no longer have are cleared**, and so are day-old leftover `download-…` folders from interrupted downloads.
- **Report first, then a `[y/N]` question.** With no answer, nothing is removed. It refuses while pacman is running.
- **Versions are ordered exactly as pacman orders them** — pacman's own comparison, ported and checked against `vercmp` over every version pair in a real cache.

On the development machine: 10.8 GB of 18.4 GB could go — 1,845 old versions and 123 leftover folders — while every installed version and three of each kernel stay. The "no longer installed" count matches `paccache` exactly (346 versions, 1.9 GB).

Also in this release: the test-tally script now reads only a matrix's Result column. It had counted a check *titled* "Failure reason…" as a FAIL, so the published v1.5.0 test record said 4 FAIL where the truth was 3; that record now carries a dated correction.

Tests: 204 → 217. Warnings unchanged at 6.

### v1.5.4 — September 30, 2026

**See where everything comes from, and when a source could not be checked** ([#28](https://github.com/jetomev/nog/issues/28), [#25](https://github.com/jetomev/nog/issues/25), [#26](https://github.com/jetomev/nog/issues/26)). Asked for by Javier: *"more information, more power."*

- **A SUMMARY table replaces the four "N update(s) reported by …" lines.** One row per official repository in `pacman.conf` order, then AUR, Flatpak and Snap: Ready now, On hold, Total. An **Ask you** column appears only when something has no trustworthy date.
- **A Source column on every table.** Official packages name their repository (`core`, `extra`, `multilib`, `chaotic-aur`…); the rest say `AUR`, `Flatpak` or `Snap`, each in its own colour (peach, blue, mauve — clear of the three tier colours). AUR rows used to carry no mark at all. The Note column is hold information again.
- **A failing AUR helper reads `could not check`, never `0`** (#25). Both yay and paru answer "nothing to update" with an empty reply and exit 1, so nog took any empty reply as "nothing". A failed check looks the same, except the helper says why on its error output. nog now reads that: an empty reply with an error is a failure, shown in the summary and quoted in the warning. Tested with a helper made to fail the way paru did on 30 September: v1.5.3 said `0 AUR update(s)`; v1.5.4 says `could not check`.
- **`nog install` refuses an AUR package when nobody is at the keyboard** (#26). The helper stops to let you review each build recipe; from a script it read end-of-input in its menu and died there, with the reason buried in its output. nog now says so before starting, in plain words. It does not answer the review for you — that review is the one moment of scrutiny the AUR offers.

Tests: 193 → 204. Warnings unchanged at 6.

### v1.5.3 — September 30, 2026

**pacman's warnings print one per line again** ([#29](https://github.com/jetomev/nog/issues/29), F-1 of v1.5.2). During `nog update`, every `warning: <package>: ignoring package upgrade` line started where the previous one ended, drifting across the screen in a staircase. Found on the first real update after v1.5.2, which was also the first to install through the error relay added in v1.4.3.

The cause is an interaction with sudo. Since 1.9.14, sudo runs the command in its own private terminal and switches yours to "raw" mode while it runs — a security default (`use_pty`). pacman's normal output passes through sudo's terminal and is fixed up on the way. The warning channel, which nog relays itself so it can remember why a step failed, is not — and in raw mode a line break moves the cursor down without returning it to the left edge. nog now adds that return itself whenever it is writing to a terminal; a file or pipe gets the output untouched.

Display only: nothing was installed or skipped wrongly, and the run log was unaffected.

Tests: 191 → 193. Warnings unchanged at 6.

### v1.5.2 — September 30, 2026

**A hold always ends** ([#27](https://github.com/jetomev/nog/issues/27), `priority-1`). nog counted each hold from the build date of the *newest* version. Arch carries only the newest build, and busy packages get a new one every week or two, so every new build restarted the countdown — and a package whose updates arrive faster than its window was never released. Nothing said so. On the development machine `linux-zen` sat at 7.0.5 from May to the end of September while nine newer versions came and went; its countdown went 28, 20, then back up to 23, 25, 29… and never reached zero. Seven of the fourteen held Tier 1 packages were stuck this way, including both kernels, `mesa` and `mkinitcpio`. Raised by Javier, who suspected exactly this.

- **The window now counts from the first new version seen.** A newer build no longer restarts it.
- **A safety wait on what actually installs.** When the window is over, the newest version is released once it is itself at least **7 days** old (Tier 1), **3** (Tier 2) or **1** (Tier 3). Settable in `nog.conf` (`tierN_safety_days`).
- **The tables say so:** `waiting since Jul 29 · 8 newer versions skipped`, and `newest build too new` during the safety wait. The run log records the same note.
- **A new record, `~/.local/state/nog/holds.tsv`,** remembers the first sightings. Holds that were already running are dated from your run logs, read by each file's own header. A source that did not answer on a run keeps its clocks, so a failed AUR query cannot restart them.
- **Never stricter than before.** Without a record, the rule is exactly the old one.

On the first run after upgrading, expect a batch of long-held packages to be Ready at once — see [Troubleshooting](../README.md#a-big-batch-of-updates-is-suddenly-ready-after-upgrading-to-v152).

Tests: 172 → 191. Warnings unchanged at 6.

### v1.5.1 — September 29, 2026

**A clean build log.** One of the tests added in v1.4.3 starts a real program that deliberately fails with `error: no space left`, to prove nog captures the reason. It passed — but it let that fake error through to the real screen, so every package build printed an error line that was not one ([#24](https://github.com/jetomev/nog/issues/24), found during the v1.5.0 smoke build). Anyone reading an AUR build log would reasonably have stopped at it. The test now sends that output nowhere. nog itself is unchanged.

Also recorded: v1.5.0 was installed on the development machine twice — first with its own `nog install <file>`, then fresh from the AUR through yay. Both paths work.

Tests: 172 → 172. Warnings unchanged at 6.

### v1.5.0 — September 29, 2026

**`nog install` now installs a package file you built yourself** ([#17](https://github.com/jetomev/nog/issues/17)).

```bash
nog install ./grubforge-1.1.1-1-any.pkg.tar.zst
# nog: 'grubforge' 1.1.1-1 (local file) is Tier 3 — installing from ./grubforge-1.1.1-1-any.pkg.tar.zst.
```

Every Forge release ends with a `makepkg` build and a test run against the installed result. Until now that one step had to leave nog for raw `sudo pacman -U`, on the machine whose whole purpose is to exercise nog. nog now recognises a package file — anything whose name contains `.pkg.tar`, which no repository package name can — and hands it to `pacman -U`.

- **The tier comes from the file itself.** A local build has no repository entry, so nog reads the name and version from the package (`pacman -Qip`, with the language forced to English so the field labels cannot be translated out from under it).
- **Names and files cannot be mixed.** `pacman -S` and `pacman -U` are separate transactions; splitting one request into two could install half of it. nog says so and asks for two commands.
- **A mistyped path is a missing file**, reported as one — never searched for in the repositories as if it were a package name.
- **No signature gate.** Like every `nog install`, this is a command you typed, and it does what you asked; pacman's own `LocalFileSigLevel` applies exactly as it would without nog. Protection lives in `nog update`, the path that runs without you choosing each package.

**This release also carries v1.4.2 and v1.4.3**, tagged the same day without GitHub Releases of their own: nog now reads which libraries programs actually use before letting a library change ([#16](https://github.com/jetomev/nog/issues/16)), and the run log records each package's own outcome, its source, and why a step failed ([#19](https://github.com/jetomev/nog/issues/19)–[#22](https://github.com/jetomev/nog/issues/22)). Both entries follow below.

**A new check on the error relay from v1.4.3.** pacman asks `Proceed with installation? [Y/n]` without a newline and then waits. A relay that waited for whole lines would hide the question you were being asked. A test now times the question's arrival — and was run once against a deliberately broken relay to prove it fails when it should (the question took a full second; the test caught it).

**Two documentation corrections.** The man page listed the run log's twelve column names as one unbreakable word, which the formatter could not fit — introduced in v1.4.3 and caught by the release checklist's formatting check. And both privilege sections said nog runs `sudo pacman` for updates "only when no AUR helper is configured"; since v1.3.0 the update always hands the official repositories to `sudo pacman` itself. They now say so, and name the new `pacman -U`.

Tests: 166 → 172. Warnings unchanged at 6.

### v1.4.3 — September 29, 2026

**The run log now tells the truth about every package in it.**

nog writes every `nog update` to a dated CSV file. A routine read of those files on September 16 found four ways they were wrong or silent.

**Held packages were recorded as installed** ([#19](https://github.com/jetomev/nog/issues/19)). The log's `outcome` was the verdict for the whole run, copied onto every row — so on a run that installed anything, every package nog had deliberately held back said `installed` too. 3,782 rows across 22 files. The holds themselves had worked; checked against pacman's own database, gimp, google-chrome, ark and the rest were still at their old versions. Only the record was false. Now each row carries its own outcome: `held`, `skipped` for an unknown you declined, and otherwise what **that package's own source step** did — `installed`, `did not complete (status N)`, `cancelled`, or `not run` when an earlier step stopped the run. An AUR failure no longer colours the pacman rows that installed fine.

**Two identical-looking `snapd` rows** ([#20](https://github.com/jetomev/nog/issues/20)). The Arch package `snapd` and the snap called `snapd` are different things that both update. Nothing in the row said which was which. There is now a `source` column — `pacman`, `aur`, `flatpak`, `snap` — and it comes from the update itself rather than from looking the name up afterwards. The on-screen tables had the same flaw and tagged the Arch `snapd` package "snap" as well; that is fixed too.

**A failed step kept only its exit code** ([#21](https://github.com/jetomev/nog/issues/21)). On September 13 an update stopped with `status 1`, succeeded a minute later, and the cause was a guess three days afterwards — pacman's own log records what it ran, not what went wrong. Each tool's error output now passes through nog on its way to your terminal, byte by byte and still live, and nog keeps the last few kilobytes. A new `detail` column records the line that explains a failure: the last `error:` line, makepkg's `==> ERROR:`, or the question you answered no to. pacman asks its questions on the error stream without a newline, which is why the relay forwards bytes, not lines: a line-based relay would have hidden the question you were being asked.

**Reboot advice left no trace** ([#22](https://github.com/jetomev/nog/issues/22)). The first real firing of the v1.4.0 reboot advice happened on September 13, and nothing recorded whether it had spoken. It is now written to a companion file, `YYYYMMDD nog-reboot.csv`, one row per line of advice — or a single `checked` row when the probes found nothing to say. It is written after the run log is on disk, so a probe problem still cannot touch the main record.

**The log's columns changed once, for all four:** `date,time,user,source,bucket,package,old_version,new_version,tier,note,outcome,detail`. Older files keep their own ten-column header. On the day you upgrade, the rows already written stay under the old header, and a blank line and the new header go in before the new rows — checked on a real log file.

Tests: 152 → 166. Warnings unchanged at 6.

### v1.4.2 — September 29, 2026

**nog now reads the programs themselves, not only what their packages declare.**

On August 29 a `nog update` installed `libbluray` 1.5.0, which moves its library from `libbluray.so.3` to `.so.4`. chaotic-aur's `ffmpeg-obs` still linked `.so.3` — but its package declared plain `libbluray`, with no version. The v1.3.1 soname rule reads declarations, so it saw nothing. pacman read the same declarations and was satisfied. The update succeeded, and nine packages that go through `ffmpeg-obs` broke silently: Thunderbird, VLC's ffmpeg plugin, Qt's ffmpeg multimedia backend, KDE's screen-capture library and five more. It went unnoticed for two days, until Spectacle refused to start ([#16](https://github.com/jetomev/nog/issues/16)).

The worst part: the fixed `ffmpeg-obs` had been in the repository since August 26. nog was holding it. The hold protected one package by breaking nine.

**When a pending update drops a library version, nog now opens every installed program and library and reads which libraries each one actually needs** — the `DT_NEEDED` entries the system loader acts on. A real linker is treated exactly like a declared one: the library is held until its users can move with it. A small ELF reader was written for this rather than taking on a dependency; it reads the dynamic section and nothing else.

- **It only runs when it can matter.** About one pending update in 130 drops a library version. On every other run nog does no extra work.
- **It skips what cannot be a program** — headers, Python and Go sources, firmware, images. On the reference machine that cuts 143,000 candidate files to 46,000. A warm scan takes about a quarter of a second.
- **A package that ships its own copy of the library is not broken by it**, so it is not counted — Thunderbird's bundled libraries were the noise that sank a simpler design.
- **A package that ships the library file without declaring it keeps the library alive**, so nothing is held for it.
- **An AUR package with no known next version is not treated as dropping anything.** Unknown is not the same as gone.

Checked against `readelf` on the machine it was written on: nog names `ffmpeg-obs` and `ffmpeg4.4` as the users of `libbluray.so.4`, exactly what `readelf` finds. The test suite replays the August incident in both directions: the declarations alone miss it, and the scan catches it.

**Also: the "continue?" question now ends its own line** when nog runs from a script ([#14](https://github.com/jetomev/nog/issues/14)). Checked by reading the code; the prompt appears only after a source step fails, which cannot be triggered on demand.

Tests: 135 → 152. Warnings unchanged at 6.

### v1.4.1 — September 16, 2026

**A snap that nog reported as held was not held.**

Found during a routine read of nog's own update logs — the kind of check that exists precisely because nothing had gone visibly wrong. The log for September 15 showed `core20` in the Held bucket with `1 day remaining`. snapd's own change log showed it refreshing that same snap in that same minute.

nog's hold on a snap had never been a hold. It was a decision not to name it. snapd runs its own auto-refresh on its own schedule — four times a day by default — and had never been told anything at all. Every snap nog held was refreshed on snapd's clock regardless.

**The test that should have caught this was called `held_snaps_can_never_be_refreshed`.** It asserted that nog's apply-list excluded held snaps. That was true, and beside the point: it proved *nog* would not refresh a held snap and asked nothing about anyone else. The gap between the name and the assertion is exactly where the bug lived. It is now called `nog_itself_never_refreshes_a_held_snap`, which is what it actually checks.

**The tier window is now placed where it binds** — in snapd, with `snap refresh --hold=<hours>`, grouped so one call covers every snap sharing a window. Durations are in hours because `d` is not a unit snapd parses, and they are clamped to snapd's own 90-day ceiling for a named hold: asking for more fails the call outright, which would leave the snap unheld.

**A zero-day window takes the ceiling, not zero.** Zero days means a Tier 1 package awaiting manual signoff — held until a person says otherwise. Left to plain arithmetic it clamped to a **one-hour hold**, which is a hold in name only, for precisely the packages that matter most. It surfaced only because the test asserted the promise rather than the arithmetic.

**If a hold cannot be placed, nog says `NOT HELD` in red.** Reporting a hold that did not happen is the shape of this bug, not a smaller version of it.

**No unhold is needed before nog's own refresh, and that is snapd's own asymmetry doing the work.** A named hold blocks auto-refreshes and blanket `snap refresh`, while leaving a *specifically named* refresh unblocked — and nog always names what it refreshes. That behaviour was verified on a real machine rather than taken from the help text: a one-hour hold on `hello` reported `General refreshes of "hello" held until …`, and `snap refresh hello` then proceeded normally.

**Two documentation claims were false and are corrected.** The man page described snap holds as working "the same way as flatpak: nog names exactly the snaps it cleared this run and nothing else" — the bug, written down as if it were the design. Separately, **PRIVILEGES AND SUDO** still said nog escalates in "exactly two places" and promised it modifies neither `/etc/pacman.conf` nor anything else; nog has commented out the Chaotic-AUR section of `pacman.conf` since v1.0.9, and the README's own escalation table has said so all along. Both sections now match the code.

Tests: 128 → 135. Warnings unchanged at 6.

### v1.4.0 — August 30, 2026

**nog now tells you when the machine you are running is no longer the machine you have installed.**

Found live on August 10. A `nog update` installed `nvidia-utils`, `lib32-nvidia-utils` and `nvidia-open-dkms`. DKMS rebuilt the modules correctly and the desktop kept working — until the first 3D application, which died with `Failed to initialize NVML: Driver/library version mismatch`. The old module was still loaded in memory. Twenty minutes went to suspecting the game, then Wine, then the server. nog knew exactly what it had just installed and said nothing.

It says something now, and the rule is that it may never say it anonymously:

- **Where nog can check, it checks, and marks the line `verified`** — the running kernel against what is installed, the loaded NVIDIA module against the installed driver, the running init system against the installed systemd. Those lines are observations, and they carry both versions.
- **Where nog cannot check, it names the packages instead** and says in words that this is advice rather than a finding. `glibc`, `mkinitcpio` and `grub` offer no reliable way to ask what is currently running, so nog does not pretend otherwise.
- **Session components are separated out.** `mesa`, `xorg-server`, `wayland` and `dbus` get "log out and back in", not "reboot". Demanding a reboot when a logout is enough is the same noise this feature exists to prevent.

**The kernel check deliberately parses no version numbers.** A running kernel reports `7.0.5-zen1-1-zen` while its own package reports `7.0.5.zen1-1`; comparing those two strings is a false-alarm generator, and normalising them is a second one waiting for the next kernel flavour. `/usr/lib/modules/` is named for the running kernel and that directory is removed when the kernel is replaced — so its absence *is* the finding, with nothing to parse.

**Silence is the common case, and it is enforced by test.** A package nog cleared but pacman never installed produces nothing — you can still decline individual packages at pacman's own prompt, and nog re-reads what actually landed rather than trusting its own request. A driver whose loaded module already matches produces nothing. An ordinary run performs no probing at all. Four tests exist for no purpose other than proving nog stays quiet, because a notice that appears after every run is one nobody reads — which is how the original twenty minutes were lost.

**nog recommends. nog never reboots anything.**

Also in this release: **the root `PKGBUILD` is gone.** It fetched `archive/refs/tags/` with `sha256sums=('SKIP')` and no `validpgpkeys`, while the AUR copy has used the signed release asset since v1.0.9 — and both files reported the same version, so every version check passed it. It was the only root PKGBUILD across seven repositories, it can never hold a correct checksum at the moment it is committed, and `makepkg` testing already happens against the AUR copy. Deleting it ends the divergence instead of promising to watch for it.

Tests: 100 → 128. Warnings unchanged at 6.

### v1.3.1 — August 28, 2026

**A package whose hold expires can no longer break one that is still waiting.**

Found the same evening v1.3.0 shipped, during its own release dogfood. `libbluray` had cleared its hold and moves `libbluray.so` from version 3 to version 4. `ffmpeg4.4` still linked the old one and had a day left on its window. nog put one in Ready and the other in Held, and pacman refused the whole transaction — seventy-eight packages, of which seventy-six had nothing to do with either:

```
error: failed to prepare transaction (could not satisfy dependencies)
:: installing libbluray (1.5.0-1) breaks dependency 'libbluray.so=3-64'
   required by ffmpeg4.4
```

Nothing broke — pacman caught it and declined, which is the opposite of the Qt6 split that prompted v1.2.1. But nothing installed either, and nog is supposed to hand pacman a plan that works.

**The three existing coupling rules all match on names** — a shared PKGBUILD, the `lib32-` prefix, a version cohort — and these two packages share none of them. The relationship exists only in the dependency graph, which nog had never had a reason to read. It does now: a new reader for pacman's local database supplies what is installed and what it requires, the repository metadata supplies what each pending package will provide, and the rule asks one question per candidate — *for each shared library this upgrade stops providing, will anything still provide it afterwards?* If nothing will, every installed package that still requires it would break, so the candidate waits and its row says who it is waiting for.

**Sonames are compared as whole strings, architecture suffix included, and that detail is the whole rule.** On the machine this was written for, eleven library names exist at two versions simultaneously — `ffmpeg4.4` provides `libavcodec.so=58` while `ffmpeg-obs` provides `libavcodec.so=63`, `libxcrypt-compat` sits beside `libxcrypt` — and a further 118 differ only by `-32` against `-64`. A rule that compared library *names* would couple every one of those pairs to each other and wedge the update queue permanently. All eleven are now negative tests.

**Dependents are drawn from every installed package, not just the pending ones.** A foreign or AUR package built against the old library has no repository update to wait for and breaks in exactly the same way. Such a partner has no countdown to inherit, so its row reads `blocked by <package>` rather than borrowing a countdown that would claim it releases today.

If the local database cannot be read, the rule goes quiet and nog behaves exactly as v1.3.0 did. It only pre-empts a refusal pacman would issue anyway, so failing closed would cost more than it saves.

Validated before a line of it was written, and again afterwards: the failure was replayed from the cached packages, a sweep of 161 pending updates against 1397 installed packages produced no false positives, and finally v1.3.0 and v1.3.1 were run against byte-identical restored state — the first putting `libbluray` in Ready, the second holding it, coupled, to clear with its partner.

Tests: 86 → 100. Warnings unchanged at 6. No measurable runtime cost.

### v1.3.0 — August 28, 2026

**One package manager per source.** Until now `nog update` handed the entire upgrade — official repositories *and* AUR — to your AUR helper in a single command. So yay drove the upgrade of some hundred and forty official packages it had no business touching, announced every held package once during its own search and then again through pacman's warnings, and blurred the source boundary that the whole report above it exists to make visible.

The handoff is now four steps, each run by the tool that owns that source:

```
pacman     official repositories, including binary repos like chaotic-aur
<helper>   the AUR packages nog cleared, by name
flatpak    unchanged
snap       unchanged
```

A source with nothing cleared is skipped entirely, so a run with no AUR updates never invokes your helper at all.

**The AUR step names its packages.** This is worth explaining, because the obvious alternative would have been to ask the helper for an AUR-only upgrade and pass it a list of exclusions. Naming turned out to be better in three ways. It is already how nog drives Flatpak and Snap, so there is now one idiom across every source instead of two. It uses only the part of the command surface that yay and paru implement identically, rather than a flag whose behaviour differs between them. And it is a stronger guarantee: a package nog does not name cannot move, whatever happens, so a failed AUR lookup can no longer release a hold simply by forgetting to mention it. That was a real bypass, caught on the maintainer's own machine in August, and it is now closed by the shape of the thing rather than by a rule guarding it.

The foreign fence that originally patched that bypass stays, demoted to a second layer and relabelled to say what it now actually does — it blocks held packages from being dragged in as build dependencies, which is a different hole and still an open one.

**Failures now behave differently depending on where they happen.** If pacman fails, nog cancels and touches nothing else: AUR packages are compiled against official libraries, and building them on a system whose repository upgrade did not finish is how you turn one problem into several. If a later step fails, nog reports it and asks whether to continue, defaulting to no. Flatpak and Snap moved to this model too, having previously stopped the run outright. A run you carry through after a failure is recorded as `installed with incomplete steps: …`, so the log describes what happened rather than implying a clean install or a cancellation.

**And nog no longer claims to know why a step stopped.** pacman exits `1` when the user declines its prompt and `1` when something genuinely breaks; the exit status cannot tell the two apart, so nog does not pretend to. It says so outright — *"That is either a declined prompt or a pacman error — the exit status alone cannot tell the two apart"* — and the run log, which is permanent and read long after the terminal is gone, records `did not complete` rather than `failed`.

**The review gate was renamed to `Begin the handoff?`.** It used to ask `Proceed with installation? [Y/n]` — word for word what pacman asks seconds later, distinguishable only by a `nog:` prefix against pacman's `::`. During the release dogfood the author answered nog's gate as pacman's three times in a row, holding a table that spelled out which was which. Two layers of confirmation only buy safety if you can tell which one you are answering.

Care, safety and control are the premise; they just do not mean the same thing at every step.

**The report block got four small changes, one of which is not cosmetic.** The banner now carries the version:

```
=============
nog v1.3.0
Update!
=============
```

Pasted output is the primary evidence in nog's own testing, and until now a transcript did not say which binary produced it — reconstructing that from a run log meant reading git history for an outcome string. Section titles are underlined with `=` to separate them from the rule that now runs under each table's column headers, and that rule is measured in characters rather than bytes, so a note carrying `·` or `—` cannot push it past the row it underlines.

The fourth: a coupled package's note leads with its countdown, `3 days · coupled to lib32-libelf` rather than `coupled to lib32-libelf · 3 days`. Every other held row opens with `N day(s)`, so the Note column can be read straight down its left edge; the coupled rows were the only ones that broke that, and they are the rows most worth finding.

Tests: 80 → 86. `aur.rs` had no test module before this release.

### v1.2.1 — August 25, 2026

**A hotfix, and the most serious bug nog has shipped.** nog could release most of a version-locked family while holding one member back, handing pacman a set that does not hold together.

Twice in three days on the maintainer's own machine. On the 23rd it split `elfutils` from `libelf`; pacman spotted the broken `libelf=0.196` dependency and refused, which was noisy but harmless. On the 25th it split the Qt6 stack — nineteen modules moved to 6.11.2 while `qt6-base` stayed at 6.11.1. Nothing objected, because nothing could: Qt modules depend on `qt6-base` with no version attached, so as far as pacman is concerned the set was fine. The upgrade succeeded. The next boot reached a black screen, the display manager dead on a missing symbol, and recovery meant a text console.

Three things were wrong, and all three are fixed.

**Packages built from the same PKGBUILD now stay together.** They share a `%BASE%` and Arch joins them with exact-version dependencies, but nog only used that grouping to decide a package's *tier* — never to decide when it was released from hold.

**Demotions now propagate.** The rule that keeps a `lib32-` package with its base ran exactly once. When it pulled `libelf` back, nothing re-checked what `libelf` was itself attached to, so `elfutils` was left behind. That pass now repeats until nothing more moves, which means any rule added later is transitive without anyone having to remember to make it so.

**And nog now notices families that no metadata describes.** This is the Qt6 case, and it is the reason the black screen happened: those twenty packages share no pkgbase, no versioned dependency, and no soname — their lockstep is a build-time convention that exists nowhere pacman can see. What *is* visible is that they all sit on one version and all move to the next together. So when three or more packages share that pattern and nog is about to release some while holding others, it now holds the whole group instead.

That last rule is a judgement call rather than a certainty, and it is deliberately cautious — it will sometimes keep a family waiting that would have been fine. Replaying the 25 August run through it produced four correct catches and no false alarms across 221 packages, including a sixty-seven-package font group and a thirty-four-package VLC group that it correctly left alone. When it does err, it errs by making you wait a few days, which is the whole idea of a tool built on the premise that packages should settle before they land.

Tests: 69 → 80.

### v1.2.0 — August 10, 2026

**C2: nog speaks Snap.** The same shape as the Flatpak backend — snaps are detected, aged through the tier windows (clock = the publish date of the pending revision in the snap's *tracked channel*, read from `snap info`), tagged `· snap` in the tables, and refreshed only when nog has cleared them. Holds are enforced by naming, as with flatpak, and pinned by their own tests.

Two structural differences from flatpak, both deliberate: `snap refresh` requires root, so nog escalates through `sudo` for that step alone (staying unprivileged everywhere else); and because snapd is AUR-only on Arch, its absence is *normal* — the source sits dormant and silent, never an error. Snap is expected to serve the tail: most software is covered long before the chain reaches it, but when it's the only home for something, nog can now manage it like everything else.

Dogfooded live on 2026-08-10 with `hello` installed at an old revision — detection, channel-date resolution (1663 days past window, honestly reported), the source tag, and a real sudo-escalated refresh.

Also in this release: the README's Roadmap and Changelog now keep only the upcoming work and the two most recent releases, with full history in [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/CHANGELOG.md](docs/CHANGELOG.md) — the file had grown to a thousand lines, which serves archaeologists better than newcomers.

### v1.1.0 — August 10, 2026

**C1 of the [v2 multi-source arc](docs/v2-design.md): nog speaks Flatpak.**

Flatpak becomes a first-class source rather than a parallel universe you update separately. `nog update` now queries flatpak alongside pacman and the AUR, reports its own per-source count, and folds every pending app into the same Ready / On-hold / Unknown tables — aged by the same tier windows, with the clock set by the pending remote commit's publish date (the build-date analogue). Rows carry a `· flatpak` marker so the source of every update is visible before you say yes.

Holds work differently under the hood because flatpak has no `--ignore`: nog enforces them **by naming**, passing exactly the refs it cleared this run. That rule lives in one pure function (`flatpak::apply_list`) with tests proving a held or skipped ref can never reach the transaction.

The backend is optional in both directions — a missing `flatpak` binary leaves the source dormant (never an error), and `nog deactivate flatpak` freezes it by choice. A failed remote query is reported and skipped, never assumed quiet (the fail-closed doctrine from v1.0.9).

Dogfooded live on 2026-08-10 across the full pipeline: detection, date resolution, tier bucketing, the source tag, the kill switch, and a real apply. One finding came out of it and shipped in the same release — [#8](https://github.com/jetomev/nog/issues/8): the flatpak handoff now shows flatpak's own transaction instead of a single silent line. *Show the work* is now a requirement for every future backend.

### v1.0.9 — August 5, 2026
**The "Ironhold" security cycle — holds that fail closed, and supply chains you can sever in one command**

Built live during the July–August 2026 AUR supply-chain attacks, as Phase A of [Operation Ironhold](https://github.com/jetomev/KognogOS/blob/main/docs/operation-ironhold.md). The trigger was nog's own CSV run log catching a real bypass on this machine: on Aug 1, with the AUR mid-lockdown, the AUR query silently returned empty, two packages that had been *held with 5 days remaining the night before* vanished from the report — and the handoff upgraded them anyway. (Both proved clean. The hole didn't.)

- 🛡 **The foreign fence ([#2](https://github.com/jetomev/nog/issues/2))** — the handoff's `--ignore` list now always includes **every** installed foreign package except the ones nog explicitly cleared this run (Ready, or a user-approved Unknown). "Couldn't check the AUR" and "no AUR updates" are treated identically — the fence stands either way, so a hold can never again evaporate because a query failed. Healthy runs behave exactly as before (ignoring an up-to-date package is a no-op). The Aug-1 bypass is now a unit test.
- 🔌 **`nog deactivate aur` / `nog activate aur` ([#3](https://github.com/jetomev/nog/issues/3))** — the AUR kill switch. One command turns off every AUR-aware path — update detection, install routing, handoff (pacman-only) — for incident response during an active attack. State persists in the new nog-owned `/etc/nog/sources.toml` (written via `sudo tee`, tier-pins style); your `nog.conf` helper setting is never touched and resumes exactly on activation. An unreadable state file fails **closed**.
- 🔌 **`nog deactivate chaotic-aur` / `activate chaotic-aur` ([#4](https://github.com/jetomev/nog/issues/4))** — the binary-repo kill switch. nog comments the `[chaotic-aur]` section in/out of `/etc/pacman.conf` itself: timestamped backup first, `#nog# ` marker so activation restores exactly and only what nog disabled (your comments inside the section survive), DB refresh after. With the section out, *nothing* on the system — pacman, helpers, libalpm GUIs — can resolve from the repo; installed chaotic packages sit frozen. Restore verified byte-exact live (`diff` against the pre-toggle backup: identical).
- 📅 **Held table sorted by days remaining ([#6](https://github.com/jetomev/nog/issues/6))** — soonest-to-release on top, Tier 1 heavyweights at the bottom: the hold list now reads as a release calendar, and — a happy accident — visualizes the tier gradient itself. The CSV log mirrors the order.
- 📦 **Released during the AUR push freeze** — v1.0.9 could only be installed from source at the time ([context](https://github.com/jetomev/KognogOS/blob/main/docs/operation-ironhold.md)). Arch reopened pushes on 2026-08-14 and every staged package shipped; `yay -S nog` now gets v1.2.0, signature-verified at build time.

Internals: new pure `sources` module (state parse/render + the pacman.conf section toggler) and `holds::foreign_fence()` + `pacman::foreign_package_names()`. Every feature was field-verified on the reference machine the day it was built — including one full 176-update run with the fence live and both kill-switch round trips. Unit tests 42 → 54; warnings unchanged at 7.

### v1.0.8 — July 29, 2026
**CSV run logging — nog remembers every update run**

The follow-through on v1.0.7's closing hint: every `nog update` now writes a history record you can grep, sort, or open in a spreadsheet.

- 🗒 **Per-day CSV log** — `YYYYMMDD nog-update.csv` under `[paths] run_logs` (default `~/.local/share/nog/logs`; leading `~/` expands against `$HOME`). One header line per file; runs on the same day append.
- 🪞 **Faithful mirror** — one row per package with the exact table columns the report showed (`bucket, package, old_version, new_version, tier, note`), snapshotted after the realign and lib32-coupling passes, plus the banner context (`date, time, user`) on every line so files stay self-describing under `cat`/`grep`.
- 🏁 **Outcome column** — how the run ended: `installed`, `cancelled` (the Proceed gate), `all held`, `up to date` (logged as a marker line, so no-op runs still count), or `handoff failed (status N)`. The log answers "did I actually install that day?" — not just "what did nog show me?"
- 🧹 **3-month retention** — files dated older than 90 days are pruned after each successful write, cutoff computed via the system `date` (still no datetime crate).
- 🛟 **Soft-fail discipline** — unwritable directory, missing `date`, failed prune: all warn and continue. Logging never blocks or aborts an update.
- ⚙️ **New config key** — `[paths] run_logs`, optional; existing `nog.conf` files keep working via a serde default. nog runs unprivileged, so the log lives in user space — `/var/log` was never an option.

Internals: new pure `runlog` module (RFC-4180 escaping, rendering, retention decision) mirroring the `format_table()` philosophy — pure core, thin soft-failing IO wrappers. Unit tests 35 → 42; warnings unchanged at 7. Also refreshed the README's `Example: nog update` block, which had missed the v1.0.7 reformat.

### v1.0.7 — July 18, 2026
**`nog update` output, reformatted**

Rebuilds the update report around scannable tables and an at-a-glance header, from a user-driven redesign.

- 🪪 **Header block** — a `nog - Update!` banner with **Date / Time / User**. Date/time come from the system `date` — no datetime-crate dependency (nog's slim dep tree is a feature).
- 🔢 **Per-source counts** — separate lines for the official (pacman) and AUR (helper) update counts, so the split is visible before the detail. Future sources (flatpak, …) slot in as additional lines.
- 📋 **Tables** — Ready / Held / Unknown each render as an aligned table: `Package (N) | Old Version | New Version | Tier | Note`. Empty sections show `(none)`. Tier is a bare, per-tier-colored digit. Terminal width is intentionally ignored — long version strings (e.g. the `gcc` `+g…` builds) simply widen the columns.
- ✋ **Proceed gate** — a new `nog: Proceed with installation? [Y/n]` before handoff. yay/pacman still presents its transaction and asks again — two deliberate review layers so an expert can catch and cancel.
- ✅ **Closing block** — `Update finished!` / `Thank you for using nog!` on success.

Internals: a pure, unit-tested `format_table()` (alignment + the `(none)` case), with the Ready/Held reason text extracted into `ready_note` / `held_note`. Unit tests 33 → 35; warnings unchanged.

The per-run **CSV log + 3-month retention** hinted at in the closing lines lands next, in v1.0.8.

### v1.0.6 — July 15, 2026
**Hotfix — split `lib32`/base pairs could abort the whole transaction**

A `lib32-<X>` multilib package hard-depends on its base `<X>` at an exact version (`lib32-nvidia-utils` → `nvidia-utils=<ver>`). Their hold windows are dated independently from each package's first-sighting date, so they can cross their thresholds on different days and land in **different buckets** — one Ready, one Held. Releasing only half the pair leaves pacman unable to satisfy the exact-version dependency, and it aborts the **entire** `nog update` — taking every other Ready package down with it. Reported in [#1](https://github.com/jetomev/nog/issues/1), hit live on the nvidia stack (`lib32-nvidia-utils` Ready while `nvidia-utils` was Held).

Same *family* as the tier-coupling (v1.0.3) and pkgbase-coupling (v1.0.4) fixes, but a distinct trigger: coupling existed for **tier bucketing**, not for **hold release** — two version-locked packages in the same tier could still be released on different days.

**Fix:**

- 🔗 **Hold-release coupling.** New `holds::lib32_coupling_demotions()` (pure, unit-tested) takes the Ready and Held name sets and returns the Ready packages to demote so each split `lib32`/base pair moves as a unit. Runs as a post-bucketing pass in `nog update`, before the ignore list is built, so a demoted package is genuinely withheld. **Bidirectional** — fires whether the `lib32-` half or the base half is the one still held.
- 🏷 **Named hold reasons.** The Held listing now says *why* a coupled package waits — `[Tier 3 · coupled to nvidia-utils · 4 days]` — inheriting the partner's countdown so both rows clear together.

**Scope:** name-pattern coupling (`lib32-` ↔ base), the reported failure; a fuller version keyed on the real `depends`/`provides` graph is noted in [#1](https://github.com/jetomev/nog/issues/1) for later. Ready↔Held only — a partner in the **Unknown** bucket keeps its per-package prompt.

Unit tests 29 → 33; warnings unchanged.

### v1.0.5 — July 7, 2026
**Hotfix — hold windows dated from stale sync DBs**

Fixes the third — and most fundamental — bug in the hold system's short history: hold windows were being measured from the **wrong package's build date**. Surfaced 2026-07-06 when a routine `nog update` reported `lib32-brotli` as *"975 days past window"* — for a package built **the day before**. Post-mortem showed all 14 "Ready" packages that day were 1–4 days old and belonged in Held; among them `bluez` ("53 days past window", built 2 days earlier) and `qtkeychain-qt6` ("62 days past window", built *that same day*).

Root cause: a **split-brain between two databases.** `nog update` gets its candidate list from `checkupdates`, which syncs fresh DBs into a private dbpath as an unprivileged user. But it read build dates from `/var/lib/pacman/sync` — which only refreshes when root syncs, i.e. during the yay/pacman handoff *after* the hold report. So for any update published since the last run (by definition, every update seen for the first time), the system DB still held the *predecessor* version, and the hold was clocked from the predecessor's builddate. Slow-moving packages (predecessor older than the window) sailed through with zero hold; fast-moving packages landed in Held with a wrong clock that silently self-corrected on later runs — which is why the bug stayed invisible from v1.0.0 until a 2.7-year-stale predecessor made the number absurd. **The Tier 1 implication was the serious one:** a new kernel arriving after a >30-day gap since the previous kernel's build would have skipped its 30-day window entirely.

**Fixes:**

- 📸 **Candidate-fresh snapshot.** `sync_db::load_fresh_packages()` walks the DBs `checkupdates` just synced (`$CHECKUPDATES_DB`, default `${TMPDIR:-/tmp}/checkup-db-<uid>/sync/`) — the exact snapshot that produced the candidate list. `nog update` prefers it and falls back to `/var/lib/pacman/sync` with a visible warning only if the snapshot is missing.
- 🛡 **Candidate-version guard.** `sync_db` now parses `%VERSION%`, and the new `holds::evaluate_candidate()` refuses to date a hold from a DB entry whose version isn't the pending candidate's. Mismatches route to **Unknown** and the per-package y/N prompt — honest about what nog actually knows, instead of trusting a clock borrowed from a different build. AUR entries (helper-provided dates, no version) skip the guard, unchanged.

**What this changes for existing installs:**
- The first `nog update` after upgrading may show a **noticeably shorter Ready list** — brand-new updates that pre-1.0.5 would have skipped their hold now correctly enter **Held** with sane countdowns. This is the protection working for the first time on first-sighting updates.
- "Days remaining" figures on already-Held packages may shift by a few days — they're now measured from the candidate's true builddate.
- The Unknown-bucket copy now also mentions version-mismatched DB entries.

Verified live before release: the fixed binary and an independent recomputation from the fresh DBs agreed on all 22 pending updates (21 repo + 1 AUR), every one correctly Held; unit tests 22 → 29.

### v1.0.4 — May 25, 2026
**Hotfix — split-PKGBUILD pkgbase coupling**

Fixes a regression-class bug in the same architectural class as v1.0.3, surfaced 2026-05-25 when `nog update` produced an unresolvable transaction. `pipewire` and `pipewire-pulse` were Tier 2 with 2 days remaining; the rest of the pipewire family (`libpipewire`, `pipewire-audio`, `pipewire-alsa`, `pipewire-jack`, `gst-plugin-pipewire`, `alsa-card-profiles`, `lib32-pipewire`, `lib32-libpipewire`) defaulted to Tier 3 Ready. pacman aborted:

```
:: installing libpipewire (1:1.6.5-2) breaks dependency 'libpipewire=1:1.6.5-1' required by pipewire
:: installing libpipewire (1:1.6.5-2) breaks dependency 'libpipewire=1:1.6.5-1' required by pipewire-pulse
```

Root cause: Arch's split-PKGBUILD convention ships multiple subpackages from one source (`pkgbase = pipewire` here) and enforces `=` version dependencies between them. Tier-mismatched holds across siblings violate that lockstep. v1.0.3 fixed the special case (`<X>-headers`); v1.0.4 generalizes.

**Fixes:**

- 🔗 **Layer A — pkgbase sibling coupling.** `sync_db.rs::parse_desc` now extracts the `%BASE%` field from every package in the sync DBs and exposes a `load_packages()` API returning rich metadata. A new `PkgbaseIndex` (constructed in `TierManager::with_pkgbase_index`) maps each package to its pkgbase and each pkgbase to its sibling list. `TierManager::classify()` consults the index: when classifying a package P with pkgbase B, the result is the highest tier present among siblings of B. Auto-handles pipewire, plasma, qt, kde-applications, gnome family — anywhere Arch ships coordinated subpackages with versioned deps.
- 🔀 **Layer B — `lib32-<X>` auto-coupling.** Multilib packages have their own PKGBUILD (different pkgbase) but Arch enforces version-pinned lockstep with the main package. The rule strips `lib32-` and inherits the base's tier if Tier 1 or Tier 2. Composes with Layer A: `lib32-libpipewire`'s pkgbase is `lib32-pipewire`, which classifies Tier 2 via the lib32- rule stripping to `pipewire` — so `lib32-libpipewire` correctly inherits Tier 2 transitively.
- 🔓 **Layer D — `nog unlock --promote` for any tier.** v1.0.3 restricted unlock to Tier 1 with the message "no unlock needed (only Tier 1 is ever held by policy)." That assumption was wrong — Tier 2 packages are held within their 15-day window too, and during a tier-mismatched lockstep failure the user needs to release Tier 2 holds to break the deadlock. The rule is now: any package can be force-upgraded via `--promote`, regardless of tier. The informational (no `--promote`) mode now shows tier-specific copy explaining the relevant hold window.

**What this changes for existing installs:**
- After upgrading to v1.0.4, **many more packages will silently re-classify** to Tier 1 or Tier 2 via pkgbase coupling. Examples:
  - pipewire family (`libpipewire`, `pipewire-audio`, etc.) → Tier 2 (inheriting from `pipewire`)
  - lib32-mesa, lib32-vulkan-icd-loader, etc. → Tier 1 (inheriting from `mesa` via lib32 prefix)
  - plasma-meta siblings → Tier 2 (inheriting from `plasma-desktop`)
  - qt5/qt6 sub-libraries → Tier 2 if any qt package is Tier 2
- On the next `nog update`, you'll see **more packages in the Held bucket** than v1.0.3. This is the fix in action — those siblings should never have been able to flow ahead of their base. Same pattern of silent re-tiering as v1.0.3's `*-headers` rule, just broader.
- `nog search` annotations now reflect pkgbase coupling too — `nog search libpipewire` shows yellow `[Tier 2 — 15d hold]` where v1.0.3 showed green Tier 3.

**Performance note:** `load_tiers()` now walks the sync DB (~18k packages on a typical Arch install) once per nog invocation to build the pkgbase index. The walk is OnceLock-cached so repeated classify calls within the same process don't re-walk. Adds a one-time cost (hundreds of ms) to commands that previously didn't touch the DB (`nog install`, `nog search`, `nog pin`, `nog unlock`). Accepted for the correctness gain.

**Tests:** 14 → 22 (8 new in `tiers::tests`):
- `lib32_inherits_tier1_when_base_is_tier1` (e.g., `lib32-mesa` → Tier 1)
- `lib32_inherits_tier2_when_base_is_tier2`
- `lib32_of_tier3_stays_tier3`
- `lib32_of_headers_inherits_via_inner_pattern`
- `pkgbase_sibling_inherits_tier2_from_base` (the pipewire family)
- `pkgbase_sibling_with_no_tier_pinned_member_stays_tier3`
- `empty_pkgbase_index_falls_through_to_tier3` (back-compat with v1.0.3 tier-pin-only behavior)
- `lib32_of_pkgbase_sibling_resolves_via_own_multilib_pkgbase` (composed Layer A + B)

**TEST-MATRIX:** new section 17 with 16 regression-guard checks across 17a (Layer A pkgbase), 17b (Layer B lib32), 17c (live regression — pipewire family upgrades together), 17d (Layer D Tier 2 unlock), 17e (no false positives on coherent systems).

No new dependencies. Same dynamic-libzstd linking contract as v1.0.1/v1.0.2/v1.0.3.

### v1.0.3 — May 13, 2026
**Hotfix — kernel / headers / DKMS coupling**

Fixes a regression-class bug where `nog update` could leave a system unbootable. On 2026-05-13 a user's machine ran `nog update`: the Tier 1 30-day hold on `linux-zen` and `linux-lts` kept the kernel binaries pinned, but `linux-zen-headers`, `linux-lts-headers`, and `nvidia-open-dkms` (all Tier 3 defaults) flowed through. The next DKMS rebuild emitted:

```
ERROR: Missing 6.18.29-1-lts kernel modules tree for module nvidia/595.71.05.
ERROR: Missing 7.0.5-zen1-1-zen kernel modules tree for module nvidia/595.71.05.
```

After reboot the running kernel was the old one, no `nvidia.ko` existed for it either, the GPU was unbound, and the user fell back to a single washed-out monitor on simpledrm framebuffer.

The root cause was architectural: kernel + headers + DKMS modules form a triplet that must move together, but `<X>-headers` packages were defaulting to Tier 3 even when their kernel was Tier 1.

**Fixes:**
- 🔗 **Auto-coupling — `<X>-headers` inherits its kernel's Tier 1.** `TierManager::classify()` now treats any package matching the `<name>-headers` pattern as Tier 1 when `<name>` is Tier 1. Same PKGBUILD produces both, so their build dates match and their holds expire together — coupling guarantees they bucket together at plan time too. Hardcoded, not configurable; the Arch convention is universal and the bug is severe.
- 📦 **New optional `[groups]` table in `tier-pins.toml`.** Escape hatch for non-standard kernel names (`linux-cachyos-cacule-headers`) and for bundling extras (e.g. `linux + nvidia-utils`). Members inherit the highest tier present among any other group member. See the commented example in the default `tier-pins.toml`.
- ⚠ **Plan-time desync detector.** At `nog update`, the installed versions of each Tier 1 kernel and its matching headers are compared via `pacman -Q`. Any mismatch prints a red ⚠ block before the Ready/Held/Unknown buckets, naming each desynced pair and pointing at the recovery flag below.
- 🔧 **New `nog update --realign` flag — forward-path recovery.** When desync is detected and the held kernel's pending upgrade version matches the installed headers version, `--realign` pulls that kernel out of the Held bucket and into Ready with the annotation `[Tier 1 · realigned to match installed headers]`. The subsequent transaction upgrades the kernel to match the headers in one coherent step. For the pathological case where no held kernel matches, the flag prints a clear notice and falls back to the standard plan.

**What this changes for existing installs:**
- After upgrading to v1.0.3, **`linux-headers`, `linux-zen-headers`, `linux-lts-headers`, and `linux-hardened-headers` move silently from Tier 3 to Tier 1**. On the next `nog update`, they will appear under **Held** with 30-day windows where v1.0.2 would have shown them as Ready with 7-day windows. This is the fix in action — those headers should never have been able to flow ahead of their kernel.
- The new `[groups]` table is optional; existing `tier-pins.toml` files without it continue to work unchanged.
- DKMS modules (e.g. `nvidia-open-dkms`) are **not** coupled explicitly — they're downstream victims that succeed automatically once kernel ↔ headers are coherent.

**Tests:** 6 → 14. Eight new unit tests in `tiers::tests` cover direct lookup (regression guard), `*-headers` auto-coupling for Tier 1, non-Tier 1 fall-through, group inheritance (both Tier 1 and Tier 2 / 3 cases), empty groups, and the `tier1_packages()` accessor used by the desync detector.

**TEST-MATRIX:** new section 16 with 16 regression-guard checks across 16a (auto-coupling, dev-build-safe), 16b ([groups]), 16c (desync warning), 16d (--realign recovery). Section 16a runs cleanly against any dev build with no system state changes.

No new dependencies. Same dynamic-libzstd linking contract as v1.0.1/v1.0.2.

### v1.0.2 — April 19, 2026
**Dogfood-surfaced polish batch**

Five small fixes and two matrix refinements, all caught during the end-to-end dogfood of the AUR-installed v1.0.1 binary. See [`v1.0 Test Results`](testing/20260419 - Test Results for nog v1-0-0.md) for the full run — every finding is documented there with observed behavior, severity, and fix rationale.

**Fixes:**
- 🛑 **F5 — graceful exit on missing tier-pins.** `load_tiers()` no longer panics with a Rust-native backtrace hint when `/etc/nog/tier-pins.toml` is unreadable. Clean `eprintln!` + `std::process::exit(1)` with the attempted path in the error message for diagnostic clarity.
- 🗂 **F4 — single-warning config load.** `NogConfig::load_default()` now cached via `OnceLock` — no more duplicate "no nog.conf found" warnings on misconfigured systems, and repeat callers read from the cache instead of re-hitting the filesystem.
- 🔒 **F2 — release binaries no longer embed the maintainer's build path.** The `CARGO_MANIFEST_DIR` dev-fallback branch is gated behind `#[cfg(debug_assertions)]`. Release binaries pass `strings` checks cleanly; dev clones still work as before via `cargo run`. Resolves the `makepkg` `$srcdir` warning.
- 🎨 **F1 — `nog search` tier annotations are now config-aware and consistent.** Tier 1 shows `30d hold` by default (was the misleading `manual sign-off`), flipping to `manual sign-off` only when `tier1 manual_signoff = true`. Tier 3 shows `7d hold` (was `fast-track`). All day counts read from `nog.conf`'s `[holds]` section.
- 📝 **F3 — error messages no longer duplicate "exit status".** Every `eprintln!("... exited with status {}", status)` now uses `status.code().unwrap_or(-1)` so output reads `exited with status 1` instead of `exited with status exit status: 1`.

**Matrix refinements:**
- 📋 **M1** — [`Test Matrix`](testing/20260513 - Test Matrix for nog v1-0-3.md) check 15.3 updated: `.pacsave`/`.pacnew` siblings are expected after any uninstall/reinstall cycle (the PKGBUILD's `backup=` directive intentionally preserves user-modified configs)
- 📋 **M2** — [`Test Matrix`](testing/20260513 - Test Matrix for nog v1-0-3.md) check 3.5 no longer keys the pass criterion on a specific exit code for nonexistent packages — helpers have inconsistent behavior here (yay returns 0 with "nothing to do"; paru may return non-zero)

**No behavior changes** beyond the error-path polish and the search label text. 6/6 hold tests still green. Same zstd-via-pkg-config dynamic-linking contract as v1.0.1.

### v1.0.1 — April 19, 2026
**Hotfix — AUR build failure on fresh environments**
- 🔨 `Cargo.toml`: switch `zstd = "0.13"` to `zstd = { version = "0.13", features = ["pkg-config"] }`. The previous config relied on `zstd-sys`'s bundled static build, which failed to link under Arch's makepkg environment (LLD + `-Wl,--as-needed` + `-nodefaultlibs`) because `zstd-sys` didn't emit the static-library link directive in that toolchain config
- 📚 Now uses system `libzstd` via dynamic linking — zero extra runtime dep (pacman already depends on libzstd, so it's always present on Arch)
- 📄 Man page header + README badge + Cargo.toml + `nog.conf` all bumped to 1.0.1
- ℹ No behavior changes; 6/6 hold tests still green. Caught by the v1.0 dogfood pass — exactly what a dogfood is for.

### v1.0.0 — April 19, 2026
**Initial stable release.**

nog is now a complete tier-aware wrapper for pacman and the common AUR helpers, built and polished across six deliberate phases documented in the entries below. This release declares the core contract stable:

**What nog does**
- Classifies every package into Tier 1 (kernel / bootloader / glibc / systemd / mesa — 30-day hold), Tier 2 (DE and key applications — 15-day hold), or Tier 3 (everything else — 7-day hold)
- Computes a full tier-aware upgrade plan before any transaction runs, grouping pending updates into **Ready**, **Held**, and **Unknown** buckets with Catppuccin Mocha tier colors
- Resolves build dates from every enabled pacman sync database (gzip + zstd), then falls back to the configured AUR helper's cached metadata (`<helper> -Sai`) for AUR-only packages — so AUR upgrades get real hold evaluation, not always-Unknown
- Hands off the final transaction to pacman or the helper with `--ignore=<held + skipped>` — pacman-native enforcement, no shadowing
- Escalates to root only via `sudo pacman` for transactions and `sudo tee` for writing `/etc/nog/tier-pins.toml`. Run `nog` as your user — never with `sudo`. The one-rule privilege model is documented exhaustively in the [Privilege model](#privilege-model--what-nog-touches-and-when) section.

**What nog doesn't do**
- Does not shadow, patch, or replace pacman — every transaction goes through pacman's signature verification
- Does not modify any system file outside `/etc/nog/tier-pins.toml`
- Does not make direct network calls — the helper owns all AUR network I/O
- Does not install, upgrade, or remove anything without pacman's own confirmation prompts
- Does not gate explicit user commands — `nog install linux-lts` always proceeds; tier protection lives in the passive `update` path

**Ecosystem**
nog is the native package manager for [KognogOS](https://github.com/jetomev/KognogOS), with a TUI companion ([nogforge](https://github.com/jetomev/nogforge)) and bootloader/terminal utilities ([grubforge](https://github.com/jetomev/grubforge), [alacrittyforge](https://github.com/jetomev/alacrittyforge)).

**Known limitations carried into v1.0**
- AUR build-date resolution depends on the helper's cached metadata being fresh. If the cache is stale, hold windows are evaluated against the cached date rather than live upstream data. Running `<helper> -Sy` (or `yay -Syy`) refreshes it.
- Tier pinning of AUR packages works, but AUR packages without a `Last Modified` field still fall into the Unknown bucket and trigger the y/N prompt.

**Thanks**
Development happened in deliberate phases (see below). Every phase closed with a tagged pre-release and a working dev build; the v1.0.0 tag is the moment the release kit (AUR submission + dogfood) begins.

### v0.12.0 — April 18, 2026
**Phase 5b (docs) — man page and help-text accuracy pass**
- 📜 Full man page rewrite: **DESCRIPTION** updated (30/15/7 day windows, AUR helper mention, expert-mode pointer); **COMMANDS** updated for every subcommand's real v0.12.0 behavior (no more stale "Tier 1 blocked" on install, accurate `nog update` bucketing description, `nog unlock` new semantics); **TIER SYSTEM** rewritten with auto-release default + expert mode; **FILES** now lists sync DBs and pacman.conf as read paths and notes `sudo tee` for tier-pins writes
- 🏷 `man nog` header bumped to `v0.12.0`
- 💬 Clap help text refresh — top-level `long_about` now summarizes the tier system and no-sudo rule in a few sentences; every subcommand (`install`, `remove`, `update`, `search`, `pin`, `unlock`) has a short description for the command list plus a longer one shown in `<cmd> --help`
- 🗂 Roadmap split Phase 5's polish work: screenshots + v1.0.0 CHANGELOG consolidation moved into the **v1.0 dogfood + release kit** step (more honest framing — they belong at release time, not pre-release)
- ℹ No behavior changes; no test regressions (6/6 still green); warnings unchanged at 7

### v0.11.0 — April 18, 2026
**Phase 5a — AUR build-date resolution (the last Unknown falls)**
- 📅 AUR pending upgrades now get real Unix-timestamp build dates by parsing the `Last Modified` field from the helper's cached metadata (`<helper> -Sai`) — no direct AUR RPC calls from nog
- 🧮 The hold evaluator sees a unified build-date map (sync-DB ∪ AUR) and buckets AUR packages as **Ready** or **Held** based on their actual dates, with countdown/past-window reasons identical to official repo packages
- 🧩 New `aur::build_dates_for(helper, packages)` — batched `-Sai` subprocess call, robust colon-split parser that tolerates variable column widths across yay/paru, Unix-timestamp conversion via `date -d`
- 🛟 **Soft-fail discipline preserved** — if the helper is unreachable, the `Last Modified` line is missing, or `date` can't parse the string, those packages fall back to the Unknown bucket and hit the existing y/N prompt. No hard errors, no crashes, no change to current user-facing error paths
- 🔒 **Zero new dependencies, zero new network surface from nog itself** — threat model identical to v0.10.0: nog spawns subprocesses, the helper owns all AUR network I/O
- 🗣 Unknown-bucket message updated — "no resolvable build date" is more accurate than "no build date in any sync DB" now that lookup has multiple paths
- ⚠ Only truly orphan packages (locally-built, disabled-repo, AUR query failure) reach the prompt now — most previous "Unknown" cases resolve automatically

### v0.10.0 — April 18, 2026
**Phase 4 — AUR helper integration + unified no-sudo privilege model**
- 🧩 New `aur` module — helper detection (`yay` → `paru` → `none`) driven by `[aur] helper` in `nog.conf`. Supports `"auto"`, `"yay"`, `"paru"`, `"none"`; hard-errors if the user requests a specific helper that isn't installed
- 📦 `nog update` folds AUR pending upgrades (`<helper> -Qua`) into the existing status-grouped output alongside official repo packages from `checkupdates`. AUR packages bucket as Unknown for now (no sync-DB build date); the y/N prompt already handles them correctly
- 🔄 `nog update` transaction handoff routes through the helper when configured (`<helper> -Syu --ignore=...`) for a single combined official+AUR upgrade. Without a helper, pacman handoff is unchanged
- 📥 `nog install <pkg>` routes through the helper when configured, so AUR-only packages "just work" without a pre-check. The helper resolves sync repos before AUR automatically
- 🔓 `nog unlock --promote` similarly routes through the helper when configured
- 🧑 **No-sudo rule** — single consistent UX: run `nog` as your user. `pacman.rs` now invokes `sudo pacman` internally; `tiers::pin_package` writes `/etc/nog/tier-pins.toml` via `sudo tee`. `nog pin` no longer needs shell-level sudo. Fully backwards-compatible: `sudo nog <cmd>` still works for non-helper paths (sudo-as-root passes through)
- 🛑 **Root-guard** — if nog is invoked via sudo (detected via `$SUDO_USER`/`$SUDO_UID`) *and* a helper is configured, it exits with a clear message pointing the user to drop the `sudo`. Necessary because `yay`/`paru` refuse to run as root
- 📖 **New "Privilege model" section in README** — documents exactly where nog escalates (`sudo pacman`, `sudo tee /etc/nog/tier-pins.toml`), which files it reads without elevation, the single file it ever writes, and the comprehensive list of system files it never touches (pacman.conf, pacman.d, /var/lib/pacman/local, keyring, sudoers, etc.)
- 📜 Man page gains a targeted **PRIVILEGES AND SUDO** section mirroring the README content; version header bumped to 0.10.0; EXAMPLES dropped their `sudo` prefixes. Full man page rewrite (command descriptions, tier metadata) deferred to Phase 5 polish
- ℹ No regressions in existing behavior: 6/6 hold tests still green, 7 warnings (unchanged since Phase 3)

### v0.9.0 — April 18, 2026
**Phase 3 — wired into `nog update` (the tier system goes live)**
- 🔌 `nog update` now calls `checkupdates` (pacman-contrib) to list pending upgrades *without* the `-Sy` side effect, then classifies every pending package against its tier's hold window
- 📊 **Status-grouped output**: three labelled buckets — `Ready to install`, `Held`, `Unknown` — each showing package name, version bump, tier, and either "N days past window", "N days remaining", or "no build date in sync DB"
- 🎨 Tier-colored output using the **Catppuccin Mocha** palette (Tier 1 red `#F38BA8`, Tier 2 yellow `#F9E2AF`, Tier 3 green `#A6E3A1`) — muted subtext color `#A6ADC8` for version/metadata
- ❓ Interactive `[y/N]` prompt per Unknown package (AUR-only, locally-built, or disabled-repo); EOF / non-TTY stdin auto-skips remaining Unknowns with a warning instead of hanging
- 🎚 **Tier 1 policy change, novice-friendly default:** `manual_signoff` now defaults to `false` — Tier 1 auto-updates once the 30-day hold expires. Expert users can set `manual_signoff = true` to restore always-held-until-promoted behavior
- 🔓 `nog unlock <pkg> --promote` kept as the expert-mode escape hatch: force-upgrade a held Tier 1 package right now, bypassing the hold and `manual_signoff`
- 🗑 **Tier 1 install block removed** — `nog install linux-lts` now proceeds normally; tier classification is shown as informational output only. Explicit user commands execute user intent; tier protection lives in the passive update path
- 🧹 `nog unlock` without `--promote` now honestly reports it has no session state to toggle, and points the user at `--promote` for the real action
- ⚠ Warnings reduced to 7 — previously-unused `is_manual_signoff` method is now live; the orphaned `tier1_packages()` helper was removed

### v0.8.0 — April 18, 2026
**Phase 2 — Hold evaluation logic (the date-math engine)**
- 🧮 New `holds` module with a pure `evaluate()` function — given a package, tier, build-date map, and hold config, returns one of `Expired { days_past_window }`, `Holding { days_remaining }`, or `Unknown`
- ✅ 6 unit tests covering all three states, the exact-window boundary, partial-day rounding (ceiling per spec), and future-dated-package edge cases
- 🔒 All inputs explicit including `now: SystemTime` — tests run deterministically, no hidden clock dependency
- 🗓 **New hold spec live in `nog.conf`:** Tier 1 = 30 days, Tier 2 = 15 days, Tier 3 = 7 days
- 🧹 Removed obsolete `hold_days` field from `tier-pins.toml` — hold durations now owned exclusively by `nog.conf [holds]` (single source of truth)
- 🔧 `tiers.rs` cleanup: dropped `hold_days` field and method, simplified `Display` for `Tier` enum, removed unused `std::path::Path` import
- 🧪 Hidden `_debug-hold <package>` subcommand added for internal verification — classifies, looks up build date, evaluates hold, prints result
- ⚠ Warnings reduced from 11 to 9 — previously-unused `HoldsConfig` fields are now active
- ℹ This phase adds no user-visible commands. The `_debug-hold` tool is hidden from `--help`. Phase 3 will wire this evaluator into `nog update`.

### v0.7.0 — April 18, 2026
**Phase 1 — Sync DB reader (foundation for date-based holds)**
- 🧱 New `sync_db` module reads every enabled pacman sync database and builds a map of package → build-date Unix timestamp
- 🗜 Auto-detects **gzip** (core, extra, multilib) and **zstd** (Chaotic-AUR and similar) compression via magic-byte sniffing
- 📋 Respects `pacman.conf` repo priority — first repo wins on name collisions, matching pacman's own resolution
- 🛡 Graceful fallback when `pacman.conf` is unreadable — scans the sync directory directly
- 📦 Indexes **18,000+** packages across all enabled repos on a standard Arch install
- 🧪 Verified against `pacman -Si` output for official and Chaotic-AUR packages — exact timestamp match
- ➕ Dependencies added: `flate2`, `tar`, `zstd`
- 🔢 Version bumped to 0.7.0 to mark v1.0 development in progress
- ℹ This phase adds no user-visible commands. It is infrastructure for Phase 2 and onward.

### v0.6.0 — April 7, 2026
**AUR package + man page**
- 📦 `nog` available on the AUR — install with `yay -S nog`
- 📖 Man page added — `nog.1` installed to `/usr/share/man/man1/`
- 🔢 Version now reads from `CARGO_PKG_VERSION` — no hardcoded strings
- 📋 PKGBUILD installs binary, config files, license, and man page

### v0.5.0 — April 5, 2026
**`nog pin` — persistent tier changes**
- 📌 `nog pin <package> --tier=<1|2|3>` writes changes to `/etc/nog/tier-pins.toml`
- ➕ Pinning to Tier 1 or 2 adds the package to the correct section
- ➖ Pinning to Tier 3 removes it from Tier 1/2 — Tier 3 is the default, no entry needed
- ♻ Changes survive reboots and are immediately reflected in `nog search` annotations

### v0.4.0 — April 5, 2026
**`nog update` — Tier 1 properly excluded**
- 🛡 `nog update` passes Tier 1 packages to pacman via `--ignore` flags
- 🔒 Tier 1 packages are genuinely untouchable during a system upgrade
- ✅ Confirmed: system upgraded 14 packages, zero Tier 1 packages touched

### v0.3.0 — April 4, 2026
**`nog search` + system install**
- 🎨 `nog search` shows color-coded tier annotations for every result
- 📂 Installed system-wide with config files at `/etc/nog/`
- 🚀 `nog` callable from anywhere on the system without a path

### v0.2.0 — March 25, 2026
**Tier system + real pacman calls**
- 🎚 Three-tier classification engine fully implemented in `tiers.rs`
- 📋 `tier-pins.toml` defines all Tier 1/2/3 package assignments
- 🔌 `pacman.rs` wires real subprocess calls — nog installs, removes, and updates for real
- ⛔ `nog install` blocks Tier 1 packages with a clear error message
- 🔓 `nog unlock --promote` allows manual Tier 1 upgrades
- ⚙ `config.rs` reads `/etc/nog/nog.conf` with graceful fallback

### v0.1.0 — March 25, 2026
**Initial release — nog CLI skeleton**
- 🦀 Rust CLI using clap with derive macros
- 📝 All subcommands defined: install, remove, update, search, pin, unlock
- 🏗 Three-tier architecture designed and stubbed

---

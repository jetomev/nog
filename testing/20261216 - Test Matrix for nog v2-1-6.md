# Test Matrix for nog v2.1.6

*Wed 12/16/2026. Three findings from real updates: F-37 [#73](https://github.com/jetomev/nog/issues/73) a program built with a newer library waits for that library · F-38 [#74](https://github.com/jetomev/nog/issues/74) a promoted package brings its partners, or nog says why it stays · F-39 [#75](https://github.com/jetomev/nog/issues/75) glibc no longer waits for every held package that uses it (found in row 2.3 on the first release candidate, fixed in the second). Roll up with `python3 testing/tally-matrix.py "<this file>"`.*

## §1 · Baseline (Claude, on the desktop, nothing installed)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | all pass, count reported | **PASS** | 361 passed + 6 ignored (349 at 2.1.5), plus the 5 version checks |
| 1.2 | Warnings | cargo's `generated N warnings` | **PASS** | 6 → 6 |
| 1.3 | The guard tests seen failing first | failed with the rule switched off | **PASS** | F-37 off: 2 fail; its undeclared-only limit off: 1; F-38 off: 1; partners held by coupling not pulled: 1; the start-over off: 1; F-39 off: 1 |
| 1.4 | Build path | `strings target/release/nog \| grep CARGO_MANIFEST_DIR` empty | **PASS** | 0 |
| 1.5 | F-37 replayed over 18 real updates | `scripts/replay-f37.py`: the 12/08 nodejs and 12/12 kwidgetsaddons cases held | **PASS** | both held; 294 of 1,803 Ready packages would have waited, 49 real breaks, 245 needless (169 in the two Qt waves) |
| 1.6 | Today's plan against 2.1.5 | `scripts/dry-run-216.sh`: nothing newly Ready, each newly held package names a held partner | **PASS** | last line OK; first look: 36 ready, 152 held → 27 ready, 161 held, 0 unknown in both |
| 1.7 | Promote a package that only waits for a partner | the same script, P2: both Ready | **PASS** | `--promote brave-bin`: brave-bin and libcups Ready. The first build failed this row (the F-37 rule made packages wait for each other, and a promote would not pull those); fixed the same day |
| 1.8 | Every held package promoted in turn, both versions | 2.1.6 promotes no fewer, except behind a lock; a failed promote moves nothing else | **PASS** | 161 tried: 2.1.5 139, 2.1.6 148; the 5 only 2.1.5 did wait for the locked nvidia-utils; 0 failed promotes moved anything. One promote brings 78 others along at the median today (2 on 2.1.5) |
| 1.9 | Version sync | 2.1.6 in Cargo.toml, Cargo.lock, nog.conf, nog.1, README | **PASS** | the `doc_agreement` tests |
| 1.10 | `man --warnings -l nog.1` | no warnings | **PASS** | |
| 1.11 | The release candidate | `scripts/make-rc-package.sh 1` with the AUR recipe and every test, last line OK | **PASS** | `dist-rc/nog-2.1.6rc1-1-x86_64.pkg.tar.zst`, 360 + 5 tests inside the recipe |
| 1.12 | The evening's plan, second candidate against the first (F-39) | `scripts/dry-run-216.sh`: only the C and C++ runtimes newly Ready | **PASS** | 0 → 2 ready: glibc and lib32-glibc, both had read "29 days · coupled to ..."; the other 170 stay held |
| 1.13 | The second release candidate | `scripts/make-rc-package.sh 2`, last line OK | **PASS** | `dist-rc/nog-2.1.6rc2-1-x86_64.pkg.tar.zst`, 361 + 5 tests inside the recipe |

Not tested: a real update with 2.1.6 in the VM. The checks in §1 stop at the plan; one real update ran with the first candidate (row 2.3).

## §2 · The maintainer's test (the release candidate, on this desktop)

How it goes: copy the line into your terminal, press Enter, look, and mark the row: **Pass**, **Fail** or **Not sure**. Only 2.1 and 2.6 change something: they install a test package of nog, nothing else. After 2.6, do 2.3, 2.4 and 2.5 on the second candidate. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Install the test package of nog 2.1.6 | `nog install ~/Programs/nog/dist-rc/nog-2.1.6rc1-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.5-1 → 2.1.6rc1-1; it asks once, you answer y; it ends with thanks and the log | PASS | nog 2.1.5-1 → 2.1.6rc1-1, one package; tier-pins.toml keeps the user's edits |
| 2.2 | Ask nog its version | `nog --version` | one line: nog 2.1.6 | PASS | `nog 2.1.6` (run by the AI co-developer after the install) |
| 2.3 | Ask for the update list; at "Begin the handoff? [Y/n]" type **n** | `nog update` | the usual tables, more packages "coupled to" another than before, no "did not converge", then "Cancelled" | PASS | The list: 28 ready, 172 held, 0 unknown, many "coupled to", no "did not converge". It was not stopped at the question: the update ran, all 28 packages went in. Checked after: no missing files, the programs tried all start, no library from the 28 missing anywhere. Again on the second candidate: glibc and lib32-glibc ready, 170 held, 0 unknown. A bare Enter at nog's question counted as yes; the **n** went to pacman's own question, nothing was installed, and nog ended with "Stopped", thanks and the log. "Cancelled" at that same question was then seen in row 2.4 |
| 2.4 | Promote one that only waits for a partner; type **n** at the question | `nog update --promote brave-bin` | brave-bin and libcups in the ready table, and a long list with them ("promoted with ...", about 80 today: they are built on each other), then "Cancelled" | PASS | 80 ready, 92 held, 0 unknown; brave-bin ready, libcups "promoted with brave-bin", the rest named with the partner that brought them; **n** gave "Cancelled — nothing was installed", thanks and the log |
| 2.5 | Promote one that cannot go; type **n** at the question | `nog update --promote cuda` | a "Promoted, but still on hold" section saying cuda waits for nvidia-utils, then "Cancelled" | PASS | 2 ready, 170 held, 0 unknown; "Promoted, but still on hold: cuda waits for nvidia-utils, which you locked", with the command that releases it; **n** gave "Cancelled — nothing was installed", thanks and the log |
| 2.6 | Install the second test package (F-39) | `nog install ~/Programs/nog/dist-rc/nog-2.1.6rc2-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.6rc1-1 → 2.1.6rc2-1; it asks once, you answer y; it ends with thanks and the log | PASS | nog 2.1.6rc1-1 → 2.1.6rc2-1, one package, thanks and log shown |

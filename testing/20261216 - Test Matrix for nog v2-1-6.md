# Test Matrix for nog v2.1.6

*Wed 12/16/2026. Two findings from real updates: F-37 [#73](https://github.com/jetomev/nog/issues/73) a program built with a newer library waits for that library · F-38 [#74](https://github.com/jetomev/nog/issues/74) a promoted package brings its partners, or nog says why it stays. Roll up with `python3 testing/tally-matrix.py "<this file>"`.*

## §1 · Baseline (Claude, on the desktop, nothing installed)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | all pass, count reported | **PASS** | 360 passed + 6 ignored (349 at 2.1.5), plus the 5 version checks |
| 1.2 | Warnings | cargo's `generated N warnings` | **PASS** | 6 → 6 |
| 1.3 | The guard tests seen failing first | failed with the rule switched off | **PASS** | F-37 off: 2 fail; its undeclared-only limit off: 1; F-38 off: 1; partners held by coupling not pulled: 1; the start-over off: 1 |
| 1.4 | Build path | `strings target/release/nog \| grep CARGO_MANIFEST_DIR` empty | **PASS** | 0 |
| 1.5 | F-37 replayed over 18 real updates | `scripts/replay-f37.py`: the 12/08 nodejs and 12/12 kwidgetsaddons cases held | **PASS** | both held; 294 of 1,803 Ready packages would have waited, 49 real breaks, 245 needless (169 in the two Qt waves) |
| 1.6 | Today's plan against 2.1.5 | `scripts/dry-run-216.sh`: nothing newly Ready, each newly held package names a held partner | **PASS** | last line OK; first look: 36 ready, 152 held → 27 ready, 161 held, 0 unknown in both |
| 1.7 | Promote a package that only waits for a partner | the same script, P2: both Ready | **PASS** | `--promote brave-bin`: brave-bin and libcups Ready. The first build failed this row (the F-37 rule made packages wait for each other, and a promote would not pull those); fixed the same day |
| 1.8 | Every held package promoted in turn, both versions | 2.1.6 promotes no fewer, except behind a lock; a failed promote moves nothing else | **PASS** | 161 tried: 2.1.5 139, 2.1.6 148; the 5 only 2.1.5 did wait for the locked nvidia-utils; 0 failed promotes moved anything. One promote brings 78 others along at the median today (2 on 2.1.5) |
| 1.9 | Version sync | 2.1.6 in Cargo.toml, Cargo.lock, nog.conf, nog.1, README | **PASS** | the `doc_agreement` tests |
| 1.10 | `man --warnings -l nog.1` | no warnings | **PASS** | |
| 1.11 | The release candidate | `scripts/make-rc-package.sh 1` with the AUR recipe and every test, last line OK | **PASS** | `dist-rc/nog-2.1.6rc1-1-x86_64.pkg.tar.zst`, 360 + 5 tests inside the recipe |

Not tested: a real update with 2.1.6 in the VM. Every check here stops at the plan.

## §2 · The maintainer's test (the release candidate, on this desktop)

How it goes: copy the line into your terminal, press Enter, look, and mark the row: **Pass**, **Fail** or **Not sure**. Only 2.1 changes something: it installs the test package of nog, nothing else. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Install the test package of nog 2.1.6 | `nog install ~/Programs/nog/dist-rc/nog-2.1.6rc1-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.5-1 → 2.1.6rc1-1; it asks once, you answer y; it ends with thanks and the log | | |
| 2.2 | Ask nog its version | `nog --version` | one line: nog 2.1.6 | | |
| 2.3 | Ask for the update list; at "Begin the handoff? [Y/n]" type **n** | `nog update` | the usual tables, more packages "coupled to" another than before, no "did not converge", then "Cancelled" | | |
| 2.4 | Promote one that only waits for a partner; type **n** at the question | `nog update --promote brave-bin` | brave-bin and libcups in the ready table, and a long list with them ("promoted with ...", about 78 today: they are built on each other), then "Cancelled" | | |
| 2.5 | Promote one that cannot go; type **n** at the question | `nog update --promote cuda` | a "Promoted, but still on hold" section saying cuda waits for nvidia-utils, then "Cancelled" | | |

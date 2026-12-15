# Test Matrix for nog v2.1.5

*Mon 12/14/2026. Five fixes from real updates, each built and tested on its own on 12/02 and 12/04 (the `20261202 - Test Matrix for nog v2-1-4-f28/f29/f33/f34.md` and `v2-1-5-f36.md` sheets), combined today: F-28 [#64](https://github.com/jetomev/nog/issues/64) a package pinned by another waits and says why · F-29 [#65](https://github.com/jetomev/nog/issues/65) an empty package list stops the plan · F-33 [#70](https://github.com/jetomev/nog/issues/70) an unused blocker is named with the way to free it · F-34 [#71](https://github.com/jetomev/nog/issues/71) promote no longer loops, and the guard names what moved · F-36 [#66](https://github.com/jetomev/nog/issues/66) nog's own parked settings are pointed out. Roll up with `python3 testing/tally-matrix.py "<this file>"`.*

## §1 · Baseline (Claude, on the desktop, nothing installed)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | all pass, count reported | **PASS** | 349 passed + 6 ignored (329 at 2.1.4, +20 from the five fixes), plus the 5 version checks |
| 1.2 | Warnings | cargo's `generated N warnings` | **PASS** | 6 → 6 |
| 1.3 | Each fix's guard tests seen failing first | failed with the fix switched off | **PASS** | on each fix's own branch, 12/02 (row 1.2 of each 12/02 sheet); combined, every one of the 20 runs (one had lost its `#[test]` in the merge: found by the count, 348 → 349, and put back) |
| 1.4 | Build path | `strings target/release/nog \| grep CARGO_MANIFEST_DIR` empty | **PASS** | 0 |
| 1.5 | Same decisions as 2.1.4 on today's lists | `NOG_NEW=<2.1.5 build> scripts/dry-run-214.sh` OK | **PASS** | 18 ready, 187 held, 0 unknown in both, every name and `coupled_to` the same (none of the five cases is on this desktop today). Again Tue 12/15 with the installed 2.1.5rc1 against 2.1.4: 30 ready, 218 held, 0 unknown, the same in both; that run's last line says FAILED only because the script still expects the version to read 2.1.4 |
| 1.6 | The 10/29 empty-[extra] case replayed | `scripts/dry-run-f29.sh <2.1.5 build>`: 2.1.4 plans anyway, 2.1.5 stops and names it | **PASS** | 2.1.4: 5 ready, 45 held, 155 it could not place, exit 0; 2.1.5: "Stopped: a package list came back empty", [extra] and its mirror named, exit 1 |
| 1.7 | The 11/27 promote run replayed (`--promote linux-zen,linux-zen-headers,flatpak`, `--json`) | no "did not converge" | **N/A** | none of the three has an update today, so nothing was promoted: this says nothing about F-34; its 4 tests and Javier's 12/04 run stand |
| 1.8 | Version sync | 2.1.5 in Cargo.toml, Cargo.lock, nog.conf, nog.1, README | **PASS** | the `doc_agreement` tests |
| 1.9 | `man --warnings -l nog.1` | no warnings | **PASS** | |
| 1.10 | The release candidate | `scripts/make-rc-package.sh 1` with the AUR recipe and every test, last line OK | **PASS** | `dist-rc/nog-2.1.5rc1-1-x86_64.pkg.tar.zst`, 349 + 5 tests inside the recipe |
| 1.11 | #64 in the VM with the 2.1.5 build (`scripts/vm-run-215.sh`): a fake sway 1:1.13 against `sway-hypeforge`'s `sway=1:1.12` | 2.1.4 puts sway in Ready (pacman would refuse); 2.1.5 holds it "blocked by sway-hypeforge" and says "Held on purpose by another package"; `nog install` of the file names the pin; sway unchanged; the VM restored | **PASS** | Mon 12/14 ~7:45 PM: 2.1.4 "sway: Ready now"; 2.1.5 "On hold, blocked by sway-hypeforge" and the notice; `nog install`: 2.1.4 "you answered no, or it hit a problem", 2.1.5 "sway is held at 1:1.12 by sway-hypeforge … on purpose"; sway still 1:1.12-4; VM back to `nog-215-before` (`logs/vm-run-215-*.log`) |

## §2 · Javier's test (the release candidate, on this desktop)

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Only 2.1 changes something: it installs the test package of nog, nothing else. In 2.4, when nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Install the test package of nog 2.1.5 | `nog install ~/Programs/nog/dist-rc/nog-2.1.5rc1-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.4-1 → 2.1.5rc1-1; it asks once, you answer y; it ends with thanks and the log | Pass | Mon 12/14 8:13 PM, Javier: one row nog 2.1.4-1 → 2.1.5rc1-1, the question under the table, thanks and the log. The real 2.1.5 from the AUR later replaces it on its own |
| 2.2 | Ask nog its version | `nog --version` | one line: nog 2.1.5 | Pass | 8:13 PM, checked by Claude on this desktop: `nog 2.1.5`, `pacman -Q nog` = 2.1.5rc1-1 |
| 2.3 | Ask nog for its summary of this computer | `nog status` | the usual summary ending with "Thank you for using nog!", and **no** section about new default settings waiting (none is parked on this desktop today) | Pass | Tue 12/15 8:13 AM, Javier's screen: v2.1.5, 30 ready, 218 held, 0 unknown; no such section; thanks and the log. No `.pacnew` in /etc/nog (checked) |
| 2.4 | Ask for the update list; at "Begin the handoff? [Y/n]" type **n** | `nog update` | the summary and the tables as usual, no line saying "did not converge", then "Cancelled", nothing changed | Pass | Tue 12/15 8:15 AM, Javier: 30 ready, 218 held, 0 unknown; no "did not converge", neither new notice (no such case today); n → "Cancelled — nothing was installed." Before the run: a "Held on purpose by another package" or "Held by a package nothing uses" section shows only if such a case exists today; none was seen this morning |
| 2.5 | **The old fault:** the practice run that empties the [extra] list, with your installed nog | `~/Programs/nog/scripts/dry-run-f29.sh /usr/bin/nog` | after about a minute, the last line: "OK: the test copy stops on the empty list and names it; nothing was planned or changed." | Pass | Tue 12/15 8:16 AM, Javier: both runs stopped, [extra] and its mirror named, exit 1, last line OK; changes nothing; both sections now show 2.1.5 stopping |

## Roll-up (tally-matrix.py, Tue 12/15/2026)

16 checks: 15 PASS, 1 N/A (1.7), 0 FAIL.

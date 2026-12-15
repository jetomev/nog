# Test Matrix for nog v2.1.4 — F-33 (issue #70)

*Built Wed 12/02/2026 on the fix day, on the local branch `fix/f33-orphan-blocker`. Nothing is pushed, released or on the AUR until Javier tests tonight. §1 is Claude's; §2 is Javier's, on this desktop, only looking (every question answered **n**); §3 is the checkers'. The roll-up is `tally-matrix.py`'s, never a hand count.*

**The fault ([#70](https://github.com/jetomev/nog/issues/70)):** gumbo-parser's update waited 38 days as "blocked by litehtml0.9". litehtml0.9 was a leftover nothing on the computer used, so the hold protected nobody and would never lift on its own, and nog never said so.

**The fix:** when the package behind a "blocked by" has no update of its own and nothing installed uses it (it was only installed to serve another package, nothing lists it as needed or optional, no program uses its libraries), the row now says *"blocked by litehtml0.9, which nothing installed uses · `nog remove litehtml0.9` frees it"*, and the same goes in a short note under the tables. nog never removes anything by itself. The manual says so under the soname section.

**What tonight can and can't show:** litehtml0.9 was removed on Wed 11/11/2026, and this morning's look found no "blocked by" row on this desktop at all. So tonight shows the fix changes nothing else; the old fault itself is proven by §1's replay of the litehtml0.9 case.

## §1 · Claude, before handing over

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | green | **PASS** | run by Claude Wed 12/02/2026 9:59 AM on this branch: 331 passed, 0 failed, 6 ignored (327 at v2.1.3; +4 new) |
| 1.2 | The litehtml0.9 case, replayed in a test: a helper package, needed by nothing, linked by nothing | named as unused, with the remove that frees gumbo-parser | **PASS** | `an_orphan_blocker_is_named_as_unused`, `an_unused_blocker_reads_how_to_free_it…`; with the check switched off, the first FAILED |
| 1.3 | Never called unused when something still uses it | listed as needed, as optional, a program links it, installed by name, or not installed | **PASS** | `a_blocker_something_still_needs_is_not_unused`, `a_blocker_that_is_not_installed_is_never_called_unused` |
| 1.4 | This desktop, read only: the plan from the installed 2.1.3 beside the branch build (`nog update --json`, what nogForge reads) | identical | **PASS** | 175 Ready / 126 Held from both, every row the same; only a 5-second clock gap between the two runs; no "blocked by" row exists today |
| 1.5 | Warning delta vs v2.1.3 | unchanged | **PASS** | 6 → 6 |
| 1.6 | `man --warnings -l nog.1` | no warnings | **PASS** | the new sentence included |
| 1.7 | Nothing committed to main, nothing pushed | local branch only | **PASS** | branch `fix/f33-orphan-blocker` |
| 1.8 | Steps 2.2 to 2.5 run by Claude first, the safe way (n answered, sudo refused, a throwaway home folder) | what §2 says you will see | **PASS** | Wed 12/02/2026 9:59 AM: no "blocked by" row; ended "Cancelled — nothing was installed." and the thank-you. The throwaway folder has no record of when updates were first seen, so its counts differ from yours; compare with your usual nog, not with a number |

## §2 · Javier, this desktop — look only

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Nothing to paste back to anyone. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter: pressing Enter alone means yes and would start a real update.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Ask tonight's test copy of nog for its version | `~/Programs/nog/target/test-builds/nog-f33 --version` | one line: nog 2.1.3 (the number moves at release) | Pass | |
| 2.2 | Ask your usual nog for the update list; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes); note the two numbers on the "Total" line of the summary | `nog update` | a summary table ending in a "Total" line (Ready now, On hold) | Pass | |
| 2.3 | Ask the test copy for the same list; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes) | `~/Programs/nog/target/test-builds/nog-f33 update` | the same two numbers on its "Total" line as 2.2 (off by a package or two? a download server moved between the two runs: mark Not sure) | Pass | |
| 2.4 | **The old fault:** in the test copy's list, look for a row that says "blocked by" | (same screen as 2.3) | each one that names a package nothing uses says so, with the one remove that frees it | Not sure | none tonight: mark Not sure (this morning there were none; Claude's test replays the old case) |
| 2.5 | If 2.4 found such a row, read the note under the tables | (same screen as 2.3) | one line naming what waits, on what, the remove, and "nog removes nothing by itself" | Not sure | none tonight: mark Not sure |
| 2.6 | At the end of the test copy's screen, after your **n** | (same screen as 2.3) | "Cancelled — nothing was installed." then "Thank you for using nog!" | Pass | |

## §3 · Checks on the change and on this sheet

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 3.1 | The change: the change does what #70 asks, nothing more | the note and the summary say so; never removes unasked | | |
| 3.2 | This sheet: every row in §2 is one plain step and one result | no commands or tech words in a row; a row about the old fault; nothing sends, pays or deletes | | |

## Handoff notes (Claude's, not for the rows)

- Test copy: `~/Programs/nog/target/test-builds/nog-f33` (the build every line runs; the branch's files are in `~/Programs/test-copies/nog-f33`), rebuilt from the branch Wed 12/02/2026 9:59 AM, its own name beside `nog-f29` and `nog-f34`; none overwrites another. If it is missing, rebuild it from the branch and copy it there again.
- Javier marks each row himself and pastes nothing back. The rows carry the exact line to copy.
- The Pass / Fail / Not sure column is read by `tally-matrix.py` once F-34's branch joins (it teaches the script those words).
- When F-33 and F-34 are joined for 2.1.4: F-34's test helper `reason_of` matches every hold kind, so it needs a line for `BlockedByUnused`; F-34's `pullable` already leaves it out (correct: a blocked package is not waiting out time).

# Test Matrix for nog v2.1.4 — F-29 (issue #65)

*Built Wed 12/02/2026 on the fix day, on the local branch `fix/f29-empty-repo-list`, whose files are in `~/Programs/test-copies/nog-f29`; its lines run the test build `~/Programs/nog/target/test-builds/nog-f29`, whatever branch the nog folder is on. Nothing is pushed, released or on the AUR until Javier tests tonight. §1 is Claude's; §2 is Javier's, on this desktop, only looking; §3 is the checkers'. The roll-up is `tally-matrix.py`'s, never a hand count.*

**The fault ([#65](https://github.com/jetomev/nog/issues/65)):** on 2026-10-29 the first mirror served an empty list for [extra]. nog made its plan from the other lists for two days and looked calm: every [extra] package (the kernel's security fix, the nvidia set) was invisible, so none could be held, and the real update broke on nvidia-utils.

**The fix:** right after nog fetches the package lists, it checks that every repository in pacman.conf has one with packages in it. If one is missing, empty or broken, `nog update` stops before planning, names the repository and its first mirror, and says nothing was changed and what to try. It stops before the "up to date" shortcut too, so an empty list can never read as "nothing to do". The manual says so, with a troubleshooting entry.

**What tonight can show:** the mirrors are healthy today, so §2 uses a look-only practice run (`scripts/dry-run-f29.sh`) that replays the 10-29 case on a throwaway copy of the lists: today's real pending list, [extra] left empty. It shows the old nog and the test copy side by side. Nothing is installed, removed or changed; sudo is refused by a stand-in.

## §1 · Claude, before handing over

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | green | **PASS** | run by Claude Wed 12/02/2026 9:53 AM on this branch: 332 passed, 0 failed, 6 ignored (327 at v2.1.3; +5 new) |
| 1.2 | An empty [extra] beside good core and multilib, in a test | [extra] named as empty; the others still read | **PASS** | `an_empty_extra_list_is_named_not_planned_around`; with the check switched off it FAILED |
| 1.3 | A list that never arrived, one with no package in it, one that is junk | each named: did not arrive / empty / broken | **PASS** | `a_missing_or_packageless_list_is_a_gap_too`; with the check switched off it FAILED |
| 1.4 | Full lists | no stop | **PASS** | `full_lists_leave_no_gap` |
| 1.5 | The mirror is read from the repository's own line or its mirror file, commented lines skipped | the first live mirror; none when it cannot be read, never a guess | **PASS** | `the_mirror_is_read_from_the_repos_own_server_or_include` |
| 1.6 | The stop's words | repository, mirror, "nothing was changed", what to try | **PASS** | `an_empty_list_stop_names_the_repo_and_the_mirror` |
| 1.7 | This desktop, today's healthy lists: the installed 2.1.3's plan beside the test copy's (`nog update --json`) | identical | **PASS** | 175 Ready / 126 Held from both, every row the same; only a 4-second clock gap |
| 1.8 | `scripts/dry-run-f29.sh` (the 10-29 case replayed) | old nog plans anyway; the test copy stops | **PASS** | old: 8 Ready, 49 Held, 244 it could not place, finished as fine; test copy: stopped, named [extra] and its mirror, no plan. Log `logs/dry-run-f29-20261202-095733.log` |
| 1.9 | Warning delta vs v2.1.3 | unchanged | **PASS** | 6 → 6 |
| 1.10 | `man --warnings -l nog.1` | no warnings | **PASS** | the new sentence and troubleshooting entry included |
| 1.11 | Nothing committed to main, nothing pushed | local branch only | **PASS** | branch `fix/f29-empty-repo-list` |

## §2 · Javier, this desktop — look only

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Nothing to paste back to anyone. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter: pressing Enter alone means yes and would start a real update.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Ask tonight's test copy of nog for its version | `~/Programs/nog/target/test-builds/nog-f29 --version` | one line: nog 2.1.3 (the number moves at release) | Pass | |
| 2.2 | Ask your usual nog for the update list; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes); note the two numbers on the "Total" line of the summary | `nog update` | a summary table ending in a "Total" line (Ready now, On hold) | Pass | |
| 2.3 | Ask the test copy for the same list, on today's healthy lists; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes) | `~/Programs/nog/target/test-builds/nog-f29 update` | the same two numbers on its "Total" line as 2.2, no red "Stopped", and at the end "Cancelled — nothing was installed." (off by a package or two? a download server moved between the two runs: mark Not sure) | Pass | |
| 2.4 | **The old fault:** run the practice that empties the [extra] list (one of the lists of packages Arch offers) on a throwaway copy, the way the bad mirror did on Thu 10/29/2026, and read the part marked "installed" | `~/Programs/test-copies/nog-f29/scripts/dry-run-f29.sh` | your usual nog still makes a plan, with a line "It made a plan anyway" and many packages it could not place | Pass | the practice changes nothing; it takes about a minute |
| 2.5 | On the same screen, read the part marked "test-copy" | (same screen as 2.4) | a red "Stopped: a package list came back empty" naming [extra] and its mirror, saying nothing was changed, and "It made no plan." | Pass | |
| 2.6 | Read the last line of that screen | (same screen as 2.4) | "OK: the test copy stops on the empty list and names it; nothing was planned or changed." | Pass | |

## §3 · Checks on the change and on this sheet

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 3.1 | The change: the change does what #65 asks, nothing more | stops on a missing or empty list, names the repository and mirror, plain words | | the issue's "optional" warn-when-a-repo-contributes-nothing is covered by the same stop |
| 3.2 | This sheet: every row in §2 is one plain step and one result | no commands or tech words in a row; a row about the old fault; nothing sends, pays or deletes | | |

## Handoff notes (Claude's, not for the rows)

- Test copy: `~/Programs/nog/target/test-builds/nog-f29`, built from the branch Wed 12/02/2026 9:55 AM, its own name beside `nog-f33` and `nog-f34`; none overwrites another. If it is missing, rebuild it from the branch and copy it there again.
- Javier marks each row himself and pastes nothing back. The rows carry the exact line to copy. The practice also logs to `logs/dry-run-f29-latest.log`.
- My own safe runs use a throwaway home folder with no record of when updates were first seen, so their counts differ from his; 2.2 and 2.3 compare his two nogs side by side instead of a fixed number.
- The Pass / Fail / Not sure column is read by `tally-matrix.py` once F-34's branch joins (it teaches the script those words).

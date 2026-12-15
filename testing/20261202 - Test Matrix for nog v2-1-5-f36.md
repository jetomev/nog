# Test Matrix for nog v2.1.5 — F-36 (issue #66; called F-35 when it was tested on 2026-12-04, renamed because 2.1.4 shipped another F-35, #72)

*Built Wed 12/02/2026 on the fix day, on the local branch `fix/f35-own-pacnew`. Nothing is pushed, released or on the AUR until Javier tests tonight. §1 is Claude's; §2 is Javier's; §3 is the checkers'. The roll-up is `tally-matrix.py`'s, never a hand count.*

**The fault ([#66](https://github.com/jetomev/nog/issues/66)):** when nog updates itself, pacman (the system's own package installer, which nog drives) keeps your own settings files and parks nog's new default beside them, as a file ending in `.pacnew`. That is correct, but nog said nothing. After nog 2.1.0 (Fri 10/23/2026) a new default tier list sat beside KognogOS's own for eight days, found by hand. The easy mistake, "use the new one", would have dropped the nvidia drivers out of nog's most careful tier. This desktop has one waiting right now: `/etc/nog/tier-pins.toml.pacnew`, dated Wed 11/11/2026.

**The fix:** after an update that went ahead, and in `nog status`, nog says in plain words that its new default is waiting beside yours, that yours is kept and in use, and for the tier list how many packages each one protects and how many only yours names. It says what to do: nothing, if yours is on purpose. A saved old copy (`.pacsave`) gets the same kind of note, the other way round.

## §1 · Claude, before handing over

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | green | **PASS** | run by Claude Wed 12/02/2026 10:11 AM on this branch: 330 passed, 0 failed, 6 ignored (327 at v2.1.3; +3 new) |
| 1.2 | A parked tier list in a test folder | named, "Yours is kept and still in use", both counts, how many only yours names, "nothing to do" | **PASS** | `the_parked_tier_list_is_named_counted_and_kept`; with the finder broken on purpose, 2 of the 3 new tests FAILED |
| 1.3 | A saved old copy, another settings file, a backup file, an empty folder | the saved copy reads the other way round; other files get no counts; a `.bak` file and no folder say nothing | **PASS** | `a_saved_copy_and_other_files_read_plainly_and_nothing_means_nothing` |
| 1.4 | This desktop, read only: `nog status` from the usual nog | no word about the parked file (the fault) | **PASS** | Wed 12/02/2026 10:12 AM: 0 lines mention it |
| 1.5 | This desktop, read only: `nog-f35 status` | the notice, naming `/etc/nog/tier-pins.toml.pacnew` | **PASS** | Wed 12/02/2026 10:12 AM: "Yours protects 169 packages (125 in Tier 1); the new default protects 16 (12 in Tier 1)"; "would stop protecting 153 packages only your list names" |
| 1.6 | After an update that goes ahead | the same notice at the end | **CANNOT TEST** | it needs a real update; never run on this desktop by Claude. Same code as `nog status` (one shared function); it shows after the next real update |
| 1.7 | Warning delta vs v2.1.3 | unchanged | **PASS** | 6 → 6 |
| 1.8 | Manual | a TROUBLESHOOTING entry under the notice's own title | **PASS** | `nog.1` |
| 1.9 | Nothing committed to main, nothing pushed | local branch only | **PASS** | branch `fix/f35-own-pacnew` |

## §2 · Javier

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Nothing to paste back to anyone. All three lines below only look; none asks a question or installs anything. The two summaries take about half a minute each while nog checks for updates.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Ask tonight's test copy of nog for its version | `~/Programs/nog/target/test-builds/nog-f35 --version` | one line: nog 2.1.3 (the number moves at release) | Pass | |
| 2.2 | **The old fault:** ask your usual nog for its summary of this computer | `nog status` | the summary ends ("Thank you for using nog!") with no section about new default settings waiting, though one has sat there since Wed 11/11/2026 | Pass | |
| 2.3 | Ask the test copy for the same summary | `~/Programs/nog/target/test-builds/nog-f35 status` | a section "nog's new default settings are waiting beside yours", saying yours is kept and still in use | Pass | |
| 2.4 | In that same section, read the counts | (same screen as 2.3) | "Yours protects 169 packages (125 in Tier 1); the new default protects 16 (12 in Tier 1)" | Pass | mark by the words, not the digits: the numbers move if either file changes before tonight |
| 2.5 | In that same section, read the last lines | (same screen as 2.3) | "Copying the new default over yours would stop protecting 153 packages only your list names", then "If yours is on purpose, there is nothing to do. To see the difference:" and a line starting "diff" that compares the two files | Pass | |

## §3 · Checks on the change and on this sheet

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 3.1 | The change: the change does what #66 asks, nothing more | says so in plain words; yours kept; what changed in one line (the counts); what to do: nothing if on purpose, how to compare if not; after an update and in `nog status`; only nog's own files | | the wider every-`.pacnew` report stays in `docs/v2-post-update-report.md` §4 |
| 3.2 | This sheet: every row in §2 is one plain step, its line to copy, one thing he sees | a row about the old fault; nothing sends, pays or deletes | | `nog status` only looks |

## Handoff notes (Claude's, not for the rows)

- Test copy: `~/Programs/nog/target/test-builds/nog-f35` (the build every line runs; the branch's files are in `~/Programs/test-copies/nog-f35`), built from the branch, the file dated Wed 12/02/2026 10:11 AM, its own name beside `nog-f28`, `nog-f29`, `nog-f33` and `nog-f34`; none overwrites another.
- `nog status` writes its usual one line to nog's own run log, as it always has; nothing else changes.
- Javier marks each row himself and pastes nothing back.
- Related: jetomev/KognogOS#17 (ship KognogOS's list in its own package, so nog's default and the distribution's list stop colliding). This fix makes the collision visible; #17 removes it.

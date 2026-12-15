# Test Matrix for nog v2.1.4 — F-28 (issue #64)

*Built Wed 12/02/2026 on the fix day, on the local branch `fix/f28-exact-dependency-hold`, whose files are in `~/Programs/test-copies/nog-f28`; its lines run the test build `~/Programs/nog/target/test-builds/nog-f28`, whatever branch the nog folder is on. Nothing is pushed, released or on the AUR until Javier tests tonight. §1 is Claude's; §2 is Javier's; §3 is the checkers'. The roll-up is `tally-matrix.py`'s, never a hand count.*

**The fault ([#64](https://github.com/jetomev/nog/issues/64)):** hypeForge's own Sway package, `sway-hypeforge`, needs Sway at exactly 1:1.12, on purpose (hypeForge D-128): a new Sway may only arrive with our rebuild. When a Sway 1:1.13 was offered in the test VM (Fri 10/30/2026), pacman refused, correctly, but nog said "you answered no, or it hit a problem shown above" and suggested `nog update`, which would hit the same wall. Nobody had answered no.

**The fix, two parts:**
- **`nog update`** gets a new hold rule: a package whose new version would break another installed package's exact-version need waits with that package. If the other package has an update of its own, both move together; if not, the row reads "blocked by sway-hypeforge", and a note under the tables says it in words: *"sway is held at 1:1.12 by sway-hypeforge, which needs exactly that version. This is on purpose: the new sway waits until sway-hypeforge is rebuilt for it."* Before, nog put such a package in Ready and pacman refused the whole update.
- **`nog install`**: when pacman refuses because of such a need, nog says the same plain words instead of "you answered no", and no longer suggests `nog update`. For a package file it uses the file's own version.

## §1 · Claude, before handing over

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | green | **PASS** | run by Claude Wed 12/02/2026 10:08 AM on this branch: 331 passed, 0 failed, 6 ignored (327 at v2.1.3; +4 new) |
| 1.2 | The Sway case in a test: sway 1:1.12 → 1:1.13 Ready, sway-hypeforge needs `sway=1:1.12` | sway waits, "blocked by sway-hypeforge"; the pin named | **PASS** | `a_new_sway_waits_for_the_package_that_pins_the_old_one`; with the rule unplugged it FAILED |
| 1.3 | A holder with its own update, held 4 days | sway waits with it and clears with it | **PASS** | `a_held_holder_lends_its_countdown`; with the rule unplugged it FAILED |
| 1.4 | Never a hold for: a rebuild of the pinned version (1:1.12-3), a `>=` range, a holder moving in the same run | nothing held | **PASS** | `a_rebuild_of_the_pinned_version_or_a_range_holds_nothing` (also: a pkgrel in the pin is exact; the epoch counts) |
| 1.5 | The words | "held at … by …, which needs exactly that version", "on purpose", what unblocks it; never "answered no" | **PASS** | `a_pin_reads_as_on_purpose_and_names_what_unblocks_it` |
| 1.6 | This desktop, read only: the installed 2.1.3's plan beside the test copy's (`nog update --json`) | identical | **PASS** | Wed 12/02/2026 10:15 AM, rerun with the test copy built 10:06 AM: 175 Ready / 126 Held from both, nothing moved between them; no exact-version hold exists here today |
| 1.7 | The VM replay, `scripts/vm-run-f28.sh` (old nog and new, against a fake Sway 1:1.13 beside the real sway-hypeforge) | old: sway in Ready, install says "answered no"; new: sway held, install says "held at 1:1.12 by sway-hypeforge" | **CANNOT TEST** | written, never run: Claude's safety check would not let it roll the test VM back to a snapshot without Javier's own yes. §2.5 to 2.8 are that run |
| 1.8 | Warning delta vs v2.1.3 | unchanged | **PASS** | 6 → 6 |
| 1.9 | Nothing committed to main, nothing pushed | local branch only | **PASS** | branch `fix/f28-exact-dependency-hold` |

## §2 · Javier

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Nothing to paste back to anyone. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter: pressing Enter alone means yes and would start a real update.

Rows 2.1 to 2.4 only look at this desktop. Rows 2.5 to 2.8 run in the test computer inside this one (the KognogOS test VM), never on this desktop: it is first saved as it is, then set back to Fri 10/30/2026 (when the fault was found), and put back as it was at the end. It takes about ten minutes, and it is the first time this practice runs, so if it stops early, mark those rows Not sure. If it stops early, the test VM may be left set back to Fri 10/30/2026: Claude puts it back from the saved point `f28-before`; nothing for you to do.

The screen of 2.5 has four parts: **U-old** and **U-new** are the update list from your usual nog and from the test copy; **I-old** and **I-new** are installing the new Sway from a file, with your usual nog and with the test copy.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Ask tonight's test copy of nog for its version | `~/Programs/nog/target/test-builds/nog-f28 --version` | one line: nog 2.1.3 (the number moves at release) | Pass | |
| 2.2 | Ask your usual nog for the update list; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes); note the two numbers on the "Total" line of the summary | `nog update` | a summary table ending in a "Total" line (Ready now, On hold) | Pass | |
| 2.3 | Ask the test copy for the same list; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes) | `~/Programs/nog/target/test-builds/nog-f28 update` | the same two numbers on its "Total" line as 2.2 (off by a package or two? a download server moved between the two runs: mark Not sure) | Pass | |
| 2.4 | At the end of the test copy's screen, after your **n** | (same screen as 2.3) | "Cancelled — nothing was installed." then "Thank you for using nog!" | Pass | |
| 2.5 | **The old fault:** run the practice in the test VM, then read the part marked "I-old" | `~/Programs/test-copies/nog-f28/scripts/vm-run-f28.sh` | your usual nog says "you answered no, or it hit a problem shown above" about Sway | Pass | the fault from Fri 10/30/2026 |
| 2.6 | On the same screen, read the part marked "I-new" | (same screen as 2.5) | "sway is held at 1:1.12 by sway-hypeforge, which needs exactly that version", "This is on purpose", and no "answered no" | Pass | |
| 2.7 | On the same screen, read the parts marked "U-old" and "U-new" | (same screen as 2.5) | U-old: "sway: Ready now"; U-new: "sway: On hold, blocked by sway-hypeforge" (the same words as the summary's "Ready now" and "On hold") | Pass | |
| 2.8 | Read the last lines of that screen | (same screen as 2.5) | "sway 1:1.12…" (Sway unchanged) and "restored" (the test VM put back as it was) | Pass | |

## §3 · Checks on the change and on this sheet

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 3.1 | The change: the change does what #64 asks, nothing more | plain words naming the package, the version, the holder, on purpose, what unblocks it; in `nog install` and in `nog update` | | |
| 3.2 | This sheet: every row in §2 is one plain step, its line to copy, one thing he sees | a row about the old fault; nothing sends, pays or deletes | | the VM practice changes only the test VM and puts it back |

## Handoff notes (Claude's, not for the rows)

- Test copy: `~/Programs/nog/target/test-builds/nog-f28`, built from the branch Wed 12/02/2026 10:06 AM, its own name beside `nog-f29`, `nog-f33` and `nog-f34`; none overwrites another. If it is missing, rebuild it from the branch and copy it there again.
- `scripts/vm-run-f28.sh` keeps the VM's current state as the snapshot `f28-before`, reverts to `sway-opt-tested` (sway-hypeforge installed, 2026-10-30), builds a fake `sway 1:1.13`, offers it as a file and from a local package source listed first, runs the old nog (copied from `/usr/bin/nog`) and the test copy, then reverts to `f28-before`. It logs to `logs/vm-run-f28-latest.log`. Javier may instead tell Claude to run it.
- Javier marks each row himself and pastes nothing back.
- The Pass / Fail / Not sure column is read by `tally-matrix.py` once F-34's branch joins.
- When joined with F-33: both add a note after the tables (F-33 "Held by a package nothing uses", F-28 "Held on purpose by another package"); a blocker that is an exact pin is used by its holder, so F-33's unused check never names it.

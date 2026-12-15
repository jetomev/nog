# Test Matrix for nog v2.1.4 — F-34 (issue #71)

*Built Wed 12/02/2026 on the fix day, on the local branch `fix/f34-coupling-names`. Nothing is pushed, released or on the AUR until Javier tests tonight. §1 is Claude's; §2 is Javier's, on this desktop, only looking (every question answered **n**); §3 is the checkers'. The roll-up is `tally-matrix.py`'s, never a hand count.*

**The fault ([#71](https://github.com/jetomev/nog/issues/71)):** on Fri 11/27/2026 a promote run (`--promote linux-zen,linux-zen-headers,flatpak`) printed "coupling did not converge after 16 passes" and named no packages.

**The cause, found:** when you promote a package, nog brings its partners along. It also brought a partner that was waiting *because of another partner* — and the next pass sent that one straight back. Pulled in, sent back, pulled in again, until the 16-pass limit. The same door let promote bring along a package you had **locked**, kept back, or that needs your sign-off, which the manual already promised never happens (`nog.1`, under `nog lock`).

**The fix:** promote now brings along only partners that are waiting out time (the tier's days, the safety wait, newer builds arriving). Any other partner stays held, and the promoted package waits with it, saying who it waits for. Each package can now move at most once each way, so the plan always settles; the limit grows with the number of updates instead of a flat 16. If it ever gives up anyway, the warning now names the packages that kept moving.

## §1 · Claude, before handing over

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | green | **PASS** | run by Claude Wed 12/02/2026 9:58 AM on this branch: 331 passed, 0 failed, 6 ignored (327 at v2.1.3; +4 new) |
| 1.2 | The new tests fail with the old behaviour put back | the two fault tests red | **PASS** | with promote allowed to pull any partner: "the promote trade that never settled" and "never pulls a locked or sign-off partner" both FAILED; restored, all green |
| 1.3 | Warning delta vs v2.1.3 | unchanged | **PASS** | 6 → 6 |
| 1.4 | Only the coupling loop changed | one file, one area | **PASS** | `src/commands/mod.rs`: the loop moved into `settle_coupling`, the `pullable` check, the warning's names, 4 tests |
| 1.5 | Nothing committed to main, nothing pushed | local branch only | **PASS** | branch `fix/f34-coupling-names` |
| 1.6 | Steps 2.2 to 2.6 run by Claude first, the safe way (no answered, sudo refused, a throwaway home folder) | what §2 says you will see | **PASS** | Wed 12/02/2026 9:58 AM: no "did not converge" line; the locked packages under Held as "locked by you"; plasma-login-manager "coupled to kwin"; ended "Cancelled — nothing was installed." and the thank-you |

## §2 · Javier, this desktop — look only

How it goes: copy the line into your terminal, press Enter, look, and mark the row yourself: **Pass**, **Fail** or **Not sure**. Nothing to paste back to anyone. When nog asks **"Begin the handoff? [Y/n]"**, type **n** and press Enter: pressing Enter alone means yes and would start a real update.

| # | Step | Line to copy | You should see | Pass / Fail / Not sure | Notes |
|---|---|---|---|---|---|
| 2.1 | Ask tonight's test copy of nog for its version | `~/Programs/nog/target/test-builds/nog-f34 --version` | one line: nog 2.1.3 (the number moves at release) | Pass | |
| 2.2 | **The old fault:** ask for the update list, moving forward the same three as on Fri 11/27/2026 (the zen kernel, its headers, flatpak); at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes) | `~/Programs/nog/target/test-builds/nog-f34 update --promote linux-zen,linux-zen-headers,flatpak` | no line saying "coupling did not converge" anywhere above the list (that line meant nog went round in circles trying to keep packages that belong together in step, and gave up without naming them) | Pass | |
| 2.3 | In that same list, find the packages you locked after the Fri 11/27/2026 rollback | (same screen) | 8 of them under **Held**, each saying "locked by you": linux-zen, linux-zen-headers, linux-lts, linux-lts-headers, nvidia-open-dkms, nvidia-utils, lib32-nvidia-utils, opencl-nvidia; none of them under **Ready** | Pass | Claude saw these 8 on this desktop Wed 12/02/2026 10:10 AM |
| 2.4 | In that same list, find a package that waits for a partner | (same screen) | it says "coupled to" and names the partner (this morning: plasma-login-manager, coupled to kwin) | Pass | if no package waits for a partner tonight, mark Not sure |
| 2.5 | At the end of that same screen, after your **n** | (same screen) | "Cancelled — nothing was installed." then "Thank you for using nog!" | Pass | |
| 2.6 | Ask for the plain update list, no moving forward; at the question "Begin the handoff? [Y/n]" type **n**, then Enter (Enter alone means yes) | `~/Programs/nog/target/test-builds/nog-f34 update` | the usual list, no "did not converge" line, and again "Cancelled — nothing was installed." | Pass | |

## §3 · Checks on the change and on this sheet

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 3.1 | The change: the change does what #71 asks, nothing more | names when it gives up; a two-rule test; the cause fixed with a negative test | | |
| 3.2 | This sheet: every row in §2 is one plain step and one result | no commands or tech words in a row; a row showing the old fault gone; nothing sends, pays or deletes | | |

## Handoff notes (Claude's, not for the rows)

- Test copy: `~/Programs/nog/target/test-builds/nog-f34` (the build every line runs; the branch's files are in `~/Programs/test-copies/nog-f34`), rebuilt from the branch, the file dated Wed 12/02/2026 9:59 AM, its own name beside `nog-f29` and `nog-f33`; none overwrites another. If it is missing, rebuild it from the branch and copy it there again.
- Javier marks each row himself and pastes nothing back. The rows carry the exact line to copy.
- The Pass / Fail / Not sure column is read by `tally-matrix.py` (this branch adds those words).

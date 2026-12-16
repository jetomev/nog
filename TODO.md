# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.5 released 15 Dec 2026 (tag signed, GitHub Latest, AUR 2.1.5-1). 2 open issues: #73 #74, the plan for 2.1.6.

---

## 2026-12-15 · Two findings from the 12-12 update on the desktop (both already in 2.1.4, not new in 2.1.5)
- [ ] **F-37 #73: a package built against a newer library than the one installed goes in without it** — on 12-12 `kwidgetsaddons 6.32.0-2` (built 12-11 with qt6-base 6.12.1-1) went in while qt6-base stayed at 6.12.0-3: the run named its packages and qt6-base was not among them, so nog marked it "kept back by you". KDE programs stopped starting: `QMenu::resizeEvent` exists in Qt 6.12.1 and not in 6.12.0, with the same version tag (`Qt_6`) and the same soname, and the package declares plain `qt6-base`. nog reads library names only (`elf.rs`). Idea to test: a Ready package that links a library whose update is held, and was built after that update's first new build, waits with it or pulls it in; replay it over real runs first, to see how many needless waits it makes. **Second case, 12-08, from a plain `nog update`:** nodejs 26.14.0-2 (built 27 minutes after simdjson 5.4.1) went in while simdjson was held, and `node` stopped starting until `nog update simdjson` on 12-16. **First in 2.1.6** (Javier, 2026-12-16)
- [ ] **F-38 #74: a promoted package that was already Ready can go back on hold without a word** — the promote step marks only packages it takes out of Held (and Unknown), so one that is already Ready by date (qt6-base, "waiting since Oct 24") does not pull its partners in; the coupling rules put it back on hold. With `--json --promote <the Qt set>` that gave an empty Ready list. Fix: mark Ready ones as promoted too, and say which promoted package went back on hold and why. Cause read in the code, not replayed yet

## 2026-12-08 · after v2.1.4
- [ ] **Matrix 2.4 (deferred)** (`testing/20261208 - Test Matrix for nog v2-1-4.md`): on the next update with an AUR package Ready, the question sits under its table. Then 2.3/2.5 and the tally
- [ ] **kognogos-dev → 2.1.5** (it ran 2.1.3 on 12-14): IT Manager's room does it with Javier (his word, 12-15); nothing to do here

## Later · 1.x (after KognogOS 1.0)
- [ ] **`nog lock` by version** (Javier, 2026-10-23): lock a package at the version it has, so a new one waits; today `nog lock` is by name only

## Still to see on real data (no action until it happens)
- [ ] The library scan firing (1.5.0 matrix 2.7), the reboot log (4.10), the #14 prompt line (3.1)
- [ ] paru's "nothing to update" answer, and an AUR update handed to paru

---

*Dropped from the list on 13 Dec 2026 (the story stays in `docs/DONE-2026-12.md`): the 3 Oct "to watch" on linux-lts/mkinitcpio (past due, never written up), the 14 Nov damage check (date gone by, not recorded), F-20 #56 (shipped in 2.1.0), the v2.0.0 release steps and #7 (released 16 Oct), nogForge 1.5.0 (nogForge's own list).*

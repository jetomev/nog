# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.5 released 15 Dec 2026 (tag signed, GitHub Latest, AUR 2.1.5-1). **v2.1.6 in testing** (#73, #74, #75): built and tested here (2.1.6rc2, 19 of 19 checks pass); next the tag, GitHub Release, the locally built package, the AUR.

---

## 2026-12-16 · v2.1.6: F-37 #73, F-38 #74 and F-39 #75 (fixed, in testing)
- [x] **The test list** (`testing/20261216 - Test Matrix for nog v2-1-6.md`): 19 of 19 pass on 12-16, the last rows on 2.1.6rc2
- [ ] **Then the release:** signed tag, GitHub Release, AUR recipe built and installed here, AUR push on the maintainer's pass, close #73, #74 and #75 with the story, the kognogos.org card
- [ ] **nogForge may use two things** (its own room decides): the new `promoted` field, and that one promote can bring many partners (78 others at the median on 12-16)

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

# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.6 released on GitHub 16 Dec 2026 (tag signed, GitHub Latest; #73, #74, #75 closed). Installed here from the AUR recipe and pushed to the AUR (2.1.6-1) the same night; the kognogos.org card says what changed.

---

## 2026-12-21 · .NET 11 broke a run (Javier, promoting Claude in nogForge)
- [ ] **F-41** [#76](https://github.com/jetomev/nog/issues/76): `dotnet-runtime` 11 dropped the name `dotnet-runtime-10.0` that `pinta` needs, and pacman refused the whole run. **Fixed in the code 2026-12-25** (`src/arrivals.rs`), not released: the new package comes in during the same step, or the update waits and says why. Tested: 382 tests; replay of 26 past updates (only 12-21 caught); test VM (`scripts/vm-run-f41.sh`, 2.1.6 refused, the new build went through); desktop dry run (`scripts/dry-run-f41.sh`, plan unchanged).
  - [x] v2.1.7: version bump, matrix (`testing/20261225 - Test Matrix for nog v2-1-7.md`, §1 and §2 pass), test package `dist-rc/nog-2.1.7rc1-1-x86_64.pkg.tar.zst`
  - [ ] **Waiting for Javier:** run a normal `nog update` with the 2.1.7 test version (installed 12-25, matrix 3.1 and 3.2 pass); how did it do? Row 3.3 (nog-03)
  - [ ] After his pass: README (roadmap, changelog, coupling list, error section, JSON row, project tree), tag and GitHub release, close #76, then the AUR recipe, his install of it, the AUR, kognogos.org
  - [ ] The VM snapshot `nog-217-before` stays until the release, then goes
  - [ ] Known gap: packages that come in are in the run's `.log`, not in the CSV history
  - [ ] nogForge could show `arrivals` from `nog update --json` (its own room decides)

## 2026-12-20 · Godot's export templates (from Cyberbrawling)
- [ ] **F-40** (issue not filed yet): `godot` (extra) and `godot-export-templates-linux` (chaotic-aur) are not tied, so their holds can split and a Godot update lands without its templates. Fix shape: a coupling rule for declared version-locked pairs. The template folder Godot does not read is KognogOS's part, not nog's. Draft: `testing/F-40-issue-draft.md`
  - [ ] **Waiting for Javier:** can the draft be posted as issue F-40 on nog's public GitHub, as written? (nog-02)

## 2026-12-16 · v2.1.6: released (GitHub + AUR)
- [x] **A full real update with the final build** (Javier, Desk nog-01, answered 12-24: "We did already, and went through some improvements"): glibc + lib32-glibc landed in the plain `nog update` of 12-20 14:13 (exit 0), which also built one AUR package, cliamp; 12-21 pacman refused a `--promote claude-desktop` run on .NET 11, which became F-41 #76 (fixed by hand); 12-22 02:18 the same promote went through (exit 0, 122 packages plus one snap): claude-desktop was held 4 days with mesa, and the promote brought its partners along early, on purpose. Moves to DONE at the next wrap.
- [ ] **nogForge may use two things** (its own room decides): the new `promoted` field, and that one promote can bring many partners (78 others at the median on 12-16)

## 2026-12-08 · after v2.1.4
- [ ] **Matrix 2.4 (deferred)** (`testing/20261208 - Test Matrix for nog v2-1-4.md`): on the next update with an AUR package Ready, the question sits under its table. Then 2.3/2.5 and the tally. Seen on 12-20 14:13 (cliamp, built by yay): in the log the question sits right under its package table. Row still to be filled in
- [ ] **kognogos-dev → 2.1.5** (it ran 2.1.3 on 12-14): IT Manager's room does it with Javier (his word, 12-15); nothing to do here

## Later · 1.x (after KognogOS 1.0)
- [ ] **`nog lock` by version** (Javier, 2026-10-23): lock a package at the version it has, so a new one waits; today `nog lock` is by name only

## Still to see on real data (no action until it happens)
- [ ] The library scan firing (1.5.0 matrix 2.7), the reboot log (4.10), the #14 prompt line (3.1)
- [ ] paru's "nothing to update" answer, and an AUR update handed to paru

---

*Dropped from the list on 13 Dec 2026 (the story stays in `docs/DONE-2026-12.md`): the 3 Oct "to watch" on linux-lts/mkinitcpio (past due, never written up), the 14 Nov damage check (date gone by, not recorded), F-20 #56 (shipped in 2.1.0), the v2.0.0 release steps and #7 (released 16 Oct), nogForge 1.5.0 (nogForge's own list).*

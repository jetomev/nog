# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.6 released on GitHub 16 Dec 2026 (tag signed, GitHub Latest; #73, #74, #75 closed). Installed here from the AUR recipe and pushed to the AUR (2.1.6-1) the same night; the kognogos.org card says what changed.

---

## Waiting for Javier
*In this order. The details are in the dated sections below.*
- [ ] **Install the second test package of 2.1.7 and run a plain `nog update`.** It has the F-42 fix (the driver that clashed with the X server). `nog install ~/Programs/nog/dist-rc/nog-2.1.7rc2-1-x86_64.pkg.tar.zst`, then `nog update`, no `--keep` needed. Matrix rows 3.4 to 3.6
- [ ] **Then: may 2.1.7 go out on GitHub?** (README, signed tag, release, close #76 and #77.) Not asked yet, nothing is public as a release. Needed: his yes, and his key's password for the signing. My pick: yes, once the update above went well with rc2
- [ ] **Then: install the final package, and a separate yes for the AUR and the kognogos.org card.** The AUR always comes last, after his own install
- [ ] **May the Godot draft be posted as issue F-40 on nog's public GitHub, as written?** (`testing/F-40-issue-draft.md`.) It says Godot and its export templates can update on different days, which breaks exporting a game. It can be answered any time, it does not wait for 2.1.7. Needed: yes, or what to change. My pick: yes (nog-02)

## 2026-12-26 · a new driver clashed with the held X server (Javier, promoting Claude)
- [ ] **F-42** [#77](https://github.com/jetomev/nog/issues/77): `xf86-input-libinput` 1.5.0-3 was Ready while `xorg-server` 26.1.0-4 was Held. The new driver declares `Conflicts: X-ABI-XINPUT_VERSION<26`, the installed server provides `X-ABI-XINPUT_VERSION=24.4`, so pacman refused the whole run (12-25 23:28, status 1). nog's coupling rules do not compare a Ready package's conflicts with what stays installed. **Fixed in the code 2026-12-26** (`src/conflicts.rs`, `d8598b2`), not released: the driver waits with the server and nog says why. Tested: 393 tests; replay of 28 past updates (only 12-25 caught); test VM (`scripts/vm-run-f42.sh`, 2.1.6 refused, the new build went through); desktop dry run. Until rc2 is installed: `--keep xf86-input-libinput`
  - [ ] Also seen: `nog update claude-desktop --promote claude-desktop` holds Claude as `blocked by mesa`, and naming mesa, lib32-mesa, brave-bin and teams-for-linux too still leaves all five held. Without names the same promote works. Cause not looked into
  - [ ] Known gap: a brand-new package pulled in as a dependency, which conflicts with something that stays, is not checked
  - [ ] Seen in the test VM: the version-family rule (three or more packages making the same version step wait together) tied a stand-in to `flac`, only because both went 1.5.0 → 1.5.0. It costs a needless wait, never a broken update. Worth a look: should a rebuild of the same version count as a family?

## 2026-12-21 · .NET 11 broke a run (Javier, promoting Claude in nogForge)
- [ ] **F-41** [#76](https://github.com/jetomev/nog/issues/76): `dotnet-runtime` 11 dropped the name `dotnet-runtime-10.0` that `pinta` needs, and pacman refused the whole run. **Fixed in the code 2026-12-25** (`src/arrivals.rs`), not released: the new package comes in during the same step, or the update waits and says why. Tested: 382 tests; replay of 26 past updates (only 12-21 caught); test VM (`scripts/vm-run-f41.sh`, 2.1.6 refused, the new build went through); desktop dry run (`scripts/dry-run-f41.sh`, plan unchanged).
  - [x] v2.1.7: version bump, matrix (`testing/20261225 - Test Matrix for nog v2-1-7.md`, §1 and §2 pass), test package `dist-rc/nog-2.1.7rc1-1-x86_64.pkg.tar.zst`
  - [x] His real update with the test version, row 3.3: done 12-26 19:26, status 0, with the F-42 driver kept back (the first try, 12-25, was refused by pacman); rows 3.1 and 3.2 pass
  - [ ] After his pass: README (roadmap, changelog, coupling list, error section, JSON row, project tree), tag and GitHub release, close #76 and #77, then the AUR recipe, his install of it, the AUR, kognogos.org
  - [ ] The VM snapshot `nog-217-before` stays until the release, then goes
  - [ ] Known gap: packages that come in are in the run's `.log`, not in the CSV history
  - [ ] nogForge could show `arrivals` from `nog update --json` (its own room decides)

## 2026-12-20 · Godot's export templates (from Cyberbrawling)
- [ ] **F-40** (issue not filed yet): `godot` (extra) and `godot-export-templates-linux` (chaotic-aur) are not tied, so their holds can split and a Godot update lands without its templates. Fix shape: a coupling rule for declared version-locked pairs. The template folder Godot does not read is KognogOS's part, not nog's. Draft: `testing/F-40-issue-draft.md`
  - [ ] Post the issue on his yes (see Waiting for Javier), then the rule itself

## 2026-12-16 · after v2.1.6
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

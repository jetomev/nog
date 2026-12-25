# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.6 released on GitHub 16 Dec 2026 (tag signed, GitHub Latest; #73, #74, #75 closed). Installed here from the AUR recipe and pushed to the AUR (2.1.6-1) the same night; the kognogos.org card says what changed.

---

## 2026-12-21 · .NET 11 broke a run (Javier, promoting Claude in nogForge)
- [ ] **F-41** [#76](https://github.com/jetomev/nog/issues/76): nog marked `dotnet-runtime` 10 → 11 Ready, but the new version drops the provide `dotnet-runtime-10.0` that `pinta` (installed, no update) depends on; Arch moved .NET 10 to a new package `dotnet-runtime-10.0`. pacman refused the whole run on 2026-12-21 ("breaks dependency 'dotnet-runtime-10.0' required by pinta"). The coupling rules only follow sonames (#13, F-31), not plain named provides. Fixed by hand: `nog install dotnet-runtime-10.0 dotnet-runtime dotnet-host` (one step; installing the 10.0 package alone fails, because the installed dotnet-runtime 10 provides that very name and pacman calls them in conflict). Fix shape: a Ready package that drops a provide an installed package needs, with no installed or pending provider left, must not go in alone: name the package that brings it back (`install dotnet-runtime-10.0`), or hold it with that reason. Log: `~/.local/share/nog/logs/20261221-175146 update brave-bin …log`. Draft: `testing/F-41-issue-draft.md`.

## 2026-12-20 · Godot's export templates (from Cyberbrawling)
- [ ] **F-40** (issue not filed yet): `godot` (extra) and `godot-export-templates-linux` (chaotic-aur) are not tied, so their holds can split and a Godot update lands without its templates. Fix shape: a coupling rule for declared version-locked pairs. The template folder Godot does not read is KognogOS's part, not nog's. Draft: `testing/F-40-issue-draft.md` · on the Home Desk: nog-02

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

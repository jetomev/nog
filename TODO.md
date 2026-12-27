# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.7 released on GitHub 26 Dec 2026 (tag signed, GitHub Latest; #76, #77 closed). The AUR still has 2.1.6-1: the final 2.1.7 package is built here and waits for Javier's install.

---

## Waiting for Javier
*In this order. The details are in the dated sections below.*
- [ ] **Install the final 2.1.7 package here**, built from the published files: `nog install ~/Programs/aur-nog/build-217/nog-2.1.7-1-x86_64.pkg.tar.zst`, then `nog --version` says `nog 2.1.7`. Handed over 12-26
- [ ] **Then a separate yes for the AUR push and the kognogos.org card.** The AUR recipe is committed in its folder, not pushed. The AUR always comes last, after his own install
- [ ] **May the Godot draft be posted as issue F-40 on nog's public GitHub, as written?** (`testing/F-40-issue-draft.md`.) It says Godot and its export templates can update on different days, which breaks exporting a game. It can be answered any time, it does not wait for 2.1.7. Needed: yes, or what to change. My pick: yes (nog-02)

## 2026-12-26 · after v2.1.7
- [ ] **A real update with the final build**: the last one that installed packages ran on rc1. `xf86-input-libinput` and `xorg-server` going in together (F-42 #77) has only been seen in the test VM, with stand-in packages
- [ ] **Naming packages with promote**: `nog update claude-desktop --promote claude-desktop` holds Claude as `blocked by mesa`, and naming mesa, lib32-mesa, brave-bin and teams-for-linux too still leaves all five held. Without names the same promote works. Cause not looked into
- [ ] **Known gap (F-42)**: a brand-new package pulled in as a dependency, which conflicts with something that stays, is not checked
- [ ] **The version-family rule** (three or more packages making the same version step wait together) tied a stand-in to `flac` in the test VM, only because both went 1.5.0 → 1.5.0. It costs a needless wait, never a broken update. Should a rebuild of the same version count as a family?
- [ ] **Known gap (F-41)**: packages that come in are in the run's `.log`, not in the CSV history
- [ ] **nogForge could show `arrivals`** from `nog update --json` (its own room decides)
- [ ] The VM snapshot `nog-217-before` stays until the final package passes, then goes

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

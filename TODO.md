# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.4 released 8 Dec 2026 (tag signed, GitHub Latest, AUR 2.1.4-1). 5 open issues: #64 #65 #66 #70 #71.

---

## 2026-12-13 · Room review (Optimization room; Javier: "Do everything that is needed, don't hold it for me")
- [ ] Rooms agreement: replace the `rooms-workflow` memory copy with the line `@~/Programs/project-rooms/WORKFLOW.md` in CLAUDE.md. Needs Javier's own yes in this room (a CLAUDE.md change is not made on a relayed word)
- [ ] Push the room-review commits to GitHub (CI's first run shows on the Actions tab)
- [ ] Janitor: `scripts/janitor.sh --apply` (the 12-13 list run showed 415 MB: 3 old build folders, 27 old packages, 15 old RCs; Claude's own run was stopped by the permission check, so it is Javier's)
- [ ] CLAUDE.md test count: 329 → 334 passing (+5 `tests/doc_agreement.rs`), with the import line above
- [ ] Old memory note `nog-next-session.md` (stale; TODO.md is the plan now): remove it (mindForge's memory guard refused a shell move)

## 2026-12-13 · Found while cleaning: fix branches already exist for 4 open issues
- [ ] `~/Programs/test-copies/nog-f28`, `-f29`, `-f33`, `-f34` (and `-f35`, shipped in 2.1.4 another way) hold branches `fix/f28-…`, `fix/f29-…`, `fix/f33-…`, `fix/f34-…` from 2026-12-04, none merged into main; `nog-joined` (`try/joined`) has 1 uncommitted change. Read each before starting D-340 from scratch

## 2026-12-12 · Leftovers from the Chief of Staff (sorted in the homelab notes)
- [ ] **D-340: fix every open issue** — F-28 #64, F-29 #65, #66, F-33 #70, F-34 #71 (each has its own line below)
- [ ] **#66 (with KognogOS#17): say so after an update when nog parked a new default of its own settings (`.pacnew`)** — the desktop still holds `/etc/nog/tier-pins.toml.pacnew`; merging it would drop the nvidia set out of Tier 1. KognogOS#17 (ship KognogOS's tier list in a package) is the other half and lives in KognogOS's room
- [ ] **F-29 #65: a mirror serving an empty `extra.db` made nog plan from half the package lists, silently** — refuse to plan, or say so, when a sync database is empty or much smaller than expected

## 2026-12-08 · after v2.1.4
- [ ] **nog's queue row** still says v2.1.3 (mindForge rot R8); newest tag is v2.1.4. One-line edit, needs Javier's yes
- [ ] **Matrix 2.4 (deferred)** (`testing/20261208 - Test Matrix for nog v2-1-4.md`): on the next update with an AUR package Ready, the question sits under its table. Then 2.3/2.5 and the tally
- [ ] **kognogos-dev → 2.1.4** (whether its 2.1.3 install before 11-14 happened is unknown) — Javier: `ssh -t kognogos-dev nog install nog`, then `ssh kognogos-dev nog --version`

## Found 2026-11-27 — Javier's desktop update (`--promote linux-zen,linux-zen-headers,flatpak`, 20:11)
- [ ] **F-34 #71**: "coupling did not converge after 16 passes; proceeding with the current plan" on a promote run with a long chain (openssl 4 promoted with linux-zen-headers, then qt5-base, python, linux-lts…, while Plasma 6.8.3 stayed coupled). Over-holding, so no damage. Not reproduced; run log kept until ~12-27. Fix: the give-up message names the packages that changed bucket in the last passes, plus a two-rule oscillation test, then the rule itself

## Found 2026-11-11 — Javier's 2.1.2 run
- [ ] **F-33 #70**: say when a `blocked by` package is an orphan nothing uses, with the way out (litehtml0.9 held gumbo-parser 38 days)

## Found 2026-10-30 — hypeForge's Sway package
- [ ] **F-28 #64: a package held by another package's exact dependency reads as "you answered no, or it hit a problem"** — `sway-hypeforge` pins `sway=1:1.12` on purpose (hypeForge D-128); nog should say Sway is held by it until the rebuild, in `install`, `update` and unattended updates

## At the next release
- [ ] **The AUR description** (Javier, 2026-10-09): the AUR `pkgdesc` (and `.SRCINFO`) gets the same "where it runs" words as the README, GitHub About and kognogos.org — distribution · desktop · plain text console. Not pushed on its own: AUR pushes stay one per proven version

## Later · 1.x (after KognogOS 1.0)
- [ ] **`nog lock` by version** (Javier, 2026-10-23): lock a package at the version it has, so a new one waits; today `nog lock` is by name only

## Still to see on real data (no action until it happens)
- [ ] The library scan firing (1.5.0 matrix 2.7), the reboot log (4.10), the #14 prompt line (3.1)
- [ ] paru's "nothing to update" answer, and an AUR update handed to paru

---

*Dropped from the list on 13 Dec 2026 (the story stays in `docs/DONE-2026-12.md`): the 3 Oct "to watch" on linux-lts/mkinitcpio (past due, never written up), the 14 Nov damage check (date gone by, not recorded), F-20 #56 (shipped in 2.1.0), the v2.0.0 release steps and #7 (released 16 Oct), nogForge 1.5.0 (nogForge's own list).*

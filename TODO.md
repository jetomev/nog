# nog — open work

nog is the package updater for KognogOS. It holds new packages back for a waiting period set by their tier, so a bad update has time to be noticed before it reaches this computer.

**Open items only, newest first, kept under 80 lines.** At each wrap, finished items move to `docs/DONE-YYYY-MM.md` (everything up to 13 Dec 2026 is in `docs/DONE-2026-12.md`). The full story behind each item is in its GitHub issue.

**Where nog stands:** v2.1.4 released 8 Dec 2026 (tag signed, GitHub Latest, AUR 2.1.4-1). 5 open issues: #64 #65 #66 #70 #71.

---

## 2026-12-14 · The five fixes already exist (next piece of work)
- [ ] **One release with the five fixes for #64 #65 #66 #70 #71** — combined 2026-12-14 on the local branch `try/five-fixes` (not pushed; built from main, replaces the old `try/joined`). Two merges needed hand work (#64 with #70/#71, #70 with #71): both sides kept, #64's pin notes moved inside the F-34 coupling block. Checked on the desktop, nothing applied: 349 tests + 5 version checks pass, warnings 6, manual clean, no build path; the plan equals installed 2.1.4's (18 Ready / 187 Held, same names and links); the empty-[extra] replay stops and names it. Not seen yet: #64, #70, #71 on a live case (none on this desktop today); the merged build not yet in the VM nor in Javier's hands. Next: version bump + RC per the `nog-release` skill
- [ ] **F-35 names two things**: the branch for #66 and the shipped fix #72. Give #66 the next free number before it merges

## 2026-12-12 · Leftovers from the Chief of Staff (sorted in the homelab notes)
- [ ] **D-340: fix every open issue** — F-28 #64, F-29 #65, #66, F-33 #70, F-34 #71 (each has its own line below)
- [ ] **#66 (with KognogOS#17): say so after an update when nog parked a new default of its own settings (`.pacnew`)** — the desktop's parked copy is gone (checked 12-14; the pins still hold the nvidia set). Merging such a copy would drop the nvidia set out of Tier 1. KognogOS#17 (ship KognogOS's tier list in a package) is the other half and lives in KognogOS's room
- [ ] **F-29 #65: a mirror serving an empty `extra.db` made nog plan from half the package lists, silently** — refuse to plan, or say so, when a sync database is empty or much smaller than expected

## 2026-12-08 · after v2.1.4
- [ ] **Matrix 2.4 (deferred)** (`testing/20261208 - Test Matrix for nog v2-1-4.md`): on the next update with an AUR package Ready, the question sits under its table. Then 2.3/2.5 and the tally
- [ ] **kognogos-dev → 2.1.4** (it runs 2.1.3, checked 12-14) — Javier: `ssh -t kognogos-dev nog install nog`, then `ssh kognogos-dev nog --version`

## Found 2026-11-27 — Javier's desktop update (`--promote linux-zen,linux-zen-headers,flatpak`, 20:11)
- [ ] **F-34 #71**: "coupling did not converge after 16 passes; proceeding with the current plan" on a promote run with a long chain (openssl 4 promoted with linux-zen-headers, then qt5-base, python, linux-lts…, while Plasma 6.8.3 stayed coupled). Over-holding, so no damage. Not reproduced; run log kept until ~12-27. Fix: the give-up message names the packages that changed bucket in the last passes, plus a two-rule oscillation test, then the rule itself

## Found 2026-11-11 — Javier's 2.1.2 run
- [ ] **F-33 #70**: say when a `blocked by` package is an orphan nothing uses, with the way out (litehtml0.9 held gumbo-parser 38 days)

## Found 2026-10-30 — hypeForge's Sway package
- [ ] **F-28 #64: a package held by another package's exact dependency reads as "you answered no, or it hit a problem"** — `sway-hypeforge` pins `sway=1:1.12` on purpose (hypeForge D-128); nog should say Sway is held by it until the rebuild, in `install`, `update` and unattended updates

## Later · 1.x (after KognogOS 1.0)
- [ ] **`nog lock` by version** (Javier, 2026-10-23): lock a package at the version it has, so a new one waits; today `nog lock` is by name only

## Still to see on real data (no action until it happens)
- [ ] The library scan firing (1.5.0 matrix 2.7), the reboot log (4.10), the #14 prompt line (3.1)
- [ ] paru's "nothing to update" answer, and an AUR update handed to paru

---

*Dropped from the list on 13 Dec 2026 (the story stays in `docs/DONE-2026-12.md`): the 3 Oct "to watch" on linux-lts/mkinitcpio (past due, never written up), the 14 Nov damage check (date gone by, not recorded), F-20 #56 (shipped in 2.1.0), the v2.0.0 release steps and #7 (released 16 Oct), nogForge 1.5.0 (nogForge's own list).*

# Test Matrix for nog v2.1.4

*2026-12-08. One fix: F-35 [#72](https://github.com/jetomev/nog/issues/72), the AUR step's `Proceed with installation?` in the middle of its package table. Roll up with `python3 testing/tally-matrix.py "<this file>"`.*

## §1 · Baseline (Claude, on the desktop, nothing installed)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | all pass, count reported | **PASS** | 329 passed + 6 ignored (327 at 2.1.3) |
| 1.2 | Warnings | cargo's `generated N warnings` | **PASS** | 6 → 6 |
| 1.3 | The guard test seen failing first | fails on 2.1.3's `aur.rs` | **PASS** | `steps_that_ask_questions_never_go_through_the_relay` failed, then passed with the fix |
| 1.4 | Build path | `strings target/release/nog \| grep CARGO_MANIFEST_DIR` empty | **PASS** | 0 |
| 1.5 | Same decisions as 2.1.3 | `scripts/dry-run-214.sh` OK | **PASS** | 0 ready, 271 held, 0 unknown in both, same coupling |
| 1.6 | Version sync | 2.1.4 in Cargo.toml, Cargo.lock, nog.conf, nog.1, README | **PASS** | |

## §2 · Javier's local test (the package built by makepkg from the published GitHub release)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 2.1 | `nog install ~/Programs/aur-nog/build-214/nog-2.1.4-1-x86_64.pkg.tar.zst` | only nog changes, 2.1.3 → 2.1.4 | **PASS** | 21:10, one row nog 2.1.3-1 → 2.1.4-1, pacman's question under the table (the install path, already right in 2.1.3) |
| 2.2 | `nog --version` | `nog 2.1.4` | **PASS** | 21:10 |
| 2.3 | `nog update` with nothing Ready | the summary, the held list, thanks and the log; nothing asked | | |
| 2.4 | The next `nog update` with an AUR package Ready | yay's `:: Proceed with installation? [Y/n]` sits under its package table, the cursor right after it | | can only be seen when an AUR update is Ready; until then DEFERRED |
| 2.5 | `NOG_NEW=/usr/bin/nog NOG_OLD=<2.1.3 binary> scripts/dry-run-214.sh` | OK | | optional: the installed package against 2.1.3 |

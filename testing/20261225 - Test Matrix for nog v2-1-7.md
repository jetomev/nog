# Test Matrix for nog v2.1.7

*Fri 12/25/2026. Two findings from real updates: F-41 [#76](https://github.com/jetomev/nog/issues/76) an update that takes away a name another package needs no longer stops the whole run: the package that brings the name back comes in with it, or the update waits and nog says why. F-42 [#77](https://github.com/jetomev/nog/issues/77) (added Sat 12/26) a new version that cannot sit beside an installed package waits with it instead of stopping the whole run. Roll up with `python3 testing/tally-matrix.py "<this file>"`.*

## §1 · Baseline (Claude, on the desktop, nothing installed)

| # | Check | Expected | Result | Notes |
|---|---|---|---|---|
| 1.1 | `cargo test --release --locked` | all pass, count reported | PASS | 377 passed + 7 ignored (361 + 6 at 2.1.6), plus the 5 version checks |
| 1.2 | Warnings | cargo's `generated N warnings` | PASS | 6 → 6 |
| 1.3 | The guard tests fail with the rule switched off | `scripts/guard-check-f41.py`: every part has a failing test, last line OK | PASS | Done after the rule was written, one part off at a time: whole rule 9 fail, each of the other six 1. The first run found one part with no guard (the rule's place in the chain); its test was added the same day |
| 1.4 | Build path | `strings target/release/nog \| grep CARGO_MANIFEST_DIR` empty | PASS | 0, also in the packaged binary |
| 1.5 | Replay of past real updates | `replay_past_updates`: only the 12/21 run is caught | PASS | 26 runs; the 12/21 one found, no false alarm |
| 1.6 | Today's plan against 2.1.6 | `scripts/dry-run-f41.sh`: same decisions, `arrivals` there | PASS | 74 ready, 160 held, 0 unknown in both; nothing arrives today |
| 1.7 | Version sync | 2.1.7 in Cargo.toml, Cargo.lock, nog.conf, nog.1, README | PASS | the `doc_agreement` tests |
| 1.8 | `man --warnings -l nog.1` | no warnings | PASS | |
| 1.9 | The release candidate | `scripts/make-rc-package.sh 1` with the AUR recipe and every test, last line OK | PASS | `dist-rc/nog-2.1.7rc1-1-x86_64.pkg.tar.zst` from `af3587f`, 377 + 5 tests inside the recipe |
| 1.10 | F-42: `cargo test --release --locked` | all pass, count reported | PASS | 388 passed + 8 ignored, plus the 5 version checks; warnings 6 → 6 |
| 1.11 | F-42: the guard tests fail with the rule switched off | `scripts/guard-check-f42.py`, last line OK | PASS | whole rule 6 fail, each of the other eight parts at least 1 |
| 1.12 | F-42: replay of past real updates | only the 12/25 clash (and the 12/21 run of F-41) is caught | PASS | 28 runs, no false alarm; older runs have many packages missing from the cache, where today's data stands in |
| 1.13 | F-42: no clash among what is installed today | the live test finds none | PASS | 1698 packages |
| 1.14 | F-42: today's plan against rc1 | only `xf86-input-libinput` changes, held with `xorg-server` | PASS | ready 1 → 0, held 148 → 149 |
| 1.15 | The second release candidate | `scripts/make-rc-package.sh 2`, last line OK | PASS | `dist-rc/nog-2.1.7rc2-1-x86_64.pkg.tar.zst` from `d8598b2`, 388 + 5 tests inside the recipe |

## §2 · Real installs in the test machine (Claude, `scripts/vm-run-f41.sh`)

Stand-in packages with the real names and versions, in the KognogOS VM, put back afterwards.

| # | Case | Expected | Result | Notes |
|---|---|---|---|---|
| 2.1 | nog 2.1.6, the update of 12/21 | pacman refuses, nothing moves | PASS | the bug as it happened |
| 2.2 | 2.1.7, nothing brings the name back | the update waits, the package that needs the name is named | PASS | |
| 2.3 | 2.1.7, the package that brings it back needs a held one | it waits with the held one | PASS | with openssl |
| 2.4 | 2.1.7, dotnet-runtime-10.0 is available | it comes in within the same pacman step and pinta keeps its dependency | PASS | marked as a dependency; dotnet-runtime still counts as asked for; a second look brings in nothing |
| 2.5 | F-42, nog 2.1.6: a Ready driver, its server held (`scripts/vm-run-f42.sh`) | pacman refuses, nothing moves | PASS | stand-ins shaped like the real pair |
| 2.6 | F-42, 2.1.7: the same update | the driver waits with the server, nog says why, the rest goes in | PASS | nog also held the VM's real `xf86-input-libinput` with its `xorg-server` |
| 2.7 | F-42, 2.1.7: the server's wait is over | both go in, in the same pacman step | PASS | The first run of this script failed five checks: a stand-in shared its version with `flac` and was tied to it, and the script named a held package, which stops on purpose. The script was corrected, not nog |

Not tested: the real .NET packages in the VM, and a real update in which something arrives on this desktop (nothing in today's plan does).

## §3 · The maintainer's test (the release candidate, on this desktop)

| # | Step | Line to copy | You should see | Result | Notes |
|---|---|---|---|---|---|
| 3.1 | Install the test package | `nog install ~/Programs/nog/dist-rc/nog-2.1.7rc1-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.6-1 → 2.1.7rc1-1; it ends with thanks and the log | PASS | 12/25 13:06, nog 2.1.6-1 → 2.1.7rc1-1, one package; tier-pins.toml keeps the user's edits, no .pacnew |
| 3.2 | Ask nog its version | `nog --version` | nog 2.1.7 | PASS | `nog 2.1.7` (run by the AI co-developer after the install) |
| 3.3 | Run a normal update | `nog update` | the usual tables, then the update finishes with thanks and the log; pacman refuses nothing | Pass, with a workaround | First try, 2026-12-25 23:28 (promoting claude-desktop): pacman refused, `xf86-input-libinput` against the held `xorg-server` (F-42). Second try, 2026-12-26 19:26, `--promote claude-desktop --keep xf86-input-libinput`: status 0, 92 repository packages plus cliamp and fresh-editor-bin from the AUR. A plain `nog update` without the `--keep` was not run |
| 3.4 | Install the second test package | `nog install ~/Programs/nog/dist-rc/nog-2.1.7rc2-1-x86_64.pkg.tar.zst` | one package in the table, nog 2.1.7rc1-1 → 2.1.7rc2-1; thanks and the log | PASS | 12/26 19:57, one package, rc1 → rc2 |
| 3.5 | Ask nog its version | `nog --version` | nog 2.1.7 | PASS | `nog 2.1.7`, package 2.1.7rc2-1 (run by the AI co-developer after the install) |
| 3.6 | Run a normal update, without `--keep` | `nog update` | "Held because two packages clash" names `xf86-input-libinput` and `xorg-server`; pacman refuses nothing | PASS | 12/26 19:58, status 0: the notice names both, `xf86-input-libinput` 6 days, coupled to `xorg-server`. All 149 pending updates were on hold, so nothing was installed and pacman had nothing to refuse; the last real install with a test version is 3.3 (rc1) |

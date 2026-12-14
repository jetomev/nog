---
description: Check a fresh nog build on this desktop without changing anything (the dry-run script, then its log)
argument-hint: [version digits, e.g. 214; default: the newest script]
---

Run nog's desktop dry run for $ARGUMENTS (or the newest `scripts/dry-run-*.sh` when none is given).

1. `cargo build --release` first; the script uses `target/release/nog` against the installed `/usr/bin/nog`.
2. Run `scripts/dry-run-<n>.sh` in the background (it logs to `logs/dry-run-<n>-<time>.log` with a `-latest` link). It runs in a throwaway HOME with a sudo stand-in that refuses at once, so nothing is installed or changed.
3. Read `logs/dry-run-<n>-latest.log`. The last line must say `OK`. Report each case (P1, P2, …) as PASS or FAIL, in one line each, plus the Ready / Held / Unknown counts.
4. A new release with no script yet: copy the newest one to `dry-run-<new>.sh`, change only its header cases and the version it checks, and say so.
5. Never swap this for a real `nog update` / `install` / `clean` on the desktop: real changes go to the VM (`vm-test` skill).

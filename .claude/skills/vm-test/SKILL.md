---
name: vm-test
description: Read BEFORE testing a nog build with a real install, removal, update or clean. Those never run on the development desktop; they run in the KognogOS test VM (kognog-hypeforge) from a named snapshot, driven through the qemu guest agent with the scripts in scripts/.
---

# Testing nog for real in the VM

The desktop never gets a real install, removal, update or clean as a test (CLAUDE.md). The VM does.

## The tools (all in `scripts/`, default VM `kognog-hypeforge`)
- `vm-put.py [--vm NAME] [--mode 755] SRC DST` — copy a file in (checks sha256 both sides).
- `vm-exec.py [--timeout S] [--input TEXT] 'command'` — run as root via `bash -lc`; prints stdout, stderr, exit code.
- `vm-drive.py 'command' REGEX ANSWER …` — copied into the VM and run there; answers each prompt only once it is printed (sudo and pacman throw away typed-ahead answers).
- Examples of a whole bench: `vm-run-210.sh` (unattended update, snapshot kept and restored), `vm-prep-nog.sh` (reset to `clean-install-3`).

## The shape of a bench (copy the newest `vm-run-*.sh`)
1. `cargo build --release` on the desktop.
2. Snapshot first: keep the VM's state as `nog-<ver>-before`, or start from it when it already exists. `virsh -c qemu:///system snapshot-create-as …` / `snapshot-revert`.
3. Start, wait for `guest-ping`, `vm-put.py target/release/nog /usr/local/bin/nog`.
4. Each case is a line in the script's header (`Y1 … → expected`), run as the VM's user `javier` (`runuser -u javier -- …`), answered by `vm-drive.py` when it asks.
5. Restore the snapshot at the end: the VM comes out as it went in.
6. Log to `logs/vm-run-<ver>-<time>.log` with a `-latest` link; the last line says `OK`. Javier says "done", I read the log.

## Watch out
- `/etc/sudoers.d/90-test-nopasswd` in the VM lets sudo say yes without a password: a case about a password prompt must move it aside (2.1.0's first Y2 never met a password because of it).
- The VM needs the guest agent running; `virsh` uses `qemu:///system`.
- Results go into the release's matrix, then `testing/tally-matrix.py`.

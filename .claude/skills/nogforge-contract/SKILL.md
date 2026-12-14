---
name: nogforge-contract
description: Read BEFORE changing anything nogForge reads from nog — a --json document or field, NOG_EVENTS lines, NOG_ASKPASS, exit statuses, or the run log's words. The checklist that keeps nog and nogForge in step.
---

# Changing nog's contract with nogForge

nogForge shows what nog decides and never decides itself, so nog's machine output is a public contract (CLAUDE.md, "The contract with nogForge").

## What counts as the contract
- `--json` on every query: exactly ONE JSON document on stdout, everything else on stderr, no banner, no run-history line.
- Fields nogForge reads today: `install_as`, `remove_as`, `coupled_to`; `nog clean --json` categories `id`, `items`, `bytes`, `names`, `how`.
- `NOG_EVENTS=<file>`: one JSON line per step (`steps`, `step`, `ask`, `end`).
- `NOG_ASKPASS=1`: every sudo gets `-A`, the helper `--sudoflags -A`.
- Exit status: 0 done, 1 stopped, 2 command line not understood, 3 update ran but a later step did not complete.

## The checklist, every change
1. **Adding** a field or event: fine on its own; document it in `nog.1` (it documents every JSON document) in the same commit.
2. **Renaming, removing or changing the meaning** of a field, event or exit code: never silently.
   - nogForge changes in step (its own room: say so to Javier in one line, do not edit nogForge from here).
   - nogForge raises its `nog>=` requirement to the release that changes it.
   - `nog.1` updated in the same commit; the changelog says it under the release.
3. A test pins the shape: run the command's `--json` in a unit test and parse it; stdout must hold one document and nothing else.
4. Check stdout stays clean: `nog <cmd> --json 2>/dev/null | python3 -m json.tool` must succeed.
5. The release notes name the change for programs reading nog (pass `public-text` first).

---
description: Start the test matrix for a nog release from the newest one's shape
argument-hint: <version, e.g. 2.1.5>
---

Start the test matrix for nog $ARGUMENTS.

1. The file: `testing/<today YYYYMMDD> - Test Matrix for nog v<version with dashes>.md` (e.g. `v2-1-5`). Do not overwrite one that exists.
2. Copy the shape of the newest `testing/* - Test Matrix for nog *.md`: the title, an italic line with the date, what this release fixes (F-n with issue links) and the roll-up command, then the sections with `| # | Check | Expected | Result | Notes |` tables.
3. §1 Baseline (Claude, on the desktop, nothing installed) always has: tests count, warnings, the new guard test seen failing first, build path empty, same decisions via `scripts/dry-run-<ver>.sh`, version sync (the `doc_agreement` tests).
4. §2 Javier's local test: install the locally built package, `nog --version`, then one row per thing only a real run shows. Add a VM section when the release changes what nog does to a system (`vm-test` skill).
5. Leave Result empty. Verdicts allowed by `testing/tally-matrix.py`: PASS, FAIL, N/A, DEFERRED, CANNOT TEST.
6. Show Javier the path; commit with the release work.

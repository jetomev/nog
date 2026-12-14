---
description: Record a new nog finding — next F-n number, a GitHub issue, and the TODO.md line
argument-hint: <what was seen, in a sentence>
---

Record this nog finding: $ARGUMENTS

1. Find the last number: `grep -o 'F-[0-9]\+' TODO.md docs/DONE-*.md | sed 's/.*F-//' | sort -n | tail -1`, and check `gh issue list --state all --search "F-" --limit 5`. The new one is that + 1.
2. Draft the issue: title `F-n: <what happened, in plain words>`; body with what was seen (date, machine, command, the exact message), why it matters, the likely cause if known, and the shape of a fix. Run it through the `public-text` skill. Show Javier the draft before `gh issue create` unless he already said to file it.
3. Add a line at the top of TODO.md under a dated heading: `- [ ] **F-n #<issue>**: <one line>`.
4. If it came from a test matrix, write `F-n` in that FAIL row's Notes and re-run `python3 testing/tally-matrix.py "<matrix>"`.
5. Commit: `todo: F-n #<issue> — <short>`. Report the number and the issue link.

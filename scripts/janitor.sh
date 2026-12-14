#!/usr/bin/env bash
# Keeps nog's build leftovers small (room review N7, 2026-12-13). Everything it
# removes can be rebuilt from git and the signed release tarballs:
#   ~/Programs/aur-nog       build-* folders: the newest 2 stay
#                            built packages (*.pkg.tar.zst, nog-debug-*): the newest 2 stay
#                            (release tarballs and their .asc signatures always stay)
#   dist-rc/                 release-candidate packages: the newest one stays
#   ~/Programs/test-copies/nog-*   a test copy goes only when its branch is merged
#                            into main AND it has no uncommitted changes
# target/ stays (rebuilding it costs minutes on every test run).
#
#   scripts/janitor.sh            list what would go, change nothing
#   scripts/janitor.sh --apply    remove it
#
# Logs to logs/janitor-<time>.log.
set -euo pipefail
cd "$(dirname "$0")/.."
NOG="$PWD"
mkdir -p logs
log="logs/janitor-$(date +%Y%m%d-%H%M%S).log"
exec > >(tee "$log") 2>&1

apply=no
[[ "${1:-}" == "--apply" ]] && apply=yes
AUR="$HOME/Programs/aur-nog"
COPIES="$HOME/Programs/test-copies"
victims=()

# Newest-first by version, all but the first $2 of the list on stdin.
all_but_newest() { sort -V -r | tail -n +"$(( $1 + 1 ))"; }

if [[ -d "$AUR" ]]; then
    while IFS= read -r d; do victims+=("$d"); done < <(
        find "$AUR" -maxdepth 1 -type d -name 'build-*' | all_but_newest 2)
    while IFS= read -r f; do victims+=("$f"); done < <(
        find "$AUR" -maxdepth 1 -type f -name 'nog-[0-9]*.pkg.tar.zst' | all_but_newest 2)
    while IFS= read -r f; do victims+=("$f"); done < <(
        find "$AUR" -maxdepth 1 -type f -name 'nog-debug-*.pkg.tar.zst' | all_but_newest 2)
fi
while IFS= read -r f; do victims+=("$f"); done < <(
    find "$NOG/dist-rc" -maxdepth 1 -type f -name '*.pkg.tar.zst' 2>/dev/null | all_but_newest 1)

if [[ -d "$COPIES" ]]; then
    for d in "$COPIES"/nog-*; do
        [[ -d "$d" ]] || continue
        head="$(git -C "$d" rev-parse HEAD 2>/dev/null)" || { echo "skip $d: not a git copy"; continue; }
        if [[ -n "$(git -C "$d" status --porcelain)" ]]; then
            echo "keep $d: uncommitted changes"; continue
        fi
        if git -C "$NOG" merge-base --is-ancestor "$head" main; then
            victims+=("$d")
        else
            echo "keep $d: branch $(git -C "$d" rev-parse --abbrev-ref HEAD) not merged into main"
        fi
    done
fi

if (( ${#victims[@]} == 0 )); then
    echo "Nothing to clean."
    exit 0
fi

echo
if [[ "$apply" == yes ]]; then echo "Removing:"; else echo "Would remove:"; fi
du -sch "${victims[@]}" | sed 's/^/  /'

[[ "$apply" == yes ]] || { echo; echo "Nothing changed. Run with --apply to remove these."; exit 0; }

for v in "${victims[@]}"; do
    # A mount inside a build folder would be wiped through it (always.md): refuse.
    if [[ -d "$v" ]] && findmnt -rn -o TARGET | grep -q "^$v/"; then
        echo "STOP: something is mounted inside $v; not touching it"; exit 1
    fi
    if [[ -d "$v" && "$v" == "$COPIES"/* ]]; then
        git -C "$NOG" worktree remove "$v"
    else
        rm -rf --one-file-system -- "$v"
    fi
    echo "removed $v"
done
echo "OK: janitor done"

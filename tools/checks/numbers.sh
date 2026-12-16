#!/bin/sh
# A decision (D-n) or an invariant (### n.) numbered here as on `main`
# means the same thing there: two branches worked on at once can each take
# "the next free number", and merged, two decisions share it and commits
# cite the wrong one (16 Dec 2026, D-58 to D-63 and invariant 32 taken
# twice). Run on a branch before it's merged into `main`; on `main` itself
# it passes. Renumber the branch's own entries past `main`'s last.
#
#   numbers.sh [BASE]   BASE defaults to main, then origin/main
set -e
cd "$(git rev-parse --show-toplevel)"

base=${1:-main}
git rev-parse -q --verify "$base^{commit}" >/dev/null || base=origin/main
if ! git rev-parse -q --verify "$base^{commit}" >/dev/null; then
    echo "numbers: no main to compare with, skipped"
    exit 0
fi

# "number<TAB>title" for each entry of a file's text on stdin.
decisions() { sed -nE 's/^- \*\*D-([0-9]+)\*\* · (\*\*)?([^*(]*).*/\1	\3/p'; }
invariants() { sed -nE 's/^### ([0-9]+)\. (.*)/\1	\2/p'; }

status=0
compare() { # file kind
    here=$(mktemp); there=$(mktemp)
    "$2" < "$1" | sort > "$here"
    git show "$base:$1" 2>/dev/null | "$2" | sort > "$there"
    # Same number, different title.
    clash=$(join -t '	' "$here" "$there" | awk -F '	' '$2 != $3')
    rm -f "$here" "$there"
    if [ -n "$clash" ]; then
        echo "numbers: $1 gives numbers $base already uses for something else (here | on $base):"
        echo "$clash" | sed 's/^/  /'
        status=1
    fi
}
compare docs/notes/decisions.md decisions
compare docs/notes/invariants.md invariants
[ "$status" -eq 0 ] || echo "Renumber this branch's entries after $base's last, and say so in decisions.md."
exit "$status"

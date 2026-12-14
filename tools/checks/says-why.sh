#!/bin/sh
# A commit that changes saved data, or what the keyboard is sent for it,
# says why in its message (invariant 30, D-57):
#   Saved-data: <why>      the settings' format, its fixtures, or the
#                          snapshot of what's kept
#   Sounds-changed: <why>  the snapshot of what's sent for kept settings
#   Published: <why>       the snapshot of the presets a release comes
#                          with (invariant 32)
#
#   says-why.sh MESSAGE_FILE        the commit being made (commit-msg hook)
#   says-why.sh REVISION...         each commit they name, as git rev-list
#                                   takes them (CI)
set -e

# The trailer a commit changing these files needs, if any.
needs() {
    saved=$(echo "$1" | grep -E '^(shared/src/schema/|shared/tests/fixtures/|shared/tests/app/snapshots/app__formats__.*\.snap$)' || true)
    sent=$(echo "$1" | grep -E '^shared/tests/app/snapshots/app__sent__.*\.snap$' || true)
    published=$(echo "$1" | grep -E '^shared/tests/app/snapshots/app__classics__.*\.snap$' || true)
    [ -n "$saved" ] && echo "Saved-data"
    [ -n "$sent" ] && echo "Sounds-changed"
    [ -n "$published" ] && echo "Published"
    return 0
}

# Whether the message says it: the trailer with words after it.
says() {
    echo "$1" | grep -qE "^$2: *[^ ]+"
}

check() { # files message name
    missing=""
    for trailer in $(needs "$1"); do
        says "$2" "$trailer" || missing="$missing $trailer"
    done
    if [ -n "$missing" ]; then
        echo "$3 changes what's saved, sent or published, without saying why. Add to its message:"
        for trailer in $missing; do echo "  $trailer: <why, and what it does to settings already kept>"; done
        echo "Because of:"
        echo "$1" | grep -E "^(shared/src/schema/|shared/tests/fixtures/|shared/tests/app/snapshots/app__(formats|sent|classics)__.*\.snap$)" | sed 's/^/  /'
        return 1
    fi
}

if [ -f "$1" ]; then
    check "$(git diff --cached --name-only)" "$(cat "$1")" "This commit"
else
    failed=0
    for commit in $(git rev-list --no-merges "$@"); do
        check "$(git diff-tree --no-commit-id --name-only -r "$commit")" \
            "$(git log -1 --format=%B "$commit")" "Commit $(git log -1 --format='%h (%s)' "$commit" | cut -c1-70)" || failed=1
    done
    exit $failed
fi

#!/bin/sh
# Print the release notes for one version from CHANGELOG.en.md.
#
# Every GitHub/GitLab release description is generated from the matching
# CHANGELOG section. A missing or empty section fails the release: a release
# must not go out without saying what changed.
#
# Usage: scripts/release-notes.sh <version> [output-file]
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo "usage: $0 <version> [output-file]" >&2
    exit 2
fi

version=$1
output=${2-}
changelog=${CHANGELOG_FILE:-CHANGELOG.en.md}

if [ ! -f "$changelog" ]; then
    echo "release-notes: $changelog not found" >&2
    exit 1
fi

notes=$(
    awk -v version="$version" '
        BEGIN { found = 0 }
        found && /^## / { exit }
        !found && /^## / {
            if (substr($0, 4, length(version)) == version) {
                rest = substr($0, 4 + length(version))
                if (rest == "" || rest ~ /^[[:space:]]/) {
                    found = 1
                    print
                    next
                }
            }
        }
        found { print }
        END { if (!found) exit 42 }
    ' "$changelog"
) || {
    echo "release-notes: no section for version '$version' in $changelog" >&2
    exit 1
}

if ! printf '%s\n' "$notes" |
    awk 'NR > 1 && /[^[:space:]]/ { found = 1 } END { exit !found }'; then
    echo "release-notes: section for version '$version' in $changelog is empty" >&2
    exit 1
fi

if [ -n "$output" ]; then
    printf '%s\n' "$notes" > "$output"
else
    printf '%s\n' "$notes"
fi

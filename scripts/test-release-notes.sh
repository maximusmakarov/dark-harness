#!/usr/bin/env bash
set -euo pipefail

# Offline test for scripts/release-notes.sh: one version section is extracted
# without leaking the next one, and missing/empty sections fail the release.
cd "$(dirname "$0")/.."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cat > "$work/CHANGELOG.en.md" <<'EOF'
# Changelog

## 9.9.9 — 2026-12-18

### Fixed

- The release notes for this version are generated.
- A second change is listed too.

## 9.9.8 — 2026-12-17

- Older release must not leak into the new notes.
EOF

out="$(CHANGELOG_FILE="$work/CHANGELOG.en.md" scripts/release-notes.sh 9.9.9)"
printf '%s\n' "$out" | grep -q '^## 9.9.9'
printf '%s\n' "$out" | grep -q 'A second change is listed too.'
if printf '%s\n' "$out" | grep -q 'Older release must not leak'; then
  echo "release-notes leaked the next version section" >&2
  exit 1
fi

CHANGELOG_FILE="$work/CHANGELOG.en.md" scripts/release-notes.sh 9.9.9 "$work/notes.md"
grep -q 'A second change is listed too.' "$work/notes.md"

if CHANGELOG_FILE="$work/CHANGELOG.en.md" scripts/release-notes.sh 9.9.7 >/dev/null 2>"$work/err"; then
  echo "release-notes accepted a missing version" >&2
  exit 1
fi
grep -q "no section for version '9.9.7'" "$work/err"

cat > "$work/empty.md" <<'EOF'
## 1.0.0

## 0.9.0

- older
EOF
if CHANGELOG_FILE="$work/empty.md" scripts/release-notes.sh 1.0.0 >/dev/null 2>"$work/err"; then
  echo "release-notes accepted an empty section" >&2
  exit 1
fi
grep -q "is empty" "$work/err"

# The repository must have a usable section for a real, already released tag.
scripts/release-notes.sh 0.3.0 >/dev/null

echo "release notes smoke ok"

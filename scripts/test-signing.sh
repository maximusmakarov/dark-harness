#!/usr/bin/env bash
set -euo pipefail

# Dry-run gate for the macOS signing/notarization pipeline.
#
# It never contacts Apple and never needs a real certificate: it checks shell
# syntax, that a missing required secret fails loudly, and that --dry-run
# accepts a complete environment and an .app bundle. CI runs it on macOS so the
# release path stays exercisable while the owner keeps ad-hoc signing.

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$root/scripts/notarize-app.sh"

if [ "$(uname -s)" != "Darwin" ]; then
  echo "test-signing: macOS only" >&2
  exit 1
fi

bash -n "$root/scripts/notarize-app.sh"
bash -n "$root/scripts/package-desktop.sh"
bash -n "$root/scripts/package-dmg.sh"
bash -n "$root/scripts/test-signing.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app="$work/dshr.app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>dev.dshr.test</string></dict></plist>
PLIST

identity="Developer ID Application: Dark Harness Test (TEAMID)"
expect_failure() {
  local label="$1"
  shift
  if "$@" >"$work/out.log" 2>&1; then
    echo "test-signing: expected failure: $label" >&2
    cat "$work/out.log" >&2
    exit 1
  fi
}

for missing in DSHR_CODESIGN_IDENTITY APPLE_ID APPLE_TEAM_ID APPLE_APP_PASSWORD; do
  case "$missing" in
    DSHR_CODESIGN_IDENTITY)
      expect_failure "missing $missing" \
        env -u DSHR_CODESIGN_IDENTITY APPLE_ID=ci@example.invalid APPLE_TEAM_ID=TEAMID \
        APPLE_APP_PASSWORD=not-a-secret "$script" --dry-run "$app"
      ;;
    APPLE_ID)
      expect_failure "missing $missing" \
        env -u APPLE_ID DSHR_CODESIGN_IDENTITY="$identity" APPLE_TEAM_ID=TEAMID \
        APPLE_APP_PASSWORD=not-a-secret "$script" --dry-run "$app"
      ;;
    APPLE_TEAM_ID)
      expect_failure "missing $missing" \
        env -u APPLE_TEAM_ID DSHR_CODESIGN_IDENTITY="$identity" APPLE_ID=ci@example.invalid \
        APPLE_APP_PASSWORD=not-a-secret "$script" --dry-run "$app"
      ;;
    APPLE_APP_PASSWORD)
      expect_failure "missing $missing" \
        env -u APPLE_APP_PASSWORD DSHR_CODESIGN_IDENTITY="$identity" APPLE_ID=ci@example.invalid \
        APPLE_TEAM_ID=TEAMID "$script" --dry-run "$app"
      ;;
  esac
done

expect_failure "missing .app bundle" \
  env DSHR_CODESIGN_IDENTITY="$identity" APPLE_ID=ci@example.invalid APPLE_TEAM_ID=TEAMID \
  APPLE_APP_PASSWORD=not-a-secret "$script" --dry-run "$work/missing.app"

output="$(env DSHR_CODESIGN_IDENTITY="$identity" APPLE_ID=ci@example.invalid \
  APPLE_TEAM_ID=TEAMID APPLE_APP_PASSWORD=not-a-secret "$script" --dry-run "$app")"
printf '%s\n' "$output" | grep -q "dry run passed"
printf '%s\n' "$output" | grep -q "notarytool submit"
printf '%s\n' "$output" | grep -q "stapler validate"
echo "test-signing: notarize-app.sh dry run and missing-secret checks passed"

#!/usr/bin/env bash
set -euo pipefail

# Sign, notarize and staple a macOS .app.
# Requires DSHR_CODESIGN_IDENTITY, APPLE_ID, APPLE_TEAM_ID, APPLE_APP_PASSWORD.
# `--dry-run` validates the inputs and prints the commands without signing or
# submitting to Apple; scripts/test-signing.sh exercises it in CI.

dry_run=0
case "${1:-}" in
  --dry-run)
    dry_run=1
    shift
    ;;
esac
app="${1:-dist/dshr.app}"
if [ "$(uname -s)" != "Darwin" ]; then
  echo "notarize-app: macOS only" >&2
  exit 1
fi
: "${DSHR_CODESIGN_IDENTITY:?DSHR_CODESIGN_IDENTITY is required}"
: "${APPLE_ID:?APPLE_ID is required}"
: "${APPLE_TEAM_ID:?APPLE_TEAM_ID is required}"
: "${APPLE_APP_PASSWORD:?APPLE_APP_PASSWORD is required}"
if [ ! -d "$app" ]; then
  echo "notarize-app: $app is not a directory; build it with scripts/package-desktop.sh first" >&2
  exit 1
fi
if [ ! -f "$app/Contents/Info.plist" ]; then
  echo "notarize-app: $app/Contents/Info.plist is missing" >&2
  exit 1
fi
if [ "$dry_run" -eq 1 ]; then
  echo "notarize-app: dry run (no signing or notary submission)"
  echo "  codesign --force --deep --options runtime --timestamp --sign <identity> $app"
  echo "  codesign --verify --deep --strict --verbose=2 $app"
  echo "  ditto -c -k --keepParent $app <temp>/dshr.zip"
  echo "  xcrun notarytool submit <temp>/dshr.zip --apple-id <APPLE_ID> --team-id <APPLE_TEAM_ID> --password <APPLE_APP_PASSWORD> --wait"
  echo "  xcrun stapler staple $app && xcrun stapler validate $app"
  echo "  spctl --assess --type execute --verbose=2 $app"
  echo "notarize-app: dry run passed; inputs are complete for $app"
  exit 0
fi

codesign --force --deep --options runtime --timestamp \
  --sign "$DSHR_CODESIGN_IDENTITY" "$app"
codesign --verify --deep --strict --verbose=2 "$app"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
zip="$work/dshr.zip"
ditto -c -k --keepParent "$app" "$zip"
xcrun notarytool submit "$zip" \
  --apple-id "$APPLE_ID" \
  --team-id "$APPLE_TEAM_ID" \
  --password "$APPLE_APP_PASSWORD" \
  --wait
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app"
echo "notarized: $app"

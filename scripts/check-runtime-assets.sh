#!/usr/bin/env bash
# Verify the vendored shared runtime (served at /v1/runtime/react-<ver>.js) still
# matches the provenance manifest. JS assets are not covered by cargo-deny.
set -euo pipefail
cd "$(dirname "$0")/../crates/server/assets/runtime"
check() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c "$1"
  else
    shasum -a 256 -c "$1"
  fi
}
check checksums.txt
(cd ../vendor/ui-primitives && check checksums.txt)
(cd ../vendor/ui-react && check checksums.txt)
(cd ../vendor/ui-theme && check checksums.txt)
(cd ../vendor/cordis && check checksums.txt)
(cd ../vendor/ui-slots && check checksums.txt)
(cd ../vendor/ui-renderer && check checksums.txt)
(cd ../vendor/ui-layout && check checksums.txt)
(cd ../vendor/ui-session && check checksums.txt)
(cd ../vendor/ui-sidebar && check checksums.txt)
(cd ../vendor/ui-context-menu && check checksums.txt)
(cd ../vendor/ui-shortcuts && check checksums.txt)
(cd ../vendor/ui-responsive && check checksums.txt)
(cd ../vendor/ui-workspace && check checksums.txt)
(cd ../vendor/zod && check checksums.txt)
(cd ../vendor/ui-conversation && check checksums.txt)
(cd ../vendor/ui-chat && check checksums.txt)
(cd ../vendor/ui-workspace && check checksums.txt)

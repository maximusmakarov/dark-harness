#!/usr/bin/env bash
# Verify the vendored shared runtime (served at /v1/runtime/react-<ver>.js) still
# matches the provenance manifest. JS assets are not covered by cargo-deny.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$(dirname "$0")/../crates/server/assets/runtime"
check() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c "$1"
  else
    shasum -a 256 -c "$1"
  fi
}
check checksums.txt
# Every vendored package directory carries its own checksums.txt (core design
# system, the 24 feature packages, cordis and zod); the loop fails if a package
# is added without one, because the inventory gate below requires it.
for dir in ../vendor/*/; do
  if [ -f "$dir/checksums.txt" ]; then
    (cd "$dir" && check checksums.txt)
  else
    echo "missing $dir/checksums.txt" >&2
    exit 1
  fi
done
python3 "$ROOT/scripts/check-vendor-inventory.py"

#!/usr/bin/env bash
# Reproduce every CI gate locally. CI runs these exact commands, so a green run
# here is the best available signal before pushing.
#
#   scripts/check.sh            # everything
#   scripts/check.sh quick      # everything except evals, perf and browser gates
set -euo pipefail
cd "$(dirname "$0")/.."

STEP_PASSED_COUNT=0
STEP_SKIPPED_COUNT=0
STEP_PASSED_LINES=""
STEP_SKIPPED_LINES=""

record_pass() {
    STEP_PASSED_COUNT=$((STEP_PASSED_COUNT + 1))
    STEP_PASSED_LINES="${STEP_PASSED_LINES}PASS  $1
"
}

record_skip() {
    STEP_SKIPPED_COUNT=$((STEP_SKIPPED_COUNT + 1))
    STEP_SKIPPED_LINES="${STEP_SKIPPED_LINES}SKIP  $1
"
}

step() {
    echo
    echo "== $*"
    local log rc
    log=$(mktemp "${TMPDIR:-/tmp}/dshr-check.XXXXXX")
    # Capture the command's own status, not tee's: the report and the exit
    # code are those of the gate. The functions below return on their first
    # failure so they keep failing fast while errexit is relaxed for the pipe.
    set +e
    "$@" 2>&1 | tee "$log"
    rc=${PIPESTATUS[0]}
    set -e
    if [ "$rc" -ne 0 ]; then
        echo "== FAIL: $*"
        rm -f "$log"
        exit "$rc"
    fi
    if grep -qE '^(SKIP|skip): ' "$log"; then
        record_skip "$*"
        echo "== SKIP: $*"
    else
        record_pass "$*"
        echo "== PASS: $*"
    fi
    rm -f "$log"
}

report() {
    echo
    echo "== gate report: ${STEP_PASSED_COUNT} passed, ${STEP_SKIPPED_COUNT} skipped"
    printf '%s' "$STEP_PASSED_LINES"
    printf '%s' "$STEP_SKIPPED_LINES"
}

# cargo-deny is a separately installed binary (not a workspace dependency), so a
# missing install would otherwise surface as a bare "command not found" and fail a
# clean machine. CI runs the same advisory set through cargo-deny-action, so skip
# loudly here instead of pretending the gate ran.
deny_check() {
    if command -v cargo-deny >/dev/null 2>&1; then
        cargo deny check
        return
    fi
    echo "SKIP: cargo-deny is not installed; the advisory/license gate was not run." >&2
    echo "  install it with: cargo install cargo-deny --locked" >&2
    echo "  CI still enforces it through cargo-deny-action (see .github/workflows/ci.yml)." >&2
}

# CI runs the workspace suite through nextest; plain cargo test is the fallback.
# Running both would only double the time, so pick the same runner CI uses and say
# which one ran.
workspace_tests() {
    if command -v cargo-nextest >/dev/null 2>&1; then
        cargo nextest run --workspace --no-fail-fast
        return
    fi
    echo "cargo-nextest not installed: running the workspace suite through cargo test instead." >&2
    echo "  install it with: cargo install cargo-nextest --locked" >&2
    cargo test --workspace
}

# The web crate is a separate workspace member exclusion (Cargo.toml) because its
# tests need the host target and its build needs wasm32, so neither
# `cargo test --workspace` nor a CI nextest run reaches it. Its bundle is compiled
# into the server through include_bytes!, so a broken crate or a stale dist breaks
# the shipped binary rather than a test. Gate both halves explicitly.
web_check() {
    cargo fmt --manifest-path crates/web/Cargo.toml -- --check || return $?
    CARGO_INCREMENTAL=0 cargo clippy --manifest-path crates/web/Cargo.toml --all-targets --locked -- -D warnings || return $?
    CARGO_INCREMENTAL=0 cargo test --manifest-path crates/web/Cargo.toml --locked || return $?
    CARGO_INCREMENTAL=0 cargo check --manifest-path crates/web/Cargo.toml --target wasm32-unknown-unknown --locked || return $?
}

# The Tauri shell is its own crate with its own lockfile and target directory, so
# `cargo test --workspace` and `cargo clippy --workspace` never reach it; CI runs
# it as a separate macOS-only step. Mirror that here, loudly skipping elsewhere
# because the Linux build needs webkit2gtk.
desktop_check() {
    if [ "$(uname -s)" != "Darwin" ]; then
        echo "SKIP: the desktop shell is checked on macOS only"
        return 0
    fi
    cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check || return $?
    CARGO_INCREMENTAL=0 cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings || return $?
    CARGO_INCREMENTAL=0 cargo test --manifest-path crates/desktop/Cargo.toml --locked || return $?
}

step cargo fmt --all -- --check
step python3 scripts/check-platform-branches.py
step scripts/check-runtime-assets.sh
step scripts/test-sync-homebrew-tap.sh
step scripts/test-release-notes.sh
step deny_check
step cargo clippy --workspace --all-targets -- -D warnings
step python3 scripts/audit-unwraps.py --check
step python3 scripts/test-web-fetch-distill-gate.py
step node scripts/vendor-ui-smoke.mjs
step python3 scripts/repo-hygiene.py --check
step python3 scripts/check-doc-pairs.py
step workspace_tests
step cargo test --workspace --doc
step web_check
step desktop_check

if [ "${1:-}" = "quick" ]; then
    record_skip "evals (not run in quick mode)"
    record_skip "perf budgets (not run in quick mode)"
    record_skip "web-e2e browser gate (not run in quick mode)"
    record_skip "plugin-smoke browser gate (not run in quick mode)"
    record_skip "approval-e2e (not run in quick mode)"
    record_skip "shell-approval-e2e (not run in quick mode)"
    report
    echo
    echo "quick run: skipped evals, perf budgets and the browser gates"
    exit 0
fi

step cargo test -p dshr-cli --test evals -- --nocapture
# Perf budgets are wall-clock measurements: a busy host (Spotlight indexing,
# another build, CI co-tenancy) can push p95 over the budget without a code
# regression. On failure, wait (bounded) for the 1-minute load to fall below the
# CPU count and retry once; a real regression fails both runs.
load_one() {
    if command -v sysctl >/dev/null 2>&1 && sysctl -n vm.loadavg >/dev/null 2>&1; then
        sysctl -n vm.loadavg | awk '{print $2}'
    elif [ -r /proc/loadavg ]; then
        awk '{print $1}' /proc/loadavg
    else
        echo 0
    fi
}
cpu_count() {
    if command -v sysctl >/dev/null 2>&1 && sysctl -n hw.ncpu >/dev/null 2>&1; then
        sysctl -n hw.ncpu
    elif command -v nproc >/dev/null 2>&1; then
        nproc
    else
        echo 1
    fi
}
perf_check() {
    if ! cargo test -p dshr-perf --release -- --nocapture; then
        threshold=$(cpu_count)
        echo
        echo "perf budgets failed; 1-min load $(load_one) (threshold ${threshold}); waiting up to 180s for the host to settle"
        waited=0
        while [ "$waited" -lt 180 ] && awk -v l="$(load_one)" -v t="$threshold" 'BEGIN { exit !(l > t) }'; do
            sleep 10
            waited=$((waited + 10))
        done
        echo "retrying perf budgets once (load $(load_one))"
        cargo test -p dshr-perf --release -- --nocapture || return $?
    fi
}
step perf_check
step python3 scripts/web-e2e.py
step python3 scripts/plugin-smoke.py
step python3 scripts/approval-e2e.py
step python3 scripts/shell-approval-e2e.py

report
echo
if [ "$STEP_SKIPPED_COUNT" -gt 0 ]; then
    echo "all executed gates passed (${STEP_SKIPPED_COUNT} skipped; see the report above)"
else
    echo "all gates passed"
fi

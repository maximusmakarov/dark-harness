#!/usr/bin/env bash
# Runs every positive TLA+ model/config pair with TLC.
#
# Requires a JDK (17+) and tla2tools.jar. The jar is looked up in:
#   $TLA2TOOLS_JAR, formal/tools/tla2tools.jar, then a few common locations.
#
# Negative controls (Bug = "..." counterexamples) and reachability witnesses
# live in formal/counterexamples and formal/witnesses and are run by
# ./formal/run_negative.sh -- they MUST fail, so they are not listed here.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$root/tlc-env.sh"

pairs=(
  "CordisSupervisor.cfg:CordisSupervisor.tla"
  "CordisSupervisorLiveness.cfg:CordisSupervisor.tla"
  "ClientAssets.cfg:ClientAssets.tla"
  "ApprovalGate.cfg:ApprovalGate.tla"
  "ApprovalGateLive.cfg:ApprovalGate.tla"
  # I4: turn delivery / ask_user / retry / cancel / queue (safety + liveness)
  "TurnDelivery.cfg:TurnDelivery.tla"
  "TurnDeliveryLive.cfg:TurnDelivery.tla"
  # I4: marketplace fetch/cache/preview/confirm/install (safety + liveness)
  "MarketInstall.cfg:MarketInstall.tla"
  "MarketInstallLive.cfg:MarketInstall.tla"
  # I4: settings revision fence / no lost update / mirror (safety + property)
  "SettingsWrite.cfg:SettingsWrite.tla"
)

# Per-run directory: concurrent local runs must not share TLC logs/metadirs.
work="$(mktemp -d "${TMPDIR:-/tmp}/tlc-run.XXXXXX")"
failures=0
for pair in "${pairs[@]}"; do
  cfg="${pair%%:*}"; tla="${pair##*:}"
  echo "=== $cfg"
  log="$work/${cfg%.cfg}.log"
  meta="$work/meta-${cfg%.cfg}"
  "$java" -cp "$jar" tlc2.TLC -workers auto -metadir "$meta" \
      -config "$root/$cfg" "$root/$tla" >"$log" 2>&1 || true
  if grep -qE "No error has been found" "$log"; then
    states="$(grep -oE '[0-9,]+ distinct states found' "$log" | tail -1 || true)"
    echo "    ok (${states:-state count unavailable})"
  else
    echo "    FAILED (see $log)"
    failures=$((failures + 1))
  fi
done

if [ "$failures" -gt 0 ]; then
  echo "$failures model(s) failed; logs: $work" >&2
  exit 1
fi
rm -rf "$work"
echo "all models checked"

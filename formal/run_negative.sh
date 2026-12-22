#!/usr/bin/env bash
# Runs the negative controls (formal/counterexamples/*.cfg) and reachability
# witnesses (formal/witnesses/*.cfg).  Every pair MUST make TLC report a
# violation; otherwise the invariant/property is vacuous or the model drifted.
#
# Usage: ./formal/run_negative.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$root/tlc-env.sh"

# model:cfg:expected needle
negative=(
  "TurnDelivery.tla:counterexamples/TurnDeliveryCompactionDropEnd.cfg:TerminalRecorded"
  "TurnDelivery.tla:counterexamples/TurnDeliveryCancelKeepsPending.cfg:TerminalClean"
  "TurnDelivery.tla:counterexamples/TurnDeliveryCancelDropsResult.cfg:ToolUseMatched"
  "TurnDelivery.tla:counterexamples/TurnDeliveryQueueJump.cfg:QueueFIFO"
  "TurnDelivery.tla:counterexamples/TurnDeliveryCancelDefers.cfg:CancelMonotonic"
  "TurnDelivery.tla:counterexamples/TurnDeliveryNoFairness.cfg:Temporal properties were violated"
  "MarketInstall.tla:counterexamples/MarketInstallStickyCache.cfg:ErrorNotSticky"
  "MarketInstall.tla:counterexamples/MarketInstallUnconfirmed.cfg:InstallRequiresConfirm"
  "MarketInstall.tla:counterexamples/MarketInstallBlockedNoForce.cfg:CapabilityBlockRequiresForce"
  "MarketInstall.tla:counterexamples/MarketInstallScriptsAlways.cfg:ScriptsOnlyWithOptIn"
  "MarketInstall.tla:counterexamples/MarketInstallFalseOk.cfg:NoFalseInstalled"
  "MarketInstall.tla:counterexamples/MarketInstallStaleTarget.cfg:InstallTargetExact"
  "SettingsWrite.tla:counterexamples/SettingsWriteCrashWindow.cfg:ConfigRevisionAtomic"
  "SettingsWrite.tla:counterexamples/SettingsWriteNoFence.cfg:StaleRejected"
  "SettingsWrite.tla:counterexamples/SettingsWriteStaleWrite.cfg:NoLostUpdate"
  "SettingsWrite.tla:counterexamples/SettingsWriteMirrorWrong.cfg:MirrorConsistent"
)
witness=(
  "TurnDelivery.tla:witnesses/TurnDeliveryReachQuestion.cfg:ReachQuestion"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachToolPending.cfg:ReachToolPending"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachRetryWait.cfg:ReachRetryWait"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachCancelled.cfg:ReachCancelled"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachError.cfg:ReachError"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachDone.cfg:ReachDone"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachMaxSteps.cfg:ReachMaxSteps"
  "TurnDelivery.tla:witnesses/TurnDeliveryReachQueueFull.cfg:ReachQueueFull"
  "MarketInstall.tla:witnesses/MarketInstallReachPreview.cfg:ReachPreview"
  "MarketInstall.tla:witnesses/MarketInstallReachConfirm.cfg:ReachConfirm"
  "MarketInstall.tla:witnesses/MarketInstallReachRunning.cfg:ReachRunning"
  "MarketInstall.tla:witnesses/MarketInstallReachDone.cfg:ReachDone"
  "MarketInstall.tla:witnesses/MarketInstallReachFailed.cfg:ReachFailed"
  "MarketInstall.tla:witnesses/MarketInstallReachErrorLookup.cfg:ReachErrorLookup"
  "MarketInstall.tla:witnesses/MarketInstallReachErrorCacheHit.cfg:ReachErrorCacheHit"
  "MarketInstall.tla:witnesses/MarketInstallReachCachedOk.cfg:ReachCachedOk"
  "MarketInstall.tla:witnesses/MarketInstallReachAdvisoryRunning.cfg:ReachAdvisoryRunning"
  "MarketInstall.tla:witnesses/MarketInstallReachBlockedForced.cfg:ReachBlockedForced"
  "SettingsWrite.tla:witnesses/SettingsWriteReachConflict.cfg:ReachConflict"
  "SettingsWrite.tla:witnesses/SettingsWriteReachRecovering.cfg:ReachRecovering"
  "SettingsWrite.tla:witnesses/SettingsWriteReachBothCommitted.cfg:ReachBothCommitted"
  "SettingsWrite.tla:witnesses/SettingsWriteReachRevisionTwo.cfg:ReachRevisionTwo"
)

work="$(mktemp -d "${TMPDIR:-/tmp}/tlc-neg.XXXXXX")"
failures=0
check() {
  local kind="$1" entry="$2"
  local tla="${entry%%:*}" rest="${entry#*:}"
  local cfg="${rest%%:*}" needle="${rest#*:}"
  local label; label="$(basename "${cfg%.cfg}")"
  local log="$work/$label.log"
  "$java" -cp "$jar" tlc2.TLC -workers auto -metadir "$work/meta-$label" \
      -config "$root/$cfg" "$root/$tla" >"$log" 2>&1 || true
  if grep -qE "No error has been found" "$log"; then
    echo "    NOT DETECTED: $label ($kind)"
    failures=$((failures + 1))
  elif grep -qF "$needle" "$log"; then
    echo "    ok ($kind): $label -> $needle"
  else
    echo "    UNEXPECTED FAILURE: $label (want '$needle', see $log)"
    failures=$((failures + 1))
  fi
}

echo "=== negative controls (must violate the named invariant/property)"
for entry in "${negative[@]}"; do check negative "$entry"; done
echo "=== reachability witnesses (must reach the named state)"
for entry in "${witness[@]}"; do check witness "$entry"; done

if [ "$failures" -gt 0 ]; then
  echo "$failures negative/witness control(s) failed; logs: $work" >&2
  exit 1
fi
rm -rf "$work"
echo "all negative and witness controls reproduced"

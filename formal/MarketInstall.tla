--------------------------- MODULE MarketInstall ---------------------------
\* Plugin marketplace protocol of the Dark Harness server (I2, docs/plans/
\* 2026-12-22-market-fix.md): configured index -> cached fetch (positive TTL
\* 300 s, bounded negative TTL 2 s, refresh=true bypass) -> preview of the
\* exact target -> explicit confirm -> compatibility check -> install (with
\* lifecycle-script opt-in) -> success/failure visible to the UI.
\*
\* TTLs are modelled in abstract ticks: PositiveTtl = 3, NegativeTtl = 2.
\* Real seconds (300 s / 2 s / 180 s timeout) and npm/network I/O are NOT
\* modelled; they are covered by crates/server/tests/plugin_index.rs and
\* crates/server/tests/plugins_market.rs.  TLC proves the cache/confirm/
\* target protocol, not wall-clock durations.
\*
\* `Bug` is a negative-control switch used only by formal/counterexamples/*
\* (positive configurations set Bug = "none"):
\*   "sticky_cache"   - negative result cached for PositiveTtl instead of
\*                      NegativeTtl (pre-I2 bug: the 502 was cached 300 s)
\*   "unconfirmed"    - install starts without explicit confirm (I2-05)
\*   "ignore_compat"  - install ignores engines.dsh compatibility
\*   "scripts_always" - lifecycle scripts run without the explicit opt-in
\*   "false_ok"       - a failed install reports ok (pre-I2 UI bug)
\*   "stale_target"   - install uses a version other than the previewed one
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS Indexes, Versions, CompatibleVersions, PositiveTtl, NegativeTtl,
          MaxTime, Bug

VARIABLES
    time, upstream, cache, cacheAt, selected, previewVersion, previewIndex,
    confirm, installPhase, installTarget, installIndex, installedVersion,
    installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge,
    scriptsOptIn, scriptsRan

vars == <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex,
          confirm, installPhase, installTarget, installIndex, installedVersion,
          installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge,
          scriptsOptIn, scriptsRan>>

NoVersion == "none"

Init ==
    /\ time = 0
    /\ upstream = [i \in Indexes |-> "ok"]
    /\ cache = [i \in Indexes |-> "empty"]
    /\ cacheAt = [i \in Indexes |-> 0]
    /\ selected = CHOOSE i \in Indexes: TRUE
    /\ previewVersion = NoVersion
    /\ previewIndex = selected
    /\ confirm = FALSE
    /\ installPhase = "idle"
    /\ installTarget = NoVersion
    /\ installIndex = selected
    /\ installedVersion = NoVersion
    /\ installedIndex = selected
    /\ uiResult = "none"
    /\ lastLookup = "none"
    /\ lastLookupCached = FALSE
    /\ lastLookupAge = 0
    /\ scriptsOptIn = FALSE
    /\ scriptsRan = FALSE

\* --- time / upstream --------------------------------------------------------
Tick ==
    /\ time < MaxTime
    /\ time' = time + 1
    /\ UNCHANGED <<upstream, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

UpstreamFail(i) ==
    /\ i \in Indexes
    /\ upstream[i] = "ok"
    /\ upstream' = [j \in Indexes |-> IF j = i THEN "down" ELSE upstream[j]]
    /\ UNCHANGED <<time, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

UpstreamRecover(i) ==
    /\ i \in Indexes
    /\ upstream[i] = "down"
    /\ upstream' = [j \in Indexes |-> IF j = i THEN "ok" ELSE upstream[j]]
    /\ UNCHANGED <<time, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

\* Selecting a configured index invalidates the preview/confirm of another
\* source (the UI asks for preview again).
Select(i) ==
    /\ i \in Indexes
    /\ installPhase /= "running"
    /\ selected' = i
    /\ previewVersion' = NoVersion
    /\ previewIndex' = i
    /\ confirm' = FALSE
    /\ installPhase' = "idle"
    /\ installTarget' = NoVersion
    /\ installIndex' = i
    /\ uiResult' = "none"
    /\ UNCHANGED <<time, upstream, cache, cacheAt, installedVersion, installedIndex, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

\* --- index reads -----------------------------------------------------------
\* TTL used for a cached failure: the bug mode extends it to PositiveTtl.
ErrorTtl == IF Bug = "sticky_cache" THEN PositiveTtl ELSE NegativeTtl

ReadCached(i) ==
    /\ i \in Indexes
    /\ i = selected
    /\ cache[i] /= "empty"
    /\ time - cacheAt[i] <
         (IF cache[i] = "ok" THEN PositiveTtl ELSE ErrorTtl)
    /\ lastLookup' = cache[i]
    /\ lastLookupCached' = TRUE
    /\ lastLookupAge' = time - cacheAt[i]
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, scriptsOptIn, scriptsRan>>

\* Cache miss/expiry: call upstream, cache the result with the current time.
FetchFresh(i) ==
    /\ i \in Indexes
    /\ i = selected
    /\ ~(cache[i] /= "empty" /\
         time - cacheAt[i] <
           (IF cache[i] = "ok" THEN PositiveTtl ELSE ErrorTtl))
    /\ cache' = [j \in Indexes |->
                  IF j = i THEN (IF upstream[i] = "ok" THEN "ok" ELSE "error")
                  ELSE cache[j]]
    /\ cacheAt' = [j \in Indexes |-> IF j = i THEN time ELSE cacheAt[j]]
    /\ lastLookup' = IF upstream[i] = "ok" THEN "ok" ELSE "error"
    /\ lastLookupCached' = FALSE
    /\ lastLookupAge' = 0
    /\ UNCHANGED <<time, upstream, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, scriptsOptIn, scriptsRan>>

\* `refresh=true` (UI Retry) and preview/install bypass every cached error.
Refresh(i) ==
    /\ i \in Indexes
    /\ i = selected
    /\ cache' = [j \in Indexes |->
                  IF j = i THEN (IF upstream[i] = "ok" THEN "ok" ELSE "error")
                  ELSE cache[j]]
    /\ cacheAt' = [j \in Indexes |-> IF j = i THEN time ELSE cacheAt[j]]
    /\ lastLookup' = IF upstream[i] = "ok" THEN "ok" ELSE "error"
    /\ lastLookupCached' = FALSE
    /\ lastLookupAge' = 0
    /\ UNCHANGED <<time, upstream, selected, previewVersion, previewIndex, confirm, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, scriptsOptIn, scriptsRan>>

\* --- preview / confirm / install -------------------------------------------
Preview(v) ==
    /\ v \in Versions
    /\ installPhase /= "running"
    /\ previewVersion' = v
    /\ previewIndex' = selected
    /\ confirm' = FALSE
    /\ installPhase' = "idle"
    /\ installTarget' = NoVersion
    /\ installIndex' = selected
    /\ uiResult' = "none"
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, installedVersion, installedIndex, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

Confirm ==
    /\ installPhase /= "running"
    /\ previewVersion /= NoVersion
    /\ previewIndex = selected
    /\ confirm' = TRUE
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex, installPhase, installTarget, installIndex, installedVersion, installedIndex, uiResult, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

\* A confirmed install request names the exact previewed version.  The
\* lifecycle-script opt-in is chosen by the user in the same request.
InstallRun(v, i, optIn) ==
    /\ v \in Versions
    /\ i \in Indexes
    /\ installPhase /= "running"
    /\ (Bug = "stale_target" =>
          \E w \in Versions: w /= v /\ installTarget' = w /\ previewVersion = v)
    /\ (Bug /= "stale_target" => installTarget' = v)
    /\ (Bug = "unconfirmed" \/ confirm = TRUE)
    /\ previewVersion = v
    /\ previewIndex = selected
    /\ i = selected
    /\ (Bug = "ignore_compat" \/ v \in CompatibleVersions)
    /\ installIndex' = i
    /\ installPhase' = "running"
    /\ uiResult' = "none"
    /\ scriptsOptIn' = optIn
    /\ scriptsRan' = IF Bug = "scripts_always" THEN TRUE ELSE optIn
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installedVersion, installedIndex, lastLookup, lastLookupCached, lastLookupAge>>

InstallOk ==
    /\ installPhase = "running"
    /\ installPhase' = "done"
    /\ installedVersion' = installTarget
    /\ installedIndex' = installIndex
    /\ uiResult' = "ok"
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installTarget, installIndex, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

InstallFail ==
    /\ installPhase = "running"
    /\ installPhase' = "failed"
    /\ uiResult' = IF Bug = "false_ok" THEN "ok" ELSE "fail"
    /\ UNCHANGED <<time, upstream, cache, cacheAt, selected, previewVersion, previewIndex, confirm, installTarget, installIndex, installedVersion, installedIndex, lastLookup, lastLookupCached, lastLookupAge, scriptsOptIn, scriptsRan>>

Next ==
    \/ Tick
    \/ \E i \in Indexes: UpstreamFail(i) \/ UpstreamRecover(i) \/ Select(i)
    \/ \E i \in Indexes: ReadCached(i) \/ FetchFresh(i) \/ Refresh(i)
    \/ \E v \in Versions: Preview(v)
    \/ Confirm
    \/ \E v \in Versions, i \in Indexes, o \in BOOLEAN: InstallRun(v, i, o)
    \/ InstallOk \/ InstallFail

Spec == Init /\ [][Next]_vars

Fairness ==
    /\ (\A i \in Indexes: WF_vars(Refresh(i)))
    /\ (\A i \in Indexes: WF_vars(FetchFresh(i)))
    /\ WF_vars(InstallOk) /\ WF_vars(InstallFail)

LiveSpec == Spec /\ Fairness

\* --- safety ----------------------------------------------------------------
TypeOK ==
    /\ time \in 0..MaxTime
    /\ upstream \in [Indexes -> {"ok", "down"}]
    /\ cache \in [Indexes -> {"empty", "ok", "error"}]
    /\ cacheAt \in [Indexes -> 0..MaxTime]
    /\ selected \in Indexes
    /\ previewVersion \in Versions \cup {NoVersion}
    /\ previewIndex \in Indexes
    /\ confirm \in BOOLEAN
    /\ installPhase \in {"idle", "running", "done", "failed"}
    /\ installTarget \in Versions \cup {NoVersion}
    /\ installIndex \in Indexes
    /\ installedVersion \in Versions \cup {NoVersion}
    /\ installedIndex \in Indexes
    /\ uiResult \in {"none", "ok", "fail"}
    /\ lastLookup \in {"none", "ok", "error"}
    /\ lastLookupCached \in BOOLEAN
    /\ lastLookupAge \in 0..MaxTime
    /\ scriptsOptIn \in BOOLEAN
    /\ scriptsRan \in BOOLEAN

\* The preview always belongs to the configured/selected index; switching the
\* index throws the preview away.
PreviewFromSelected ==
    (previewVersion /= NoVersion => previewIndex = selected)
    /\ (installPhase /= "idle" => previewIndex = selected)

\* The running/done install is exactly the previewed target (version+index).
InstallTargetExact ==
    (installPhase = "running" =>
        (installTarget = previewVersion /\ installIndex = previewIndex))

\* No install starts without an explicit confirm of the preview.
InstallRequiresConfirm ==
    (installPhase \in {"running", "done"} => confirm = TRUE)

\* engines.dsh compatibility is checked before the installer runs.
NoIncompatibleInstall ==
    (installPhase = "running" => installTarget \in CompatibleVersions)

\* Lifecycle scripts run only when the request opted in (a later Select may
\* clear `confirm`; the opt-in recorded on the install request stays).
ScriptsOnlyWithOptIn ==
    scriptsRan => scriptsOptIn

\* A failed install is never reported as ok, and ok only comes from a
\* completed install (HTTP 200 {ok:false} must not render as "Installed").
NoFalseInstalled ==
    /\ (uiResult = "ok" => (installPhase = "done" /\ installedVersion /= NoVersion))
    /\ (installPhase = "failed" => uiResult = "fail")

\* A cached failure may be returned only inside the bounded negative window.
\* A fresh upstream error or a refresh is always allowed to hit the network.
ErrorNotSticky ==
    (lastLookup = "error" /\ lastLookupCached) =>
        lastLookupAge < NegativeTtl

\* A cached success is served only within the positive TTL and reflects an
\* index that was actually fetched ok.
OriginTruthful ==
    /\ ((lastLookup = "ok" /\ lastLookupCached) =>
          (lastLookupAge < PositiveTtl /\ cache[selected] = "ok"))
    /\ (lastLookup /= "none" => cacheAt[selected] <= time)
    /\ (cache[selected] = "ok" => lastLookup /= "none" \/ upstream[selected] = "ok")

Safety ==
    /\ TypeOK
    /\ PreviewFromSelected
    /\ InstallTargetExact
    /\ InstallRequiresConfirm
    /\ NoIncompatibleInstall
    /\ ScriptsOnlyWithOptIn
    /\ NoFalseInstalled
    /\ ErrorNotSticky
    /\ OriginTruthful

\* --- liveness ---------------------------------------------------------------
\* With the upstream healthy and the index currently holding an error, a
\* Retry (refresh) or a read after the negative TTL eventually stores ok.
\* If the upstream stays healthy while the cache holds an error, a Retry
\* (refresh, always enabled and weakly fair) eventually stores ok.  An
\* upstream that keeps flapping is outside this liveness assumption.
RetryEventuallySucceeds ==
    ((([](upstream[selected] = "ok"))) /\ cache[selected] = "error") ~>
        (cache[selected] = "ok")

\* A running installer eventually succeeds or fails (no silent hang).
InstallEventuallyDecided ==
    (installPhase = "running") ~> (installPhase \in {"done", "failed"})

\* --- reachability witnesses -------------------------------------------------
\* Used only by formal/witnesses/*.cfg (anti-vacuity).
ReachPreview == previewVersion = NoVersion
ReachConfirm == confirm = FALSE
ReachRunning == installPhase /= "running"
ReachDone == installPhase /= "done"
ReachFailed == installPhase /= "failed"
ReachErrorLookup == lastLookup /= "error"
ReachErrorCacheHit == ~(lastLookup = "error" /\ lastLookupCached)
ReachCachedOk == ~(lastLookup = "ok" /\ lastLookupCached)

===========================================================================

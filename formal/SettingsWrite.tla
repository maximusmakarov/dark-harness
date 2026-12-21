---------------------------- MODULE SettingsWrite ---------------------------
\* Settings write protocol of the Dark Harness server (I1/I4,
\* docs/plans/2026-12-22-settings-parity.md, crates/server/src/settings_api.rs):
\*
\*   ql.y read -> edit/stage -> commit with expected_revision
\*   -> accept only when expected_revision == revision (else 409 + reload)
\*   -> read-modify-write under the process settings lock
\*   -> write config.yaml atomically -> bump config.revision atomically
\*   -> mirror (response / settings/document-updated) reflects the committed
\*      {config, revision}.
\*
\* Writers = {w1, w2}; w1 owns e1 and sets it to "v1", w2 owns e2 and sets it
\* to "v2".  Entries = {e1, e2}.  Two writers are enough to explore the
\* interleavings; the lock and the revision fence are what make the protocol
\* safe, not the number of writers.
\*
\* Real I/O, YAML validation and the 409 HTTP envelope are not modelled;
\* crates/server/tests/quality_settings.rs covers them (409 + revision +
\* config.yaml untouched).  TLA proves the concurrency contract.
\*
\* `Bug` is a negative-control switch used only by formal/counterexamples/*
\* (the positive configuration sets Bug = "none"):
\*   "crash_window" - config.yaml written, config.revision not yet bumped,
\*                     process crashes and the old revision is observable
\*                     (the two-file window before the I4 fix)
\*   "no_fence"     - commit ignores expected_revision and accepts a stale
\*                     writer (mutation control for the 409 fence)
\*   "stale_write"   - a client that ignores the fence overwrites the whole
\*                     document from its stale snapshot (lost update control)
\*   "mirror_wrong" - the successful response reports the new revision with
\*                     the pre-commit snapshot (mirror inconsistency control)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS Writers, Entries, MaxRevision, Bug

Owner(w) == IF w = "w1" THEN "e1" ELSE "e2"
Value(w) == IF w = "w1" THEN "v1" ELSE "v2"

VARIABLES
    config, revision, accepted, lock, snapshotConfig, baseRev, staged, wrote,
    hasRead, mirrorRev, mirrorConfig, recovering, staleAccepted, everWritten,
    lastDecision

vars == <<config, revision, accepted, lock, snapshotConfig, baseRev, staged, wrote,
          hasRead, mirrorRev, mirrorConfig, recovering, staleAccepted, everWritten,
          lastDecision>>

EmptyConfig == [e \in Entries |-> "none"]

Init ==
    /\ config = EmptyConfig
    /\ revision = 0
    /\ accepted = 0
    /\ lock = "free"
    /\ snapshotConfig = [w \in Writers |-> EmptyConfig]
    /\ baseRev = [w \in Writers |-> 0]
    /\ staged = [w \in Writers |-> FALSE]
    /\ wrote = [w \in Writers |-> FALSE]
    /\ hasRead = [w \in Writers |-> FALSE]
    /\ mirrorRev = [w \in Writers |-> 0]
    /\ mirrorConfig = [w \in Writers |-> EmptyConfig]
    /\ recovering = FALSE
    /\ staleAccepted = FALSE
    /\ everWritten = {}
    /\ lastDecision = [w \in Writers |-> "none"]

\* --- read / edit ------------------------------------------------------------
Read(w) ==
    /\ w \in Writers
    /\ recovering = FALSE
    /\ lock /= w
    /\ snapshotConfig' = [v \in Writers |-> IF v = w THEN config ELSE snapshotConfig[v]]
    /\ baseRev' = [v \in Writers |-> IF v = w THEN revision ELSE baseRev[v]]
    /\ mirrorRev' = [v \in Writers |-> IF v = w THEN revision ELSE mirrorRev[v]]
    /\ mirrorConfig' = [v \in Writers |-> IF v = w THEN config ELSE mirrorConfig[v]]
    /\ staged' = [v \in Writers |-> IF v = w THEN FALSE ELSE staged[v]]
    /\ hasRead' = [v \in Writers |-> IF v = w THEN TRUE ELSE hasRead[v]]
    /\ lastDecision' = [v \in Writers |-> IF v = w THEN "none" ELSE lastDecision[v]]
    /\ UNCHANGED <<config, revision, accepted, lock, wrote, recovering, staleAccepted, everWritten>>

Edit(w) ==
    /\ w \in Writers
    /\ recovering = FALSE
    /\ hasRead[w]
    /\ staged[w] = FALSE
    /\ staged' = [v \in Writers |-> IF v = w THEN TRUE ELSE staged[v]]
    /\ UNCHANGED <<config, revision, accepted, lock, snapshotConfig, baseRev, wrote, hasRead, mirrorRev, mirrorConfig, recovering, staleAccepted, everWritten, lastDecision>>

\* --- commit -----------------------------------------------------------------
\* Lock free and the writer's base revision matches the stored revision: the
\* commit takes the process settings lock.  With Bug = "no_fence" a stale
\* writer is accepted as well (staleAccepted records the violation).
AcceptStart(w) ==
    /\ w \in Writers
    /\ staged[w]
    /\ recovering = FALSE
    /\ lock = "free"
    /\ (baseRev[w] = revision \/ Bug \in {"no_fence", "stale_write"})
    /\ lock' = w
    /\ lastDecision' = [v \in Writers |-> IF v = w THEN "ok" ELSE "none"]
    /\ staleAccepted' = (staleAccepted \/ (baseRev[w] /= revision))
    /\ UNCHANGED <<config, revision, accepted, snapshotConfig, baseRev, staged, wrote, hasRead, mirrorRev, mirrorConfig, recovering, everWritten>>

\* Stale expected_revision: 409 with the actual revision; nothing is written.
RejectStale(w) ==
    /\ w \in Writers
    /\ staged[w]
    /\ recovering = FALSE
    /\ lock = "free"
    /\ Bug \notin {"no_fence", "stale_write"}
    /\ baseRev[w] /= revision
    /\ staged' = [v \in Writers |-> IF v = w THEN FALSE ELSE staged[v]]
    /\ hasRead' = [v \in Writers |-> IF v = w THEN FALSE ELSE hasRead[v]]
    /\ mirrorRev' = [v \in Writers |-> IF v = w THEN revision ELSE mirrorRev[v]]
    /\ mirrorConfig' = [v \in Writers |-> IF v = w THEN config ELSE mirrorConfig[v]]
    /\ lastDecision' = [v \in Writers |-> IF v = w THEN "conflict" ELSE lastDecision[v]]
    /\ UNCHANGED <<config, revision, accepted, lock, snapshotConfig, baseRev, wrote, recovering, staleAccepted, everWritten>>

\* Read-modify-write under the lock: the writer applies only its own field to
\* the *current* config, so a concurrent save of another field is preserved.
\* With Bug = "stale_write" the whole stale snapshot is written instead.
WriteConfig(w) ==
    /\ w \in Writers
    /\ lock = w
    /\ wrote[w] = FALSE
    /\ recovering = FALSE
    /\ accepted < MaxRevision
    /\ config' =
         IF Bug = "stale_write"
         THEN [e \in Entries |->
                 IF e = Owner(w) THEN Value(w) ELSE snapshotConfig[w][e]]
         ELSE [e \in Entries |->
                 IF e = Owner(w) THEN Value(w) ELSE config[e]]
    /\ accepted' = accepted + 1
    /\ wrote' = [v \in Writers |-> IF v = w THEN TRUE ELSE wrote[v]]
    /\ everWritten' = everWritten \cup {Owner(w)}
    /\ UNCHANGED <<revision, lock, snapshotConfig, baseRev, staged, hasRead, mirrorRev, mirrorConfig, recovering, staleAccepted, lastDecision>>

\* Atomic rename of config.revision after config.yaml.
BumpRevision(w) ==
    /\ w \in Writers
    /\ lock = w
    /\ wrote[w]
    /\ recovering = FALSE
    /\ revision < MaxRevision
    /\ revision' = revision + 1
    /\ lock' = "free"
    /\ wrote' = [v \in Writers |-> IF v = w THEN FALSE ELSE wrote[v]]
    /\ staged' = [v \in Writers |-> IF v = w THEN FALSE ELSE staged[v]]
    /\ hasRead' = [v \in Writers |-> IF v = w THEN FALSE ELSE hasRead[v]]
    /\ mirrorRev' = [v \in Writers |-> IF v = w THEN revision + 1 ELSE mirrorRev[v]]
    /\ mirrorConfig' = [v \in Writers |->
                         IF v = w
                         THEN (IF Bug = "mirror_wrong" THEN snapshotConfig[w] ELSE config)
                         ELSE mirrorConfig[v]]
    /\ lastDecision' = [v \in Writers |-> IF v = w THEN "ok" ELSE "none"]
    /\ UNCHANGED <<config, accepted, snapshotConfig, baseRev, recovering, staleAccepted, everWritten>>

\* The process dies between the two renames.  A durable intent marker (the
\* fixed implementation) makes recovery finish the revision bump before any
\* reader or writer is served; without it the new config is visible under the
\* old revision.
CrashAfterConfig(w) ==
    /\ w \in Writers
    /\ lock = w
    /\ wrote[w]
    /\ recovering = FALSE
    /\ lock' = "free"
    /\ wrote' = [v \in Writers |-> IF v = w THEN FALSE ELSE wrote[v]]
    /\ staged' = [v \in Writers |-> IF v = w THEN FALSE ELSE staged[v]]
    /\ hasRead' = [v \in Writers |-> IF v = w THEN FALSE ELSE hasRead[v]]
    /\ recovering' = IF Bug = "crash_window" THEN FALSE ELSE TRUE
    /\ UNCHANGED <<config, revision, accepted, snapshotConfig, baseRev, mirrorRev, mirrorConfig, staleAccepted, everWritten, lastDecision>>

Recover ==
    /\ recovering = TRUE
    /\ revision' = accepted
    /\ recovering' = FALSE
    /\ UNCHANGED <<config, accepted, lock, snapshotConfig, baseRev, staged, wrote, hasRead, mirrorRev, mirrorConfig, staleAccepted, everWritten, lastDecision>>

\* settings/document-updated or a client reload brings the mirror up to date.
SyncMirror(w) ==
    /\ w \in Writers
    /\ recovering = FALSE
    /\ mirrorRev' = [v \in Writers |-> IF v = w THEN revision ELSE mirrorRev[v]]
    /\ mirrorConfig' = [v \in Writers |-> IF v = w THEN config ELSE mirrorConfig[v]]
    /\ UNCHANGED <<config, revision, accepted, lock, snapshotConfig, baseRev, staged, wrote, hasRead, recovering, staleAccepted, everWritten, lastDecision>>

Next ==
    \/ \E w \in Writers: Read(w) \/ Edit(w) \/ AcceptStart(w) \/ RejectStale(w)
                        \/ WriteConfig(w) \/ BumpRevision(w) \/ CrashAfterConfig(w)
                        \/ SyncMirror(w)
    \/ Recover

Spec == Init /\ [][Next]_vars

\* --- safety ----------------------------------------------------------------
TypeOK ==
    /\ config \in [Entries -> {"none", "v1", "v2"}]
    /\ revision \in 0..MaxRevision
    /\ accepted \in 0..MaxRevision
    /\ lock \in Writers \cup {"free"}
    /\ snapshotConfig \in [Writers -> [Entries -> {"none", "v1", "v2"}]]
    /\ baseRev \in [Writers -> 0..MaxRevision]
    /\ staged \in [Writers -> BOOLEAN]
    /\ wrote \in [Writers -> BOOLEAN]
    /\ hasRead \in [Writers -> BOOLEAN]
    /\ mirrorRev \in [Writers -> 0..MaxRevision]
    /\ mirrorConfig \in [Writers -> [Entries -> {"none", "v1", "v2"}]]
    /\ recovering \in BOOLEAN
    /\ staleAccepted \in BOOLEAN
    /\ everWritten \subseteq Entries
    /\ lastDecision \in [Writers -> {"none", "conflict", "ok"}]

\* A successful commit applies to the latest config (never a stale snapshot):
\* entries that were ever committed are never reverted to "none".
NoLostUpdate ==
    \A e \in everWritten: config[e] = (IF e = "e1" THEN "v1" ELSE "v2")

\* Two files must never be observable as one inconsistent pair: whenever the
\* system is serving (lock free, not recovering) the stored revision equals the
\* number of config writes, and on disk config.yaml and config.revision agree.
ConfigRevisionAtomic ==
    (lock = "free" /\ recovering = FALSE) => (revision = accepted)

RevisionMonotonic ==
    /\ revision <= accepted
    /\ accepted <= MaxRevision
    /\ revision <= MaxRevision

\* A stale expected_revision never mutates config/revision (the RejectStale
\* action assigns neither) and never gets accepted.
StaleRejected ==
    /\ staleAccepted = FALSE
    /\ \A w \in Writers:
         ((staged[w] /\ baseRev[w] /= revision /\ lock = "free" /\
           recovering = FALSE) => lastDecision[w] /= "ok")

\* The 409 response carries the actual revision and config: a rejected writer's
\* mirror is refreshed, and a writer only works from a snapshot it read.
ConflictReturnsCurrent ==
    /\ \A w \in Writers:
         (lastDecision[w] = "conflict" =>
            (lock = "free" /\ recovering = FALSE /\
             mirrorRev[w] = revision /\ mirrorConfig[w] = config))
    /\ \A w \in Writers: (staged[w] => hasRead[w])
    /\ \A w \in Writers: (wrote[w] => staged[w])

\* After a successful response, or after a settings/document-updated sync, the
\* mirror equals the committed document at that revision.  During a write
\* (lock held / recovery pending) the intermediate state is not observable.
MirrorConsistent ==
    \A w \in Writers:
        mirrorRev[w] <= revision /\
        ((lock = "free" /\ recovering = FALSE /\ mirrorRev[w] = revision) =>
            mirrorConfig[w] = config)

\* The lock is held by at most one writer and only the holder writes/bumps.
LockSerializes ==
    /\ lock = "free" \/ lock \in Writers
    /\ (lock /= "free" => (\A v \in Writers: v /= lock => wrote[v] = FALSE))
    /\ (\A w \in Writers: (wrote[w] => lock = w))

Safety ==
    /\ TypeOK
    /\ NoLostUpdate
    /\ ConfigRevisionAtomic
    /\ RevisionMonotonic
    /\ StaleRejected
    /\ ConflictReturnsCurrent
    /\ MirrorConsistent
    /\ LockSerializes

\* Revision never goes backwards across a transition (liveness-style action
\* property checked by TLC PROPERTY in SettingsWrite.cfg).
RevisionNeverDecreases == [][revision' >= revision]_vars

\* --- reachability witnesses -------------------------------------------------
\* Used only by formal/witnesses/*.cfg (anti-vacuity).
ReachConflict == ~(lastDecision["w1"] = "conflict" \/ lastDecision["w2"] = "conflict")
ReachRecovering == recovering = FALSE
ReachBothCommitted == ~(config["e1"] = "v1" /\ config["e2"] = "v2")
ReachRevisionTwo == revision < 2

===========================================================================

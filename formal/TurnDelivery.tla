--------------------------- MODULE TurnDelivery ---------------------------
\* Turn delivery protocol of the Dark Harness server (I3, docs/plans/
\* 2026-12-22-latency-fix.md §3):
\*
\*   user message -> model attempt -> (retry/timeout)* -> assistant text
\*   -> tool_use -> approval? -> ask_user? -> tool_result -> next step
\*   -> terminal (completed / error / cancelled / max_steps) -> turn_end.
\*
\* The persisted journal is the source of truth; live SSE events (attempt,
\* retry, heartbeat) are deliberately NOT journal tokens.  Real seconds are
\* NOT modelled: 25 s header timeout / 60 s idle timeout / 1 s heartbeat are
\* checked by the timed tests in crates/server/tests/turn_delivery.rs and
\* scripts/web-e2e.py (I3-01..I3-10).  TLC only proves the protocol order.
\*
\* `Bug` is a negative-control switch used only by formal/counterexamples/*
\* (the positive configurations set Bug = "none"):
\*   "compaction_drop_end"  - pre-I3 compaction error closes the turn without
\*                            assistant_attempt/turn_end (t4 fixed the code)
\*   "cancel_keeps_pending" - cancel commit forgets to clear the pending slot
\*   "cancel_drops_result"  - cancel commit clears toolOpen without writing
\*                            the synthetic tool_result for the open tool_use
\*   "queue_jump"           - drain starts the last queued prompt, not the head
\*   "cancel_defers"        - a cancelled turn keeps starting attempts/tools
\*                            before it finally commits the cancellation
\*
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANTS Prompts, MaxAttempts, MaxSteps, Bug

\* Active (non-terminal) phases of the turn state machine.
ActivePhases ==
    {"model_wait", "retry_wait", "streaming", "tool_pending", "awaiting_question"}
TerminalPhases == {"done", "error", "cancelled", "max_steps"}
EndTokens ==
    {"turn_end_completed", "turn_end_error", "turn_end_cancelled", "turn_end_max_steps"}

VARIABLES
    phase, busy, queue, current, expectedNext, expectedAtStart, fromQueue,
    attempt, steps, pendingQuestion, pendingApproval, toolOpen,
    toolUseCount, toolResultCount, cancelRequested, log, progressAfterCancel

vars == <<phase, busy, queue, current, expectedNext, expectedAtStart, fromQueue,
          attempt, steps, pendingQuestion, pendingApproval, toolOpen,
          toolUseCount, toolResultCount, cancelRequested, log, progressAfterCancel>>

Init ==
    /\ phase = "idle"
    /\ busy = FALSE
    /\ queue = <<>>
    /\ current = "none"
    /\ expectedNext = "none"
    /\ expectedAtStart = "none"
    /\ fromQueue = FALSE
    /\ attempt = 0
    /\ steps = 0
    /\ pendingQuestion = FALSE
    /\ pendingApproval = FALSE
    /\ toolOpen = FALSE
    /\ toolUseCount = 0
    /\ toolResultCount = 0
    /\ cancelRequested = FALSE
    /\ log = {}
    /\ progressAfterCancel = FALSE

\* --- starting a turn -------------------------------------------------------
UserSend(p) ==
    /\ phase = "idle"
    /\ p \in Prompts
    /\ p \notin {queue[i] : i \in 1..Len(queue)}
    /\ current' = p
    /\ phase' = "model_wait"
    /\ busy' = TRUE
    /\ attempt' = 0
    /\ steps' = 0
    /\ pendingQuestion' = FALSE
    /\ pendingApproval' = FALSE
    /\ toolOpen' = FALSE
    /\ toolUseCount' = 0
    /\ toolResultCount' = 0
    /\ cancelRequested' = FALSE
    /\ progressAfterCancel' = FALSE
    /\ fromQueue' = FALSE
    /\ log' = {"turn_start", "user_message"}
    /\ UNCHANGED <<queue, expectedNext, expectedAtStart>>

\* The shell persists a follow-up while a turn is busy.
QueueAdd(p) ==
    /\ phase \in ActivePhases \/ phase \in TerminalPhases
    /\ p \in Prompts
    /\ p \notin {queue[i] : i \in 1..Len(queue)}
    /\ p # current
    /\ Len(queue) < Cardinality(Prompts)
    /\ queue' = Append(queue, p)
    /\ expectedNext' = IF Len(queue) = 0 THEN p ELSE expectedNext
    /\ UNCHANGED <<phase, busy, current, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested, log, progressAfterCancel>>

\* After the terminal state is written the server clears busy and asks for the
\* next persisted prompt; the FIFO head is the only prompt that can start.
DrainNext ==
    /\ phase = "idle"
    /\ queue # <<>>
    /\ expectedNext = Head(queue)
    /\ current' = Head(queue)
    /\ queue' = Tail(queue)
    /\ expectedNext' = IF Len(Tail(queue)) > 0 THEN Head(Tail(queue)) ELSE "none"
    /\ expectedAtStart' = Head(queue)
    /\ phase' = "model_wait"
    /\ busy' = TRUE
    /\ fromQueue' = TRUE
    /\ attempt' = 0
    /\ steps' = 0
    /\ pendingQuestion' = FALSE
    /\ pendingApproval' = FALSE
    /\ toolOpen' = FALSE
    /\ toolUseCount' = 0
    /\ toolResultCount' = 0
    /\ cancelRequested' = FALSE
    /\ progressAfterCancel' = FALSE
    /\ log' = {"turn_start", "user_message"}

\* Negative control: drain skips the queue head (pre-I3 queue race class).
DrainJump ==
    /\ Bug = "queue_jump"
    /\ phase = "idle"
    /\ Len(queue) >= 2
    /\ current' = queue[Len(queue)]
    /\ queue' = Tail(queue)
    /\ expectedNext' = Head(Tail(queue))
    /\ expectedAtStart' = Head(queue)
    /\ phase' = "model_wait"
    /\ busy' = TRUE
    /\ fromQueue' = TRUE
    /\ attempt' = 0
    /\ steps' = 0
    /\ pendingQuestion' = FALSE
    /\ pendingApproval' = FALSE
    /\ toolOpen' = FALSE
    /\ toolUseCount' = 0
    /\ toolResultCount' = 0
    /\ cancelRequested' = FALSE
    /\ progressAfterCancel' = FALSE
    /\ log' = {"turn_start", "user_message"}

\* --- model request / attempts ---------------------------------------------
ModelStart ==
    /\ phase = "model_wait"
    /\ attempt = 0
    /\ cancelRequested = FALSE
    /\ phase' = "streaming"
    /\ attempt' = 1
    /\ progressAfterCancel' = (progressAfterCancel \/ (cancelRequested /\ Bug = "cancel_defers"))
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested, log>>

\* Compaction runs at the top of a step, before any attempt.  I3/t4 fixed the
\* early return: the error branch now goes through end_with_attempt.
CompactionFail ==
    /\ phase = "model_wait"
    /\ attempt = 0
    /\ cancelRequested = FALSE
    /\ phase' = "error"
    /\ log' = IF Bug = "compaction_drop_end"
             THEN log
             ELSE log \cup {"assistant_attempt", "turn_end_error"}
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested, progressAfterCancel>>

\* Final prose response: assistant_message + turn_end(Completed).
ModelText ==
    /\ phase = "streaming"
    /\ (cancelRequested = FALSE \/ Bug = "cancel_defers")
    /\ phase' = "done"
    /\ log' = log \cup {"assistant_message", "turn_end_completed"}
    /\ progressAfterCancel' = (progressAfterCancel \/ cancelRequested)
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested>>

\* A tool call: assistant_message + tool_use; approval is policy-dependent and
\* modelled nondeterministically.  The step counter advances here.
ModelToolUse ==
    /\ phase = "streaming"
    /\ steps < MaxSteps
    /\ (cancelRequested = FALSE \/ Bug = "cancel_defers")
    /\ phase' = "tool_pending"
    /\ steps' = steps + 1
    /\ toolOpen' = TRUE
    /\ toolUseCount' = toolUseCount + 1
    /\ pendingApproval' \in BOOLEAN
    /\ log' = log \cup {"assistant_message", "tool_use"}
    /\ progressAfterCancel' = (progressAfterCancel \/ cancelRequested)
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, pendingQuestion, toolResultCount, cancelRequested>>

\* Header/idle timeout of one attempt: retry while the attempt budget remains,
\* otherwise the turn ends with assistant_attempt + turn_end(Error).
StreamTimeout ==
    /\ phase = "streaming"
    /\ (cancelRequested = FALSE \/ Bug = "cancel_defers")
    /\ phase' = IF attempt < MaxAttempts THEN "retry_wait" ELSE "error"
    /\ log' = IF attempt < MaxAttempts
              THEN log
              ELSE log \cup {"assistant_attempt", "turn_end_error"}
    /\ progressAfterCancel' = (progressAfterCancel \/ cancelRequested)
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested>>

RetryStart ==
    /\ phase = "retry_wait"
    /\ attempt < MaxAttempts
    /\ (cancelRequested = FALSE \/ Bug = "cancel_defers")
    /\ phase' = "streaming"
    /\ attempt' = attempt + 1
    /\ progressAfterCancel' = (progressAfterCancel \/ cancelRequested)
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested, log>>

\* --- tool execution / approval / ask_user ---------------------------------
ApproveTool ==
    /\ phase = "tool_pending"
    /\ pendingApproval = TRUE
    /\ cancelRequested = FALSE
    /\ pendingApproval' = FALSE
    /\ UNCHANGED <<phase, busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, toolOpen, toolUseCount, toolResultCount, cancelRequested, log, progressAfterCancel>>

\* Denied (or timed-out) approval still produces the paired tool_result.
DenyTool ==
    /\ phase = "tool_pending"
    /\ pendingApproval = TRUE
    /\ cancelRequested = FALSE
    /\ pendingApproval' = FALSE
    /\ toolOpen' = FALSE
    /\ toolResultCount' = toolResultCount + 1
    /\ log' = log \cup {"tool_result"} \cup
               (IF steps = MaxSteps THEN {"turn_end_max_steps"} ELSE {})
    /\ phase' = IF steps < MaxSteps THEN "model_wait" ELSE "max_steps"
    /\ attempt' = IF steps < MaxSteps THEN 0 ELSE attempt
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingQuestion, toolUseCount, cancelRequested, progressAfterCancel>>

\* The tool ran (no approval needed or approved): tool_result -> next step.
ToolResult ==
    /\ phase = "tool_pending"
    /\ pendingApproval = FALSE
    /\ cancelRequested = FALSE
    /\ toolOpen' = FALSE
    /\ toolResultCount' = toolResultCount + 1
    /\ log' = log \cup {"tool_result"} \cup
               (IF steps = MaxSteps THEN {"turn_end_max_steps"} ELSE {})
    /\ phase' = IF steps < MaxSteps THEN "model_wait" ELSE "max_steps"
    /\ attempt' = IF steps < MaxSteps THEN 0 ELSE attempt
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingQuestion, pendingApproval, toolUseCount, cancelRequested, progressAfterCancel>>

\* ask_user parks the turn on a pending question (300 s timeout in code; here a
\* nondeterministic timeout action).
AskUser ==
    /\ phase = "tool_pending"
    /\ pendingApproval = FALSE
    /\ cancelRequested = FALSE
    /\ phase' = "awaiting_question"
    /\ pendingQuestion' = TRUE
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingApproval, toolOpen, toolUseCount, toolResultCount, cancelRequested, log, progressAfterCancel>>

Answer ==
    /\ phase = "awaiting_question"
    /\ pendingQuestion = TRUE
    /\ cancelRequested = FALSE
    /\ pendingQuestion' = FALSE
    /\ toolOpen' = FALSE
    /\ toolResultCount' = toolResultCount + 1
    /\ log' = log \cup {"tool_result"} \cup
               (IF steps = MaxSteps THEN {"turn_end_max_steps"} ELSE {})
    /\ phase' = IF steps < MaxSteps THEN "model_wait" ELSE "max_steps"
    /\ attempt' = IF steps < MaxSteps THEN 0 ELSE attempt
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingApproval, toolUseCount, cancelRequested, progressAfterCancel>>

\* The 300 s ask_user timeout yields an error tool_result (answer = None).
QuestionTimeout ==
    /\ phase = "awaiting_question"
    /\ pendingQuestion = TRUE
    /\ cancelRequested = FALSE
    /\ pendingQuestion' = FALSE
    /\ toolOpen' = FALSE
    /\ toolResultCount' = toolResultCount + 1
    /\ log' = log \cup {"tool_result"} \cup
               (IF steps = MaxSteps THEN {"turn_end_max_steps"} ELSE {})
    /\ phase' = IF steps < MaxSteps THEN "model_wait" ELSE "max_steps"
    /\ attempt' = IF steps < MaxSteps THEN 0 ELSE attempt
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, steps, pendingApproval, toolUseCount, cancelRequested, progressAfterCancel>>

\* --- cancellation ----------------------------------------------------------
\* CancelRequested is the cancellation token; it is monotonic and no progress
\* action above may run once it is set (CancelMonotonic).
CancelRequestedAction ==
    /\ phase \in ActivePhases
    /\ cancelRequested = FALSE
    /\ cancelRequested' = TRUE
    /\ UNCHANGED <<phase, busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, pendingQuestion, pendingApproval, toolOpen, toolUseCount, toolResultCount, log, progressAfterCancel>>

\* The cancellation commit: synthetic tool_result for an open tool_use (incl.
\* ask_user), pending question/approval cleared, turn_end(Cancelled).
CancelCommit ==
    /\ phase \in ActivePhases
    /\ cancelRequested = TRUE
    /\ phase' = "cancelled"
    /\ log' = log
             \cup (IF toolOpen /\ Bug # "cancel_drops_result"
                   THEN {"tool_result_synthetic"} ELSE {})
             \cup {"turn_end_cancelled"}
    /\ toolOpen' = FALSE
    /\ toolResultCount' = IF toolOpen /\ Bug /= "cancel_drops_result"
                           THEN toolResultCount + 1 ELSE toolResultCount
    /\ pendingQuestion' = IF Bug = "cancel_keeps_pending" THEN pendingQuestion ELSE FALSE
    /\ pendingApproval' = IF Bug = "cancel_keeps_pending" THEN pendingApproval ELSE FALSE
    /\ UNCHANGED <<busy, queue, current, expectedNext, expectedAtStart, fromQueue, attempt, steps, toolUseCount, cancelRequested, progressAfterCancel>>

\* --- terminal release -------------------------------------------------------
Release ==
    /\ phase \in TerminalPhases
    /\ phase' = "idle"
    /\ busy' = FALSE
    /\ current' = "none"
    /\ fromQueue' = FALSE
    /\ expectedAtStart' = "none"
    /\ cancelRequested' = FALSE
    /\ attempt' = 0
    /\ steps' = 0
    /\ pendingQuestion' = FALSE
    /\ pendingApproval' = FALSE
    /\ toolOpen' = FALSE
    /\ progressAfterCancel' = FALSE
    /\ UNCHANGED <<queue, expectedNext, toolUseCount, toolResultCount, log>>

Next ==
    \/ \E p \in Prompts: UserSend(p) \/ QueueAdd(p)
    \/ DrainNext \/ DrainJump
    \/ ModelStart \/ CompactionFail \/ ModelText \/ ModelToolUse \/ StreamTimeout
    \/ RetryStart \/ ApproveTool \/ DenyTool \/ ToolResult \/ AskUser \/ Answer
    \/ QuestionTimeout \/ CancelRequestedAction \/ CancelCommit \/ Release

Spec == Init /\ [][Next]_vars

\* --- safety ----------------------------------------------------------------
TypeOK ==
    /\ phase \in {"idle"} \cup ActivePhases \cup TerminalPhases
    /\ busy \in BOOLEAN
    /\ queue \in Seq(Prompts)
    /\ Len(queue) <= Cardinality(Prompts)
    /\ current \in Prompts \cup {"none"}
    /\ expectedNext \in Prompts \cup {"none"}
    /\ expectedAtStart \in Prompts \cup {"none"}
    /\ fromQueue \in BOOLEAN
    /\ attempt \in 0..MaxAttempts
    /\ steps \in 0..MaxSteps
    /\ pendingQuestion \in BOOLEAN
    /\ pendingApproval \in BOOLEAN
    /\ toolOpen \in BOOLEAN
    /\ toolUseCount \in 0..MaxSteps
    /\ toolResultCount \in 0..MaxSteps
    /\ cancelRequested \in BOOLEAN
    /\ log \subseteq {"turn_start", "user_message", "assistant_message",
                     "assistant_attempt", "tool_use", "tool_result",
                     "tool_result_synthetic", "turn_end_completed",
                     "turn_end_error", "turn_end_cancelled",
                     "turn_end_max_steps"}
    /\ progressAfterCancel \in BOOLEAN

\* One session has at most one active turn; busy mirrors the non-idle phase.
BusyExclusive ==
    /\ busy = (phase /= "idle")
    /\ (current /= "none") = (phase /= "idle")

\* No assistant/tool/attempt record exists without the turn's opening pair.
AssistantOnlyAfterStart ==
    (("assistant_message" \in log \/ "assistant_attempt" \in log \/
      "tool_use" \in log \/ "tool_result" \in log \/
      "tool_result_synthetic" \in log) =>
        ("turn_start" \in log /\ "user_message" \in log))

\* Every emitted tool_use is paired with exactly one tool_result (the synthetic
\* one on cancel); while parked on a tool/question the toolOpen flag is set.
ToolUseMatched ==
    /\ toolOpen => (toolUseCount = toolResultCount + 1)
    /\ toolOpen = FALSE => (toolUseCount = toolResultCount)
    /\ (phase \notin {"tool_pending", "awaiting_question"} => toolOpen = FALSE)
    /\ (toolOpen => ("tool_use" \in log /\ "tool_result_synthetic" \notin log))
    /\ ("tool_result" \in log => "tool_use" \in log)
    /\ ("tool_result_synthetic" \in log => "tool_use" \in log)
    /\ (toolResultCount > 0 <=> ("tool_result" \in log \/ "tool_result_synthetic" \in log))
    /\ (phase \in TerminalPhases => toolUseCount = toolResultCount)

\* A terminal phase has no pending question/approval and no open tool.
TerminalClean ==
    phase \in TerminalPhases =>
        (pendingQuestion = FALSE /\ pendingApproval = FALSE /\ toolOpen = FALSE)

\* A terminal phase always has exactly its turn_end record; an error terminal
\* also has assistant_attempt or assistant_message (end_with_attempt).
TerminalRecorded ==
    /\ Cardinality(log \cap EndTokens) <= 1
    /\ (phase = "done" => "turn_end_completed" \in log)
    /\ (phase = "error" =>
          ("turn_end_error" \in log /\
           ("assistant_attempt" \in log \/ "assistant_message" \in log)))
    /\ (phase = "cancelled" => "turn_end_cancelled" \in log)
    /\ (phase = "max_steps" => "turn_end_max_steps" \in log)
    /\ (phase \in {"idle"} => ("turn_start" \in log => Cardinality(log \cap EndTokens) = 1))

\* Queue order: only the head can start, queued prompts are distinct and never
\* duplicate the running prompt.
QueueFIFO ==
    /\ \A i, j \in 1..Len(queue): i /= j => queue[i] /= queue[j]
    /\ (queue # <<>> => (expectedNext = Head(queue) /\
                         \A i \in 1..Len(queue): queue[i] /= current))
    /\ (fromQueue /\ phase /= "idle" => current = expectedAtStart)

\* Cancellation is monotonic: after the token is set no attempt/tool/assistant
\* progress happens; only the cancellation commit remains.
CancelMonotonic ==
    /\ progressAfterCancel = FALSE
    /\ (cancelRequested = TRUE => phase \in ActivePhases \/ phase = "cancelled")
    /\ (phase = "cancelled" => cancelRequested = TRUE)

\* No accepted turn can vanish from the journal: while active or terminal the
\* opening pair is present, and after Release the terminal token is still there.
NoLostTurnRecord ==
    /\ (phase /= "idle" => ("turn_start" \in log /\ "user_message" \in log))
    /\ (phase = "idle" /\ Cardinality(log) > 0 =>
          ("turn_start" \in log /\ Cardinality(log \cap EndTokens) = 1))

Safety ==
    /\ TypeOK
    /\ BusyExclusive
    /\ AssistantOnlyAfterStart
    /\ ToolUseMatched
    /\ TerminalClean
    /\ TerminalRecorded
    /\ QueueFIFO
    /\ CancelMonotonic
    /\ NoLostTurnRecord

\* --- liveness ---------------------------------------------------------------
\* Every action that can move an active turn forward is weakly fair: the model
\* provider/user answers, the retry budget is finite (attempt <= MaxAttempts),
\* and each tool step consumes one of MaxSteps.  This is "eventually", NOT
\* "within N seconds".
Fairness ==
    /\ WF_vars(ModelStart)
    /\ WF_vars(CompactionFail)
    /\ WF_vars(ModelText)
    /\ WF_vars(ModelToolUse)
    /\ WF_vars(StreamTimeout)
    /\ WF_vars(RetryStart)
    /\ WF_vars(ApproveTool)
    /\ WF_vars(DenyTool)
    /\ WF_vars(ToolResult)
    /\ WF_vars(AskUser)
    /\ WF_vars(Answer)
    /\ WF_vars(QuestionTimeout)
    /\ WF_vars(CancelCommit)
    /\ WF_vars(Release)

LiveSpec == Spec /\ Fairness

\* While a turn is accepted (active phase) its turn_end is eventually in the
\* journal.  The property is stated on the journal tokens, not on the transient
\* terminal phase, because Release follows immediately.
AcceptedTurnTerminal ==
    (phase \in ActivePhases) ~> (log \cap EndTokens /= {})

\* A pending ask_user question is eventually answered or the turn cancels/ends.
PendingQuestionResolved ==
    (pendingQuestion = TRUE) ~>
        (pendingQuestion = FALSE \/ phase \in TerminalPhases)

\* --- reachability witnesses -------------------------------------------------
\* Used only by formal/witnesses/*.cfg: each predicate is true in Init and
\* false in the named state, so a TLC counterexample proves that state is
\* reachable (anti-vacuity of the safety invariants).
ReachQuestion == phase /= "awaiting_question"
ReachToolPending == phase /= "tool_pending"
ReachRetryWait == phase /= "retry_wait"
ReachCancelled == phase /= "cancelled"
ReachError == phase /= "error"
ReachDone == phase /= "done"
ReachMaxSteps == phase /= "max_steps"
ReachQueueFull == Len(queue) < 2

===========================================================================

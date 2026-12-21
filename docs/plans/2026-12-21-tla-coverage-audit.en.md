[Русский](2026-12-21-tla-coverage-audit.md) | English

# TLA+ coverage audit after DSH 0.3.0-rc.4 parity (2026-12-21)

> **Status as of 22.12.2026 (I4/t5): the gaps are closed.** Added
> `formal/TurnDelivery.tla` (+ `TurnDelivery.cfg`, `TurnDeliveryLive.cfg`),
> `formal/MarketInstall.tla` (+ cfg/Live) and `formal/SettingsWrite.tla` (+ cfg),
> negative controls `formal/counterexamples/*` and witness states
> `formal/witnesses/*`; all pairs are in `formal/run_tlc.sh`; report —
> [`docs/plans/2026-12-22-tla-coverage.en.md`](2026-12-22-tla-coverage.en.md).
> The statements below are the historical audit snapshot of 21.12.2026: the
> turn loop, queue, `ask_user`, retry/timeout/cancel, market and Settings writes
> are now covered by TLA (liveness = "eventually under fairness"); real seconds
> are still not expressible in TLA and are checked by timed tests.

**Question:** does the TLA+ specification cover a slow agent reply to a user
request (for example, “give me a link to the bugs document”), when the answer
does not arrive immediately?

**Verdict: no.** TLA+ covers three protocols — the approval gate, capability
tickets and the Cordis sidecar lifecycle. `formal/` has no model of the agent
turn, the LLM call, SSE delivery, the message queue or waiting for a user
answer (`ask_user`). TLA+ neither proves nor disproves response latency.

## 1. What was checked

- `formal/*.tla` — exactly three models: `ApprovalGate.tla`, `ClientAssets.tla`,
  `CordisSupervisor.tla`; five configurations (`ApprovalGate.cfg`,
  `ApprovalGateLive.cfg`, `ClientAssets.cfg`, `CordisSupervisor.cfg`,
  `CordisSupervisorLiveness.cfg`).
- `./formal/run_tlc.sh` → `all models checked` (2026-12-21).
- Coverage tables in `docs/formal/README.md` §Models and
  `docs/formal/AUDIT.md` §4.

## 2. What is covered

| Model | Modelled protocol | Does not model |
|---|---|---|
| `ApprovalGate.tla` | `mode`, `proposed`, `pending`, `approved`, `denied`, `executed`: approval gate, cancellation and turn completion | LLM, streaming, queue, `ask_user`, answer delivery, time |
| `ClientAssets.tla` | capability tickets: scope, provenance, TTL | LLM, dialog, delivery |
| `CordisSupervisor.tla` | sidecar lifecycle, zero-downtime reload, tool registry generations | LLM, dialog, delivery |

## 3. Gaps for the reported complaint

1. **Turn loop / LLM / SSE.** `docs/formal/AUDIT.md` (line 118) marks the LLM
   layer “— (network, SSE)”: wire/replay/mock tests only, not TLA. Agent steps,
   timeouts, retries, stream events and message delivery to the UI are absent.
   `ApprovalGate` stops at `mode` and the approval sets — it has no wall-clock
   time, no step count, and no “an answer eventually arrives” property.
2. **`ask_user` / pending question.** `ApprovalGate` has only pending approvals
   (line 9: `mode, proposed, pending, approved, denied, executed`). A question
   to the user, its answer and turn resumption are not in TLA — only Rust tests
   (`cancellation_clears_a_pending_question` etc., `docs/testing/test-cases.md`).
3. **Liveness is not about latency.** `PendingEventuallyDecided` and `Fairness`
   (`WF_vars(Approve(c)) /\ WF_vars(Deny(c))`, `ApprovalGate.tla:108-115`) hold,
   per the comment, “when the UI stays responsive”. TLA+ has no clocks: it
   cannot express “reply within N seconds”, only “eventually under fairness”.
4. **New 0.3.0-rc.4 surfaces** (file sidebar, “/” menu, `/plan`, `/feedback`,
   parallel MCP startup) have no TLA model — outside the current scope in
   `docs/formal/README.md`.

## 4. Observation, 2026-12-21

In session `ses_01a294a7-4673-7386-8591-9fcb0849c7fe`, after `tool_result` seq 92
(`2026-12-21T11:44:34Z`), the next `assistant_message` had not appeared 2 min
17 s later (observed 11:46:51Z), nor later. The turn is not finished. This
falls into the “no/late reply” class — outside TLA; the formal model gives no
guarantee here.

## 5. What closing it would take

- Add a model such as `TurnDelivery.tla` (or `QuestionGate.tla`): actions
  `UserSend`, `BeginStep`, `AskUser`, `Answer`, `Continue`, `Finish`, `Cancel`,
  `Fail`; invariants “no pending question in a finished turn”, “an answer is not
  lost”; liveness “under user/provider fairness, waiting for the question/answer
  terminates”. Then add the pair to `formal/run_tlc.sh` and the coverage table.
- Actual latency needs measurements/timeouts (SSE timings, profiling, the
  120-second timeout in `llm-deepseek`), not TLA.

Until that model exists, response latency is **outside the formally verified
contract** — not “covered by TLA+”.

**Closed 22.12.2026:** `TurnDelivery` covers the turn loop, queue, `ask_user`,
retry/timeout/cancel and liveness; `MarketInstall` and `SettingsWrite` close the
market and Settings writes; see the report
[`2026-12-22-tla-coverage.en.md`](2026-12-22-tla-coverage.en.md). Latency in
seconds is still verified by timed tests, not TLA.

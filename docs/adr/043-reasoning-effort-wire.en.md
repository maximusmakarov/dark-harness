[Русский](043-reasoning-effort-wire.md) | English

# 043. Reasoning effort on the wire: connection config, not the request

- **Status:** Accepted
- **Date:** 2026-11-22
- **Refines:** [PARITY](../PARITY.en.md) §"Web UI: settings", [MODELS-PORT](../MODELS-PORT.en.md) stage 3
- **Affects:** CONFIG.md, SERVER.md, PARITY.md, MODELS-PORT.md, TECH-DEBT.md, ROUNDS.md

## Context

The Models section port (`ui-settings-models`, rounds 140–147) brought everything to the UI and to `models.yaml` except the last link: the reasoning-level editor saved the "level → provider value" map, but **no adapter sent effort in the request**. This was a recorded tech-debt line, not a conscious boundary.

The question: where the selected level lives and how it gets into the request body.

Constraints:

- `dshr_llm::Request` (`crates/llm/src/types.rs`) is a shared wire type for both adapters and the agent; adding a field to it drags in `crates/agent` (including the `Request` literal with all fields in `title.rs`) and changes the public contract for a value that does not change within a session.
- The level is a property of the connection and the model, not of an individual turn: the user selects it in Models, not in the dialog.
- `run`/`tui`/`acp` build adapters from env keys and deliberately do not read `models.yaml`; their behavior was not agreed to change.
- Upstream `0.2.2-rc.3` @ `39163dd` keeps effort on `connection.defaults` (`reasoningEffort`) and rewrites the config to the effective value if the requested one did not match the actual one.

## Decision

Effort is a **connection config field**: `DeepSeekConfig.reasoning_effort` and `OpenAiConfig.reasoning_effort`, a regular `Option<String>` with the **provider value** (what sits in `models.yaml` to the right of the level), not the local level name. `dshr serve` resolves the chain

```
config.yaml → model.reasoning_effort   (локальный уровень)
  → models.yaml → providers.<route>.models[].reasoning_efforts.<level>   (значение провайдера)
  → <Adapter>Config.reasoning_effort     (провод)
```

at startup, next to the endpoint, the key and the retry plan. `dshr_llm::Request`, `dshr_agent` and `title.rs` are untouched; `run`/`tui`/`acp` continue to build adapters without effort (the field remains `None`).

Behavior on the wire (by protocol):

- **DeepSeek Messages:** `thinking: {type: enabled|disabled}` plus `output_config: {effort}`; for `off` — only `thinking: disabled`, `output_config` is not sent.
- **OpenAI-compatible:** by model family — a flat `reasoning_effort` for an id containing `gpt-oss`; a nested `reasoning: {effort}` for the other `gpt-*`; nothing for the remaining models.
- A missing value (`None`) means "no parameter at all".

Validation happens before network I/O: `new()` and `request_body` reject a level the protocol does not know (`LlmError::Config`), without clamping and without substituting the nearest one. `serve`, however, lets a level not declared in the profile through with a warning (permissive), while a level declared but incompatible with the protocol it turns into `DshrError::config`.

In the UI there is a level selector next to the active model with a **Provider default** item (empty string → `None` → the `model.reasoning_effort` key is removed). The selector appears only when the model declares ≥ 2 levels; a model without reasoning metadata has no control.

## Consequences

- Simpler: effort changes without touching wire types, the agent and all seven `AgentConfig` construction sites are unaffected; `run`/`tui`/`acp` keep their previous behavior.
- Simpler: the level is visible in `GET /v1/config/providers` (the `active` block) and is re-read after saving, so the selector does not "reset".
- We pay: `dshr serve` is the only command that reads `model.reasoning_effort`; `run`/`tui`/`acp` remain env-only (recorded in TECH-DEBT and PARITY).
- We pay: one conscious divergence from upstream remains — when effort is absent the adapter does not send a reasoning parameter, whereas upstream substitutes `high` and always sends `thinking`. Reason: the DeepSeek adapter does not reproduce signed thinking blocks, so an unexpected thinking turn breaks the tool loop.
- Divergence (a) from the first revision was closed in round 153: per-model `thinkingLevelMap` was ported with upstream semantics into `models.yaml` (`reasoning_efforts`): standard levels `off`…`high` are supported by default with the remap `minimal`→`low`, `xhigh`/`max` are opt-in, and `null` declares a level unsupported. The value is still sent from the document as is — dshr has no thinking budget tables (`thinkingBudgetTokens`), because the DeepSeek endpoint does not accept them.
- We pay: the parameter cannot be confirmed by cassette replay — the primary evidence is unit tests of request bodies (`llm-deepseek` 15, `llm-openai` 13) plus `provider_settings` 10 and a live run 14/14 over the HTTP config and UI.
- Verified in round 153: upstream sends `thinkingLevelMap` in the model catalog, the remap was ported (`DEFAULT_WIRE_VALUES` + `null`), and the `xhigh`/`max` levels are no longer sent to the provider without an explicit declaration.

## Alternatives

- **A field in `dshr_llm::Request`** — rejected: the value is not per-turn, and the `Request` contract would have to change along with `crates/agent` and the literal in `title.rs`; no gain.
- **Read `model.reasoning_effort` inside the adapters** — rejected: the adapters know neither `config.yaml` nor `models.yaml` (they receive a ready connection config), and this would drag file I/O into the protocol layer.
- **Thread effort into `run`/`tui`/`acp`** — rejected at this step: these commands do not read `models.yaml` at all (neither endpoint nor retry), so a single effort parameter would make their behavior inconsistent; the question is deferred to tech debt as a separate line.
- **Reproduce the upstream `high` default** — rejected: see (b) in "Consequences", plus a silent substitution contradicts the rule "an unsupported level fails before the network".

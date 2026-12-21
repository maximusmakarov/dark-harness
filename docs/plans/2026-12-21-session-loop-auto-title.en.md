[Русский](2026-12-21-session-loop-auto-title.md) | English

# Session-loop investigation and automatic titles (2026-12-21)

## What the journal shows

Session `ses_01a2998d-07aa-732a-bdfc-6751c52f9be3`: **one** `user_message`
(17:02:47Z), one `turn_start`, 50 assistant replies, 90 **unique** tool calls
(89 bash, 1 browser_open), 51 `llm attempt started` — all `attempt=1`, without
retries or errors. This is one long agent turn: every `tool_result` starts the
next model request.

`max_steps` was then 64: after 50 steps, 14 remained before the hard stop.
At 20:05:03 local time `dshr-desktop` was closed; no `turn_end` was recorded
(on the next start reconciliation marks the turn interrupted). No extra
sessions were created.

## Fixes

1. **`session.auto_title` never fired.** In `turn_api.rs` the
   `session.header.title.is_none()` check ran after the first-prompt fallback
   had already written the title. The `title_was_missing` flag is now captured
   before the fallback, so the LLM title can replace it. Regression:
   `auto_title_replaces_the_first_prompt_fallback_after_the_first_turn`
   (`crates/server/tests/turn_delivery.rs`), red before the fix.
   `~/.dshr/config.yaml` now enables `session.auto_title: true`.
2. **Bounded long chains.** `dshr serve --max-steps` default 64 → 32
   (`crates/cli/src/serve_cmd.rs`); `--max-steps`/`agent.max_steps` still
   override. The `turn.max_steps` error already explains to send a follow-up
   message or raise the limit.

## Verification

- `cargo test -p dshr-server -p dshr-cli`: exit 0, 385 passed, 0 failed,
  1 ignored; the new auto-title test is green.
- `web-e2e` on `target/debug/dshr`: 490/490, exit 0.
- Rebuilt `dist/dshr`, `dist/dshr.app`; `/Applications/Dark Harness.app`
  updated. `target/debug/dshr` sha256 `f6477a19…`, `dist/dshr` `c60a3aaa…`,
  installed binary `dd860c90…`.
- `check-doc-pairs.py`: 159 pairs, 0 problems.

The meaning of "automatically jump to a new session when selecting a session"
is still undefined — it needs user clarification.

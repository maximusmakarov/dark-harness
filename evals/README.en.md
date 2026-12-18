[Русский](README.md) | English

# `dshr` eval suite (ROADMAP 2.12)

Ten deterministic tasks that check not only "the agent answered" but the actual result: the right tool was called, the file was created/modified, the journal is consistent. No model is invoked: responses are replayed from a cassette, so the suite works offline and in CI.

## How a task is structured

`evals/tasks/NN-*.json`:

| Field | Meaning |
|---|---|
| `id`, `title` | Identifier and human-readable name |
| `prompt` | User request (positional argument of `dshr run`) |
| `files` | Files created in a clean temporary workspace before the run |
| `calls` | Cassette: one element per model request (`start` → `tool_use_start` / `text_delta` → `usage` → `done`) |
| `expect.stdout_contains` | Substrings that must appear in the final response text |
| `expect.files_contain` | Files and substrings that must appear after the run |
| `expect.files_absent` | Files that must not exist |
| `expect.steps_max` / `tool_calls_max` | Hard limits on agent steps and tool calls |
| `expect.tokens_max` | Task "cost" budget (usage from the cassette) |

## Metrics

For each run, `target/evals/report.json` is written (the path can be overridden via `DSHR_EVAL_REPORT`): per task — `ok`, `steps`, `tool_calls`, `tokens`, `elapsed_ms`, failure reasons; in `summary` — success rate, total tokens and time. Gate: **success rate = 100%**, exceeding step/token limits fails the test.

## Running

```bash
cargo test -p dshr-cli --test evals -- --nocapture
```

Adding a task is a new JSON file; no code changes are needed. `calls` can be written by hand or obtained via `dshr run --record <file>`, then trim extra calls from it.

## Live answer-quality eval for DeepSeek Flash

The cassette suite above does not invoke the model: it exercises the harness and catches regressions, but it does not measure answer quality. For that there is an opt-in live suite in `evals/live/tasks/*.json`: 13 tasks without `calls` — a fact from a file, reasoning, strict JSON, grounding (the fact is absent — say `unknown`), a Russian answer, the read/grep/glob/write/edit/apply_patch/bash tools and a multi-step fix loop. `dshr run --json --model deepseek-flash` calls the real provider, and the checks are deterministic (no LLM judge).

Live tasks go through the same runner in `crates/cli/tests/evals.rs`, but the test is marked `#[ignore]`: plain `cargo test` does not run it (network and token spend). Extra `expect` fields: `stdout_not_contains` (false facts/forbidden text), `stdout_matches` (regex), `tools_used` (chosen tools), `tool_errors_max` (tool errors from the journal). `tokens_max` is not set for live tasks: real input includes the system prompt and tool schemas, so the budget is calibrated from the first run. `session.auto_title` is disabled in the temp home to avoid a separate LLM call.

Run it (the key comes from the environment or `.env`, like `dshr`; keys are never written to the temp home — `DEEPSEEK_API_KEY` selects the `deepseek-official` route, `DSH_DEEPSEEK_TOKEN` selects `deepseek-account`):

```bash
cargo test -p dshr-cli --test evals -- --ignored --nocapture
```

Variables: `DSHR_LIVE_ATTEMPTS` (1..=5, default 1 — for stability), `DSHR_LIVE_FILTER` (task id substring), `DSHR_LIVE_TIMEOUT_SECS` (180), `DSHR_LIVE_REASONING_EFFORT` (`off`/`low`/`high`/`max`; default is `high`, the DeepSeek default in the harness), `DSHR_LIVE_MIN_SUCCESS_RATE` (when set, the test fails below the threshold; by default report-only), `DSHR_LIVE_EVAL_REPORT` (report path, default `target/evals/live-report.json`).

| Metric | Meaning |
|---|---|
| `success_rate` | share of attempts passing every check of a task (pass@1 over attempts) |
| `categories` | success rate per task type: answer, reasoning, instruction, grounding, language, tool-use, multi-step |
| `failure_counts` | failures by cause: `answer` (answer/instructions), `grounding` (false fact), `artifact` (files), `tool-use`, `budget` (limits), `provider`, `timeout`, `error` |
| `consistency` | share of tasks passed in every attempt (`consistent_tasks` / `tasks`) |
| `tool_errors` / `tool_error_rate` | tool errors from the journal (`ToolResult.is_error`) |
| `assistant_attempts` / `retry_rate` | provider retries (`AssistantAttempt` / (`AssistantMessage` + `AssistantAttempt`)) |
| `steps_avg`, `tool_calls` | agent efficiency |
| `tokens` | input, output, cache_creation, cache_read; `total = input + output` |
| `elapsed_ms` | wall-clock time: total and avg |
| `max_steps_reached`, `max_tokens_stop` | hit the step or output-token limit |

## Coverage

read, grep, glob, write, edit, apply_patch, bash, todo, subagent, a multi-step read → edit → bash loop. These are the ten most common harness scenarios; each task carries its own token budget, so "cost" growth is caught as a regression.

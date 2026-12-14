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

## Coverage

read, grep, glob, write, edit, apply_patch, bash, todo, subagent, a multi-step read → edit → bash loop. These are the ten most common harness scenarios; each task carries its own token budget, so "cost" growth is caught as a regression.

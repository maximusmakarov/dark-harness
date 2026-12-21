[Русский](QUALITY.md) | English

# Answer quality out of the box

Dark Harness is a harness, not a model: answer quality combines the chosen model, the system prompt and context, the tools, result verification and limits. This page describes what is already enabled on a fresh install (no `config.yaml`) and what the project needs to add so the harness works well.

## What is enabled by default

- **Working rules in the system prompt**: rely on files read and tool results, never invent facts/paths/APIs, say plainly when something is unknown, prefer dedicated file tools over bash, verify changes after editing and report what was checked, follow the requested format/language/length exactly, fix the cause of a tool error instead of repeating the same call, and plan multi-step work with `todo`.
- **Presets** `plan`, `coding`, `question`, `orchestration` add role instructions: a plan with risks and verification, minimal changes with verification, answers citing files and honestly saying "not in the workspace", decomposition with verification criteria for subagents.
- **Model reasoning**: for DeepSeek Flash/Pro, an unset `model.reasoning_effort` means `high`; an explicit `off`/`low`/`max` overrides it, and an empty string `""` selects the provider default. Other models without reasoning levels keep the provider default. In the web UI the "Default" option selects this harness default (high on DeepSeek).
- **Limits and tools**: 4096 output tokens per request (run/tui/serve/acp/schedule), 16 steps in the CLI (serve keeps 64 so long web sessions are not cut off; an explicit `agent.max_steps` wins), `tools.output_limit_chars = 30000` (large output spills to a file), compaction at 100k tokens, the built-in tools read/glob/grep/edit/apply_patch/write/bash/todo/ask_user/present/subagent/workflow/team/schedule and the sandbox. **Effective** `agent.*` and `tools.output_limit_chars` are read from the merged config (`defaults → profile → bundles → user → patches`) — identically in the CLI (`run`/`tui`/`acp`/`schedule`) and in `serve`; ACP applies `agent.compaction` to its session, and `serve` re-reads the merged config on every turn so profile/bundle/user edits apply without a restart (explicit `serve --max-steps/--max-tokens` override the config). In the web UI and desktop, limits and compaction live in **Settings → Quality** and write the user layer of `config.yaml`.
- **Project skills and instructions**: `AGENTS.md` (global `~/.dshr/AGENTS.md` and project files) and skills from `~/.dshr/skills` / `.dshr/skills` are included automatically.

## Quality section in Settings

**Settings → Quality** (web UI, opened from the desktop **App settings…** button) shows effective values and edits them without a restart:

Screenshots of the screen (1440×900 and 1280×800, dark and light themes):
[dshr-quality-1440-dark.png](screenshots/ui/dshr-quality-1440-dark.png),
[dshr-quality-1280-light.png](screenshots/ui/dshr-quality-1280-light.png);
the full matrix is in [docs/screenshots/ui/README.en.md](screenshots/ui/README.en.md).

- the active model/route and **reasoning effort** with its source (`set in Models`, `recommended default` or `provider default`);
- `max_steps`, `max_tokens`, `output_limit_chars`, `compaction.threshold_tokens`, `keep_last_turns`, `max_summary_tokens`;
- **Save** and **Reset to defaults** (reset removes the user-layer overrides and returns profile/bundle values or the `serve` defaults);
- the discovered `AGENTS.md` files and skills with their paths — files are read from disk on every turn and edited in your editor.

API replies carry `revision`; **Save/Reset** send the revision they read (`expected_revision`), and a stale one gets `409`. The UI then reloads the effective values and asks to save again — an edit from another tab is not overwritten silently (Quality and General UI share one `config.yaml` revision).

The provider and model have one home — `config.yaml` (the `model` section): the desktop native window and the web **Models** page write the same file, while `desktop.env` stores only credentials. Legacy `DSHR_DESKTOP_PROVIDER/MODEL` keys are migrated into `config.yaml` at startup.

## What the user needs to add for better quality

- **Model access**: `DSH_DEEPSEEK_TOKEN` (account) or `DEEPSEEK_API_KEY` (API), or a compatible route; check `dshr doctor`. Without a key the harness does not answer.
- **A project `AGENTS.md`** — the strongest lever: build/test/lint commands, style rules, change boundaries, known pitfalls. The model sees it on every turn.
- **A verifiable environment**: tests/linter/build must actually work in the workspace and inside the sandbox; bash has network denied by default (grant it explicitly when the task needs network).
- **Skills for repeatable procedures** — recipes for common tasks (how to cut a release, how to fix a particular module).
- **Permissions and approvals**: `workspace-write` by default; use `--danger`/auto-approve deliberately for autonomous runs; plan/question modes are read-only.
- **Adequate limits**: for large tasks raise `--max-steps`/`--max-tokens` or `--max-total-tokens`; watch `max_steps_reached`/`max_tokens_stop` in the live report.
- **Model choice**: Flash for routine and bulk work; switch to `deepseek-v4-pro` for hard analysis/review while keeping Flash as the executor.

## Configuration example

```yaml
model:
  provider: deepseek-account
  name: deepseek-flash
  reasoning_effort: high   # off | low | high | max; unset = high for DeepSeek
agent:
  max_steps: 16            # unset = 16 (serve keeps 32); profile/bundle layers apply too
  max_tokens: 4096         # per request
  compaction:
    threshold_tokens: 100000
    keep_last_turns: 2
    max_summary_tokens: 1024
```

Or per run: `dshr run --model deepseek-flash --max-steps 24 --max-tokens 8192 "..."`.

## How to measure that quality did not regress

The live eval calls the real model on 13 tasks (answer, reasoning, format, grounding, Russian language, tools, multi-step fix) and writes `target/evals/live-report.json`:

```bash
cargo test -p dshr-cli --test evals -- --ignored --nocapture
DSHR_LIVE_ATTEMPTS=3 DSHR_LIVE_REASONING_EFFORT=high cargo test -p dshr-cli --test evals -- --ignored --nocapture
```

Watch `success_rate`, `categories`, `failure_counts`, `tool_error_rate`, `consistency`, tokens and time ([metrics and variables](../evals/README.en.md)). The cassette suite (`cargo test -p dshr-cli --test evals`) must stay 10/10 — it catches harness regressions without network. When changing the prompt or defaults, compare on the same set and keep separate tasks that are not fitted to the model. Tuning limits for one run does not replace checking content.

[Русский](WORKFLOWS.md) | English

# Workflows

A workflow is a YAML file with a DAG of steps. Each step is executed by a child agent; the result of previous steps is available via `{{step_id.output}}`, the input — via `{{input}}`.

Search directories: `~/.dshr/workflows` and `<cwd>/.dshr/workflows`.

```yaml
name: review
description: Inspect a change, then summarize risks
steps:
  - id: inspect
    prompt: |
      Inspect the repository at {{input}}. List changed files and risks.
  - id: summarize
    prompt: |
      Summarize this inspection for a reviewer:
      {{inspect.output}}
    depends_on: [inspect]
    retries: 1
```

Run:

```sh
dshr run --danger "use workflow review with input '.'"
```

- Steps are executed in topological order; a cycle or an unknown dependency is a load error.
- `retries` (0–10) retries the step on error; after exhausting them, the error contains the number of attempts.
- Steps are separate subagent sessions; `workflow` is not registered in the child registry, so nesting is limited.
- `workflow` requires approval, like `subagent`; in headless mode use `--yes`/`--danger`.

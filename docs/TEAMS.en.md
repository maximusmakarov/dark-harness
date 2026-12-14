[Русский](TEAMS.md) | English

# Agent teams

A team is a YAML file with a task DAG and a worker count. Workers are subagents; they atomically claim ready tasks from a shared board, so a task is never executed twice.

Directories: `~/.dshr/teams` and `<cwd>/.dshr/teams`.

```yaml
name: release
workers: 3
tasks:
  - id: inspect
    title: Inspect changes
    prompt: Inspect the repository and list risks.
  - id: tests
    title: Run tests
    prompt: Run the test suite and report failures.
  - id: report
    title: Write report
    prompt: |
      Combine the inspection and test results into a release report.
      Inspection: {{inspect.output}}
      Tests: {{tests.output}}
    depends_on: [inspect, tests]
```

Launch:

```sh
dshr run --danger "use team release with input 'HEAD~1'"
```

How it works:

1. A task is ready when all of its `depends_on` are in status `done`.
2. `claim_next` under a mutex moves the task to `in_progress` and assigns it to a worker.
3. The worker receives the task prompt + dependency outputs + the command input.
4. Success → `done` with a result; failure → `failed`, and dependents remain blocked.
5. Workers run concurrently (up to 8); the report contains statuses, owners and results.

## Durable state

State is written to `.dshr/teams/<name>.state.json` after every task change.

```sh
# продолжить прерванный запуск
dshr run --danger "use team release with resume true"
```

- `resume: true` loads the state, returns `in_progress` to `pending` and keeps `done`.
- Without `resume`, a new board is created.
- State is a snapshot, not a journal; on `kill -9` the last snapshot may lag.

M7 limits: tasks cannot be added while running, worker budgets are not set, and merge/PR are not automated.

[Русский](SCHEDULES.md) | English

# Schedules

Schedules are durable records in `~/.dshr/schedules.yaml`. Cron expressions are in **UTC** and **with seconds** (6 fields, as in the `cron` crate): `0 */5 * * * *` — every 5 minutes.

```sh
dshr schedule add --name nightly --cron "0 0 2 * * *" --prompt "Run the nightly checks and summarize"
dshr schedule list
dshr schedule disable nightly
dshr schedule remove nightly
```

Check and run what is due once (handy for cron/systemd):

```sh
dshr schedule run-due
# или на фиксированный момент:
dshr schedule run-due --now 2030-01-01T00:00:00Z
```

Autonomous loop:

```sh
dshr schedule daemon --interval-secs 30
```

Behaviour:

- `run-due` takes records with `next_run <= now`, creates a new session (or opens `--session`), executes the prompt and advances `next_run`.
- The session title is `schedule: <id>`; sessions are visible in `sessions list`.
- An autonomous run does not ask for approval: it uses `AutoApprover` and `WorkspaceWrite` + sandbox. `--danger` removes the restrictions — use it deliberately.
- A step failure does not block subsequent runs: `next_run` still advances, and the error is printed.
- Two daemons are not coordinated; for production, run a single instance or use `run-due` from system cron.

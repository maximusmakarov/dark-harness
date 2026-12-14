[Русский](020-workflows-worktrees.md) | English

# 020. Workflows and worktrees: the first M7 slice

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M7 is parity across a dozen subsystems. Starting with the most expensive one (LSP/Office/CUA/desktop) is irrational; we need a slice that immediately strengthens agent scenarios and can be verified without external services.

## Decision

1. **Workflows** (`dshr-workflow`): a YAML file with a DAG of steps, `depends_on`, templates `{{input}}` and `{{step_id.output}}`. Steps execute sequentially in topological order; each step is a separate subagent session. Cycles, duplicate ids and unknown dependencies are rejected at load time.
2. **Recursion isolation:** `workflow` and `subagent` are registered only in the parent registry; the child agent does not see them.
3. **Worktrees**: `worktree_create/list/remove` create a git worktree under `.dshr/worktrees`; removal is allowed only inside this directory.
4. **Slice boundaries:** parallel steps, retries, schedules and agent teams are out of scope; worktrees do not automate merge/PR.

## Consequences

- Multi-agent scenarios are available without external services and are verified with cassettes.
- Workflow files are user artifacts; their format is versioned through ADRs.
- Worktrees require git and work within the workspace; on Windows the path is checked with the same `starts_with`.

## Alternatives

- Workflows on Rhai/Lua — deferred: a YAML DAG covers typical chains.
- Parallel step execution — deferred until subagent budgeting exists.
- Start M7 with LSP/Office/CUA — rejected: high cost, weak verifiability without external dependencies.

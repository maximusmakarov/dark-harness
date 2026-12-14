[Русский](050-plugin-skill-providers.md) | English

# 050. Plugin skill providers via the sidecar control tool

- **Status:** Accepted (round 223)
- **Date:** 2026-12-08
- **Affects:** the `skills` bridge (`ctx.skills`), `dshr-skills`, `dshr-cordis`, `dshr-server`

## Context

Triaging round 222 showed: `@michengai/dsh-skills-manager@1.4.8` calls
`ctx.skills.registerProvider(control => ({ name, list, get }))`, and there is no
`skills` service in the sidecar. `ctx.effect` swallows the `TypeError`, the plugin keeps
working, but its external skills (repositories, skills.sh directories, custom
sources) do not go anywhere.

A fake stub will not do here: if the service accepts a provider and never
calls it, the plugin reports skills that the agent cannot see. We need a path
all the way to the agent: late provider binding, a catalog in the `skill` tool and
body loading.

## Decision

1. **Service in the sidecar.** `ctx.skills.registerProvider(factory)` keeps factories in
   registration order and returns a disposer. The factory is called lazily on
   every request with `control = { invalidate() }`; `control.signal` is not passed
   (see boundaries). `ctx.effect`/`ctx.on` semantics do not change.
2. **Control tool `__dshr_skills`.** Like `__dshr_routes`, it is not exposed to the agent
   (the host filters `__dshr_*`) and answers two requests:
   - `{action: "list"}` → `[{provider, name, description, candidate}]`, where
     `candidate` is the provider's original object (pass-through, JSON);
   - `{action: "get", provider, candidate}` → `{body}` (Markdown string).
   Bodies are not cached in the sidecar: the provider decides freshness itself.
3. **Bridge in the manager.** `CordisManager::skill_candidates()` queries each
   running sidecar (provider id = `<plugin>#<index>`), while
   `skill_body(provider, candidate)` goes only to the needed sidecar. Provider errors
   become an empty list/body and a log entry: a plugin must not break the turn.
4. **Skill registry.** `dshr_skills` receives `ExternalSkill { provider, name,
   description, candidate }` and `trait ExternalSkills { async candidates();
   async body(&skill) }`. `SkillRegistry::set_external` replaces the set wholesale;
   `catalog()` returns file-based skills, then external ones without shadowing (the
   file wins on a name match). `SkillTool` asks the source on a miss in the files; an
   empty call returns the catalog of file and external skills.
5. **Model visibility.** The system prompt remains static (assembled at
   `serve` startup): the description of the `skill` tool explicitly says that a call without
   arguments lists skills, including plugin ones. This is deliberately more modest than a
   dynamic prompt — but it does not break the KV cache and does not require rebuilding the
   prompt on every plugin event.
6. **Refresh.** The source (the `crates/server` impl of `ExternalSkills` over
   `CordisManager`) is called at startup after `manager.sync(...)` and on every
   `PluginEvent` (broadcast), with debouncing; `set_external` atomically replaces the catalog.

## Alternatives

- **Append external skills to `system_prompt` on a plugin event** — the model
  would see them in the prompt, but the prompt would change mid-session (the request prefix
  stops being cached), and `ServerConfig.system_prompt` is currently immutable.
  Deferred.
- **Push candidates to the server (`POST /v1/internal/skills`)** — a new route,
  token, retries and state; an MCP control tool already exists and is idempotent. Rejected.
- **Serve `list`/`get` over the sidecar's HTTP** — the port and token already exist (C1), but
  then the bridge needs an HTTP client and a separate auth check; the control tool goes over
  the same channel as `__dshr_routes`. Rejected.
- **Leave `undefined`** — the plugin silently loses its skills (the current state).
  Rejected.

## Consequences

- External skills are visible only in the `skill` tool, not in the system prompt; on a
  cold start between `serve` and the first plugin event the list may be empty
  (the refresh arrives as a supervisor event).
- `control.signal` is not passed, `invalidate()` is a no-op: the provider never learns
  that its catalog is stale and rebuilds it on its own TTL.
- Per-agent providers (the plugin's `agentCtx` branch) are bridged only as
  global ones: `ctx.on("agent/created")` is not emitted in the sidecar.
- `skills` leaves the missing-services line in TECH-DEBT; the service matrix
  in PLUGINS gets the status "works (providers)".

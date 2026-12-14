[Русский](009-sandbox-scope.md) | English

# 009. Network and exec in sandbox policy

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

DSH `SandboxMode` covers only file effects; we need network and process execution.

## Decision

`SandboxPolicy` extends the file mode with `network` and `exec` fields; this is a deliberate extension, documented separately.

## Consequences

A fuller threat model; more attack surface and responsibility.

## Alternatives

- Keep as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.

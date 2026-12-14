[Русский](037-http-rate-limit.md) | English

# 037. HTTP rate limit per token

- **Status:** Accepted
- **Date:** 2026-11-13

## Decision

`serve --rate-limit N` / `DSHR_RATE_LIMIT`: a fixed 60 s window, N requests per bearer token; unauthenticated requests share one bucket. `/v1/health` is excluded. Response `429` + `Retry-After: 60`.

## Boundaries

In-memory, one instance; no distributed limit and no separate limits per endpoint.

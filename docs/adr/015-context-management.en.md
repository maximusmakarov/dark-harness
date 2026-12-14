[Русский](015-context-management.md) | English

# 015. Prompt, AGENTS.md, skills and compaction

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

The agent needs a stable system prompt, project instructions, a skill catalog, and a way not to hit the context window limit. All of this affects provider caching and behavior reproducibility.

## Decision

1. **The prompt is assembled deterministically** (`dshr-prompt`): identity → environment → tools → skills → project instructions → rules. The order and text of sections are pinned by tests.
2. **`AGENTS.md`** is read from `~/.dshr/AGENTS.md` and from every directory from the root to `cwd` (root-first), with per-file and total limits. Missing files are not an error.
3. **Skills** (`dshr-skills`): discovery in `~/.dshr/skills` and `<cwd>/.dshr/skills`; only the "name + description" catalog goes into the prompt; the body of `SKILL.md` is loaded by the `skill` tool on demand.
4. **Compaction** (`dshr-compaction`): when the threshold is exceeded, the size is estimated; old turns are summarized in a separate model call, and a `compaction` event with `replaced_until_seq` is written to the journal. `derive_messages` discards events before the cutoff, puts the summary first and keeps the last turns.
5. **Search** is currently a linear pass over journals with snippets; SQLite FTS5 is deferred to avoid pulling in a C dependency before real volumes appear.

## Consequences

- The prompt is stable and testable; changing sections is a visible edit with a test.
- Summarization costs an extra model call, but is performed only when the threshold is exceeded.
- Compaction does not rewrite the journal: history remains for audit, only the projection changes.
- Linear search is sufficient for hundreds of sessions; as volume grows — FTS5.

## Alternatives

- Dynamic prompt without a fixed order — rejected: breaks caching and tests.
- Full `AGENTS.md` without limits — rejected: risk of bloating the context.
- Rewriting the journal on compaction — rejected: audit is lost.

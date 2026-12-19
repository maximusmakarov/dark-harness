[Русский](REVIEW-P3-WEB-FETCH.md) | English

# P3 review: `web_fetch` distillation

**Date:** 12.12.2026. **Subject:** the P3 hypothesis from
[docs/TECH-DEBT.md](../TECH-DEBT.en.md) and its gate
(`scripts/web-fetch-distill-gate.py`). **Verdict:** the hypothesis is plausible, but in
its current form it is not proven; the gate measures the wrong signal; it is too early
to write distillation code — cheap alternatives and a strict measurement first.

## 1. Hypothesis

As stated in the registry: `web_fetch` cuts the response at `output_limit_chars`
(30 000 bytes), the model receives "truncated + path to the spill file" and reads out the
tail via `read` with offset/limit; distillation (`--query`/`--section`, budget
~8 KB) should remove this multi-step pattern. Gate: median ≥ 2 follow-up
`read`s per truncated fetch, otherwise it is a hypothesis, not debt.

## 2. What the code actually does

- `web_fetch` (`crates/tools/src/tools/web.rs`): `reqwest` with a 5 MiB limit,
  blocking of private addresses and 3 redirects; HTML is converted to text
  via `html2text::from_read(bytes, 100)` ([web.rs:116](../../crates/tools/src/tools/web.rs#L116)).
  The tool itself has **no** limit of its own.
- The common limit is `tools.output_limit_chars` (30 000 by default,
  [config/lib.rs:238](../../crates/config/src/lib.rs#L238), range 1 KiB–1 MiB).
  Exceeding it spills to a spill file, and the marker
  `[output truncated at N bytes; full output: <path>]` is added to the result
  ([registry.rs:315](../../crates/tools/src/registry.rs#L315)).
- `read` accepts `offset`/`limit` (lines, maximum 5 000) and is **also** cut by
  the same limit; that is, one `read` of a large spill file returns no more than
  ~30 KB, even if more lines would fit.
- `web_fetch` is not in `ToolClass` (`crates/kernels/src/lib.rs`), so the
  policy classifies it as `Unknown` → `Ask`: in an interactive session every fetch
  requires approval. `read`/`grep`/`glob` inside the workspace are allowed without
  approval. This affects which sessions will even provide data for the gate.

## 3. Empirical check of one large page

The page `https://en.wikipedia.org/wiki/Rust_(programming_language)` through
a real `dshr run` with a cassette (`web_fetch` → result in the journal):

| Metric | Value |
|---|---|
| Text after `html2text` | 256 958 bytes / 4 515 lines / 242 069 characters |
| Delivered to the model | 26 073 characters (truncated at 30 000 bytes) |
| Spill file | `…/sessions/spills/web_fetch-<uuid>.txt`, 256 958 bytes |
| Full page in tokens (≈ characters/4) | ≈ 60 500 |
| First chunk in tokens | ≈ 7 500 |
| `read`s of 30 KB to cover the tail | ≈ 9 |

The first chunk starts with `[Jump to content][1]`, the menus and navigation of
Wikipedia — `html2text` does not extract the main content, so a noticeable share of the
limit goes to the page chrome.

Local sample of dshr journals on the machine: **3 journals, 0 `web_fetch`** — the gate
is not measurable on real traffic right now.

### 3a. Experiment: main-content extraction (round 356)

`web_fetch` now first extracts `<main>` (fallback `<article>`) and converts only it;
if the fragment is smaller than 500 bytes or less than a fifth of the full text,
the whole document is used (so that a login form or an empty wrapper does not hide the article).

Re-measurement of the same page:

| Metric | before | after |
|---|---|---|
| Spill file | 256 958 bytes | 249 280 bytes |
| First chunk | `[Jump to content]`, menus, navigation | article title, no menus |
| Limit coverage | 30 000 bytes | 30 000 bytes (the page is still ≈ 8.3× the limit) |

Conclusion: extraction removes chrome and can rescue pages where navigation
ate a noticeable share of the limit, but for large articles by itself it does not remove
tail reading. The next cheap steps are a separate `web_fetch` limit and/or
a table of contents with offsets; only then a strict gate.

### 3b. Experiment: section map (round 356)

For long HTML pages, `web_fetch` adds a compact map of
`##`/`###` headings to the beginning of the response (up to 40 lines or 2 KB). The model can find the needed section
via `grep` over the spill file instead of scanning all ≈ 9 chunks of 30 KB.
Re-measurement: spill 250 193 bytes (+~900 for the TOC), the first chunk begins with
`# Rust (programming language)` and the map `History`/`Syntax and features`/….
The strict gate still requires real traffic: the map reduces the **cost** of
searching, but does not answer whether the model reads the tail in real sessions.

### 3c. Experiment: a separate `web_fetch` limit (round 357)

Added `tools.web_fetch_max_chars` (`null` = `output_limit_chars`,
range 1 KiB–1 MiB) and a per-tool cap in the registry; the setting survives
`filtered()` (otherwise the server lost it during allow/deny filtering). Measurement with
`100000` on the same page: a result of 93 839 characters, marker
`[output truncated at 100000 bytes]`, spill 250 193 bytes. One call serves
≈ 23.5k tokens instead of ≈ 7.5k, but instead of ≈ 9 tail reads it needs ≈ 2–3.
The default does not change — this is a knob for an experiment with real traffic.

## 4. Gate review

The gate (`scripts/web-fetch-distill-gate.py`) was written to the wording "follow-up
read before the next model response", but that wording measures the wrong thing
for the decision.

| # | Finding | Impact |
|---|---|---|
| G1 | **A read from the same step counts as a follow-up.** The model issues all tool-calls of one step in a single message, before it has seen the fetch result. A `read` in the same assistant message cannot be a reaction to truncation, but the script counts it (window "from the fetch result to the next assistant_message"). With P2 (parallel reads) this has become even more likely. | Systematic overstatement of the metric; a false "gate passed". |
| G2 | **Any `read` counts, not only a read of the spill file.** Reads of source files, other pages or unrelated files are attributed to reconstruction. | Systematic overstatement; the signal is not about truncation. |
| G3 | **No cost in tokens/time.** One `read` of 30 KB is heavier than two `read`s of 1 KB; a median by call count does not distinguish this. | The gate can pass with negligible savings. |
| G4 | **Too few samples.** 5 by default; a median over 5 points is unstable, and the `Ask` policy for `web_fetch` makes accumulation slow. | Decision by noise. |
| G5 | **`output_limit_chars` is not taken into account.** In different sessions the limit may be changed (1 KiB–1 MiB); mixing them in one median is not allowed. | The metric is incomparable. |
| G6 | **No accounting for `grep` over the spill or repeated URLs.** The model may grep the spill instead of using `read`; a repeated fetch of the same URL is a stronger signal for caching/distillation. | Underestimation (grep) and a lost separate signal (cache). |
| G7 | **Only `session.v1.jsonl`.** Compressed/other journal formats are not read. | Part of the sample is lost (not critical for dshr). |
| G8 | The wording "before the next model response" is ambiguous: the correct window is the **next** assistant message (after the model has seen the truncation), not the result of the same step. | Definition of the metric. |

**Fixed in round 355:** the strict metric is a `read`/`grep` of the **recognized
spill path** in the **next** assistant message; separately, the old
"any read" metric is kept for comparison; added `followup_chars`, `samples` and
an explicit "insufficient data" verdict. Tests cover G1, G2, a G5-like case
(wrong file), a tail fetch and the absence of truncations.

## 5. Economics and alternatives

There is potential: one large page is 60 KB of text ≈ 60k tokens versus
~2k for distillation into 8 KB. But the very same effect is achieved by cheaper steps:

1. **Main content extraction (readability/article) before `html2text`.**
   Removes menus/navigation; deterministic, testable with fixtures, does not change
   the tool contract. For the example above — immediately a noticeable share of chrome is gone.
2. **A `web_fetch` limit separate from the common one** (for example, 60–100 KB) or
   the `tools.web_fetch_max_chars` config. One experiment will show whether the
   model reads the tail because of the limit or because it really needs the whole text.
   This is cheaper than any distillation and does not take away content.
3. **Table of contents + offsets in the truncated result.** The model reads the needed
   section with one `read` with an offset instead of scanning 9 chunks. Headings are already
   present in the `html2text` text; a parser and a limit on the TOC size are needed.
4. **Distillation `--query`/`--section`** — only if after 1–3 the strict gate
   still shows ≥ 2 reads of the spill file per truncated fetch and the token gain
   outweighs the risk of losing content.

Risks of 4: the selected fragment may not contain the answer (the model will not find out
about this), a fallback to the spill is needed; parsing untrusted HTML; determinism and
tests; maintenance. Plus `web_fetch` requires approval — some sessions will not have it at all.

## 6. Decision

- We **do not write** distillation code until the strict gate passes.
- The gate is fixed (round 355); threshold — median ≥ 2 targeted-reads per truncated
  fetch, at least 20 samples (the script defaults to 5, raise it for the decision).
- Main-content extraction, the section map and the opt-in `web_fetch` limit
  are implemented and measured (rounds 356–357): chrome is removed, navigation is cheaper,
  a large limit reduces the number of reads; the default is unchanged. The next step is
  real traffic for the strict gate. If spill reads remain —
  return to `--query`/`--section` with a fallback.

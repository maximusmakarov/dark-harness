[Русский](030-office.md) | English

# 030. Office: docx, xlsx, pptx

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

The agent needs documents, spreadsheets and presentations, but pulling in the LibreOffice/Python stack
into a single binary is not an option. Ready-made Rust crates for pptx pulled in vulnerable `quick-xml`/`zip`;
this is unacceptable for the security path.

## Decision

1. **docx:** reading via `zip` + `quick-xml` (`word/document.xml`); creation — a minimal OOXML package (Content Types, rels, document.xml) via `zip`.
2. **xlsx:** reading via `calamine`, creation via `rust_xlsxwriter` (string cells, multiple sheets).
3. **pptx:** a built-in `assets/default.pptx` template (MIT, from the `pptx` crate 0.1.0) as the skeleton of masters/layout/theme; slides and text are generated locally via `zip` + `quick-xml`. The dependency on the `pptx` crate itself was removed — it pulled in vulnerable `quick-xml 0.39` and `zip 7`.
4. **Tools:** `office_read`, `office_create_docx`, `office_create_xlsx`, `office_create_pptx`.
5. **Boundaries:** no styles/images/formulas/charts, no editing of existing files; pptx text is one textbox per slide.

## Consequences

- No external processes and no vulnerable transitive dependencies.
- Formatting is minimal; LibreOffice is needed for complex documents (deferred).
- OOXML validity is checked by our parsers and the ZIP structure; an office suite was not run.
- Office files are untrusted input: parsers only read; output is limited by the tool output limit.

## Alternatives

- `pptx`/`docx-rs` — rejected: vulnerable `zip`/`quick-xml`.
- LibreOffice headless — rejected: an external dependency and a heavy image.
- A full OOXML editor — deferred: disproportionate for M7.

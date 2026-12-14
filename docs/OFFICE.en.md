[Русский](OFFICE.md) | English

# Office

Tools for docx/xlsx/pptx.

| Tool | Purpose |
|---|---|
| `office_read` | text from docx/xlsx/pptx (by extension) |
| `office_create_docx` | docx with a heading and paragraphs |
| `office_create_xlsx` | xlsx with named sheets and string cells |
| `office_create_pptx` | pptx with a title slide and bullet slides |

Examples:

```json
{"path": "report.docx", "title": "Report", "paragraphs": ["First", "Second"]}
```

```json
{"path": "data.xlsx", "sheets": [{"name": "Data", "rows": [["name", "value"], ["a", "1"]]}]}
```

```json
{"path": "deck.pptx", "title": "Deck", "slides": [{"title": "Intro", "bullets": ["one", "two"]}]}
```

```json
{"path": "deck.pptx"}
```

Features:

- docx is read through `word/document.xml` (paragraphs/tables); styles and images are not extracted.
- xlsx is read through `calamine`; values are converted to text.
- pptx is read through `pptx`: text AutoShapes; tables/charts/notes are not extracted.
- Creation is basic: no styles, images, or formulas.
- pptx is assembled from a bundled MIT template (masters/layout/theme); slides and text are generated locally.
- OOXML validity is checked via ZIP structure and our parsers; no office suite is run in CI.
- Files are created relative to the workspace; tools require approval like other write operations.

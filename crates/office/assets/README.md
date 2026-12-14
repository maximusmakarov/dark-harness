Русский | [English](README.en.md)

# Office fixtures

## PPTX template

`default.pptx` is copied from the MIT-licensed `pptx` crate 0.1.0
(https://github.com/hidemi-ito/rust-pptx), used only as a minimal OOXML
package skeleton (masters, layouts, theme). Slides are generated locally.

Original license: MIT. See the upstream repository for the full notice.

## Real Office documents

`word-sample.docx` and `excel-sample.xlsx` are real documents produced by
Microsoft Word and Excel, taken from Apache POI's test data
(https://github.com/apache/poi) at commit
`43bed55866813b81f30b06bf3309fb421a8b66a5`:

- `test-data/document/SampleDoc.docx`
- `test-data/spreadsheet/SampleSS.xlsx`

They exercise the readers against styles, multiple paragraphs, three sheets,
shared strings and cell formatting instead of the synthetic package that the
writers generate. Apache POI is Apache-2.0, compatible with this repository's
MIT/Apache-2.0 dual license; see the upstream repository for the notice.

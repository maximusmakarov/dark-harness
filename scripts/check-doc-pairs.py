#!/usr/bin/env python3
"""Check that every first-party Markdown document has an English mirror.

The repository is bilingual: `<name>.md` is the Russian (canonical) document and
`<name>.en.md` is its full English mirror. This gate verifies the file set, the
language switcher, matching heading structure and code fences, relative links,
and that English prose contains no Cyrillic outside code.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXCLUDED_PREFIXES = (
    "reference/",
    "vendor/",
    "crates/server/assets/vendor/",
    "crates/cordis/tests/fixtures/",
)
EXCLUDED_PARTS = ("target/", "node_modules/", ".git/")
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
CYRILLIC_RE = re.compile(r"[\u0400-\u04FF]")
HEADING_RE = re.compile(r"^(#{1,6})\s+")


def tracked_markdown() -> list[str]:
    files: list[str] = []
    for path in ROOT.rglob("*.md"):
        relative = path.relative_to(ROOT).as_posix()
        if is_excluded(relative):
            continue
        files.append(relative)
    return files


def is_excluded(path: str) -> bool:
    prefixes = EXCLUDED_PREFIXES + (".git/", "target/", "dist/", ".doc-parts/", ".vm/", ".dshr/", ".openidea/")
    if path.startswith(prefixes):
        return True
    return any(part in path for part in EXCLUDED_PARTS)


def english_name(path: str) -> str:
    return path[: -len(".md")] + ".en.md"


def strip_code(text: str) -> tuple[str, list[str], list[str]]:
    """Return prose without fences/inline code plus heading and fence markers."""
    lines = text.splitlines()
    prose: list[str] = []
    headings: list[str] = []
    fences: list[str] = []
    in_fence = False
    for line in lines:
        if ("[English](" in line and "Русский" in line) or ("[Русский](" in line and "English" in line):
            continue
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            fences.append(line.strip())
            continue
        if in_fence:
            continue
        line = re.sub(r"`[^`]*`", "", line)
        match = HEADING_RE.match(line)
        if match:
            headings.append(match.group(1))
        prose.append(line)
    return "\n".join(prose), headings, fences


def links(prose: str) -> list[str]:
    out = []
    for target in LINK_RE.findall(prose):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        out.append(target.split("#", 1)[0].split("?", 1)[0])
    return out


def check_file(ru: str, en: str) -> list[str]:
    errors: list[str] = []
    rus = (ROOT / ru).read_text(encoding="utf-8")
    ens = (ROOT / en).read_text(encoding="utf-8")
    ru_first = next((line for line in rus.splitlines() if line.strip()), "")
    en_first = next((line for line in ens.splitlines() if line.strip()), "")
    if Path(en).name not in ru_first or "[English]" not in ru_first:
        errors.append(f"{ru}: missing language switcher")
    if Path(ru).name not in en_first or "[Русский]" not in en_first:
        errors.append(f"{en}: missing language switcher")

    ru_prose, ru_headings, ru_fences = strip_code(rus)
    en_prose, en_headings, en_fences = strip_code(ens)
    if ru_headings != en_headings:
        errors.append(
            f"{en}: heading structure differs ({len(ru_headings)} RU vs {len(en_headings)} EN)"
        )
    if ru_fences != en_fences:
        errors.append(f"{en}: code fences differ")

    if CYRILLIC_RE.search(en_prose):
        errors.append(f"{en}: contains Cyrillic prose outside code")

    for doc, prose in ((ru, ru_prose), (en, en_prose)):
        base = (ROOT / doc).parent
        for target in links(prose):
            if not target:
                continue
            if doc == en and target.endswith(".md") and not target.endswith(".en.md"):
                candidate = base / (target[: -len(".md")] + ".en.md")
                if candidate.exists():
                    errors.append(f"{en}: link `{target}` should point to its English mirror")
            resolved = (base / target).resolve()
            if not resolved.exists():
                errors.append(f"{doc}: broken link `{target}`")
    return errors


def main() -> int:
    files = set(tracked_markdown())
    missing: list[str] = []
    errors: list[str] = []
    for path in sorted(files):
        if path.endswith(".en.md"):
            ru = path[: -len(".en.md")] + ".md"
            if ru not in files:
                errors.append(f"{path}: English mirror without a Russian original")
            continue
        en = english_name(path)
        if en not in files:
            missing.append(en)
            continue
        errors.extend(check_file(path, en))
    if missing:
        errors.append("missing English mirrors:\n  " + "\n  ".join(sorted(missing)))
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        print(f"doc pairs: {len(errors)} problem(s)", file=sys.stderr)
        return 1
    print(f"doc pairs: {len(files) // 2} pairs checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

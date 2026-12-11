#!/usr/bin/env python3
"""Self-test for scripts/web-fetch-distill-gate.py (no network, no journals)."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("web-fetch-distill-gate.py")
TRUNCATION = "[output truncated at 30000 bytes; full output: /tmp/spill.txt]"


def write_journal(home: Path, name: str, cases: list[tuple[bool, int]]) -> None:
    directory = home / "sessions" / name
    directory.mkdir(parents=True)
    lines = []
    for truncated, reads in cases:
        content = "page" + (TRUNCATION if truncated else "")
        lines.append(
            {"type": "tool_result", "name": "web_fetch", "content": content}
        )
        for _ in range(reads):
            lines.append({"type": "tool_result", "name": "read", "content": "chunk"})
        lines.append({"type": "assistant_message", "content": []})
    (directory / "session.v1.jsonl").write_text(
        "\n".join(json.dumps(line) for line in lines) + "\n", encoding="utf-8"
    )


def run(root: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--dir", str(root), "--json"],
        capture_output=True,
        text=True,
        check=False,
    )


class GateTest(unittest.TestCase):
    def test_passes_with_two_followups(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            write_journal(home, "s1", [(True, 2)] * 5)
            result = run(home / "sessions")
            report = json.loads(result.stdout)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(report["median"], 2)
            self.assertEqual(report["samples"], 5)
            self.assertTrue(report["gate"]["passed"])

    def test_fails_with_one_followup(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            write_journal(home, "s1", [(True, 1)] * 5)
            result = run(home / "sessions")
            report = json.loads(result.stdout)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(report["median"], 1)
            self.assertEqual(report["verdict"], "not met")

    def test_untruncated_fetches_do_not_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            write_journal(home, "s1", [(False, 3)] * 5)
            result = run(home / "sessions")
            report = json.loads(result.stdout)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(report["truncated"], 0)
            self.assertEqual(report["samples"], 0)
            self.assertEqual(report["verdict"], "insufficient data")

    def test_tail_fetch_without_a_closing_message(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            directory = home / "sessions" / "s1"
            directory.mkdir(parents=True)
            lines = [
                {"type": "tool_result", "name": "web_fetch", "content": "x" + TRUNCATION},
                {"type": "tool_result", "name": "read", "content": "a"},
                {"type": "tool_result", "name": "read", "content": "b"},
            ]
            (directory / "session.v1.jsonl").write_text(
                "\n".join(json.dumps(line) for line in lines) + "\n", encoding="utf-8"
            )
            result = run(home / "sessions")
            report = json.loads(result.stdout)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(report["followups"], [2])
            self.assertEqual(report["samples"], 1)


if __name__ == "__main__":
    unittest.main()

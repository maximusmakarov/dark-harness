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
SPILL = "/home/u/.dshr/sessions/spills/web_fetch-abc.txt"
SPILL_DIR = "/home/u/.dshr/sessions/spills"
TRUNCATION = f"[output truncated at 30000 bytes; full output: {SPILL}]"


def assistant(calls: list[tuple[str, str, dict]], text: str | None = None) -> dict:
    content: list[dict] = [
        {"type": "tool_use", "id": call_id, "name": name, "input": input_value}
        for call_id, name, input_value in calls
    ]
    if text is not None:
        content.append({"type": "text", "text": text})
    return {"type": "assistant_message", "content": content}


def result(call_id: str, name: str, content: str) -> dict:
    return {
        "type": "tool_result",
        "tool_call_id": call_id,
        "name": name,
        "content": content,
        "is_error": False,
    }


def write_journal(home: Path, name: str, lines: list[dict]) -> None:
    directory = home / "sessions" / name
    directory.mkdir(parents=True)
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
    def test_passes_with_two_targeted_reads_in_the_next_message(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = []
            for index in range(5):
                fetch = f"f{index}"
                read_a = f"r{index}a"
                read_b = f"r{index}b"
                lines.append(assistant([(fetch, "web_fetch", {"url": "https://x"})]))
                lines.append(result(fetch, "web_fetch", "page" + TRUNCATION))
                lines.append(
                    assistant(
                        [
                            (read_a, "read", {"path": SPILL}),
                            (read_b, "read", {"path": SPILL}),
                        ]
                    )
                )
                lines.append(result(read_a, "read", "chunk-a"))
                lines.append(result(read_b, "read", "chunk-b"))
                lines.append(assistant([], text="done"))
            write_journal(home, "s1", lines)
            outcome = run(home / "sessions")
            report = json.loads(outcome.stdout)
            self.assertEqual(outcome.returncode, 0, outcome.stderr)
            self.assertEqual(report["samples"], 5)
            self.assertEqual(report["followups"], [2] * 5)
            self.assertEqual(report["median"], 2)
            self.assertGreater(report["followup_chars"], 0)
            self.assertTrue(report["gate"]["passed"])

    def test_same_step_read_is_not_a_follow_up(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = [
                assistant(
                    [
                        ("f1", "web_fetch", {"url": "https://x"}),
                        ("r1", "read", {"path": SPILL}),
                    ]
                ),
                result("f1", "web_fetch", "page" + TRUNCATION),
                result("r1", "read", "chunk"),
                assistant([], text="done"),
            ]
            write_journal(home, "s1", lines)
            report = json.loads(run(home / "sessions").stdout)
            self.assertEqual(report["followups"], [0])
            self.assertEqual(report["legacy_followups"], [1])
            self.assertEqual(report["verdict"], "insufficient data")

    def test_read_of_another_file_is_not_a_follow_up(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = [
                assistant([("f1", "web_fetch", {"url": "https://x"})]),
                result("f1", "web_fetch", "page" + TRUNCATION),
                assistant([("r1", "read", {"path": "/tmp/other.txt"})]),
                result("r1", "read", "other"),
                assistant([], text="done"),
            ]
            write_journal(home, "s1", lines)
            report = json.loads(run(home / "sessions").stdout)
            self.assertEqual(report["followups"], [0])

    def test_grep_of_the_spill_directory_counts(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = [
                assistant([("f1", "web_fetch", {"url": "https://x"})]),
                result("f1", "web_fetch", "page" + TRUNCATION),
                assistant([("g1", "grep", {"path": SPILL_DIR, "pattern": "Rust"})]),
                result("g1", "grep", "Rust: 1"),
                assistant([], text="done"),
            ]
            write_journal(home, "s1", lines)
            report = json.loads(run(home / "sessions").stdout)
            self.assertEqual(report["followups"], [1])

    def test_untruncated_fetches_do_not_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = [
                assistant([("f1", "web_fetch", {"url": "https://x"})]),
                result("f1", "web_fetch", "small page"),
                assistant([("r1", "read", {"path": SPILL})]),
                result("r1", "read", "chunk"),
                assistant([], text="done"),
            ]
            write_journal(home, "s1", lines)
            report = json.loads(run(home / "sessions").stdout)
            self.assertEqual(report["truncated"], 0)
            self.assertEqual(report["samples"], 0)
            self.assertEqual(report["verdict"], "insufficient data")

    def test_tail_fetch_without_a_next_message_is_not_a_sample(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            lines = [
                assistant([("f1", "web_fetch", {"url": "https://x"})]),
                result("f1", "web_fetch", "page" + TRUNCATION),
            ]
            write_journal(home, "s1", lines)
            report = json.loads(run(home / "sessions").stdout)
            self.assertEqual(report["truncated"], 1)
            self.assertEqual(report["samples"], 0)
            self.assertEqual(report["verdict"], "insufficient data")


if __name__ == "__main__":
    unittest.main()

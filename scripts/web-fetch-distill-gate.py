#!/usr/bin/env python3
"""Measure whether `web_fetch` distillation is justified (TECH-DEBT P3).

The register treats distillation (`--query`/`--section`, ~8 KB budget) as a
hypothesis, not a debt: it is only worth writing when model traffic shows that
truncated fetches are followed by enough reads of the spill file to reconstruct
the page. This script reads dshr session journals and counts, per truncated
`web_fetch`:

    python3 scripts/web-fetch-distill-gate.py                  # $DSH_HOME or ~/.dshr
    python3 scripts/web-fetch-distill-gate.py --dir DIR        # journal tree
    python3 scripts/web-fetch-distill-gate.py --json

The strict gate counts `read`/`grep` calls that target the **spill path from the
truncation marker** and were issued in the **next assistant message** (the model
had seen the truncation by then). Reads issued in the same step as the fetch are
not follow-ups: all calls of a step are written before any result is observed.
The legacy metric ("any read before the next assistant message") is reported
only for comparison.

Gate: at least `--min-samples` (default 5) truncated fetches with a next model
message and a median of at least `--min-median` (default 2) spill-targeted
follow-ups per fetch. A decision threshold of 20 samples is recommended in the
review.

Exit codes: 0 gate passed (write the distillation), 1 gate not met or not
enough samples (keep the hypothesis).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import statistics
import sys
from pathlib import Path

TRUNCATION_RE = re.compile(r"\[output truncated at \d+ bytes; full output: (.+)\]")
READ_LIKE = ("read", "grep")


def journal_paths(root: Path) -> list[Path]:
    if root.is_file():
        return [root]
    if not root.is_dir():
        return []
    found = sorted(root.rglob("session.*.jsonl"))
    if not found and any(root.glob("session.*.jsonl")):
        found = sorted(root.glob("session.*.jsonl"))
    return found


def events(path: Path):
    try:
        handle = path.open("r", encoding="utf-8", errors="replace")
    except OSError:
        return
    with handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            try:
                yield json.loads(line)
            except json.JSONDecodeError:
                continue


def spill_path(content: str) -> str | None:
    match = TRUNCATION_RE.search(content)
    return match.group(1).strip() if match else None


def same_path(candidate: str, target: str) -> bool:
    """Compare paths seen in journals; relative reads fall back to the basename.

    The spill name carries a UUID, so a relative reference to it is unambiguous.
    """
    candidate_path = Path(candidate)
    target_path = Path(target)
    if candidate_path.is_absolute():
        return os.path.normpath(str(candidate_path)) == os.path.normpath(
            str(target_path)
        )
    return candidate_path.name == target_path.name


def measure(root: Path, min_samples: int, min_median: float) -> dict:
    journals = journal_paths(root)
    fetches = 0
    truncated = 0
    samples = 0
    followups: list[int] = []
    legacy_followups: list[int] = []
    followup_chars = 0
    per_journal = []

    for journal in journals:
        parsed = list(events(journal))
        calls: dict[str, tuple[int, str, dict]] = {}
        calls_by_message: dict[int, list[tuple[str, str, dict]]] = {}
        message_index = -1
        for event in parsed:
            if event.get("type") != "assistant_message":
                continue
            message_index += 1
            for block in event.get("content") or []:
                if not isinstance(block, dict) or block.get("type") != "tool_use":
                    continue
                call_id = block.get("id")
                if not call_id:
                    continue
                name = block.get("name") or ""
                input_value = block.get("input") or {}
                calls[call_id] = (message_index, name, input_value)
                calls_by_message.setdefault(message_index, []).append(
                    (call_id, name, input_value)
                )
        message_count = message_index + 1
        results = {
            event.get("tool_call_id"): event
            for event in parsed
            if event.get("type") == "tool_result"
        }

        journal_fetches = 0
        journal_truncated = 0
        journal_followups: list[int] = []
        for index, event in enumerate(parsed):
            if event.get("type") != "tool_result":
                continue
            if (event.get("name") or "") != "web_fetch":
                continue
            journal_fetches += 1
            fetches += 1
            content = event.get("content") or ""
            spill = spill_path(content)
            if spill is None:
                continue
            journal_truncated += 1
            truncated += 1

            # Legacy: any read in the current step, before the next model answer.
            legacy = 0
            for later in parsed[index + 1 :]:
                if later.get("type") == "assistant_message":
                    break
                if later.get("type") == "tool_result" and (
                    later.get("name") or ""
                ) == "read":
                    legacy += 1
            legacy_followups.append(legacy)

            call = calls.get(event.get("tool_call_id") or "")
            if call is None:
                continue
            if call[0] + 1 >= message_count:
                # The journal ends (or the session was trimmed) without a model
                # answer to the truncation: not a sample either way.
                continue
            next_calls = calls_by_message.get(call[0] + 1, [])

            targeted = 0
            for call_id, name, input_value in next_calls:
                if name not in READ_LIKE:
                    continue
                path = input_value.get("path") if isinstance(input_value, dict) else None
                if not isinstance(path, str):
                    continue
                target = spill if name == "read" else str(Path(spill).parent)
                if not (same_path(path, target) or same_path(path, spill)):
                    continue
                targeted += 1
                result = results.get(call_id)
                if result and isinstance(result.get("content"), str):
                    followup_chars += len(result["content"])
            samples += 1
            followups.append(targeted)
            journal_followups.append(targeted)

        per_journal.append(
            {
                "journal": str(journal),
                "fetches": journal_fetches,
                "truncated": journal_truncated,
                "followups": journal_followups,
            }
        )

    median = statistics.median(followups) if followups else None
    legacy_median = (
        statistics.median(legacy_followups) if legacy_followups else None
    )
    passed = (
        median is not None
        and samples >= min_samples
        and median >= min_median
    )
    if samples < min_samples:
        verdict = "insufficient data"
    elif passed:
        verdict = "passed"
    else:
        verdict = "not met"
    return {
        "root": str(root),
        "journals": len(journals),
        "fetches": fetches,
        "truncated": truncated,
        "truncated_share": (truncated / fetches) if fetches else 0.0,
        "samples": samples,
        "followups": followups,
        "median": median,
        "followup_chars": followup_chars,
        "legacy_followups": legacy_followups,
        "legacy_median": legacy_median,
        "gate": {
            "min_samples": min_samples,
            "min_median": min_median,
            "passed": passed,
        },
        "verdict": verdict,
        "per_journal": per_journal,
    }


def print_human(report: dict) -> None:
    print(f"journals: {report['journals']} under {report['root']}")
    print(
        "web_fetch results: "
        f"{report['fetches']} (truncated {report['truncated']}, "
        f"{report['truncated_share']:.1%})"
    )
    print(
        "spill-targeted follow-ups in the next model message: "
        f"{report['followups']}"
    )
    median = report["median"]
    print(
        f"median: {'n/a' if median is None else median} "
        f"over {report['samples']} sample(s); "
        f"follow-up content: {report['followup_chars']} chars"
    )
    legacy = report["legacy_median"]
    print(
        "legacy (any read in the same step): "
        f"median {legacy if legacy is not None else 'n/a'}, "
        f"{report['legacy_followups']}"
    )
    gate = report["gate"]
    print(
        f"gate: {report['verdict']} "
        f"(need >= {gate['min_samples']} samples and median >= {gate['min_median']})"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--home",
        type=Path,
        default=Path(os.environ.get("DSH_HOME") or Path.home() / ".dshr"),
        help="dshr home (default: $DSH_HOME or ~/.dshr)",
    )
    parser.add_argument(
        "--dir",
        type=Path,
        default=None,
        help="journal tree to scan instead of <home>/sessions",
    )
    parser.add_argument("--json", action="store_true", help="machine-readable report")
    parser.add_argument("--min-samples", type=int, default=5)
    parser.add_argument("--min-median", type=float, default=2.0)
    args = parser.parse_args()

    root = args.dir if args.dir is not None else args.home / "sessions"
    report = measure(root, args.min_samples, args.min_median)
    if args.json:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print_human(report)
    return 0 if report["gate"]["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())

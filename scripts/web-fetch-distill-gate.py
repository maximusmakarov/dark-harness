#!/usr/bin/env python3
"""Measure whether `web_fetch` distillation is justified (TECH-DEBT P3).

The register treats distillation (`--query`/`--section`, ~8 KB budget) as a
hypothesis, not a debt: it is only worth writing when model traffic shows that
truncated fetches are followed by enough `read` calls to reconstruct the page.
This script reads dshr session journals, counts `web_fetch` tool results that
hit the output limit, and counts the `read` results between such a fetch and the
next assistant message.

    python3 scripts/web-fetch-distill-gate.py                  # $DSH_HOME or ~/.dshr
    python3 scripts/web-fetch-distill-gate.py --dir DIR        # journal tree
    python3 scripts/web-fetch-distill-gate.py --json

Gate: at least `--min-samples` (default 5) truncated fetches and a median of at
least `--min-median` (default 2) follow-up reads per truncated fetch.

Exit codes: 0 gate passed (write the distillation), 1 gate not met or not
enough samples (keep the hypothesis).
"""

from __future__ import annotations

import argparse
import json
import os
import statistics
import sys
from pathlib import Path

TRUNCATION_MARKER = "[output truncated at "


def journal_paths(root: Path) -> list[Path]:
    if root.is_file():
        return [root]
    if not root.is_dir():
        return []
    found = sorted(root.rglob("session.*.jsonl"))
    # A directory that itself holds journals (for example <home>/sessions/<id>).
    if not found and any(root.glob("session.*.jsonl")):
        found = sorted(root.glob("session.*.jsonl"))
    return found


def measure(root: Path, min_samples: int, min_median: float) -> dict:
    journals = journal_paths(root)
    fetches = 0
    truncated = 0
    followups: list[int] = []
    per_journal = []

    for journal in journals:
        journal_fetches = 0
        journal_truncated = 0
        pending: list[int] = []
        local: list[int] = []
        try:
            handle = journal.open("r", encoding="utf-8", errors="replace")
        except OSError as error:
            per_journal.append({"journal": str(journal), "error": str(error)})
            continue
        with handle:
            for line in handle:
                line = line.strip()
                if not line:
                    continue
                try:
                    event = json.loads(line)
                except json.JSONDecodeError:
                    continue
                kind = event.get("type")
                if kind == "assistant_message":
                    # The next model answer ends the step: finalize the fetches
                    # that are still waiting for follow-up reads.
                    local.extend(pending)
                    followups.extend(pending)
                    pending = []
                    continue
                if kind != "tool_result":
                    continue
                name = event.get("name") or ""
                if name == "read":
                    pending = [count + 1 for count in pending]
                    continue
                if name != "web_fetch":
                    continue
                journal_fetches += 1
                fetches += 1
                content = event.get("content") or ""
                if TRUNCATION_MARKER in content:
                    journal_truncated += 1
                    truncated += 1
                    pending.append(0)
        # A fetch at the tail of a journal has no closing assistant message.
        if pending:
            local.extend(pending)
            followups.extend(pending)
        per_journal.append(
            {
                "journal": str(journal),
                "fetches": journal_fetches,
                "truncated": journal_truncated,
                "followups": local,
            }
        )

    median = statistics.median(followups) if followups else None
    passed = (
        median is not None and len(followups) >= min_samples and median >= min_median
    )
    if len(followups) < min_samples:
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
        "samples": len(followups),
        "followups": followups,
        "median": median,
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
    print(f"follow-up reads after a truncated fetch: {report['followups']}")
    median = report["median"]
    print(
        f"median: {'n/a' if median is None else median} "
        f"over {report['samples']} sample(s)"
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

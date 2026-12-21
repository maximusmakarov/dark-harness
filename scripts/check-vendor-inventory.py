#!/usr/bin/env python3
"""Vendor design-system inventory gate (CF-1, FP-1).

Compares the pinned upstream list of `@deepseek-ai/dsh-client-ui-*` packages
(`crates/server/assets/vendor/reference-ui-packages.txt`) with the packages
actually vendored in `crates/server/assets/vendor/`.

The gate fails when:

  * a vendored ui-* package is not in the pinned reference list (stale vendor);
  * a vendored package has no LICENSE, no checksums.txt, a checksum mismatch,
    no README.dshr.md, or no entry in both THIRD_PARTY_NOTICES.md and
    THIRD_PARTY_NOTICES.en.md;
  * a vendored package has no provenance entry in `decisions.json` under
    `vendored` (version, tarball, tarball_sha256, integrity), the version is
    not the pinned reference version, or the digest/integrity is malformed;
  * a reference package is neither vendored nor covered by a recorded
    owner decision in `decisions.json` (and the decision lacks owner/date/reason).
  * an `implemented-in-shell` decision does not name existing implementation
    files: that status means the surface is implemented in the Dark Harness
    shell, not that the upstream package is equivalent or vendored.

Usage:
    python3 scripts/check-vendor-inventory.py [--verbose]

Exit codes: 0 clean, 1 violation.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENDOR = ROOT / "crates" / "server" / "assets" / "vendor"
REFERENCE = VENDOR / "reference-ui-packages.txt"
DECISIONS = VENDOR / "decisions.json"
NOTICES = [ROOT / "THIRD_PARTY_NOTICES.md", ROOT / "THIRD_PARTY_NOTICES.en.md"]

NON_UI_PACKAGES = {
    "cordis": "@deepseek-ai/cordis",
    "zod": "zod",
}

SHA256_HEX = re.compile(r"^[0-9a-f]{64}$")


def reference_packages() -> list[str]:
    packages = []
    for raw in REFERENCE.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        packages.append(line)
    return packages


def vendored_packages() -> dict[str, Path]:
    found: dict[str, Path] = {}
    for directory in sorted(VENDOR.iterdir()):
        if not directory.is_dir() or directory.name.startswith("."):
            continue
        if directory.name.startswith("ui-"):
            package = "@deepseek-ai/dsh-client-" + directory.name
        elif directory.name in NON_UI_PACKAGES:
            package = NON_UI_PACKAGES[directory.name]
        else:
            continue
        found[package] = directory
    return found


def verify_checksums(directory: Path) -> list[str]:
    problems = []
    listing = directory / "checksums.txt"
    if not listing.is_file():
        return [f"{directory.name}: missing checksums.txt"]
    for raw in listing.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            problems.append(f"{directory.name}: malformed checksum line {raw!r}")
            continue
        expected, name = parts
        name = name.lstrip("*")
        target = directory / name
        if not target.is_file():
            problems.append(f"{directory.name}: checksum entry for missing file {name}")
            continue
        digest = hashlib.sha256(target.read_bytes()).hexdigest()
        if digest != expected:
            problems.append(
                f"{directory.name}: checksum mismatch for {name} ({digest} != {expected})"
            )
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()

    problems: list[str] = []
    reference = reference_packages()
    vendored = vendored_packages()
    decisions = json.loads(DECISIONS.read_text(encoding="utf-8"))
    decided = decisions.get("missing", {})
    provenance = decisions.get("vendored", {})
    reference_info = decisions.get("reference", {})
    reference_version = str(reference_info.get("version") or "").strip()
    if not reference_version:
        problems.append("decisions.json: reference.version is missing")

    notices = {path.name: path.read_text(encoding="utf-8") for path in NOTICES}

    # Every vendored package: metadata, checksums, notices, provenance and
    # reference match.
    for package, directory in sorted(vendored.items()):
        licenses = [p for p in directory.iterdir() if p.name.upper().startswith("LICENSE")]
        if not licenses:
            problems.append(f"{package}: no LICENSE next to the vendored files")
        problems.extend(verify_checksums(directory))
        readme = directory / "README.dshr.md"
        if not readme.is_file():
            problems.append(f"{package}: no README.dshr.md next to the vendored files")
        elif str(provenance.get(package, {}).get("version") or "") and str(
            provenance.get(package, {}).get("version")
        ) not in readme.read_text(encoding="utf-8"):
            problems.append(
                f"{package}: README.dshr.md does not record the vendored version"
            )
        record = provenance.get(package)
        if not isinstance(record, dict):
            problems.append(f"{package}: no provenance entry in decisions.json (vendored)")
        else:
            for field in ("version", "tarball", "tarball_sha256", "integrity"):
                if not str(record.get(field) or "").strip():
                    problems.append(f"{package}: provenance is missing '{field}'")
            if reference_version and directory.name.startswith("ui-"):
                if str(record.get("version") or "") != reference_version:
                    problems.append(
                        f"{package}: provenance version {record.get('version')!r} "
                        f"is not the pinned reference version {reference_version!r}"
                    )
            if not SHA256_HEX.match(str(record.get("tarball_sha256") or "")):
                problems.append(f"{package}: provenance tarball_sha256 is not a sha256 hex digest")
            if not str(record.get("integrity") or "").startswith("sha512-"):
                problems.append(f"{package}: provenance integrity is not an npm sha512 integrity")
        for name, text in notices.items():
            if package not in text:
                problems.append(f"{package}: missing from {name}")
        if directory.name.startswith("ui-") and package not in reference:
            problems.append(
                f"{package}: vendored but absent from the pinned reference list "
                f"({REFERENCE.relative_to(ROOT)})"
            )

    # Provenance entries must not linger after a package is removed.
    for package in sorted(provenance):
        if package not in vendored:
            problems.append(
                f"{package}: provenance present but the package is not vendored"
            )

    # Every reference package is vendored or has a recorded owner decision.
    for package in reference:
        if package in vendored:
            continue
        decision = decided.get(package)
        if not isinstance(decision, dict):
            problems.append(
                f"{package}: not vendored and no recorded owner decision in decisions.json"
            )
            continue
        for field in ("status", "owner", "date", "reason"):
            if not str(decision.get(field) or "").strip():
                problems.append(f"{package}: decision is missing '{field}'")
        status = str(decision.get("status") or "?")
        if status not in (
            "equivalent-in-shell",
            "accepted-gap",
            "external-boundary",
            "implemented-in-shell",
        ):
            problems.append(f"{package}: unknown decision status '{status}'")
        if status == "implemented-in-shell":
            implementation = decision.get("implementation")
            if not isinstance(implementation, list) or not implementation:
                problems.append(
                    f"{package}: implemented-in-shell needs a non-empty 'implementation' path list"
                )
            else:
                for rel in implementation:
                    if not isinstance(rel, str) or not rel.strip():
                        problems.append(
                            f"{package}: implementation entry is not a repo-relative path"
                        )
                    elif not (ROOT / rel).exists():
                        problems.append(
                            f"{package}: implementation path does not exist: {rel}"
                        )
        elif "implementation" in decision:
            problems.append(
                f"{package}: 'implementation' is only valid for implemented-in-shell"
            )

    # Decisions must not linger after a package is vendored or removed upstream.
    for package, decision in sorted(decided.items()):
        if package in vendored:
            problems.append(f"{package}: decision present but the package is vendored")
        elif package not in reference:
            problems.append(f"{package}: decision present but the package is not in the reference list")
        elif args.verbose:
            print(
                f"decision {package}: {decision.get('status')} "
                f"({decision.get('owner')}, {decision.get('date')})"
            )

    if problems:
        for problem in problems:
            print(f"FAIL {problem}")
        print(f"vendor inventory: {len(problems)} violation(s)")
        return 1
    feature_vendored = sum(1 for package in vendored if package in reference)
    print(
        f"vendor inventory: {len(vendored)} vendored package(s) "
        f"({feature_vendored} of {len(reference)} reference ui packages), "
        f"{len(decided)} recorded owner decision(s), "
        f"{len(provenance)} provenance record(s), clean"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""End-to-end approval and question test for the dshr turn API.

Starts `dshr serve` with a two-call cassette (write outside the workspace,
then a final text), opens the session SSE feed, submits the turn, waits for
the `approval` event, approves it through the HTTP route and verifies that
the tool ran and the turn finished with the replayed answer.

Usage:
    python3 scripts/approval-e2e.py [--binary target/debug/dshr]
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = "smoke-token"


def load_smoke():
    spec = importlib.util.spec_from_file_location(
        "plugin_smoke", ROOT / "scripts" / "plugin-smoke.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def call(base: str, method: str, path: str, body: dict | None = None) -> dict:
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(
        base + path,
        data=data,
        method=method,
        headers={
            "Authorization": f"Bearer {TOKEN}",
            "Content-Type": "application/json",
        },
    )
    with urllib.request.urlopen(request, timeout=20) as response:
        raw = response.read()
    return json.loads(raw) if raw else {}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/debug/dshr")
    args = parser.parse_args()

    smoke = load_smoke()
    binary = (ROOT / args.binary).resolve()
    workspace_root = Path(tempfile.mkdtemp(prefix="dshr-approval-e2e-"))
    home = workspace_root / "home"
    workspace = workspace_root / "workspace"
    workspace.mkdir(parents=True, exist_ok=True)
    smoke.write_fixtures(home, workspace)
    target = Path(tempfile.gettempdir()) / f"dshr-approval-{os.getpid()}.txt"
    target.unlink(missing_ok=True)
    cassette = home / "approval-cassette.json"
    cassette.write_text(
        json.dumps(
            {
                "model": "deepseek-flash",
                "calls": [
                    [
                        {"type": "start", "model": "deepseek-flash"},
                        {
                            "type": "tool_use_start",
                            "index": 0,
                            "id": "call_approval_e2e",
                            "name": "write",
                        },
                        {
                            "type": "tool_input_delta",
                            "index": 0,
                            "json": json.dumps(
                                {"path": str(target), "content": "approved by e2e"}
                            ),
                        },
                        {"type": "done", "stop_reason": "tool_use"},
                    ],
                    [
                        {"type": "start", "model": "deepseek-flash"},
                        {"type": "text_delta", "text": "approval flow completed"},
                        {"type": "done", "stop_reason": "end_turn"},
                    ],
                    [
                        {"type": "start", "model": "deepseek-flash"},
                        {
                            "type": "tool_use_start",
                            "index": 0,
                            "id": "call_question_e2e",
                            "name": "ask_user",
                        },
                        {
                            "type": "tool_input_delta",
                            "index": 0,
                            "json": json.dumps(
                                {"question": "Pick a colour", "options": ["Blue", "Green"]}
                            ),
                        },
                        {"type": "done", "stop_reason": "tool_use"},
                    ],
                    [
                        {"type": "start", "model": "deepseek-flash"},
                        {"type": "text_delta", "text": "question flow completed"},
                        {"type": "done", "stop_reason": "end_turn"},
                    ],
                ],
            }
        ),
        encoding="utf-8",
    )
    port = smoke.free_port()
    server = smoke.start_server(binary, home, workspace, port, cassette)
    base = f"http://127.0.0.1:{port}"
    failures: list[str] = []
    approved = False
    done_text = ""

    try:
        session = call(base, "POST", "/v1/sessions", {"cwd": str(workspace)})
        session_id = session["session"]["id"]
        sse_url = f"{base}/v1/sessions/{session_id}/events?token={TOKEN}"
        stream = urllib.request.urlopen(sse_url, timeout=90)

        def submit() -> None:
            call(
                base,
                "POST",
                f"/v1/sessions/{session_id}/turns",
                {"prompt": "write outside the workspace", "attachments": []},
            )

        thread = threading.Thread(target=submit, daemon=True)
        thread.start()
        deadline = time.time() + 60
        for raw in stream:
            if time.time() > deadline:
                failures.append("timed out waiting for approval/done")
                break
            line = raw.decode(errors="replace").strip()
            if not line.startswith("data:"):
                continue
            try:
                event = json.loads(line[5:].strip())
            except json.JSONDecodeError:
                continue
            kind = event.get("type")
            if kind == "approval":
                approved = True
                result = call(
                    base,
                    "POST",
                    f"/v1/sessions/{session_id}/approvals/{event['id']}",
                    {"approved": True},
                )
                if result.get("resolved") != event["id"]:
                    failures.append(f"approval not resolved: {result}")
            elif kind == "done":
                done_text = event.get("text", "")
                break
            elif kind == "error":
                failures.append(f"turn error: {event.get('message')}")
                break
        stream.close()
        thread.join(timeout=10)

        if not approved:
            failures.append("no approval event was emitted")
        if "approval flow completed" not in done_text:
            failures.append(f"final answer missing: {done_text!r}")
        if not target.exists():
            failures.append(f"approved write did not create {target}")
        elif target.read_text(encoding="utf-8") != "approved by e2e":
            failures.append("approved write has unexpected content")

        session_detail = call(base, "GET", f"/v1/sessions/{session_id}")
        messages = json.dumps(session_detail.get("messages", []))
        if "approval flow completed" not in messages:
            failures.append("session transcript does not contain the final answer")

        stream = urllib.request.urlopen(sse_url, timeout=90)
        question_seen = False
        question_text = ""
        question_final = ""

        def submit_question() -> None:
            call(
                base,
                "POST",
                f"/v1/sessions/{session_id}/turns",
                {"prompt": "ask me a question", "attachments": []},
            )

        thread = threading.Thread(target=submit_question, daemon=True)
        thread.start()
        deadline = time.time() + 60
        for raw in stream:
            if time.time() > deadline:
                failures.append("timed out waiting for question/done")
                break
            line = raw.decode(errors="replace").strip()
            if not line.startswith("data:"):
                continue
            try:
                event = json.loads(line[5:].strip())
            except json.JSONDecodeError:
                continue
            kind = event.get("type")
            if kind == "question":
                question_seen = True
                question_text = event.get("question", "")
                result = call(
                    base,
                    "POST",
                    f"/v1/sessions/{session_id}/questions/{event['id']}",
                    {"answer": "Blue"},
                )
                if result.get("resolved") != event["id"]:
                    failures.append(f"question not resolved: {result}")
            elif kind == "done":
                question_final = event.get("text", "")
                break
            elif kind == "error":
                failures.append(f"question turn error: {event.get('message')}")
                break
        stream.close()
        thread.join(timeout=10)
        if not question_seen:
            failures.append("no question event was emitted")
        if "Pick a colour" not in question_text:
            failures.append(f"question text missing: {question_text!r}")
        if "question flow completed" not in question_final:
            failures.append(f"question final answer missing: {question_final!r}")
        session_detail = call(base, "GET", f"/v1/sessions/{session_id}")
        if "Blue" not in json.dumps(session_detail.get("messages", [])):
            failures.append("answered question is not visible in the transcript")
    finally:
        target.unlink(missing_ok=True)
        server.terminate()
        try:
            server.wait(timeout=10)
        except Exception:  # noqa: BLE001 - best-effort shutdown
            server.kill()
        import shutil

        shutil.rmtree(workspace_root, ignore_errors=True)

    if failures:
        for failure in failures:
            print(f"FAIL {failure}")
        return 1
    print("approval/question e2e: approval -> tool, ask_user -> answer OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())

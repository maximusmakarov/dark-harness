#!/usr/bin/env python3
"""Browser e2e: the official shell resolves a real approval turn.

Starts `dshr serve` with a two-call cassette whose first call writes a file
outside the workspace (approval required) and whose second call answers.
Creates a session, opens `/conversation-probe?demo=shell`, submits a prompt
through the official composer, approves the card and waits for the final
text in the chat snapshot.

Chrome is required; the script skips with exit code 0 when it is missing,
printing the reason and the check groups that did not run. Set
`DSHR_REQUIRE_LIVE=1` to turn a skip into a failure (CI does this).

Usage:
    python3 scripts/shell-approval-e2e.py [--binary target/debug/dshr]
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import shutil
import sys
import tempfile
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


def api(base: str, method: str, path: str, body: dict | None = None) -> dict:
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
    chrome = smoke.chrome_binary()
    if chrome is None:
        return smoke.report_skip(
            "chrome was not found (set CHROME)",
            (
                "official shell composer submits a prompt",
                "official shell renders and resolves the approval card",
                "chat snapshot shows the final answer",
            ),
        )
    binary = (ROOT / args.binary).resolve()
    root = Path(tempfile.mkdtemp(prefix="dshr-shell-approval-"))
    home = root / "home"
    workspace = root / "workspace"
    workspace.mkdir(parents=True, exist_ok=True)
    smoke.write_fixtures(home, workspace)
    target = Path(tempfile.gettempdir()) / f"dshr-shell-approval-{os.getpid()}.txt"
    target.unlink(missing_ok=True)
    cassette = home / "shell-approval-cassette.json"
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
                            "id": "call_shell_approval",
                            "name": "write",
                        },
                        {
                            "type": "tool_input_delta",
                            "index": 0,
                            "json": json.dumps(
                                {"path": str(target), "content": "shell approved"}
                            ),
                        },
                        {"type": "done", "stop_reason": "tool_use"},
                    ],
                    [
                        {"type": "start", "model": "deepseek-flash"},
                        {"type": "text_delta", "text": "shell approval completed"},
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
    profile = root / "chrome"
    profile.mkdir()
    chrome_process = None
    shell = None
    failures: list[str] = []

    try:
        session = api(base, "POST", "/v1/sessions", {"cwd": str(workspace)})
        session_id = session["session"]["id"]
        debug_port = smoke.free_port()
        chrome_process = smoke.start_chrome(chrome, debug_port, profile)
        shell = smoke.DevTools(smoke.page_target(debug_port))
        shell.call("Page.enable")
        shell.call("Runtime.enable")
        shell.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1280, "height": 800, "deviceScaleFactor": 1, "mobile": False},
        )
        shell.call(
            "Page.navigate",
            {
                "url": (
                    f"{base}/conversation-probe?token={TOKEN}&demo=shell"
                )
            },
        )
        smoke.wait_until(
            lambda: shell.eval(
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''"
            )
            != "",
            timeout=60,
            label="official shell",
        )
        smoke.wait_until(
            lambda: shell.eval(
                "!!document.querySelector("
                "'#next-official-shell [data-slot=\"conversation.composer.bar\"] [contenteditable=\"true\"]')"
            ),
            timeout=30,
            label="composer editor",
        )
        shell.eval(
            "(() => { const ed = document.querySelector("
            "'#next-official-shell [data-slot=\"conversation.composer.bar\"] [contenteditable=\"true\"]');"
            " ed.focus(); return document.activeElement === ed; })()"
        )
        shell.call("Input.insertText", {"text": "approval browser turn"})
        smoke.wait_until(
            lambda: "approval browser turn"
            == str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const u = c.get('uiSession'); const id = u.current.value.key;"
                    " if (!id) return ''; const src = u.bindingSource({sessionId: id,"
                    " binding: c.get('sessions').binding(id)});"
                    " return src.value.hooks.input.getSnapshot().draft; })()"
                )
            ),
            timeout=10,
            label="composer draft",
        )
        shell.eval(
            "(() => { const root = document.getElementById('next-official-shell');"
            " const button = [...root.querySelectorAll("
            "'[data-slot=\"conversation.composer.bar\"] button')]"
            ".find(b => (b.getAttribute('aria-label') || '').toLowerCase().includes('send'));"
            " if (button) button.click(); return !!button; })()"
        )
        smoke.wait_until(
            lambda: "Approval required"
            in str(
                shell.eval(
                    "document.getElementById('next-approval-card')?.innerText || ''"
                )
            ),
            timeout=40,
            label="approval card",
        )
        shell.eval(
            "(() => { const button = [...document.querySelectorAll("
            "'#next-approval-card button')].find("
            "b => (b.textContent || '').trim() === 'Allow');"
            " if (button) button.click(); return !!button; })()"
        )
        smoke.wait_until(
            lambda: "shell approval completed"
            in str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const u = c.get('uiSession'); const id = u.current.value.key;"
                    " const conv = c.get('uiConversation');"
                    " if (!id || !conv) return '';"
                    " return JSON.stringify(conv.binding(id).target('chat').getSnapshot()); })()"
                )
            ),
            timeout=60,
            label="final approval answer",
        )
        if not target.exists():
            failures.append(f"approved write did not create {target}")
        elif target.read_text(encoding="utf-8") != "shell approved":
            failures.append("approved write has unexpected content")
    except Exception as error:  # noqa: BLE001 - report as a failed gate
        failures.append(str(error))
    finally:
        if shell is not None:
            try:
                shell.close()
            except Exception:  # noqa: BLE001
                pass
        if chrome_process is not None:
            chrome_process.terminate()
            try:
                chrome_process.wait(timeout=10)
            except Exception:  # noqa: BLE001
                chrome_process.kill()
        target.unlink(missing_ok=True)
        server.terminate()
        try:
            server.wait(timeout=10)
        except Exception:  # noqa: BLE001
            server.kill()
        shutil.rmtree(root, ignore_errors=True)

    if failures:
        for failure in failures:
            print(f"FAIL {failure}")
        return 1
    print("shell approval e2e: composer -> approval card -> final answer OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())

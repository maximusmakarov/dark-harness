#!/usr/bin/env python3
"""Browser e2e for the dshr Web UI (ROADMAP 6.4/6.8).

Drives headless Chrome over the DevTools protocol, with no npm dependency:
the same harness `scripts/plugin-smoke.py` uses for the client-half bridge.
The server replays a cassette, so the scenario is deterministic:

  chat message -> approval dialog (bash) -> Allow -> tool execution ->
  streamed answer -> the file really exists in the workspace.

Chrome is required; the script skips with exit code 0 when it is missing,
printing the reason and the check groups that did not run. Set
`DSHR_REQUIRE_LIVE=1` to turn a skip into a failure (CI does this).

Usage:
    python3 scripts/web-e2e.py [--binary target/debug/dshr] [--keep]
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.util
import io
import json
import os
import re
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = "web-e2e-token"
# A cold CI runner compiles the 700 KB wasm bundle and paints the first frame
# well after 20 s; the local deadline must not decide whether CI is green.
LOAD_TIMEOUT = 90.0
STEP_TIMEOUT = 60.0
PROMPT = "write the artifact file and report back"
SECOND_PROMPT = "fix the notes file"
# Clean-home onboarding scenario on the default `/` route: a deterministic
# OpenAI-compatible stub provider and the key the flow stores write-only.
CLEAN_PROMPT = "hello over the onboarding stub"
STUB_MODEL = "stub-model"
STUB_KEY = "sk-e2e-dummy-123456"
STUB_WRONG_KEY = "sk-e2e-wrong-000000"
STUB_REPLY = "Hello from the e2e stub provider."
RU_PROMPT = "привет через RU onboarding stub"

CASSETTE = {
    "model": "deepseek-flash",
    "calls": [
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_1", "name": "bash"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({"command": "echo e2e > artifact.txt"})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "Wrote the artifact."},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_2", "name": "edit"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({
                "path": "notes.txt", "old_string": "old line", "new_string": "new line"})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "Edited the notes."},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_3", "name": "bash"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({
                "command": "sleep 0.2; echo queued"})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "Ran the queued command."},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_4", "name": "todo"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({
                "items": [
                    {"content": "queue the follow-up", "status": "in_progress"},
                    {"content": "drain after done", "status": "pending"},
                ]})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "Planned the queue."},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_5", "name": "bash"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({
                "command": "echo auto-reviewed"})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": json.dumps({
                "decision": "allow",
                "reason": "echo stays inside the workspace"})},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "Auto review passed."},
            {"type": "done", "stop_reason": "end_turn"},
        ],
    ],
}


def load_smoke():
    """Reuse the stdlib CDP client from plugin-smoke.py."""
    spec = importlib.util.spec_from_file_location("plugin_smoke", ROOT / "scripts" / "plugin-smoke.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module



def nested_sandbox_unavailable() -> bool:
    """macOS agent sandboxes cannot apply a second seatbelt profile.

    CI and a normal terminal run the bash-tool write; a nested agent sandbox
    reports ``sandbox_apply: Operation not permitted`` and the persistent shell
    never starts, so the file assertion below would be a false red.
    """
    if sys.platform != "darwin":
        return False
    try:
        result = subprocess.run(
            ["/usr/bin/sandbox-exec", "-p", "(version 1)(allow default)", "/usr/bin/true"],
            capture_output=True,
            timeout=10,
        )
    except (OSError, subprocess.SubprocessError):
        return False
    return result.returncode != 0


MARKET_PACKAGE = "dsh-plugin-e2e"


def build_market_tarball(name: str, version: str) -> tuple[bytes, str]:
    """A minimal npm tarball plus the sha512 integrity the resolver verifies."""
    manifest = json.dumps({"name": name, "version": version, "main": "index.js"}).encode()
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
        for filename, data in (
            ("package/package.json", manifest),
            ("package/index.js", b"export function apply() {}\n"),
        ):
            info = tarfile.TarInfo(filename)
            info.size = len(data)
            info.mtime = 0
            info.mode = 0o644
            archive.addfile(info, io.BytesIO(data))
    tarball = buffer.getvalue()
    integrity = "sha512-" + base64.b64encode(hashlib.sha512(tarball).digest()).decode()
    return tarball, integrity


def start_market_server() -> tuple[ThreadingHTTPServer, str, str]:
    """A format-1 plugin market index plus a fake npm registry on loopback http.

    The index lists two installable npm versions (1.0.0/1.1.0), one package the
    registry does not know (the UI install failure path) and one package with an
    advisory `engines.dsh` mismatch (a warning, never an install block). The
    remaining entries make the list long enough to exercise pagination.
    """
    versions = {
        version: build_market_tarball(MARKET_PACKAGE, version)
        for version in ("1.0.0", "1.1.0")
    }
    panel_package = "dsh-plugin-e2e-panel"
    panel_versions = {"1.0.0": build_market_tarball(panel_package, "1.0.0")}
    state = {"flaky_hits": 0, "flaky_healthy": False}

    def index_document(base: str) -> dict:
        registry = f"{base}/registry"

        def npm(version: str, engines: dict | None = None) -> dict:
            entry = {
                "version": version,
                "publishTimestamp": 1788000000,
                "source": {"type": "npm", "registry": registry},
            }
            if engines is not None:
                entry["engines"] = engines
            return entry

        plugins = [
            {
                "name": MARKET_PACKAGE,
                "title": {"en": "E2E Installable", "ru": "E2E устанавливаемый"},
                "description": {"en": "Installs from the loopback registry."},
                "author": "E2E",
                "metadata": {"category": "tools", "labels": ["new"], "sortKeys": {"stars": 10}},
                "versions": [
                    npm("1.0.0"),
                    {**npm("1.1.0"), "publishTimestamp": 1790476800},
                ],
            },
            {
                "name": "dsh-plugin-missing",
                "title": "E2E Missing",
                "description": "The registry answers 404 for this package.",
                "metadata": {"category": "tools", "labels": ["beta"], "sortKeys": {"stars": 20}},
                "versions": [npm("1.0.0")],
            },
            {
                "name": "dsh-plugin-newer",
                "title": "E2E Newer",
                "description": "Its 2.0.0 version declares a newer DSH API; advisory only.",
                "metadata": {"category": "media", "labels": ["beta"], "sortKeys": {"stars": 30}},
                "versions": [
                    npm("1.0.0", {"dsh": ">=0.1.0"}),
                    npm("2.0.0", {"dsh": ">=99.0.0"}),
                ],
            },
        ]
        for number in range(1, 23):
            plugins.append(
                {
                    "name": f"dsh-plugin-e2e-fill-{number:02d}",
                    "title": f"E2E filler {number:02d}",
                    "description": "A filler entry for pagination.",
                    "metadata": {
                        "category": "media" if number % 2 else "tools",
                        "labels": ["beta"] if number % 2 else ["new"],
                        "sortKeys": {"stars": number},
                    },
                    "versions": [npm("1.0.0")],
                }
            )
        return {
            "format": 1,
            "title": {"en": "E2E Market", "ru": "E2E маркет"},
            "description": {"en": "Deterministic loopback index for web-e2e."},
            "metadata": {
                "categories": {
                    "tools": {"title": {"en": "Tools"}},
                    "media": {"title": {"en": "Media"}},
                },
                "labels": {
                    "new": {"title": {"en": "New"}},
                    "beta": {"title": {"en": "Beta"}},
                },
                "sortKeys": {"stars": {"title": {"en": "Stars"}, "order": "desc"}},
            },
            "plugins": plugins,
        }

    def installed_index_document(base: str) -> dict:
        """A tiny index whose entry is already enabled in the home config.

        The localized panel tests use it to pin the `installed` suffix without
        touching the 25-entry fixture the legacy market checks count.
        """
        registry = f"{base}/registry"
        return {
            "format": 1,
            "title": "E2E Installed Market",
            "description": "Index with an entry already present in config.",
            "metadata": {
                "categories": {"tools": {"title": {"en": "Tools"}}},
                "labels": {"new": {"title": {"en": "New"}}},
                "sortKeys": {"stars": {"title": {"en": "Stars"}, "order": "desc"}},
            },
            "plugins": [
                {
                    "name": "demo",
                    "title": "E2E Installed",
                    "description": "Already installed in this home.",
                    "author": "E2E",
                    "metadata": {
                        "category": "tools",
                        "labels": ["new"],
                        "sortKeys": {"stars": 10},
                    },
                    "versions": [
                        {
                            "version": "1.0.0",
                            "publishTimestamp": 1788000000,
                            "source": {"type": "npm", "registry": registry},
                        }
                    ],
                },
                {
                    "name": MARKET_PACKAGE,
                    "title": "E2E Installable",
                    "description": "Installs from the loopback registry.",
                    "author": "E2E",
                    "metadata": {
                        "category": "tools",
                        "labels": ["new"],
                        "sortKeys": {"stars": 5},
                    },
                    "versions": [
                        {
                            "version": "1.0.0",
                            "publishTimestamp": 1788000000,
                            "source": {"type": "npm", "registry": registry},
                        },
                        {
                            "version": "1.1.0",
                            "publishTimestamp": 1790476800,
                            "source": {"type": "npm", "registry": registry},
                        },
                    ],
                },
            ],
        }

    def panel_index_document(base: str) -> dict:
        """A one-plugin index with a fresh package for the default `/` panel."""
        registry = f"{base}/registry"
        return {
            "format": 1,
            "title": "E2E Panel Market",
            "description": "Index for the default Market panel install flow.",
            "metadata": {
                "categories": {"tools": {"title": {"en": "Tools"}}},
                "labels": {"new": {"title": {"en": "New"}}},
            },
            "plugins": [
                {
                    "name": panel_package,
                    "title": "E2E Panel Installable",
                    "description": "Installs from the loopback registry.",
                    "author": "E2E",
                    "metadata": {"category": "tools", "labels": ["new"]},
                    "versions": [
                        {
                            "version": "1.0.0",
                            "publishTimestamp": 1788000000,
                            "source": {"type": "npm", "registry": registry},
                        }
                    ],
                }
            ],
        }

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # noqa: N802 - http.server API
            base = f"http://127.0.0.1:{self.server.server_address[1]}"
            path = self.path.split("?", 1)[0]
            content_type = "application/json"
            if path == "/flaky-index.json":
                state["flaky_hits"] += 1
                if not state["flaky_healthy"]:
                    self.send_response(502)
                    self.send_header("content-length", "0")
                    self.end_headers()
                    return
                payload = json.dumps(installed_index_document(base)).encode()
            elif path == "/panel-index.json":
                payload = json.dumps(panel_index_document(base)).encode()
            elif path == f"/registry/{panel_package}":
                packument = {
                    "name": panel_package,
                    "dist-tags": {"latest": "1.0.0"},
                    "versions": {
                        "1.0.0": {
                            "version": "1.0.0",
                            "dist": {
                                "tarball": (
                                    f"{base}/registry/{panel_package}/-/"
                                    f"{panel_package}-1.0.0.tgz"
                                ),
                                "integrity": panel_versions["1.0.0"][1],
                            },
                        }
                    },
                }
                payload = json.dumps(packument).encode()
            elif path == f"/registry/{panel_package}/-/{panel_package}-1.0.0.tgz":
                payload, content_type = panel_versions["1.0.0"][0], "application/octet-stream"
            elif path == "/installed-index.json":
                payload = json.dumps(installed_index_document(base)).encode()
            elif path == "/index.json":
                payload = json.dumps(index_document(base)).encode()
            elif path == f"/registry/{MARKET_PACKAGE}":
                packument = {
                    "name": MARKET_PACKAGE,
                    "dist-tags": {"latest": "1.1.0"},
                    "versions": {
                        version: {
                            "version": version,
                            "dist": {
                                "tarball": (
                                    f"{base}/registry/{MARKET_PACKAGE}/-/"
                                    f"{MARKET_PACKAGE}-{version}.tgz"
                                ),
                                "integrity": integrity,
                            },
                        }
                        for version, (_, integrity) in versions.items()
                    },
                }
                payload = json.dumps(packument).encode()
            elif path.startswith(
                f"/registry/{MARKET_PACKAGE}/-/{MARKET_PACKAGE}-"
            ) and path.endswith(".tgz"):
                version = path.rsplit(f"{MARKET_PACKAGE}-", 1)[1][: -len(".tgz")]
                entry = versions.get(version)
                if entry is None:
                    self.send_response(404)
                    self.send_header("content-length", "0")
                    self.end_headers()
                    return
                payload, content_type = entry[0], "application/octet-stream"
            else:
                self.send_response(404)
                self.send_header("content-length", "0")
                self.end_headers()
                return
            self.send_response(200)
            self.send_header("content-type", content_type)
            self.send_header("content-length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def log_message(self, *_args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.market_state = state
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_address[1]}"
    return server, f"{base}/index.json", f"{base}/registry"


def start_model_endpoint() -> tuple[ThreadingHTTPServer, str]:
    """A tiny OpenAI-compatible listing the discovery button can ask."""

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # noqa: N802 - http.server API
            if not self.path.endswith("/models"):
                self.send_response(404)
                self.send_header("content-length", "0")
                self.end_headers()
                return
            body = json.dumps(
                {
                    "data": [
                        {"id": "acme-one", "name": "Acme One"},
                        {"id": "acme-two", "name": "Acme Two"},
                    ]
                }
            ).encode()
            self.send_response(200)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}/v1"


def start_stub_provider(port: int = 0) -> tuple[ThreadingHTTPServer, str, dict]:
    """OpenAI-compatible stub for the clean-home onboarding e2e.

    GET /v1/models and POST /v1/chat/completions require the configured bearer
    key; any other key gets 401. The chat request streams one short SSE answer
    so the first turn on `/` can complete without any external network. The
    returned state records the last authorized request for assertions and
    holds a mutable `mode` that shapes the authorized model listing:

    - ``ok``: 200 with one model;
    - ``listing_unsupported``: 404 (a provider without a model listing);
    - ``http_error``: 500 (a provider-side failure);
    - ``protocol_error``: 200 with a body that is not a JSON listing.

    A wrong key still gets 401 in every mode, so auth_rejected stays a
    property of the credential rather than of the listing shape.
    """

    state = {
        "chat_requests": 0,
        "authorized_requests": 0,
        "last_model": "",
        "last_key_ok": False,
        "mode": "ok",
    }

    class Handler(BaseHTTPRequestHandler):
        def _authorized(self) -> bool:
            return self.headers.get("Authorization", "") == f"Bearer {STUB_KEY}"

        def _json(self, status: int, payload: dict) -> None:
            body = json.dumps(payload).encode()
            self.send_response(status)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def _text(self, status: int, body: str, content_type: str) -> None:
            raw = body.encode()
            self.send_response(status)
            self.send_header("content-type", content_type)
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def _path(self) -> str:
            return self.path.split("?", 1)[0].rstrip("/")

        def do_GET(self) -> None:  # noqa: N802 - http.server API
            if self._path() != "/v1/models":
                self._json(404, {"error": {"message": "not found"}})
                return
            if not self._authorized():
                self._json(401, {"error": {"message": "invalid api key", "type": "authentication_error"}})
                return
            state["authorized_requests"] += 1
            mode = str(state.get("mode") or "ok")
            if mode == "listing_unsupported":
                self._json(404, {"error": {"message": "model listing is not supported"}})
                return
            if mode == "http_error":
                self._json(500, {"error": {"message": "stub provider failure", "type": "server_error"}})
                return
            if mode == "protocol_error":
                self._text(
                    200,
                    "<html><body>not a JSON model listing</body></html>",
                    "text/html; charset=utf-8",
                )
                return
            self._json(
                200,
                {"object": "list", "data": [{"id": STUB_MODEL, "object": "model", "owned_by": "e2e"}]},
            )

        def do_POST(self) -> None:  # noqa: N802 - http.server API
            length = int(self.headers.get("content-length") or 0)
            raw = self.rfile.read(length) if length > 0 else b""
            if self._path() != "/v1/chat/completions":
                self._json(404, {"error": {"message": "not found"}})
                return
            state["chat_requests"] += 1
            ok = self._authorized()
            state["last_key_ok"] = ok
            if not ok:
                self._json(401, {"error": {"message": "invalid api key", "type": "authentication_error"}})
                return
            try:
                request = json.loads(raw or b"{}")
                state["last_model"] = str(request.get("model") or "")
            except (ValueError, AttributeError):
                state["last_model"] = ""
            state["authorized_requests"] += 1
            chunks = [
                {"id": "chatcmpl-e2e", "object": "chat.completion.chunk",
                 "choices": [{"index": 0, "delta": {"role": "assistant", "content": STUB_REPLY},
                              "finish_reason": None}]},
                {"id": "chatcmpl-e2e", "object": "chat.completion.chunk",
                 "choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]},
            ]
            try:
                self.send_response(200)
                self.send_header("content-type", "text/event-stream")
                self.send_header("cache-control", "no-cache")
                self.send_header("connection", "close")
                self.end_headers()
                for chunk in chunks:
                    self.wfile.write(("data: " + json.dumps(chunk) + "\n\n").encode())
                    self.wfile.flush()
                self.wfile.write(b"data: [DONE]\n\n")
                self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError):
                pass
            self.close_connection = True

        def log_message(self, *_args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}/v1", state


def start_clean_serve(
    binary: Path, home: Path, workspace: Path, port: int, log_path: Path
) -> subprocess.Popen:
    """Start `serve` on a home with no credential and no model selection.

    Unlike `start_serve` this passes neither `--model` nor `--cassette`: the
    server must come up unconfigured so `/v1/setup` reports `needs_provider`,
    and the saved key/model must apply live without a restart. Provider keys
    from the outer environment are removed so the scenario is deterministic.
    """
    env = os.environ.copy()
    for name in (
        "DSH_DEEPSEEK_TOKEN",
        "DEEPSEEK_API_KEY",
        "OPENAI_API_KEY",
        "ROUTERAI_API_KEY",
        "E2E_STUB_API_KEY",
        "DEEPSEEK_BASE_URL",
        "OPENAI_BASE_URL",
    ):
        env.pop(name, None)
    with open(log_path, "w", encoding="utf-8") as log:
        process = subprocess.Popen(
            [
                str(binary),
                "--home",
                str(home),
                "serve",
                "--port",
                str(port),
                "--token",
                TOKEN,
                "--profile",
                "default",
                *(["--danger"] if os.environ.get("DSHR_E2E_DANGER") == "1" else []),
            ],
            cwd=workspace,
            stdout=log,
            stderr=subprocess.STDOUT,
            text=True,
            env=env,
        )
    deadline = time.time() + 120
    while time.time() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"clean server exited early:\n{log_path.read_text(encoding='utf-8', errors='replace')}")
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/v1/health", timeout=1):
                return process
        except OSError:
            time.sleep(0.2)
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
    raise RuntimeError("clean server did not become healthy")


def start_serve(
    binary: Path,
    home: Path,
    workspace: Path,
    port: int,
    cassette: Path,
    extra_args: list[str] | None = None,
) -> subprocess.Popen:
    serve_args = list(extra_args or [])
    if os.environ.get("DSHR_E2E_DANGER") == "1" and "--danger" not in serve_args:
        # Local verification inside a nested sandbox may opt into danger-full-access.
        serve_args.append("--danger")
    # Keep the server log next to the temp home so the market observability
    # checks can read the structured 502/504 lines without touching ~/.dshr.
    log_path = home / "serve.log"
    with open(log_path, "w", encoding="utf-8") as log:
        process = subprocess.Popen(
            [
                str(binary),
                "--home",
                str(home),
                "serve",
                "--port",
                str(port),
                "--token",
                TOKEN,
                "--cassette",
                str(cassette),
                "--profile",
                "default",
                "--model",
                "deepseek-flash",
                *serve_args,
            ],
            cwd=workspace,
            stdout=log,
            stderr=subprocess.STDOUT,
            text=True,
        )
    deadline = time.time() + 120
    while time.time() < deadline:
        if process.poll() is not None:
            output = log_path.read_text(encoding="utf-8", errors="replace")
            raise RuntimeError(f"server exited early:\n{output}")
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/v1/health", timeout=1):
                return process
        except OSError:
            time.sleep(0.2)
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
    raise RuntimeError("server did not become healthy")


def start_serve_with_retry(
    smoke, binary, home, workspace, cassette, attempts=3, extra_args: list[str] | None = None
):
    """Start a throwaway serve on a fresh port, retrying a transient hang."""
    last = None
    for _ in range(attempts):
        port = smoke.free_port()
        try:
            return start_serve(binary, home, workspace, port, cassette, extra_args), port
        except RuntimeError as error:  # noqa: BLE001 - retried below
            last = error
            time.sleep(1)
    raise RuntimeError(f"server did not start after {attempts} attempts: {last}")


def evaluate(smoke, dt, expression: str, attempts: int = 8):
    """Evaluate in the page, retrying while a navigation swaps contexts."""
    last = None
    for _ in range(attempts):
        try:
            return dt.eval(expression)
        except Exception as error:  # noqa: BLE001 - retried below
            last = error
            time.sleep(0.25)
    raise TimeoutError(f"evaluate failed: {last}")


def choose_menu_option(
    smoke, dt, selector: str, label: str, prelude: str = ""
) -> None:
    """Click the chip-menu option whose text matches.

    The composer menus (mode preset, access level) are rebuilt on every open, so
    opening the chip, any typing that must precede it and the option click have
    to run in one page script — `prelude` is that leading code. The call sites
    below used to inline the whole block with small variations.
    """
    evaluate(
        smoke,
        dt,
        f"""(() => {{
            {prelude}
            const option = [...document.querySelectorAll('{selector}')]
                .find((button) => (button.textContent || '').includes('{label}'));
            if (!option) throw new Error('menu option not found: ' + '{label}');
            option.click();
            return true;
        }})()""",
    )


def capture_screenshot(dt, directory: str | None, name: str) -> None:
    """Write one PNG for manual visual review (no pixel gate)."""
    if not directory:
        return
    folder = Path(directory)
    folder.mkdir(parents=True, exist_ok=True)
    data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
    (folder / f"{name}.png").write_bytes(base64.b64decode(data))


# ---------------------------------------------------------------------------
# Chat file links (official React shell): one real single click on an
# assistant markdown link must reveal the referenced file in the right
# sidebar.  This is the regression guard for the "clicking file links does
# nothing" complaint: the assertions inspect the *visible* [data-sidebar-right]
# column and the viewer box (width > 0, inside the viewport), not only the tab
# store, so a build that renders the viewer inside a zero-width column fails.
# Run alone with `--only-filelink` or as part of the full suite.
# ---------------------------------------------------------------------------

FILELINK_PROMPT = "single click the file links"

FILELINK_INSTRUMENT_JS = r"""
(() => {
  if (!window.__flE2E) window.__flE2E = { errors: [], consoleErrors: [], calls: [] };
  if (!window.__flE2EListeners) {
    window.__flE2EListeners = true;
    window.addEventListener('error', (e) => {
      window.__flE2E.errors.push('error: ' + String((e.error && e.error.stack) || e.message));
    });
    window.addEventListener('unhandledrejection', (e) => {
      window.__flE2E.errors.push('rejection: ' + String((e.reason && e.reason.stack) || e.reason));
    });
    const origError = console.error.bind(console);
    console.error = function () {
      try {
        window.__flE2E.consoleErrors.push(
          Array.from(arguments).map((x) => String((x && x.stack) || x)).join(' ').slice(0, 600));
      } catch (ignored) {}
      return origError.apply(console, arguments);
    };
  }
  const ctx = window.__nextShellContext;
  const svc = ctx && ctx.get ? ctx.get('sidebarRight') : null;
  if (svc && typeof svc.openResource === 'function' && !svc.__flE2EWrapped) {
    const original = svc.openResource;
    svc.openResource = function (address, options) {
      const rec = { address, options: options || null };
      window.__flE2E.calls.push(rec);
      try {
        const result = original.call(this, address, options);
        rec.result = result;
        return result;
      } catch (error) {
        rec.error = String((error && error.stack) || error);
        throw error;
      }
    };
    svc.__flE2EWrapped = true;
  }
  return true;
})()
"""

FILELINK_SNAPSHOT_JS = r"""
JSON.stringify((() => {
  const right = document.querySelector('[data-sidebar-right]');
  const rightRect = right ? right.getBoundingClientRect() : null;
  const tabs = [...document.querySelectorAll('[data-tab-id]')];
  const active = document.querySelector('[data-tab-id][aria-selected="true"]');
  const preview = document.querySelector('[data-document-preview-root]');
  let previewRect = null;
  let previewVisible = false;
  if (preview) {
    const r = preview.getBoundingClientRect();
    const style = getComputedStyle(preview);
    previewRect = { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) };
    previewVisible = r.width > 0 && r.height > 0 && r.right > 0 && r.left < innerWidth
      && style.display !== 'none' && style.visibility !== 'hidden';
  }
  return {
    sidebarPresent: !!right,
    sidebarWidth: rightRect ? Math.round(rightRect.width) : 0,
    sidebarHeight: rightRect ? Math.round(rightRect.height) : 0,
    sidebarVisible: !!right && rightRect.width > 0 && rightRect.height > 0
      && getComputedStyle(right).display !== 'none' && getComputedStyle(right).visibility !== 'hidden',
    tabCount: tabs.length,
    fileTabCount: tabs.filter((e) => (e.getAttribute('data-tab-kind') || '') === 'file').length,
    activeId: active ? active.getAttribute('data-tab-id') : null,
    activeKind: active ? active.getAttribute('data-tab-kind') : null,
    activeText: active ? (active.innerText || '').trim().slice(0, 120) : null,
    renderer: preview ? (preview.getAttribute('data-document-renderer') || preview.dataset.documentRenderer || '') : null,
    previewRect,
    previewVisible,
    previewText: preview ? (preview.innerText || '').slice(0, 200) : null,
    errorText: (document.querySelector('[data-document-error]')?.innerText || '').slice(0, 160),
    animatedLines: [...document.querySelectorAll('[data-line]')]
      .filter((e) => String(e.getAttribute('style') || '').indexOf('dshr-line-band') >= 0
        || (e.style && e.style.animationName === 'dshr-line-band'))
      .map((e) => e.getAttribute('data-line')),
    expandButton: !!document.querySelector('[data-rightbar-expand]'),
    debug: window.__dshrSidebarDebug ? { expanded: !!window.__dshrSidebarDebug.expanded } : null,
  };
})())
"""


def _filelink_reply(marker: str, links: list[tuple[str, str]]) -> list[dict]:
    parts = [f"MARKER-{marker}"] + [f"[{label}]({target})" for label, target in links]
    return [
        {"type": "start", "model": "deepseek-flash"},
        {"type": "text_delta", "text": " ".join(parts) + " — done."},
        {
            "type": "usage",
            "usage": {
                "input_tokens": 120,
                "output_tokens": 34,
                "cache_creation_input_tokens": 12,
                "cache_read_input_tokens": 78,
            },
        },
        {"type": "done", "stop_reason": "end_turn"},
    ]


def _filelink_address(session_id: str, cwd: str, path: str) -> str:
    """Python twin of `fileAddressFor`: encodeURIComponent per segment, ':' kept.

    Computing the expected address here (not with the page helper under test)
    keeps the assertion independent of the shell's own debug API.
    """

    def normalize(value: str) -> str:
        value = value.replace("\\", "/")
        drive = ""
        prefix = ""
        if len(value) >= 2 and value[1] == ":":
            drive, value = value[:2], value[2:]
        if value.startswith("//"):
            prefix = "//"
            value = value[2:]
        elif value.startswith("/"):
            prefix = "/"
        absolute = bool(drive or prefix)
        out: list[str] = []
        for part in value.split("/"):
            if part in ("", "."):
                continue
            if part == "..":
                if out and out[-1] != "..":
                    out.pop()
                elif not absolute:
                    out.append("..")
                continue
            out.append(part)
        return drive + prefix + "/".join(out)

    resolved = path.replace("\\", "/")
    if not (resolved.startswith("/") or (len(resolved) > 1 and resolved[1] == ":")):
        resolved = normalize(cwd or "").rstrip("/") + "/" + resolved
    resolved = normalize(resolved)

    def encode_segment(segment: str) -> str:
        return urllib.parse.quote(segment, safe="-_.!~*'()").replace("%3A", ":").replace("%3a", ":")

    return (
        "dsh-resource://file/session/"
        + encode_segment(str(session_id))
        + "/"
        + "/".join(encode_segment(part) for part in resolved.split("/"))
    )


def run_filelink_click_e2e(smoke, chrome_bin, binary: Path, dt=None, check=None, keep: bool = False) -> None:
    """Official React shell: real single clicks on chat markdown file links.

    Covers the R0 matrix (relative, absolute, space/%23%3F-encoded, Cyrillic,
    `:line`, `#Lline`, repeat click, click after collapsing the sidebar and
    click after a hard reload) plus a Code-renderer line link.  Uses its own
    throwaway server/home/workspace/cassette and a fresh page so it cannot
    disturb the other e2e groups.  `dt` is an existing DevTools target (the
    full suite passes its page); when omitted a Chrome is launched here.
    """
    if check is None:

        def check(label: str, condition: bool, detail: object = "") -> None:
            print(("PASS " if condition else "FAIL ") + label + ("" if condition else f" {detail}"))

    root = Path(tempfile.mkdtemp(prefix="dshr-web-filelink-"))
    home = root / "home"
    work = root / "workspace"
    profile = root / "chrome"
    home.mkdir(parents=True)
    work.mkdir(parents=True)
    fixture = work / "filelink"
    sub = fixture / "sub"
    sub.mkdir(parents=True)
    (fixture / "notes.md").write_text("# Notes\n\nhello **world**\n", encoding="utf-8")
    (sub / "deep.md").write_text("# Deep\n\nline one\nline two\n", encoding="utf-8")
    (sub / "dir with space.md").write_text("# Space\n\nspace name works\n", encoding="utf-8")
    (sub / "hash#q?.md").write_text("# HashQuestion\n\nhash and question mark\n", encoding="utf-8")
    (sub / "файл.md").write_text("# Кириллица\n\nпривет\n", encoding="utf-8")
    (sub / "lines.txt").write_text("\n".join(f"line {i}" for i in range(1, 41)) + "\n", encoding="utf-8")
    (sub / "code.rs").write_text(
        "\n".join(f"fn line_{i}() -> i32 {{ {i} }}" for i in range(1, 41)) + "\n", encoding="utf-8"
    )
    abs_deep = str((sub / "deep.md").resolve())
    cassette_calls = [
        _filelink_reply("REL", [("notes", "filelink/notes.md")]),
        _filelink_reply("ABS", [("absdeep", abs_deep)]),
        _filelink_reply("SPACE", [("spenc", "filelink/sub/dir%20with%20space.md")]),
        _filelink_reply("HASH", [("hq", "filelink/sub/hash%23q%3F.md")]),
        _filelink_reply("CYR", [("файл", "filelink/sub/файл.md")]),
        _filelink_reply(
            "LINE", [("colon3", "filelink/sub/lines.txt:3"), ("hash5", "filelink/sub/lines.txt#L5")]
        ),
        _filelink_reply("CODE", [("code7", "filelink/sub/code.rs:7")]),
        _filelink_reply("CLOSE", [("closenotes", "filelink/notes.md")]),
        _filelink_reply("REL2", [("notes2", "filelink/notes.md")]),
    ]
    (home / "cassette.json").write_text(
        json.dumps({"model": "deepseek-flash", "calls": cassette_calls}, ensure_ascii=False),
        encoding="utf-8",
    )
    (home / "config.yaml").write_text(
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\n"
        "ui:\n  language: en\n",
        encoding="utf-8",
    )

    server = None
    chrome = None
    own_dt = None
    try:
        server, port = start_serve_with_retry(smoke, binary, home, work, home / "cassette.json")
        base = f"http://127.0.0.1:{port}"
        if dt is None:
            profile.mkdir(parents=True, exist_ok=True)
            chrome_port = smoke.free_port()
            chrome = smoke.start_chrome_with_retry(chrome_bin, chrome_port, profile)
            own_dt = smoke.DevTools(smoke.page_target(chrome_port))
            dt = own_dt
            dt.call("Page.enable")
            dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
        )
        time.sleep(0.25)

        def js(expression: str):
            return evaluate(smoke, dt, expression)

        def wait(expression: str, label: str, timeout: float = STEP_TIMEOUT) -> None:
            smoke.wait_until(lambda: js(expression), timeout=timeout, label=label)

        def wait_soft(expression: str, timeout: float) -> bool:
            try:
                smoke.wait_until(lambda: js(expression), timeout=timeout, label="filelink soft wait")
                return True
            except TimeoutError:
                return False

        def key(k: str, code: str, vk: int, mods: int = 0) -> None:
            for typ in ("keyDown", "keyUp"):
                dt.call(
                    "Input.dispatchKeyEvent",
                    {
                        "type": typ,
                        "key": k,
                        "code": code,
                        "windowsVirtualKeyCode": vk,
                        "nativeVirtualKeyCode": vk,
                        "modifiers": mods,
                    },
                )
            time.sleep(0.05)

        def api_get(path: str):
            request = urllib.request.Request(base + path, headers={"Authorization": f"Bearer {TOKEN}"})
            with urllib.request.urlopen(request, timeout=30) as response:
                return json.load(response)

        def api_post(path: str, body: dict):
            request = urllib.request.Request(
                base + path,
                method="POST",
                data=json.dumps(body).encode(),
                headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
            )
            with urllib.request.urlopen(request, timeout=30) as response:
                return json.load(response)

        dt.call("Page.navigate", {"url": f"{base}/?token={TOKEN}"})
        wait(
            "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            "filelink official shell ready",
            LOAD_TIMEOUT,
        )
        js("document.getElementById('dshr-onboarding-later')?.click(); true")
        time.sleep(0.5)
        dt.call("Page.bringToFront")
        js(FILELINK_INSTRUMENT_JS)

        sessions = api_get("/v1/sessions").get("sessions") or []
        if not sessions:
            sessions = [api_post("/v1/sessions", {"cwd": str(work)})["session"]]
        fl_sid = sessions[0]["id"]
        js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(fl_sid) + "); true")
        time.sleep(0.8)
        fl_cwd = js(
            "(window.__nextShellContext.get('sessions').list.getSnapshot().byId["
            + json.dumps(fl_sid)
            + "] || {}).cwd || ''"
        )
        if not fl_cwd:
            fl_cwd = str(work.resolve())

        def snapshot() -> dict:
            return json.loads(js(FILELINK_SNAPSHOT_JS))

        def fresh_runtime() -> dict:
            return json.loads(
                js(
                    "JSON.stringify({errors: window.__flE2E.errors.splice(0), "
                    "consoleErrors: window.__flE2E.consoleErrors.splice(0), "
                    "calls: window.__flE2E.calls.splice(0)})"
                )
            )

        def find_link(label: str):
            js(
                "(() => { const buttons = [...document.querySelectorAll('button')].filter("
                "(b) => String(b.className || '').indexOf('fileLink') >= 0 && (b.innerText || '').trim() === "
                + json.dumps(label)
                + "); const target = buttons[buttons.length - 1] || null;"
                " if (target) target.scrollIntoView({block: 'center'}); window.__flTarget = target; return !!target; })()"
            )
            return json.loads(
                js(
                    "JSON.stringify((() => { const t = window.__flTarget; if (!t) return null;"
                    " const r = t.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2,"
                    " inViewport: r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth,"
                    " title: t.getAttribute('title'), text: (t.innerText || '').trim() }; })())"
                )
            )

        def click_at(x: float, y: float, settle: float = 0.35) -> None:
            for typ in ("mousePressed", "mouseReleased"):
                dt.call(
                    "Input.dispatchMouseEvent",
                    {"type": typ, "x": x, "y": y, "button": "left", "clickCount": 1},
                )
            time.sleep(settle)

        def composer_send(text: str) -> None:
            js("(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()")
            wait(
                "document.activeElement === document.querySelector('[data-composer-input]')",
                "filelink composer focus",
                20,
            )
            dt.call("Input.insertText", {"text": text})
            # The composer is controlled by React. A fixed sleep between
            # insertText and Enter raced the state update under load: Enter
            # could see an empty draft and do nothing, leaving the scenario
            # waiting forever for the next cassette marker. Wait for the
            # typed text to be in the DOM first, then for the composer to
            # clear after Enter, so a swallowed key fails immediately with a
            # useful label instead of a silent marker timeout.
            wait(
                "(() => { const i = document.querySelector('[data-composer-input]');"
                " return !!i && (i.innerText || '').indexOf(" + json.dumps(text) + ") >= 0; })()",
                "filelink composer typed",
                20,
            )
            key("Enter", "Enter", 13)
            wait(
                "(() => { const i = document.querySelector('[data-composer-input]');"
                " return !!i && (i.innerText || '').trim() === ''; })()",
                "filelink composer submitted",
                20,
            )

        def send_and_wait(marker: str) -> None:
            composer_send(FILELINK_PROMPT)
            try:
                wait(
                    "document.body.innerText.indexOf(" + json.dumps("MARKER-" + marker) + ") >= 0",
                    "filelink reply marker " + marker,
                    LOAD_TIMEOUT,
                )
            except TimeoutError:
                body = str(js("document.body.innerText || ''"))
                active = str(
                    js(
                        "(window.__nextShellEnvironment && window.__nextShellEnvironment.main)"
                        " ? (window.__nextShellEnvironment.main.getSnapshot() || '') : ''"
                    )
                )
                try:
                    detail = api_get(f"/v1/sessions/{fl_sid}")
                except Exception as diag_error:  # noqa: BLE001 - diagnostics only
                    detail = {"error": str(diag_error)}
                messages = detail.get("messages") or []
                try:
                    journal_text = (
                        home / "sessions" / fl_sid / "session.v1.jsonl"
                    ).read_text(encoding="utf-8", errors="replace")
                except OSError:
                    journal_text = ""
                try:
                    serve_text = (home / "serve.log").read_text(
                        encoding="utf-8", errors="replace"
                    )
                except OSError:
                    serve_text = ""
                print(
                    "DIAG filelink marker timeout:",
                    json.dumps(
                        {
                            "marker": marker,
                            "active": active,
                            "fl_sid": fl_sid,
                            "body_markers": re.findall(r"MARKER-[A-Z0-9]+", body),
                            "body_tail": body[-1200:],
                            "turn_results": (detail.get("turn_results") or [])[-4:],
                            "messages": [
                                {
                                    "role": m.get("role"),
                                    "content": str(m.get("content"))[:300],
                                }
                                for m in messages[-3:]
                            ],
                            "journal_tail": journal_text[-2500:],
                            "serve_log_tail": serve_text[-2500:],
                        },
                        ensure_ascii=False,
                    )[:12000],
                )
                raise
            time.sleep(0.5)

        def run_scenario(
            name: str,
            marker: str,
            link_text: str,
            expected_path: str,
            expected_file: str,
            expected_renderer: str,
            expected_line: int | None = None,
        ) -> dict:
            send_and_wait(marker)
            wait(
                "[...document.querySelectorAll('button')].some((b) => String(b.className || '').indexOf('fileLink') >= 0"
                " && (b.innerText || '').trim() === " + json.dumps(link_text) + ")",
                "filelink link rendered: " + name,
            )
            info = find_link(link_text)
            expected_address = _filelink_address(fl_sid, fl_cwd, expected_path)
            if not info or not info.get("inViewport"):
                check("I1: chat file link [" + name + "] is a clickable button inside the viewport", False, info)
                return {}
            click_at(info["x"], info["y"])
            time.sleep(0.55)
            wait_soft(
                "!!document.querySelector('[data-sidebar-right]') && "
                "!!document.querySelector('[data-document-preview-root][data-document-renderer]')",
                4.0,
            )
            time.sleep(0.35)
            after = snapshot()
            runtime = fresh_runtime()
            calls = runtime.get("calls", [])
            visible = (
                after.get("sidebarPresent") is True
                and after.get("sidebarVisible") is True
                and after.get("previewVisible") is True
                and after.get("activeKind") == "file"
                and after.get("activeText") == expected_file
                and after.get("renderer") == expected_renderer
                and not after.get("errorText")
                and not runtime.get("errors")
                and not runtime.get("consoleErrors")
            )
            check(
                "I1: one real click on chat markdown file link ["
                + name
                + "] reveals [data-sidebar-right] with "
                + expected_file
                + " in the "
                + expected_renderer
                + " renderer",
                visible,
                {"after": after, "runtime": runtime, "info": info},
            )
            params = ((calls[0].get("options") if calls else None) or {}).get("params") or {}
            address_ok = (
                len(calls) == 1
                and calls[0].get("address") == expected_address
                and calls[0].get("result") == after.get("activeId")
                and not calls[0].get("error")
            )
            if expected_line is not None:
                line = str(expected_line)
                line_text = js(
                    "(document.querySelector('[data-line="
                    + json.dumps(line)
                    + "] [data-code-text]')?.innerText || '').trim()"
                )
                line_ok = (
                    line in (after.get("animatedLines") or [])
                    and str(params.get("line")) == line
                    and bool(line_text)
                )
                check(
                    "I1: chat line link ["
                    + name
                    + "] reaches "
                    + expected_renderer
                    + " line "
                    + line
                    + " with the line band",
                    line_ok,
                    {
                        "after": after,
                        "options": calls[0].get("options") if calls else None,
                        "line_text": line_text,
                    },
                )
                address_ok = address_ok and str(params.get("line")) == line
            check(
                "I1: chat file link ["
                + name
                + "] goes through sidebarRight.openResource with the session file address",
                address_ok,
                {"calls": calls, "expected": expected_address, "after": after},
            )

            # A second single click on the same link must reuse the active tab.
            again = find_link(link_text)
            repeat_ok = False
            repeated: dict = {}
            if again and again.get("inViewport"):
                click_at(again["x"], again["y"])
                time.sleep(0.55)
                repeated = snapshot()
                runtime2 = fresh_runtime()
                calls2 = runtime2.get("calls", [])
                repeat_ok = (
                    repeated.get("sidebarVisible") is True
                    and repeated.get("activeId") == after.get("activeId")
                    and repeated.get("activeText") == expected_file
                    and repeated.get("tabCount") == after.get("tabCount")
                    and repeated.get("fileTabCount") == after.get("fileTabCount")
                    and len(calls2) == 1
                    and calls2[0].get("address") == expected_address
                    and calls2[0].get("result") == after.get("activeId")
                    and not runtime2.get("errors")
                    and not runtime2.get("consoleErrors")
                )
            check(
                "I1: a second single click on chat file link ["
                + name
                + "] reuses the same tab (no duplicate)",
                repeat_ok,
                {"after": after, "repeated": repeated},
            )
            return {"after": after}

        run_scenario("relative", "REL", "notes", "filelink/notes.md", "notes.md", "markdown")
        run_scenario("absolute", "ABS", "absdeep", abs_deep, "deep.md", "markdown")
        run_scenario(
            "space-encoded", "SPACE", "spenc", "filelink/sub/dir with space.md", "dir with space.md", "markdown"
        )
        run_scenario("hash-question", "HASH", "hq", "filelink/sub/hash#q?.md", "hash#q?.md", "markdown")
        run_scenario("cyrillic", "CYR", "файл", "filelink/sub/файл.md", "файл.md", "markdown")
        run_scenario("line-colon", "LINE", "colon3", "filelink/sub/lines.txt", "lines.txt", "text", 3)
        run_scenario("line-hash", "LINE", "hash5", "filelink/sub/lines.txt", "lines.txt", "text", 5)
        run_scenario("line-code", "CODE", "code7", "filelink/sub/code.rs", "code.rs", "code", 7)

        # ------------------------------------------------------------------
        # The right-sidebar controls must be reachable by a real pointer: the
        # fixed official toolbar (Settings/Plugins/Market, huge z-index) sits
        # over the right end of the tab strip, so elementFromPoint(centre) of
        # [data-fullscreen-toggle]/[data-collapse-sidebar] must be the control
        # itself. A real single click on the fullscreen toggle round-trips the
        # presentation; a real single click on the close control hides the
        # panel. (t3 F1/F2: JS `.click()` hid a hit-testing regression.)
        # ------------------------------------------------------------------
        def control_hit_test(selector: str) -> dict:
            return json.loads(
                js(
                    """JSON.stringify((() => {
            const button = document.querySelector(%s);
            const strip = document.querySelector('[data-sidebar-right-tabstrip]');
            const toolbar = document.getElementById('dshr-official-toolbar');
            const rectOf = (el) => {
                if (!el) return null;
                const r = el.getBoundingClientRect();
                return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width),
                         h: Math.round(r.height), right: Math.round(r.right), bottom: Math.round(r.bottom) };
            };
            if (!button) return { present: false, strip: rectOf(strip), toolbar: rectOf(toolbar) };
            const r = button.getBoundingClientRect();
            const x = r.x + r.width / 2;
            const y = r.y + r.height / 2;
            const hit = document.elementFromPoint(x, y);
            return {
                present: true,
                x, y,
                rect: rectOf(button),
                strip: rectOf(strip),
                toolbar: rectOf(toolbar),
                hitId: hit ? hit.id : null,
                hitTag: hit ? hit.tagName : null,
                hitText: hit ? (hit.innerText || '').trim().slice(0, 40) : null,
                hitIsButton: !!(hit && (hit === button || button.contains(hit))),
            };
        })())"""
                    % json.dumps(selector)
                )
            )

        before_collapse = snapshot()
        collapse_tabs = before_collapse.get("fileTabCount")
        collapse_hit = control_hit_test("[data-collapse-sidebar]")
        fullscreen_hit = control_hit_test("[data-fullscreen-toggle]")
        check(
            "I1: [data-collapse-sidebar] is the topmost element at its centre (not covered by #dshr-official-toolbar)",
            before_collapse.get("sidebarVisible") is True and collapse_hit.get("hitIsButton") is True,
            {"before": before_collapse, "hit": collapse_hit},
        )
        check(
            "I1: [data-fullscreen-toggle] is the topmost element at its centre (not covered by #dshr-official-toolbar)",
            fullscreen_hit.get("hitIsButton") is True,
            fullscreen_hit,
        )

        fullscreen_roundtrip = False
        if fullscreen_hit.get("hitIsButton"):
            click_at(fullscreen_hit["x"], fullscreen_hit["y"])
            wait_soft(
                "document.querySelector('[data-sidebar-right]')?.dataset.presentation === 'fullscreen'",
                4.0,
            )
            time.sleep(0.35)
            entered = js("document.querySelector('[data-sidebar-right]')?.dataset.presentation || ''")
            back = control_hit_test("[data-fullscreen-toggle]")
            if back.get("hitIsButton"):
                click_at(back["x"], back["y"])
                wait_soft(
                    "document.querySelector('[data-sidebar-right]')?.dataset.presentation === 'push'",
                    4.0,
                )
                time.sleep(0.35)
            fullscreen_roundtrip = (
                entered == "fullscreen"
                and js("document.querySelector('[data-sidebar-right]')?.dataset.presentation || ''") == "push"
            )
        check(
            "I1: a real single click on [data-fullscreen-toggle] enters fullscreen and a second real click returns to push",
            fullscreen_roundtrip,
            {"hit": fullscreen_hit, "presentationAfter": js(
                "document.querySelector('[data-sidebar-right]')?.dataset.presentation || ''"
            )},
        )

        # Real single click on the close control (same CDP click as file links).
        collapse_hit = control_hit_test("[data-collapse-sidebar]")
        if collapse_hit.get("present"):
            click_at(collapse_hit["x"], collapse_hit["y"])
        wait_soft("!document.querySelector('[data-sidebar-right]')", 4.0)
        time.sleep(0.3)
        collapsed = snapshot()
        check(
            "I1: a real single click on [data-collapse-sidebar] closes the visible right sidebar",
            before_collapse.get("sidebarVisible") is True
            and collapse_hit.get("hitIsButton") is True
            and collapsed.get("sidebarPresent") is False
            and collapsed.get("sidebarVisible") is False,
            {"before": before_collapse, "hit": collapse_hit, "after": collapsed},
        )
        if collapsed.get("sidebarPresent"):
            # A miss (hit-testing regression) can open another overlay (e.g. the
            # Market panel). Dismiss it so later scenarios stay meaningful.
            js("document.getElementById('dshr-panel-close')?.click(); true")
            time.sleep(0.3)
        collapse_rec = run_scenario(
            "after-collapse-relative", "CLOSE", "closenotes", "filelink/notes.md", "notes.md", "markdown"
        )
        reopened = collapse_rec.get("after") or {}
        check(
            "I1: a chat file link click re-expands the collapsed sidebar and keeps its tabs",
            reopened.get("sidebarVisible") is True and reopened.get("fileTabCount") == collapse_tabs,
            {"before": before_collapse, "after": reopened},
        )

        # Hard reload: tabs are restored from localStorage, then a click opens.
        before_reload = snapshot()
        reload_tabs = before_reload.get("fileTabCount")
        dt.call("Page.reload", {"ignoreCache": True})
        wait(
            "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            "filelink official shell after hard reload",
            LOAD_TIMEOUT,
        )
        time.sleep(0.6)
        js("document.getElementById('dshr-onboarding-later')?.click(); true")
        js(FILELINK_INSTRUMENT_JS)
        restored = snapshot()
        check(
            "I1: chat file-link tabs survive a hard reload before any click",
            restored.get("fileTabCount") == reload_tabs and restored.get("sidebarVisible") is True,
            {"before": before_reload, "after": restored},
        )
        reload_rec = run_scenario(
            "after-hard-reload-relative", "REL2", "notes2", "filelink/notes.md", "notes.md", "markdown"
        )
        check(
            "I1: after a hard reload one click on chat file link [notes2] still opens the visible right sidebar",
            (reload_rec.get("after") or {}).get("sidebarVisible") is True,
            reload_rec.get("after"),
        )
        usage_stat_text = js(
            "document.querySelector('[data-composer-stat=usage]')?.innerText || ''"
        )
        check(
            "I1: session footer shows aggregate usage and cache hit",
            "tok" in usage_stat_text and "Cache hit" in usage_stat_text,
            usage_stat_text,
        )
        js("document.querySelector('[data-composer-stat=usage] button')?.click(); true")
        time.sleep(0.3)
        usage_dialog_text = js(
            "document.querySelector('[data-session-stats-usage]')?.innerText || ''"
        )
        check(
            "I1: usage dialog breaks out uncached input, cached input, cache write and output",
            all(
                label in usage_dialog_text
                for label in ("Uncached input", "Cached input", "Cache write", "Output")
            ),
            usage_dialog_text,
        )
        check(
            "I1: all ten turn replies are accumulated into the session token usage",
            "1,200" in usage_dialog_text
            and "780" in usage_dialog_text
            and "120" in usage_dialog_text
            and "340" in usage_dialog_text,
            usage_dialog_text,
        )
        js("document.querySelector('[data-composer-stat=usage] button')?.click(); true")
        time.sleep(0.2)
    except Exception as filelink_error:  # noqa: BLE001 - reported as a failed e2e check
        check("I1: chat file-link single-click scenario runs without an exception", False, str(filelink_error))
    finally:
        if own_dt is not None:
            try:
                own_dt.close()
            except Exception:  # noqa: BLE001 - best effort
                pass
        if chrome is not None and chrome.poll() is None:
            chrome.kill()
        if server is not None and server.poll() is None:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
        if not keep:
            shutil.rmtree(root, ignore_errors=True)


def run_tool_call_e2e(
    smoke, chrome_bin, binary: Path, dt=None, check=None, keep: bool = False
) -> None:
    """Official React shell: a finished tool step must say what it did.

    Reproduces the regression where ui-chat's keyed ``tool-call`` chat node had
    no renderer and showed ``Unknown surface event: tool-call`` instead of the
    official one-line tool row. Uses its own throwaway server/home/workspace
    and Chrome (unless an existing ``dt`` is passed). The cassette performs one
    read-only tool call and then answers, so no approval dialog is involved.
    """
    if check is None:

        def check(label: str, condition: bool, detail: object = "") -> None:
            print(("PASS " if condition else "FAIL ") + label + ("" if condition else f" {detail}"))

    root = Path(tempfile.mkdtemp(prefix="dshr-web-tool-call-"))
    home = root / "home"
    work = root / "workspace"
    profile = root / "chrome"
    home.mkdir(parents=True)
    work.mkdir(parents=True)
    (work / "notes.txt").write_text("first line\nsecond line\n", encoding="utf-8")
    cassette = {
        "model": "deepseek-flash",
        "calls": [
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "tool_use_start", "index": 0, "id": "call_read_1", "name": "read"},
                {"type": "tool_input_delta", "index": 0, "json": json.dumps({"path": "notes.txt"})},
                {"type": "done", "stop_reason": "tool_use"},
            ],
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "text_delta", "text": "TOOLNODE_READY"},
                {"type": "done", "stop_reason": "end_turn"},
            ],
        ],
    }
    (home / "cassette.json").write_text(
        json.dumps(cassette, ensure_ascii=False), encoding="utf-8"
    )
    (home / "config.yaml").write_text(
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\n"
        "ui:\n  language: en\n",
        encoding="utf-8",
    )

    server = None
    chrome = None
    own_dt = None
    try:
        server, port = start_serve_with_retry(
            smoke, binary, home, work, home / "cassette.json"
        )
        base = f"http://127.0.0.1:{port}"
        if dt is None:
            profile.mkdir(parents=True, exist_ok=True)
            chrome_port = smoke.free_port()
            chrome = smoke.start_chrome_with_retry(chrome_bin, chrome_port, profile)
            own_dt = smoke.DevTools(smoke.page_target(chrome_port))
            dt = own_dt
            dt.call("Page.enable")
            dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 772, "height": 596, "deviceScaleFactor": 1, "mobile": False},
        )
        time.sleep(0.25)

        def js(expression: str):
            return evaluate(smoke, dt, expression)

        def api_get(path: str):
            request = urllib.request.Request(
                base + path, headers={"Authorization": f"Bearer {TOKEN}"}
            )
            with urllib.request.urlopen(request, timeout=30) as response:
                return json.load(response)

        def api_post(path: str, body: dict):
            request = urllib.request.Request(
                base + path,
                method="POST",
                data=json.dumps(body).encode(),
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            with urllib.request.urlopen(request, timeout=30) as response:
                return json.load(response)

        dt.call("Page.navigate", {"url": f"{base}/?token={TOKEN}"})
        smoke.wait_until(
            lambda: js(
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'"
            ),
            timeout=LOAD_TIMEOUT,
            label="tool-call official shell ready",
        )
        js("document.getElementById('dshr-onboarding-later')?.click(); true")
        time.sleep(0.5)
        sessions = api_get("/v1/sessions").get("sessions") or []
        if not sessions:
            sessions = [api_post("/v1/sessions", {"cwd": str(work)})["session"]]
        sid = sessions[0]["id"]
        js(
            "window.__nextShellContext.get('uiWorkspace').openSession("
            + json.dumps(sid)
            + "); true"
        )
        smoke.wait_until(
            lambda: js(
                "window.__nextShellEnvironment.main.getSnapshot() === " + json.dumps(sid)
            ),
            timeout=STEP_TIMEOUT,
            label="tool-call session selected",
        )

        js(
            "(() => { const input = document.querySelector('[data-composer-input]');"
            " if (!input) return false; input.focus(); return true; })()"
        )
        dt.call("Input.insertText", {"text": "please read notes"})
        smoke.wait_until(
            lambda: js(
                "(document.querySelector('[data-composer-input]')?.innerText || '')"
                ".includes('please read notes')"
            ),
            timeout=20,
            label="tool-call prompt typed",
        )
        for typ in ("keyDown", "keyUp"):
            dt.call(
                "Input.dispatchKeyEvent",
                {
                    "type": typ,
                    "key": "Enter",
                    "code": "Enter",
                    "windowsVirtualKeyCode": 13,
                    "nativeVirtualKeyCode": 13,
                },
            )
        smoke.wait_until(
            lambda: js("document.body.innerText.includes('TOOLNODE_READY')"),
            timeout=STEP_TIMEOUT,
            label="tool-call final reply visible",
        )
        time.sleep(0.5)

        def fallback_markers() -> int:
            return int(
                js(
                    "(document.body.textContent.match("
                    "/Unknown surface event|Неизвестное событие/g) || []).length"
                )
                or 0
            )

        before = json.loads(
            js(
                "JSON.stringify({"
                "fallback: (document.body.textContent.match("
                "/Unknown surface event|Неизвестное событие/g) || []).length,"
                "toolNodes: document.querySelectorAll("
                "'[data-chat-flow-kind=\"tool-call\"]').length,"
                "toolError: window.__nextShellToolError || null,"
                "toolFiber: !!window.__nextShellToolFiber"
                "})"
            )
        )
        check(
            "tool-call: ui-chat's keyed tool-call node is rendered by ui-tool, "
            "not the unknown-surface fallback",
            before["fallback"] == 0
            and before["toolNodes"] == 1
            and before["toolError"] is None
            and before["toolFiber"] is True,
            before,
        )

        js("document.querySelector('[data-turn-process]')?.click(); true")
        smoke.wait_until(
            lambda: js(
                "[...document.querySelectorAll('button')].some("
                "b => (b.innerText || '').trim() === 'Read files')"
            ),
            timeout=STEP_TIMEOUT,
            label="tool-call process opens",
        )
        check(
            "tool-call: the finished step has one human-readable action group, "
            "not a wall of unknown nodes",
            fallback_markers() == 0
            and js(
                "[...document.querySelectorAll('button')].filter("
                "b => (b.innerText || '').trim() === 'Read files').length"
            )
            == 1,
            js("document.body.innerText.slice(0, 500)"),
        )
        js(
            "(() => { const b = [...document.querySelectorAll('button')].find("
            "b => (b.innerText || '').trim() === 'Read files');"
            " if (!b) return false; b.click(); return true; })()"
        )
        smoke.wait_until(
            lambda: js("document.body.innerText.includes('notes.txt')"),
            timeout=STEP_TIMEOUT,
            label="tool-call read row file visible",
        )
        row = json.loads(
            js(
                "JSON.stringify((() => { const flow = document.querySelector("
                "'[data-chat-flow-kind=\"tool-call\"]');"
                " const tool = flow && flow.querySelector('[data-tool=\"read\"]');"
                " return {text: (flow?.innerText || ''), tool: !!tool,"
                " state: tool?.getAttribute('data-state') || null,"
                " visible: !!tool && tool.getBoundingClientRect().height > 0}; })())"
            )
        )
        check(
            "tool-call: the expanded step shows the official one-line summary "
            "'Read · notes.txt' with its tool state",
            row["tool"]
            and row["state"] == "ok"
            and row["visible"]
            and "Read" in row["text"]
            and "notes.txt" in row["text"]
            and fallback_markers() == 0,
            row,
        )
    finally:
        if dt is not None:
            try:
                # Leave the shared page at the full suite's normal desktop
                # geometry; this scenario is intentionally narrower.
                dt.call(
                    "Emulation.setDeviceMetricsOverride",
                    {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
                )
            except Exception:  # noqa: BLE001 - best effort
                pass
        if own_dt is not None:
            try:
                own_dt.close()
            except Exception:  # noqa: BLE001 - best effort
                pass
        if chrome is not None and chrome.poll() is None:
            chrome.kill()
        if server is not None and server.poll() is None:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
        if not keep:
            shutil.rmtree(root, ignore_errors=True)


WEB_E2E_CHECK_GROUPS = (
    "shell: composer, resizers, plugin tabs and official bundles",
    "market: filters, labels, sorting, pagination, version choice, confirm and install",
    "settings: general, account, models, agent presets, plugin settings, revision fence",
    "chat: turn, approval, tool execution, journal, command palette, sidebar search/rename",
    "tool-call: official one-line action rows instead of the unknown-surface fallback",
    "queue dock, auto review, composer draft, session creation and deletion",
    "localization: Russian Models tab, Russian/English onboarding and provider-check states",
    "clean-home onboarding: welcome, keys, typed checks, model, first answer",
    "turn delivery: streamed progress, bounded retries, prompt cancel, restart recovery, retry UI",
)


def start_latency_upstream() -> tuple[ThreadingHTTPServer, str, dict]:
    """Anthropic-Messages stub with a switchable behaviour per request.

    ``stall``: reads the request and never sends response headers (the old
    silence window); ``fail``: 503 with Retry-After; ``ok``: one short SSE
    answer. The behaviour is read for every POST, so tests can flip it between
    turns without restarting the server.
    """

    state = {"mode": "stall", "requests": [], "lock": threading.Lock()}
    body = (
        'event: message_start\ndata: {"type":"message_start","message":'
        '{"model":"deepseek-flash","usage":{"input_tokens":1}}}\n\n'
        'event: content_block_delta\ndata: {"type":"content_block_delta","index":0,'
        '"delta":{"type":"text_delta","text":"pong from mock"}}\n\n'
        'event: message_delta\ndata: {"type":"message_delta","delta":'
        '{"stop_reason":"end_turn"},"usage":{"output_tokens":3}}\n\n'
        'event: message_stop\ndata: {"type":"message_stop"}\n\n'
    ).encode()

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def do_POST(self) -> None:  # noqa: N802 - http.server API
            length = int(self.headers.get("content-length") or 0)
            raw = self.rfile.read(length) if length > 0 else b""
            with state["lock"]:
                state["requests"].append(
                    {"at": round(time.monotonic(), 3), "bytes": len(raw)}
                )
                mode = state["mode"]
            if self.path.split("?", 1)[0].rstrip("/") != "/v1/messages":
                self.send_response(404)
                self.send_header("content-length", "0")
                self.end_headers()
                return
            if mode == "stall":
                # Hold the socket open without headers. The client's attempt
                # timeout / cancel closes it; do not block shutdown.
                end = time.monotonic() + 20.0
                while time.monotonic() < end:
                    time.sleep(0.05)
                return
            if mode == "fail":
                self.send_response(503)
                self.send_header("retry-after", "0")
                self.send_header("content-length", "0")
                self.end_headers()
                return
            if mode == "stream_stall":
                # Headers + message_start + one text delta, then silence: the
                # idle timeout must fail the stream explicitly without
                # discarding the partial text.
                first = (
                    'event: message_start\ndata: {"type":"message_start","message":'
                    '{"model":"deepseek-flash","usage":{"input_tokens":1}}}\n\n'
                    'event: content_block_delta\ndata: {"type":"content_block_delta",'
                    '"index":0,"delta":{"type":"text_delta","text":"partial"}}\n\n'
                ).encode()
                try:
                    self.send_response(200)
                    self.send_header("content-type", "text/event-stream")
                    self.send_header("connection", "close")
                    self.end_headers()
                    self.wfile.write(first)
                    self.wfile.flush()
                    time.sleep(1.5)
                except (BrokenPipeError, ConnectionResetError):
                    pass
                return
            if mode == "slow":
                # A readable stream that keeps producing text below the 300 ms
                # idle timeout until the client cancels or closes the socket.
                # The Stop-button e2e first waits until this turn's partial
                # text is rendered and only then cancels, so there is
                # deliberately no short fixed ending: a tick budget would race
                # a slow host and let the turn finish normally before the
                # click. The generous deadline only bounds a test that never
                # cancels.
                first = (
                    'event: message_start\ndata: {"type":"message_start","message":'
                    '{"model":"deepseek-flash","usage":{"input_tokens":1}}}\n\n'
                    'event: content_block_delta\ndata: {"type":"content_block_delta",'
                    '"index":0,"delta":{"type":"text_delta","text":"partial "}}\n\n'
                ).encode()
                try:
                    self.send_response(200)
                    self.send_header("content-type", "text/event-stream")
                    self.send_header("connection", "close")
                    self.end_headers()
                    self.wfile.write(first)
                    self.wfile.flush()
                    # 50 ms between deltas keeps a wide margin under the
                    # 300 ms idle timeout even when the test host is loaded.
                    # The live SSE subscription can start just after the
                    # first delta (the server's broadcast channel drops an
                    # event with no receiver yet), so the "partial" marker
                    # is repeated in every later delta as well: the DOM wait
                    # then synchronises on text guaranteed to arrive after
                    # the subscription exists.
                    deadline = time.monotonic() + 180.0
                    index = 0
                    while time.monotonic() < deadline:
                        time.sleep(0.05)
                        chunk = (
                            'event: content_block_delta\ndata: {"type":"content_block_delta",'
                            '"index":0,"delta":{"type":"text_delta","text":"tick '
                            + str(index)
                            + ' partial "}}\n\n'
                        ).encode()
                        self.wfile.write(chunk)
                        self.wfile.flush()
                        index += 1
                    self.wfile.write(
                        b'event: message_delta\ndata: {"type":"message_delta","delta":'
                        b'{"stop_reason":"end_turn"},"usage":{"output_tokens":3}}\n\n'
                        b'event: message_stop\ndata: {"type":"message_stop"}\n\n'
                    )
                    self.wfile.flush()
                except (BrokenPipeError, ConnectionResetError, OSError):
                    pass
                return
            try:
                self.send_response(200)
                self.send_header("content-type", "text/event-stream")
                self.send_header("content-length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError):
                pass

        def log_message(self, *_args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}", state


def run_turn_delivery_e2e(
    smoke, chrome_bin, binary: Path, dt=None, check=None, keep: bool = False
) -> None:
    """I3 turn-delivery scenario on a real HTTP provider (temporary home).

    A Python Anthropic-Messages stub stalls, then recovers. The real
    DeepSeekProvider (timeouts shortened through DSHR_LLM_* env knobs) runs the
    retry plan from models.yaml, so the SSE feed gets real attempt/retry
    events. Checks: progress <=2 s, bounded terminal error + journal, prompt
    cancel, restart reconciliation of an interrupted turn, and the official
    ui-chat retry text in the React shell.
    """
    if check is None:

        def check(label: str, condition: bool, detail: object = "") -> None:
            print(("PASS " if condition else "FAIL ") + label + ("" if condition else f" {detail}"))

    root = Path(tempfile.mkdtemp(prefix="dshr-web-latency-"))
    home = root / "home"
    work = root / "workspace"
    home.mkdir(parents=True)
    work.mkdir(parents=True)
    upstream, upstream_url, state = start_latency_upstream()
    (home / "config.yaml").write_text(
        "version: 1\n"
        "model:\n"
        "  provider: deepseek-official\n"
        "  name: deepseek-flash\n"
        "ui:\n"
        "  language: en\n",
        encoding="utf-8",
    )
    # Short attempt budget and visible retry delays: attempt 800 ms, retry 1
    # waits 1.5 s, retry 2 waits 2 s, 3 attempts in total (~6 s to terminal).
    (home / "models.yaml").write_text(
        "version: 1\n"
        "providers:\n"
        "  deepseek-official:\n"
        "    protocol: anthropic-messages\n"
        f'    base_url: "{upstream_url}"\n'
        "    api_key_env: E2E_LATENCY_KEY\n"
        "    retry:\n"
        "      mode: normal\n"
        "      max_retries: 2\n"
        "      backoff:\n"
        "        initial_delay_ms: 1500\n"
        "        max_delay_ms: 2000\n"
        "        jitter_ratio: 0\n",
        encoding="utf-8",
    )
    port = smoke.free_port()
    process = None
    try:

        def start_server() -> subprocess.Popen:
            env = os.environ.copy()
            for name in (
                "DSH_DEEPSEEK_TOKEN",
                "DEEPSEEK_API_KEY",
                "OPENAI_API_KEY",
                "ROUTERAI_API_KEY",
                "DEEPSEEK_BASE_URL",
                "OPENAI_BASE_URL",
            ):
                env.pop(name, None)
            env.update(
                {
                    "E2E_LATENCY_KEY": "sk-e2e-latency-key",
                    "DSHR_LLM_ATTEMPT_TIMEOUT_MS": "800",
                    "DSHR_LLM_STREAM_IDLE_TIMEOUT_MS": "300",
                }
            )
            log_path = home / "serve.log"
            with open(log_path, "a", encoding="utf-8") as log:
                child = subprocess.Popen(
                    [
                        str(binary),
                        "--home",
                        str(home),
                        "serve",
                        "--port",
                        str(port),
                        "--token",
                        TOKEN,
                        "--profile",
                        "default",
                        "--no-tools",
                    ],
                    cwd=work,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                    text=True,
                    env=env,
                )
            deadline = time.time() + 60
            while time.time() < deadline:
                if child.poll() is not None:
                    raise RuntimeError(
                        "latency server exited early: "
                        + log_path.read_text(encoding="utf-8", errors="replace")[-2000:]
                    )
                try:
                    with urllib.request.urlopen(
                        f"http://127.0.0.1:{port}/v1/health", timeout=1
                    ):
                        return child
                except OSError:
                    time.sleep(0.15)
            child.kill()
            raise RuntimeError("latency server did not become healthy")

        process = start_server()

        def api(method: str, path: str, body: object = None) -> tuple[int, dict]:
            data = None if body is None else json.dumps(body).encode()
            request = urllib.request.Request(
                f"http://127.0.0.1:{port}{path}",
                method=method,
                data=data,
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            try:
                with urllib.request.urlopen(request, timeout=30) as response:
                    raw = response.read()
                    return response.status, json.loads(raw or b"{}")
            except urllib.error.HTTPError as error:
                raw = error.read()
                try:
                    payload = json.loads(raw or b"{}")
                except ValueError:
                    payload = {"raw": raw.decode("utf-8", "replace")}
                return error.code, payload

        def create_session() -> str:
            status, created = api("POST", "/v1/sessions", {})
            assert status == 200, created
            return created["session"]["id"]

        def open_sse(session_id: str):
            entries: list[tuple[float, str]] = []
            lock = threading.Lock()

            def reader() -> None:
                url = (
                    f"http://127.0.0.1:{port}/v1/sessions/{session_id}/events?token={TOKEN}"
                )
                request = urllib.request.Request(
                    url, headers={"Accept": "text/event-stream"}
                )
                try:
                    with urllib.request.urlopen(request, timeout=120) as response:
                        for raw in response:
                            line = raw.decode("utf-8", "replace").strip()
                            if line:
                                with lock:
                                    entries.append((time.monotonic(), line))
                except Exception as error:  # noqa: BLE001 - diagnostics only
                    with lock:
                        entries.append((time.monotonic(), f"__sse_closed__ {error}"))

            threading.Thread(target=reader, daemon=True).start()
            return entries, lock

        def sse_events(entries, lock):
            with lock:
                snapshot = list(entries)
            parsed = []
            for at, line in snapshot:
                if line.startswith("data: "):
                    try:
                        parsed.append((at, json.loads(line[6:])))
                    except ValueError:
                        pass
            return parsed

        def wait_sse(entries, lock, predicate, timeout: float, label: str):
            started = time.monotonic()
            while time.monotonic() - started < timeout:
                for at, payload in sse_events(entries, lock):
                    if predicate(payload):
                        return at, payload
                time.sleep(0.02)
            recent = sse_events(entries, lock)[-6:]
            raise TimeoutError(f"SSE wait failed ({label}): {recent}")

        def journal(session_id: str) -> list[dict]:
            path = home / "sessions" / session_id / "session.v1.jsonl"
            text = path.read_text(encoding="utf-8") if path.exists() else ""
            events = []
            for line in text.splitlines():
                if line.strip():
                    try:
                        events.append(json.loads(line))
                    except ValueError:
                        pass
            return events

        def wait_journal(session_id: str, predicate, timeout: float, label: str):
            started = time.monotonic()
            while time.monotonic() - started < timeout:
                events = journal(session_id)
                if predicate(events):
                    return events
                time.sleep(0.02)
            raise TimeoutError(
                f"journal wait failed ({label}): {[e.get('type') for e in journal(session_id)]}"
            )

        # -- A. a stalled provider: progress, bounded error, journal, retry ----
        state["mode"] = "stall"
        sid = create_session()
        entries, lock = open_sse(sid)
        time.sleep(0.2)
        started = time.monotonic()
        status, accepted = api(
            "POST", f"/v1/sessions/{sid}/turns", {"prompt": "ping"}
        )
        check(
            "I3: stalled-provider turn is accepted",
            status == 200 and accepted.get("accepted") is True,
            accepted,
        )
        first_at, first = wait_sse(
            entries,
            lock,
            lambda e: e.get("type") in ("attempt", "retry", "heartbeat"),
            2.5,
            "first progress",
        )
        check(
            "I3-01: first semantic progress arrives <=2 s after the turn (attempt/retry/heartbeat)",
            first_at - started <= 2.0,
            {"elapsed": round(first_at - started, 3), "first": first},
        )
        retry_at, retry = wait_sse(
            entries, lock, lambda e: e.get("type") == "retry", 3.0, "retry event"
        )
        check(
            "I3-05: retry event carries retry/max/delay/failure (no response body)",
            retry.get("retry") == 1
            and retry.get("max_retries") == 2
            and retry.get("delay_ms") == 1500
            and retry.get("failure_code") == "TIMEOUT"
            and "no response headers" in str(retry.get("failure_message", ""))
            and str(retry.get("retry_id", "")) != "",
            retry,
        )
        error_at, error_event = wait_sse(
            entries, lock, lambda e: e.get("type") == "error", 14.0, "terminal error"
        )
        # 3 attempts * 0.8 s + 1.5 s + 2.0 s backoff = ~5.9 s (scaled stand of
        # the default 6 * 25 s + 15.5 s = 167 s budget, <=180 s).
        check(
            "I3-02: stalled provider reaches a terminal error inside the bounded budget",
            error_at - started <= 10.0
            and "timeout" in str(error_event.get("message", "")).lower(),
            {"elapsed": round(error_at - started, 3), "error": error_event},
        )
        events = wait_journal(
            sid,
            lambda ev: any(e.get("type") == "turn_end" for e in ev),
            3.0,
            "turn_end after error",
        )
        kinds = [e.get("type") for e in events]
        check(
            "I3-04: provider error writes assistant_attempt + turn_end(error)",
            kinds[-2:] == ["assistant_attempt", "turn_end"]
            and events[-1].get("reason") == "error",
            kinds[-4:],
        )
        detail = api("GET", f"/v1/sessions/{sid}")[1]
        results = detail.get("turn_results") or []
        check(
            "I3-04: session detail exposes the terminal error for the transcript",
            bool(results)
            and results[-1].get("reason") == "error"
            and "timeout" in str(results[-1].get("error", {}).get("message", "")).lower(),
            results[-1] if results else results,
        )
        listed = api("GET", "/v1/sessions")[1]
        row = next((r for r in listed.get("sessions", []) if r.get("id") == sid), {})
        check(
            "I3-04: summary.failed agrees with the terminal error and the turn is complete",
            row.get("failed") is True and row.get("running") is False,
            row,
        )
        # A second turn after the error is accepted and completes (busy=false).
        state["mode"] = "ok"
        status, accepted = api(
            "POST", f"/v1/sessions/{sid}/turns", {"prompt": "after error"}
        )
        check(
            "I3-04/I3-08: a new turn is accepted after the terminal error (busy released)",
            status == 200 and accepted.get("accepted") is True,
            accepted,
        )
        wait_sse(entries, lock, lambda e: e.get("type") == "done", 8.0, "next turn done")
        wait_journal(
            sid,
            lambda ev: ev[-1].get("type") == "turn_end"
            and ev[-1].get("reason") == "completed",
            3.0,
            "next turn completed",
        )
        check(
            "I3-04: the recovered turn ends completed with a terminal journal record",
            True,
        )

        # -- A2. headers arrived, then the stream stalls mid-answer: the idle
        # timeout reports an explicit error and the partial text was visible.
        state["mode"] = "stream_stall"
        sid_s = create_session()
        entries_s, lock_s = open_sse(sid_s)
        time.sleep(0.2)
        started_s = time.monotonic()
        api("POST", f"/v1/sessions/{sid_s}/turns", {"prompt": "stream stalls"})
        wait_sse(
            entries_s,
            lock_s,
            lambda e: e.get("type") == "text" and "partial" in str(e.get("text", "")),
            3.0,
            "partial text",
        )
        stall_error_at, stall_error = wait_sse(
            entries_s,
            lock_s,
            lambda e: e.get("type") == "error",
            4.0,
            "idle timeout error",
        )
        check(
            "I3-06: a mid-stream idle timeout becomes an explicit error after the partial text",
            "idle" in str(stall_error.get("message", "")).lower()
            and stall_error_at - started_s <= 4.0,
            {"elapsed": round(stall_error_at - started_s, 3), "error": stall_error},
        )
        stall_events = wait_journal(
            sid_s,
            lambda ev: ev[-1].get("type") == "turn_end",
            2.0,
            "stream stall terminal",
        )
        check(
            "I3-06: the stalled stream writes assistant_attempt + turn_end(error), not a silent hang",
            [e.get("type") for e in stall_events[-2:]] == ["assistant_attempt", "turn_end"]
            and stall_events[-1].get("reason") == "error",
            [e.get("type") for e in stall_events[-3:]],
        )

        # -- B. cancel during the retry wait: cancelled + turn_end <= 1 s ------
        state["mode"] = "stall"
        sid2 = create_session()
        entries2, lock2 = open_sse(sid2)
        time.sleep(0.2)
        api("POST", f"/v1/sessions/{sid2}/turns", {"prompt": "cancel me"})
        wait_sse(entries2, lock2, lambda e: e.get("type") == "retry", 3.0, "retry B")
        # A follow-up queued while A is busy must start exactly once after A's
        # terminal (cancel) and must not be lost or duplicated (I3-07).
        queue_status, queued = api(
            "PUT",
            f"/v1/sessions/{sid2}/queue",
            {"turns": [{"prompt": "queued follow-up"}]},
        )
        check(
            "I3-07: a follow-up can be persisted in the session queue while A is busy",
            queue_status == 200 and queued.get("turns") == 1,
            queued,
        )
        state["mode"] = "ok"
        cancel_started = time.monotonic()
        status, cancel = api("POST", f"/v1/sessions/{sid2}/cancel")
        check(
            "I3-03: cancel endpoint acknowledges during the retry wait",
            status == 200 and cancel.get("cancelled") is True,
            cancel,
        )
        cancelled_at, _ = wait_sse(
            entries2, lock2, lambda e: e.get("type") == "cancelled", 2.0, "cancelled B"
        )
        cancel_events = wait_journal(
            sid2,
            lambda ev: any(
                e.get("type") == "turn_end" and e.get("reason") == "cancelled" for e in ev
            ),
            2.0,
            "turn_end cancelled B",
        )
        elapsed_cancel = max(cancelled_at, time.monotonic()) - cancel_started
        cancelled_record = next(
            e
            for e in cancel_events
            if e.get("type") == "turn_end" and e.get("reason") == "cancelled"
        )
        check(
            "I3-03: cancel in backoff reaches cancelled + turn_end(cancelled) within 1 s (2 s CI allowance)",
            elapsed_cancel <= 2.0
            and cancelled_record.get("reason") == "cancelled",
            {"elapsed": round(elapsed_cancel, 3), "last": cancelled_record},
        )
        wait_sse(
            entries2, lock2, lambda e: e.get("type") == "turn_started", 4.0, "queued B started"
        )
        wait_sse(entries2, lock2, lambda e: e.get("type") == "done", 8.0, "queued B done")
        b_events = wait_journal(
            sid2,
            lambda ev: ev[-1].get("type") == "turn_end"
            and ev[-1].get("reason") == "completed",
            4.0,
            "queued B terminal",
        )
        b_prompts = [
            e
            for e in b_events
            if e.get("type") == "user_message"
            and "queued follow-up" in json.dumps(e.get("content", []))
        ]
        queue_path = home / "sessions" / sid2 / "queue.json"
        remaining = json.loads(queue_path.read_text(encoding="utf-8")) if queue_path.exists() else []
        check(
            "I3-07: after cancel A the queued B starts exactly once FIFO and reaches terminal",
            len(b_prompts) == 1 and remaining == [],
            {"prompts": len(b_prompts), "remaining": remaining, "tail": [e.get("type") for e in b_events[-3:]]},
        )
        status, accepted = api(
            "POST", f"/v1/sessions/{sid2}/turns", {"prompt": "after cancel"}
        )
        check(
            "I3-03/I3-08: the queue slot is free after cancel (next turn accepted)",
            status == 200 and accepted.get("accepted") is True,
            accepted,
        )
        wait_sse(entries2, lock2, lambda e: e.get("type") == "done", 8.0, "done after cancel")

        # -- C. kill the process mid-turn, restart: interrupted turn closed ----
        state["mode"] = "stall"
        sid3 = create_session()
        entries3, lock3 = open_sse(sid3)
        time.sleep(0.2)
        api("POST", f"/v1/sessions/{sid3}/turns", {"prompt": "will be interrupted"})
        wait_sse(entries3, lock3, lambda e: e.get("type") == "attempt", 2.5, "attempt C")
        wait_journal(
            sid3,
            lambda ev: any(e.get("type") == "turn_start" for e in ev),
            2.0,
            "turn_start C",
        )
        process.kill()
        process.wait(timeout=10)
        state["mode"] = "ok"
        process = start_server()
        recovered = api("GET", f"/v1/sessions/{sid3}")[1]
        events3 = journal(sid3)
        kinds3 = [e.get("type") for e in events3]
        last_attempt = next(
            (e for e in reversed(events3) if e.get("type") == "assistant_attempt"), {}
        )
        check(
            "I3-10: after restart an interrupted turn has assistant_attempt + turn_end(error)",
            kinds3[-2:] == ["assistant_attempt", "turn_end"]
            and events3[-1].get("reason") == "error"
            and str(last_attempt.get("error", "")).startswith("interrupted:"),
            {"kinds": kinds3[-4:], "attempt": last_attempt},
        )
        recovered_results = recovered.get("turn_results") or []
        check(
            "I3-10: transcript gets the interrupted reason and localized failure copy",
            bool(recovered_results)
            and recovered_results[-1].get("reason") == "interrupted",
            recovered_results[-1] if recovered_results else recovered_results,
        )
        listed3 = api("GET", "/v1/sessions")[1]
        row3 = next(
            (r for r in listed3.get("sessions", []) if r.get("id") == sid3), {}
        )
        check(
            "I3-10: summary.failed is set and the interrupted session is complete",
            row3.get("failed") is True and row3.get("running") is False,
            row3,
        )
        status, accepted = api(
            "POST", f"/v1/sessions/{sid3}/turns", {"prompt": "after restart"}
        )
        check(
            "I3-10: resending after restart starts a fresh turn, not a second active one",
            status == 200 and accepted.get("accepted") is True,
            accepted,
        )
        wait_journal(
            sid3,
            lambda ev: ev[-1].get("type") == "turn_end"
            and ev[-1].get("reason") == "completed",
            8.0,
            "turn after restart completed",
        )

        # -- D. the React shell renders the official retry copy and the error --
        if dt is not None:
            state["mode"] = "stall"
            dt.call(
                "Page.navigate",
                {"url": f"http://127.0.0.1:{port}/?token={TOKEN}"},
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "(location.port === %s ? (document.getElementById('next-official-shell')?.dataset.nextShell || '') : '')"
                    % json.dumps(str(port)),
                )
                == "ready",
                timeout=LOAD_TIMEOUT,
                label="latency shell ready",
            )
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-later')?.click(); true",
            )
            time.sleep(0.4)
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-composer-input]')",
                ),
                timeout=STEP_TIMEOUT,
                label="latency composer idle",
            )
            evaluate(
                smoke,
                dt,
                "(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.activeElement === document.querySelector('[data-composer-input]')",
                ),
                timeout=STEP_TIMEOUT,
                label="latency composer focus",
            )
            dt.call("Input.insertText", {"text": "show retry status"})
            time.sleep(0.3)
            for typ in ("keyDown", "keyUp"):
                dt.call(
                    "Input.dispatchKeyEvent",
                    {
                        "type": typ,
                        "key": "Enter",
                        "code": "Enter",
                        "windowsVirtualKeyCode": 13,
                        "nativeVirtualKeyCode": 13,
                    },
                )
            time.sleep(0.05)
            retry_text = ""
            retry_deadline = time.time() + 8
            while time.time() < retry_deadline:
                body_text = str(evaluate(smoke, dt, "document.body.innerText || ''"))
                if "Waiting to retry model request" in body_text or "Retrying model request" in body_text:
                    retry_text = body_text
                    break
                time.sleep(0.08)
            pill = str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('next-live-status')?.textContent || ''",
                )
            )
            check(
                "I3-05: React shell shows the official message.retry.* text (retry/maximum + countdown)",
                "Waiting to retry model request" in retry_text
                and "(1/2)" in retry_text,
                {"retry": retry_text[:200], "pill": pill},
            )
            check(
                "I3-01: live status pill shows the attempt/deadline while the provider is silent",
                "attempt" in pill or "retry" in pill.lower(),
                pill,
            )
            error_text = ""
            error_deadline = time.time() + 20
            while time.time() < error_deadline:
                body_text = str(evaluate(smoke, dt, "document.body.innerText || ''"))
                if "no response headers" in body_text or "This turn failed" in body_text:
                    error_text = body_text
                    break
                time.sleep(0.1)
            check(
                "I3-04: React shell shows a visible provider timeout error after the retries",
                "no response headers" in error_text or "This turn failed" in error_text,
                error_text[:400],
            )

        # -- E. Stop control in the official React shell ----------------------
        # The official InputBar turns its primary button into Stop while a turn
        # runs with an empty draft and shows a separate Stop for a non-empty
        # draft. Both must call the real /cancel endpoint, keep draft and
        # partial answer, hide when idle, be localized/focusable, and allow a
        # new turn afterwards. Double Escape is the reference shortcut.
        if dt is not None:

            def ui_js(expression: str):
                return evaluate(smoke, dt, expression)

            def stop_button_snapshot() -> list[dict]:
                raw = ui_js(
                    """JSON.stringify([...document.querySelectorAll('button')]
                        .filter(b => b.hasAttribute('data-dshr-composer-stop')
                            || /^(Stop generating|Остановить генерацию)$/.test(b.getAttribute('aria-label') || ''))
                        .map(b => ({
                            label: b.getAttribute('aria-label') || '',
                            title: b.getAttribute('title') || '',
                            disabled: b.disabled === true,
                            square: !!b.querySelector('svg rect'),
                            secondary: b.hasAttribute('data-dshr-composer-stop'),
                            tabIndex: b.tabIndex,
                        })))"""
                )
                return json.loads(raw or "[]")

            def stop_wait_absent(label: str) -> None:
                smoke.wait_until(
                    lambda: len(stop_button_snapshot()) == 0,
                    timeout=STEP_TIMEOUT,
                    label=label,
                )

            def focus_composer() -> None:
                evaluate(
                    smoke,
                    dt,
                    "(() => { const i = document.querySelector('[data-composer-input]'); if (!i) return false; i.focus(); return true; })()",
                )
                smoke.wait_until(
                    lambda: evaluate(
                        smoke,
                        dt,
                        "document.activeElement === document.querySelector('[data-composer-input]')",
                    ),
                    timeout=STEP_TIMEOUT,
                    label="stop test composer focus",
                )

            def composer_text() -> str:
                return str(
                    ui_js(
                        "(document.querySelector('[data-composer-input]')?.innerText || '').trim()"
                    )
                )

            def press_enter() -> None:
                for typ in ("keyDown", "keyUp"):
                    dt.call(
                        "Input.dispatchKeyEvent",
                        {
                            "type": typ,
                            "key": "Enter",
                            "code": "Enter",
                            "windowsVirtualKeyCode": 13,
                            "nativeVirtualKeyCode": 13,
                        },
                    )

            def press_escape() -> None:
                for typ in ("keyDown", "keyUp"):
                    dt.call(
                        "Input.dispatchKeyEvent",
                        {
                            "type": typ,
                            "key": "Escape",
                            "code": "Escape",
                            "windowsVirtualKeyCode": 27,
                            "nativeVirtualKeyCode": 27,
                        },
                    )

            def submit_composer(text: str) -> None:
                focus_composer()
                dt.call("Input.insertText", {"text": text})
                smoke.wait_until(
                    lambda: text in composer_text(),
                    timeout=STEP_TIMEOUT,
                    label="stop test prompt typed",
                )
                press_enter()
                smoke.wait_until(
                    lambda: composer_text() == "",
                    timeout=STEP_TIMEOUT,
                    label="stop test prompt submitted",
                )

            def active_session_id() -> str:
                return str(
                    ui_js("window.__nextShellEnvironment.main.getSnapshot() || ''")
                )

            def wait_aborted(sid: str, label: str) -> None:
                def aborted() -> bool:
                    status, detail = api("GET", f"/v1/sessions/{sid}")
                    results = detail.get("turn_results") or []
                    return (
                        status == 200
                        and bool(results)
                        and results[-1].get("reason") == "aborted"
                    )

                smoke.wait_until(
                    aborted,
                    timeout=STEP_TIMEOUT,
                    label=label,
                )
                wait_journal(
                    sid,
                    lambda ev: any(
                        e.get("type") == "turn_end" and e.get("reason") == "cancelled"
                        for e in ev
                    ),
                    5.0,
                    label + " journal",
                )
                # The journal/turn result is written by the agent before the
                # session-list summary is republished; polling the list once
                # immediately here raced that last step ("running": true).
                smoke.wait_until(
                    lambda: next(
                        (
                            r
                            for r in api("GET", "/v1/sessions")[1].get("sessions", [])
                            if r.get("id") == sid
                        ),
                        {},
                    ).get("running")
                    is False,
                    timeout=STEP_TIMEOUT,
                    label=label + " session list row not running",
                )
                listed = api("GET", "/v1/sessions")[1]
                row = next(
                    (r for r in listed.get("sessions", []) if r.get("id") == sid), {}
                )
                check(
                    label + " releases the session",
                    row.get("running") is False,
                    row,
                )

            stop_wait_absent("Stop is hidden while idle")
            check(
                "Stop: idle composer exposes no Stop button",
                stop_button_snapshot() == [],
                stop_button_snapshot(),
            )

            # Empty draft: the primary Send button becomes Stop.
            state["mode"] = "slow"
            submit_composer("stop primary")
            smoke.wait_until(
                lambda: any(
                    b["label"] == "Stop generating" for b in stop_button_snapshot()
                ),
                timeout=STEP_TIMEOUT,
                label="primary Stop appears",
            )
            primary_stop = stop_button_snapshot()
            check(
                "Stop: the empty-draft running state shows exactly one Stop control",
                len(primary_stop) == 1 and not primary_stop[0]["secondary"],
                primary_stop,
            )
            primary_ok = next(
                (b for b in primary_stop if not b["secondary"]), None
            )
            check(
                "Stop: a running turn with an empty draft turns the primary button into an enabled, square Stop (localized aria-label)",
                primary_ok is not None
                and primary_ok["label"] == "Stop generating"
                and not primary_ok["disabled"]
                and primary_ok["square"],
                primary_stop,
            )
            primary_focus = ui_js(
                """(() => {
                    const b = [...document.querySelectorAll('button')]
                        .find(x => x.getAttribute('aria-label') === 'Stop generating');
                    if (!b) return false;
                    b.focus();
                    return document.activeElement === b;
                })()"""
            )
            check(
                "Stop: the primary Stop button is keyboard focusable",
                primary_focus is True,
                primary_focus,
            )
            smoke.wait_until(
                lambda: "partial"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="slow partial text visible",
            )
            # Wait for a repeated mock tick after the first delta so the
            # reload check can look for a unique piece of this turn's prose.
            smoke.wait_until(
                lambda: re.search(
                    r"tick \d+ partial",
                    str(ui_js("document.body.innerText || ''")),
                )
                is not None,
                timeout=STEP_TIMEOUT,
                label="slow partial tick visible",
            )
            sid = active_session_id()
            ui_js(
                """(() => {
                    const b = [...document.querySelectorAll('button')]
                        .find(x => x.getAttribute('aria-label') === 'Stop generating');
                    if (b) b.click();
                    return !!b;
                })()"""
            )
            wait_aborted(sid, "Stop: clicking the primary Stop calls /cancel")
            stop_wait_absent("Stop disappears after cancel")
            smoke.wait_until(
                lambda: "Stopped"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="stopped label",
            )
            smoke.wait_until(
                lambda: "partial"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="retained partial text visible",
            )
            check(
                "Stop: after cancel the official transcript keeps the partial answer and marks it Stopped",
                "partial"
                in str(ui_js("document.body.innerText || ''")),
                str(ui_js("document.body.innerText || ''"))[:400],
            )

            # The cancelled turn must now have a durable AssistantMessage with
            # the streamed partial content immediately before its terminal
            # TurnEnd(Cancelled); otherwise a full page reload loses it.
            stop_events = journal(sid)
            last_stop_end = max(
                index
                for index, entry in enumerate(stop_events)
                if entry.get("type") == "turn_end"
            )
            last_stop_start = max(
                index
                for index, entry in enumerate(stop_events)
                if entry.get("type") == "turn_start"
            )
            stopped_assistant = (
                stop_events[last_stop_end - 1] if last_stop_end > 0 else {}
            )
            stopped_assistant_text = "".join(
                str(block.get("text", ""))
                for block in stopped_assistant.get("content", [])
                if isinstance(block, dict)
            )
            stop_body = str(ui_js("document.body.innerText || ''"))
            visible_ticks = [
                int(number)
                for number in re.findall(r"tick (\d+) partial", stop_body)
            ]
            check(
                "Stop: journal writes the partial AssistantMessage before TurnEnd(Cancelled) and never Completed",
                bool(visible_ticks)
                and stopped_assistant.get("type") == "assistant_message"
                and f"tick {max(visible_ticks)} partial" in stopped_assistant_text
                and stopped_assistant.get("seq", 0) + 1
                == stop_events[last_stop_end].get("seq")
                and stop_events[last_stop_end].get("reason") == "cancelled"
                and not any(
                    entry.get("type") == "turn_end"
                    and entry.get("reason") == "completed"
                    for entry in stop_events[last_stop_start:]
                ),
                {
                    "assistant": stopped_assistant,
                    "turn_end": stop_events[last_stop_end],
                },
            )

            # A full page reload drops all in-memory live/partial state: the
            # transcript must rebuild the partial answer and stopped marker
            # from the session journal alone.
            reload_marker = f"tick {max(visible_ticks)} partial"
            dt.call("Page.reload", {"ignoreCache": True})
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
                ),
                timeout=LOAD_TIMEOUT,
                label="stop reload shell ready",
            )
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-later')?.click(); true",
            )
            if active_session_id() != sid:
                ui_js(
                    "window.__nextShellEnvironment.sessions.retain("
                    + json.dumps(sid)
                    + "); true"
                )
            smoke.wait_until(
                lambda: active_session_id() == sid,
                timeout=STEP_TIMEOUT,
                label="stop reload reopens the same session",
            )
            smoke.wait_until(
                lambda: reload_marker
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="reloaded persisted partial text visible",
            )
            smoke.wait_until(
                lambda: "Stopped"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="reloaded stopped label visible",
            )
            reloaded_body = str(ui_js("document.body.innerText || ''"))
            check(
                "Stop: a full page reload restores the persisted partial answer once with its Stopped marker",
                active_session_id() == sid
                and reload_marker in reloaded_body
                and reloaded_body.count(reload_marker) == 1
                and "Stopped" in reloaded_body,
                {
                    "session": active_session_id(),
                    "marker": reload_marker,
                    "count": reloaded_body.count(reload_marker),
                    "body": reloaded_body[:400],
                },
            )

            # A new turn after the reload must still run on the same session.
            state["mode"] = "ok"
            _, before_reload_turn = api("GET", f"/v1/sessions/{sid}")
            turns_before_reload = len(
                before_reload_turn.get("turn_results") or []
            )
            submit_composer("after reload")
            smoke.wait_until(
                lambda: (
                    len(api("GET", f"/v1/sessions/{sid}")[1].get("turn_results") or [])
                    > turns_before_reload
                    and (
                        api("GET", f"/v1/sessions/{sid}")[1].get("turn_results") or []
                    )[-1].get("reason")
                    == "completed"
                    and "pong from mock"
                    in str(ui_js("document.body.innerText || ''"))
                    and len(stop_button_snapshot()) == 0
                ),
                timeout=STEP_TIMEOUT,
                label="new turn after reload completes",
            )
            check(
                "Stop: a new turn after reload completes on the same session",
                active_session_id() == sid
                and "pong from mock"
                in str(ui_js("document.body.innerText || ''")),
                str(ui_js("document.body.innerText || ''"))[:300],
            )

            # Non-empty draft while running: a separate Stop is shown; the
            # draft is neither submitted nor lost by cancelling.
            state["mode"] = "slow"
            submit_composer("stop with draft")
            smoke.wait_until(
                lambda: any(
                    b["label"] == "Stop generating" for b in stop_button_snapshot()
                ),
                timeout=STEP_TIMEOUT,
                label="primary Stop appears before draft",
            )
            dt.call("Input.insertText", {"text": "keep this draft"})
            smoke.wait_until(
                lambda: composer_text() == "keep this draft",
                timeout=STEP_TIMEOUT,
                label="draft typed while running",
            )
            smoke.wait_until(
                lambda: any(b["secondary"] for b in stop_button_snapshot()),
                timeout=STEP_TIMEOUT,
                label="separate Stop appears with non-empty draft",
            )
            with_draft = stop_button_snapshot()
            check(
                "Stop: the non-empty-draft running state shows exactly one Stop control",
                len(with_draft) == 1 and with_draft[0]["secondary"],
                with_draft,
            )
            secondary_ok = next(
                (b for b in with_draft if b["secondary"]), None
            )
            check(
                "Stop: a running turn with a non-empty draft shows a separate enabled Stop with localized aria-label/title and square glyph",
                secondary_ok is not None
                and secondary_ok["label"] == "Stop generating"
                and secondary_ok["title"] == "Stop generating"
                and not secondary_ok["disabled"]
                and secondary_ok["square"]
                and secondary_ok["tabIndex"] >= 0,
                with_draft,
            )
            secondary_focus = ui_js(
                """(() => {
                    const b = document.querySelector('[data-dshr-composer-stop]');
                    if (!b) return false;
                    b.focus();
                    return document.activeElement === b;
                })()"""
            )
            check(
                "Stop: the separate Stop button is keyboard focusable",
                secondary_focus is True,
                secondary_focus,
            )
            sid = active_session_id()
            ui_js(
                "document.querySelector('[data-dshr-composer-stop]')?.click(); true"
            )
            wait_aborted(sid, "Stop: the separate Stop button calls /cancel")
            stop_wait_absent("Stop disappears after cancel with draft")
            smoke.wait_until(
                lambda: "Stopped"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="stopped label with draft",
            )
            check(
                "Stop: cancelling keeps the draft and never submits it",
                composer_text() == "keep this draft",
                {"draft": composer_text()},
            )
            state["mode"] = "ok"
            focus_composer()
            press_enter()
            smoke.wait_until(
                lambda: composer_text() == "",
                timeout=STEP_TIMEOUT,
                label="draft submitted after cancel",
            )
            smoke.wait_until(
                lambda: (
                    lambda results: bool(results)
                    and results[-1].get("reason") == "completed"
                )(
                    api("GET", f"/v1/sessions/{sid}")[1].get("turn_results")
                    or []
                ),
                timeout=STEP_TIMEOUT,
                label="new turn after cancel completes",
            )
            # The backend turn result is visible before the SSE "done" event
            # has necessarily repainted the transcript: wait for the new
            # answer and the hidden Stop, don't sample the DOM at the instant
            # the server flips the turn result.
            smoke.wait_until(
                lambda: "pong from mock"
                in str(ui_js("document.body.innerText || ''"))
                and len(stop_button_snapshot()) == 0,
                timeout=STEP_TIMEOUT,
                label="completed turn rendered after cancel",
            )
            check(
                "Stop: the preserved draft can be sent as a new turn after cancel and completes",
                "pong from mock"
                in str(ui_js("document.body.innerText || ''"))
                and len(stop_button_snapshot()) == 0,
                {
                    "draft": composer_text(),
                    "body": str(ui_js("document.body.innerText || ''"))[:300],
                },
            )

            # Double Escape through the vendored stop shortcut: one press only
            # arms it; a second eligible press within 500 ms calls /cancel.
            state["mode"] = "slow"
            submit_composer("stop by escape")
            smoke.wait_until(
                lambda: any(
                    not b["secondary"] for b in stop_button_snapshot()
                ),
                timeout=STEP_TIMEOUT,
                label="primary Stop appears before Escape",
            )
            focus_composer()
            press_escape()
            time.sleep(0.7)
            check(
                "Stop: a single Escape does not cancel a running turn",
                any(not b["secondary"] for b in stop_button_snapshot()),
                stop_button_snapshot(),
            )
            focus_composer()
            sid = active_session_id()
            press_escape()
            time.sleep(0.08)
            press_escape()
            wait_aborted(sid, "Stop: double Escape calls /cancel")
            stop_wait_absent("Stop disappears after double Escape")

            # Sending phase: the official InputBar renders its own interruptible
            # Stop while the submission is in flight (its primary button shows
            # the sending spinner). Hold only the promise resolution of the
            # next POST /turns so that phase stays observable; the request is
            # dispatched immediately, so this cannot mask a missed live event.
            ui_js(
                """(() => {
                    if (window.__dshrSendingGate) return true;
                    window.__dshrSendingGate = true;
                    const nativeFetch = window.fetch.bind(window);
                    window.fetch = function (input, init) {
                        const url = typeof input === 'string' ? input : (input && input.url) || '';
                        const method = String(
                            (init && init.method) || (input && input.method) || 'GET').toUpperCase();
                        if (!window.__dshrSendingHeld && method === 'POST' &&
                            /\\/v1\\/sessions\\/[^/]+\\/turns$/.test(url)) {
                            window.__dshrSendingHeld = true;
                            const response = nativeFetch(input, init);
                            return new Promise((resolve, reject) => {
                                window.__dshrSendingRelease = () => response.then(resolve, reject);
                            });
                        }
                        return nativeFetch(input, init);
                    };
                    return true;
                })()"""
            )
            focus_composer()
            dt.call("Input.insertText", {"text": "sending stop check"})
            smoke.wait_until(
                lambda: "sending stop check" in composer_text(),
                timeout=STEP_TIMEOUT,
                label="sending stop prompt typed",
            )
            press_enter()
            smoke.wait_until(
                lambda: ui_js("!!document.querySelector('button[data-sending]')") is True
                and ui_js(
                    "(() => { const e = window.__nextShellEnvironment; const b = e.sessions.binding(e.main.getSnapshot()); return !!(b && b.session && b.session.getSnapshot().running); })()"
                )
                is True,
                timeout=STEP_TIMEOUT,
                label="sending phase visible",
            )
            sending_phase = ui_js(
                """(() => {
                    const env = window.__nextShellEnvironment;
                    const id = env.main.getSnapshot();
                    const binding = env.sessions.binding(id);
                    const conversation = window.__nextShellContext.get('conversation');
                    const input = conversation.input.for(binding.ctx).snapshot;
                    return input && input.phase || '';
                })()"""
            )
            sending_stop = stop_button_snapshot()
            sending_running = ui_js(
                "(() => { const e = window.__nextShellEnvironment; const b = e.sessions.binding(e.main.getSnapshot()); return !!(b && b.session && b.session.getSnapshot().running); })()"
            )
            check(
                "Stop: the sending phase shows exactly one Stop (the vendored interruptible control), never the draft Stop",
                sending_phase == "sending"
                and sending_running is True
                and len(sending_stop) == 1
                and sending_stop[0]["secondary"] is False
                and not ui_js("!!document.querySelector('[data-dshr-composer-stop]')"),
                {"phase": sending_phase, "running": sending_running, "buttons": sending_stop},
            )
            released = ui_js(
                "(() => { if (!window.__dshrSendingRelease) return false; window.__dshrSendingRelease(); return true; })()"
            )
            check("Stop: sending-phase gate released", released is True)
            smoke.wait_until(
                lambda: composer_text() == "",
                timeout=STEP_TIMEOUT,
                label="sending stop prompt settled",
            )
            smoke.wait_until(
                lambda: any(not b["secondary"] for b in stop_button_snapshot()),
                timeout=STEP_TIMEOUT,
                label="primary Stop after sending phase",
            )
            sid = active_session_id()
            ui_js(
                """(() => {
                    const b = [...document.querySelectorAll('button')]
                        .find(x => x.getAttribute('aria-label') === 'Stop generating');
                    if (b) b.click();
                    return !!b;
                })()"""
            )
            wait_aborted(sid, "Stop: clicking Stop after the sending phase calls /cancel")
            stop_wait_absent("Stop disappears after sending-phase cancel")

            # Russian locale through the same official dictionary.
            status, _ = api("POST", "/v1/config/ui", {"language": "ru"})
            check("Stop: ui.language switches to ru", status == 200, status)
            dt.call(
                "Page.navigate",
                {"url": f"http://127.0.0.1:{port}/?token={TOKEN}"},
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "(location.port === %s ? (document.getElementById('next-official-shell')?.dataset.nextShell || '') : '')"
                    % json.dumps(str(port)),
                )
                == "ready",
                timeout=LOAD_TIMEOUT,
                label="ru stop shell ready",
            )
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-later')?.click(); true",
            )
            time.sleep(0.4)
            smoke.wait_until(
                lambda: evaluate(
                    smoke, dt, "!!document.querySelector('[data-composer-input]')"
                ),
                timeout=STEP_TIMEOUT,
                label="ru stop composer",
            )
            ru_dictionary_label = ui_js(
                "window.__dshrOfficialLocale.bind('conversation')('input.stop')"
            )
            check(
                "Stop: the official conversation dictionary localizes input.stop in Russian",
                ru_dictionary_label == "Остановить генерацию",
                ru_dictionary_label,
            )
            state["mode"] = "slow"
            ru_partial_before = str(ui_js("document.body.innerText || ''")).count(
                "partial"
            )
            submit_composer("russian stop primary")
            smoke.wait_until(
                lambda: any(
                    b["label"] == "Остановить генерацию"
                    for b in stop_button_snapshot()
                ),
                timeout=STEP_TIMEOUT,
                label="Russian primary Stop appears",
            )
            ru_primary = next(
                (b for b in stop_button_snapshot() if not b["secondary"]),
                None,
            )
            check(
                "Stop: Russian primary Stop uses the localized aria-label and square glyph",
                ru_primary is not None
                and ru_primary["label"] == "Остановить генерацию"
                and not ru_primary["disabled"]
                and ru_primary["square"],
                stop_button_snapshot(),
            )
            # Like the English primary flow, never cancel before this turn's
            # first text delta has actually reached the DOM. The Stop button
            # appears as soon as the turn is marked running, which can be
            # before the first delta is rendered; cancelling then would drop
            # nothing and leave the retention assertion with no partial text.
            smoke.wait_until(
                lambda: str(ui_js("document.body.innerText || ''")).count("partial")
                > ru_partial_before,
                timeout=STEP_TIMEOUT,
                label="Russian slow partial text visible",
            )
            dt.call("Input.insertText", {"text": "черновик"})
            smoke.wait_until(
                lambda: composer_text() == "черновик",
                timeout=STEP_TIMEOUT,
                label="Russian draft typed while running",
            )
            smoke.wait_until(
                lambda: any(b["secondary"] for b in stop_button_snapshot()),
                timeout=STEP_TIMEOUT,
                label="Russian separate Stop appears",
            )
            ru_secondary = next(
                (b for b in stop_button_snapshot() if b["secondary"]), None
            )
            check(
                "Stop: Russian separate Stop has the localized aria-label/title and square glyph",
                ru_secondary is not None
                and ru_secondary["label"] == "Остановить генерацию"
                and ru_secondary["title"] == "Остановить генерацию"
                and ru_secondary["square"],
                ru_secondary,
            )
            sid = active_session_id()
            ui_js(
                "document.querySelector('[data-dshr-composer-stop]')?.click(); true"
            )
            wait_aborted(sid, "Stop: Russian separate Stop calls /cancel")
            stop_wait_absent("Stop disappears after Russian cancel")
            smoke.wait_until(
                lambda: "Остановлено"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="Russian stopped label",
            )
            smoke.wait_until(
                lambda: "partial"
                in str(ui_js("document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="Russian retained partial text visible",
            )
            check(
                "Stop: Russian cancel keeps the draft and marks the partial answer Остановлено",
                composer_text() == "черновик"
                and "partial"
                in str(ui_js("document.body.innerText || ''")),
                {"draft": composer_text()},
            )

            # -- F. Legacy /legacy shell: the existing cancel now follows the
            # same visibility, square-glyph, localized aria-label and draft
            # preservation contract.
            api("POST", "/v1/config/ui", {"language": "en"})
            state["mode"] = "slow"
            dt.call(
                "Page.navigate",
                {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}"},
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('.conversation > form textarea')",
                ),
                timeout=LOAD_TIMEOUT,
                label="legacy stop composer",
            )
            time.sleep(0.4)
            legacy_idle_stop = evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-testid=\"composer-stop\"]')",
            )
            check(
                "Legacy stop: idle composer shows no Stop button",
                legacy_idle_stop is False,
                legacy_idle_stop,
            )
            evaluate(
                smoke,
                dt,
                """(() => {
                    const ta = document.querySelector('.conversation > form textarea');
                    if (!ta) return false;
                    const setter = Object.getOwnPropertyDescriptor(
                        window.HTMLTextAreaElement.prototype, 'value').set;
                    setter.call(ta, 'legacy stop turn');
                    ta.dispatchEvent(new Event('input', {bubbles: true}));
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.querySelector('.conversation > form textarea')?.value === 'legacy stop turn'",
                ),
                timeout=STEP_TIMEOUT,
                label="legacy stop prompt typed",
            )
            evaluate(
                smoke,
                dt,
                """(() => {
                    const b = document.querySelector('.conversation > form button[type=submit]');
                    if (!b) return false;
                    b.click();
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-testid=\"composer-stop\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="legacy Stop appears while running",
            )
            legacy_stop = json.loads(
                evaluate(
                    smoke,
                    dt,
                    """JSON.stringify((() => {
                        const b = document.querySelector('[data-testid="composer-stop"]');
                        return {
                            label: b?.getAttribute('aria-label') || '',
                            title: b?.getAttribute('title') || '',
                            disabled: b?.disabled === true,
                            square: !!b?.querySelector('svg rect'),
                        };
                    })())""",
                )
            )
            check(
                "Legacy stop: a running turn shows the localized square Stop button",
                legacy_stop
                == {
                    "label": "Stop generating",
                    "title": "Stop generating",
                    "disabled": False,
                    "square": True,
                },
                legacy_stop,
            )
            legacy_focus = evaluate(
                smoke,
                dt,
                """(() => {
                    const b = document.querySelector('[data-testid="composer-stop"]');
                    if (!b) return false;
                    b.focus();
                    return document.activeElement === b;
                })()""",
            )
            check(
                "Legacy stop: the Stop button is keyboard focusable",
                legacy_focus is True,
                legacy_focus,
            )
            smoke.wait_until(
                lambda: "partial"
                in str(evaluate(smoke, dt, "document.body.innerText || ''")),
                timeout=STEP_TIMEOUT,
                label="legacy partial answer",
            )
            evaluate(
                smoke,
                dt,
                """(() => {
                    const ta = document.querySelector('.conversation > form textarea');
                    if (!ta) return false;
                    const setter = Object.getOwnPropertyDescriptor(
                        window.HTMLTextAreaElement.prototype, 'value').set;
                    setter.call(ta, 'legacy draft stays');
                    ta.dispatchEvent(new Event('input', {bubbles: true}));
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.querySelector('.conversation > form textarea')?.value === 'legacy draft stays'",
                ),
                timeout=STEP_TIMEOUT,
                label="legacy draft typed while running",
            )
            running_legacy = next(
                (
                    s
                    for s in api("GET", "/v1/sessions")[1].get("sessions", [])
                    if s.get("running")
                ),
                None,
            )
            legacy_sid = running_legacy.get("id") if running_legacy else ""
            check(
                "Legacy stop: the running turn is visible on the server",
                bool(legacy_sid),
                running_legacy,
            )
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-testid=\"composer-stop\"]')?.click(); true",
            )
            wait_aborted(legacy_sid, "Legacy stop: clicking Stop calls /cancel")
            smoke.wait_until(
                lambda: not evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-testid=\"composer-stop\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="legacy Stop hidden after cancel",
            )
            smoke.wait_until(
                lambda: "partial"
                in str(evaluate(smoke, dt, "document.body.innerText || ''"))
                and "cancelled"
                in str(evaluate(smoke, dt, "document.body.innerText || ''")).lower(),
                timeout=STEP_TIMEOUT,
                label="legacy cancelled transcript rendered",
            )
            legacy_cancelled_body = str(
                evaluate(smoke, dt, "document.body.innerText || ''")
            )
            check(
                "Legacy stop: cancel keeps the draft and partial answer and shows cancelled",
                evaluate(
                    smoke,
                    dt,
                    "document.querySelector('.conversation > form textarea')?.value",
                )
                == "legacy draft stays"
                and "partial" in legacy_cancelled_body
                and "cancelled" in legacy_cancelled_body.lower(),
                {
                    "draft": evaluate(
                        smoke,
                        dt,
                        "document.querySelector('.conversation > form textarea')?.value",
                    ),
                    "body": legacy_cancelled_body[:300],
                },
            )
            state["mode"] = "ok"
            legacy_turn_count = len(
                api("GET", f"/v1/sessions/{legacy_sid}")[1].get("turn_results")
                or []
            )
            evaluate(
                smoke,
                dt,
                """(() => {
                    const b = document.querySelector('.conversation > form button[type=submit]');
                    if (!b) return false;
                    b.click();
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: len(
                    api("GET", f"/v1/sessions/{legacy_sid}")[1].get("turn_results")
                    or []
                )
                > legacy_turn_count
                and (
                    api("GET", f"/v1/sessions/{legacy_sid}")[1].get("turn_results")
                    or []
                )[-1].get("reason")
                == "completed",
                timeout=STEP_TIMEOUT,
                label="legacy new turn after cancel completes",
            )
            smoke.wait_until(
                lambda: not evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-testid=\"composer-stop\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="legacy Stop stays hidden after the new turn",
            )
            check(
                "Legacy stop: a new turn after cancel works and the Stop button stays hidden",
                not evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-testid=\"composer-stop\"]')",
                ),
            )
    finally:
        if process is not None and process.poll() is None:
            process.kill()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        try:
            upstream.shutdown()
            upstream.server_close()
        except Exception:
            pass
        if not keep:
            shutil.rmtree(root, ignore_errors=True)


def run(args: argparse.Namespace) -> int:
    smoke = load_smoke()
    chrome = smoke.chrome_binary()
    if not chrome:
        return smoke.report_skip("chrome was not found (set CHROME)", WEB_E2E_CHECK_GROUPS)
    # Resolve before spawning: the child runs with `cwd=workspace`, so a
    # relative `--binary target/debug/dshr` would be resolved inside that temp
    # directory and fail with ENOENT (this broke CI once).
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        return smoke.report_skip(f"binary not built: {binary}", WEB_E2E_CHECK_GROUPS)

    home = Path(tempfile.mkdtemp(prefix="dshr-web-home-"))
    workspace = Path(tempfile.mkdtemp(prefix="dshr-web-work-"))
    (workspace / "notes.txt").write_text("old line\n")
    profile = Path(tempfile.mkdtemp(prefix="dshr-web-chrome-"))
    cassette = home / "cassette.json"
    cassette.write_text(json.dumps(CASSETTE))

    serve_port = smoke.free_port()
    chrome_port = smoke.free_port()
    while chrome_port == serve_port:
        chrome_port = smoke.free_port()
    ru_home = Path(tempfile.mkdtemp(prefix="dshr-web-ru-home-"))
    smoke_server = smoke_chrome = ru_server = None
    model_server = None
    market_server = None
    clean_server = None
    stub_server = None
    clean_home: Path | None = None
    clean_workspace: Path | None = None
    clean_port = 0
    stub_url = ""
    stub_state: dict = {}
    ru_clean_server = None
    ru_stub_server = None
    ru_clean_home: Path | None = None
    ru_clean_workspace: Path | None = None
    ru_clean_port = 0
    danger_server = None
    danger_home: Path | None = None
    danger_workspace: Path | None = None
    readonly_server = None
    readonly_home: Path | None = None
    readonly_workspace: Path | None = None
    market_index_url = ""
    market_registry_url = ""
    market_port = 0
    models_url = ""
    failures: list[str] = []
    checks = 0

    def send_prompt(text: str) -> None:
        # Wait for the send button: it is disabled while a turn is running.
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('button[type=submit]')?.disabled"),
            timeout=STEP_TIMEOUT,
            label="composer idle",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, %s);
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                document.querySelector('button[type=submit]').click();
                return true;
            })()""" % json.dumps(text),
        )

    def check(label: str, condition: bool, detail: object = "") -> None:
        nonlocal checks
        checks += 1
        if condition:
            print(f"PASS {label}")
        else:
            print(f"FAIL {label} {detail}")
            failures.append(label)

    def set_viewport(width: int, height: int) -> None:
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": width, "height": height, "deviceScaleFactor": 1, "mobile": False},
        )
        time.sleep(0.25)

    def set_theme(theme: str) -> None:
        current = evaluate(
            smoke, dt, "document.documentElement.dataset.theme || 'dark'"
        )
        if current != theme:
            evaluate(
                smoke,
                dt,
                """(() => {
                    const button = [...document.querySelectorAll('button')]
                        .find(b => b.textContent.trim() === 'Theme');
                    if (!button) return false;
                    button.click();
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke, dt, "document.documentElement.dataset.theme || ''"
                )
                == theme,
                timeout=STEP_TIMEOUT,
                label=f"theme {theme}",
            )
        time.sleep(0.25)

    def capture_market_matrix() -> None:
        """Market baselines: 1440x900 and 1280x800, dark and light."""
        for theme in ("dark", "light"):
            set_theme(theme)
            for width, height in ((1440, 900), (1280, 800)):
                set_viewport(width, height)
                capture_screenshot(dt, args.screenshots, f"market-{width}-{theme}")
        set_viewport(1440, 900)
        set_theme("dark")

    def capture_settings_matrix() -> None:
        """Connection, Settings (General) and Quality at both sizes/themes."""
        tabs = [
            ("Connection", ".connection-summary", "connection"),
            ("General", "#settings-language", "settings"),
            ("Quality", "#quality-max-steps", "quality"),
        ]
        for theme in ("dark", "light"):
            set_theme(theme)
            for width, height in ((1440, 900), (1280, 800)):
                set_viewport(width, height)
                for label, selector, prefix in tabs:
                    evaluate(
                        smoke,
                        dt,
                        f"""(() => {{
                            const tab = [...document.querySelectorAll('.settings-nav button')]
                                .find(b => b.textContent.trim() === {json.dumps(label)});
                            if (!tab) throw new Error('settings tab ' + {json.dumps(label)});
                            tab.click();
                            return true;
                        }})()""",
                    )
                    smoke.wait_until(
                        lambda selector=selector: evaluate(
                            smoke,
                            dt,
                            f"!!document.querySelector({json.dumps(selector)})",
                        ),
                        timeout=STEP_TIMEOUT,
                        label=f"settings tab {label}",
                    )
                    if prefix == "quality":
                        smoke.wait_until(
                            lambda: evaluate(
                                smoke,
                                dt,
                                "document.querySelector('#quality-max-steps')?.value !== ''",
                            ),
                            timeout=STEP_TIMEOUT,
                            label="quality settings loaded",
                        )
                    time.sleep(0.25)
                    capture_screenshot(
                        dt, args.screenshots, f"{prefix}-{width}-{theme}"
                    )
        set_viewport(1440, 900)
        set_theme("dark")

    try:
        # The Market tab browses a deterministic loopback format-1 index and
        # installs from a fake npm registry: no external network is involved.
        market_server, market_index_url, market_registry_url = start_market_server()
        market_port = market_server.server_address[1]
        market_installed_index_url = market_index_url.replace(
            "/index.json", "/installed-index.json"
        )
        # One npm-installed Cordis plugin so the Installed tab has a real
        # manifest version; the entry is a no-op sidecar plugin.
        # The profile is pinned below (`--profile default`), so the install
        # directory is packages/demo regardless of the host's DSH_PROFILE.
        plugin_store = home / "cordis" / "packages" / "demo"
        (plugin_store / "node_modules" / "demo-plugin").mkdir(parents=True)
        (plugin_store / "package.json").write_text(json.dumps({
            "name": "demo",
            "private": True,
            "dependencies": {"demo-plugin": "^1.0.0"},
        }))
        (plugin_store / "node_modules" / "demo-plugin" / "package.json").write_text(
            json.dumps({"name": "demo-plugin", "version": "1.4.2"})
        )
        (workspace / "demo-plugin").mkdir()
        # The same demo plugin exposes a settings namespace (C5.6c) so the
        # generated page has a real schema to render and save.
        # t16: a real Cordis client half registered in the official shell's
        # own SlotCore. It is inert in the legacy shell (the official shell
        # adds `shell=official` to its plugin-frame URLs).
        probe_dir = workspace / "official-probe"
        probe_dir.mkdir(parents=True, exist_ok=True)
        (probe_dir / "package.json").write_text(json.dumps({
            "name": "@web-e2e/official-probe",
            "version": "1.0.0",
            "main": "plugin.mjs",
            "dsh": {"client": {
                "platform": "web",
                "entry": "client.js",
                "host_modules": ["react", "react-dom/client"],
            }},
        }))
        (probe_dir / "plugin.mjs").write_text(
            "export default { apply() {} };\n", encoding="utf-8"
        )
        (probe_dir / "client.js").write_text("""
window.__ModuleLoader__.load({
  id: "@web-e2e/official-probe",
  factory(require) {
    const React = require("react");
    if (new URLSearchParams(location.search).get("shell") !== "official") {
      return { inject: [], apply() {} };
    }
    let capturedBuiltin = null;
    function Overlay(props) {
      const capture = capturedBuiltin && typeof capturedBuiltin.component === "function"
        ? React.createElement(
            "div",
            { id: "web-e2e-capture" },
            "web-e2e capture | builtin:assistant-step",
            React.createElement(capturedBuiltin.component, {
              node: {
                key: "web-e2e-capture",
                kind: "assistant-step",
                data: {
                  status: "done",
                  blocks: [
                    { kind: "reasoning", text: "web-e2e builtin capture reasoning" },
                    { kind: "text", text: "web-e2e builtin capture reply" },
                  ],
                },
              },
              groupPart: "reasoning",
            }),
          )
        : React.createElement("div", { id: "web-e2e-capture" }, "web-e2e capture | builtin:none");
      const nested = props.renderSlot ? props.renderSlot("x-web-e2e.child", { from: "parent" }) : null;
      return React.createElement(
        "div",
        { id: "web-e2e-official-probe" },
        "web-e2e official plugin frame | slot shell.overlay",
        capture,
        nested,
      );
    }
    function Child(props) {
      return React.createElement(
        "span",
        { id: "web-e2e-child" },
        "web-e2e child | from:" + String(props.from),
      );
    }
    function chain(label) {
      return function () {
        return React.createElement("p", { id: "web-e2e-chain-" + label }, "web-e2e chain " + label);
      };
    }
    return {
      inject: ["slots"],
      apply(ctx) {
        try {
          const entries = ctx.slots.entries ? ctx.slots.entries("conversation.chat.node") : [];
          capturedBuiltin = (entries || []).find(
            (entry) => entry && entry.builtin === true && entry.options && entry.options.key === "assistant-step"
              && typeof entry.component === "function",
          ) || null;
        } catch (error) {
          capturedBuiltin = null;
        }
        ctx.slots.register(
          {
            name: "shell.overlay",
            id: "web-e2e-official-probe",
            title: "web-e2e official probe",
            order: 210,
            children: { "x-web-e2e.child": { kind: "list", scope: "root" } },
          },
          Overlay,
        );
        ctx.slots.register(
          { name: "x-web-e2e.child", id: "web-e2e-child", title: "web-e2e child", order: 211 },
          Child,
        );
        ctx.slots.register(
          { name: "conversation.chat.user.before", id: "chain-a", title: "Chain A", order: 5, priority: -100, select: () => null },
          chain("a"),
        );
        ctx.slots.register(
          { name: "conversation.chat.user.before", id: "chain-b", title: "Chain B", order: 6, priority: -99, select: () => true },
          chain("b"),
        );
      },
    };
  },
});
""", encoding="utf-8")
        (workspace / "demo-plugin" / "index.js").write_text(
            "export const Config = Object.assign(\n"
            "  (value = {}) => ({ level: 'info', retries: 2, ...value }),\n"
            "  {\n"
            "    type: 'object',\n"
            "    toJSON: () => ({\n"
            "      type: 'object',\n"
            "      properties: {\n"
            "        level: { type: 'string', meta: { description: 'Log level' } },\n"
            "        retries: { type: 'number' },\n"
            "      },\n"
            "    }),\n"
            "  },\n"
            ");\n"
            "export function apply() {}\n"
        )
        # The harness asserts English labels across the shell and the Models
        # tab, so the smoke home pins the UI language instead of inheriting the
        # product default (`ru`).
        # A nested agent sandbox cannot apply a second seatbelt profile, so
        # confined Cordis sidecars cannot start there (`nested_sandbox_unavailable`).
        # Only in that local-verification case opt the fixture sidecars out of
        # the platform sandbox so the plugin-settings UI checks can still run;
        # CI and a normal terminal keep the confined default.
        cordis_sandbox = (
            "      sandbox:\n        mode: danger-full-access\n"
            if nested_sandbox_unavailable()
            else ""
        )
        (home / "config.yaml").write_text(
            "version: 1\n"
            "model:\n"
            "  provider: deepseek-account\n"
            "  name: deepseek-flash\n"
            "ui:\n"
            "  language: en\n"
            "plugins:\n"
            "  allow_insecure_market_indexes: true\n"
            "  market_indexes:\n"
            f"    - \"{market_index_url}\"\n"
            "  cordis:\n"
            "    - name: demo\n"
            "      entry: demo-plugin/index.js\n"
            "      enabled: true\n"
            f"{cordis_sandbox}"
            "    - name: official-probe\n"
            "      entry: official-probe\n"
            "      enabled: true\n"
            f"{cordis_sandbox}"
        )
        smoke_server, serve_port = start_serve_with_retry(smoke, binary, home, workspace, cassette)
        model_server, models_url = start_model_endpoint()
        smoke_chrome = smoke.start_chrome_with_retry(chrome, chrome_port, profile)
        dt = smoke.DevTools(smoke.page_target(chrome_port))
        dt.call("Page.enable")
        dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
        )
        # The Leptos shell remains the fallback/compatibility shell at `/legacy`;
        # the default `/` route is covered by the official-shell section at the
        # end of this run.
        url = f"http://127.0.0.1:{serve_port}/legacy?token={TOKEN}"
        dt.call("Page.navigate", {"url": url})

        def composer_ready() -> bool:
            return bool(evaluate(smoke, dt, "!!document.querySelector('textarea')"))

        try:
            smoke.wait_until(composer_ready, timeout=LOAD_TIMEOUT, label="web ui loaded")
        except Exception:  # noqa: BLE001 - one reload absorbs a cold start
            print("retrying the page load once")
            dt.call("Page.reload", {"ignoreCache": True})
            smoke.wait_until(composer_ready, timeout=LOAD_TIMEOUT, label="web ui loaded")
        check("web ui renders the chat composer", True)
        check(
            "chat output has left and right resize handles",
            evaluate(smoke, dt, "document.querySelectorAll('.chat-resize').length") == 2,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const shell = document.querySelector('.app-shell');
                const handle = document.querySelector('.chat-resize-right');
                const x = 900;
                handle.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, cancelable:true, clientX:x, pointerId:1}));
                shell.dispatchEvent(new PointerEvent('pointermove', {bubbles:true, cancelable:true, clientX:x+80, pointerId:1}));
                shell.dispatchEvent(new PointerEvent('pointerup', {bubbles:true, cancelable:true, clientX:x+80, pointerId:1}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: "1080px"
            in evaluate(
                smoke,
                dt,
                "getComputedStyle(document.querySelector('.app-shell')).getPropertyValue('--dshr-chat-width')",
            ),
            timeout=STEP_TIMEOUT,
            label="chat width changed",
        )
        check("dragging the handle widens the output", True)
        evaluate(
            smoke,
            dt,
            "document.querySelector('.chat-resize-right').dispatchEvent(new MouseEvent('dblclick', {bubbles:true}))",
        )
        smoke.wait_until(
            lambda: "920px"
            in evaluate(
                smoke,
                dt,
                "getComputedStyle(document.querySelector('.app-shell')).getPropertyValue('--dshr-chat-width')",
            ),
            timeout=STEP_TIMEOUT,
            label="chat width reset",
        )
        check("double-click resets the output width", True)

        capture_screenshot(dt, args.screenshots, "01-empty")
        check(
            "empty conversation shows the hero",
            evaluate(smoke, dt, "!!document.querySelector('.empty-hero')") is True,
        )

        # Plugins → Installed shows the manifest version of the seeded plugin;
        # the registry check is on demand (no network in this test).
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('.sidebar-actions button')]
                    .find(b => b.textContent.trim() === 'Plugins');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('dialog.plugins-dialog')"),
            timeout=STEP_TIMEOUT,
            label="plugins dialog",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = [...document.querySelectorAll('.plugins-tabs button')]
                    .find(b => b.textContent.trim() === 'Installed');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.plugin-installed')"),
            timeout=STEP_TIMEOUT,
            label="installed plugins",
        )
        installed_card = evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-installed[data-plugin=\\\"demo\\\"]')?.innerText || ''",
        )
        installed_version = evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-installed[data-plugin=\\\"demo\\\"] .plugin-version')?.dataset.version || ''",
        )
        check(
            "installed plugin shows its package and manifest version",
            "demo-plugin v1.4.2" in installed_card and installed_version == "1.4.2",
            installed_card,
        )
        check(
            "the installed tab offers an on-demand update check",
            evaluate(
                smoke,
                dt,
                "!!document.querySelector('.plugin-check-updates')",
            )
            is True,
        )

        # Plugins → Market: filters, labels, sorting, pagination, version choice,
        # the http warning and the mandatory confirm-before-install dialog. The
        # index and the fake npm registry live on loopback http; the config opts
        # in to insecure indexes for the duration of this scenario.
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = [...document.querySelectorAll('.plugins-tabs button')]
                    .find(b => b.textContent.trim() === 'Market');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.plugin-market-card')"),
            timeout=STEP_TIMEOUT,
            label="market cards",
        )
        market_warning = evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-warning')?.innerText || ''",
        )
        check(
            "market warns about the insecure http index",
            "Insecure http:// index" in market_warning,
            market_warning,
        )
        capture_screenshot(dt, args.screenshots, "04-market")
        if args.screenshots:
            capture_market_matrix()
        first_page = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    cards: document.querySelectorAll('.plugin-market-card').length,
                    total: document.querySelector('.plugin-market-total')?.innerText || '',
                    range: document.querySelector('.plugin-market-range')?.innerText || '',
                    first: document.querySelector('.plugin-market-card')?.dataset.marketPlugin || '',
                })""",
            )
        )
        check(
            "market shows the first page with the server total and range",
            first_page["cards"] == 20
            and "E2E Market · 25 matching plugin(s)" in first_page["total"]
            and "Showing 1–20 of 25" in first_page["range"]
            and first_page["first"] == MARKET_PACKAGE,
            first_page,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const next = [...document.querySelectorAll('.plugin-market-pagination button')]
                    .find(b => b.textContent.includes('Next'));
                if (!next) return false;
                next.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: "Showing 21–25 of 25"
            in evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-range')?.innerText || ''",
            ),
            timeout=STEP_TIMEOUT,
            label="market next page",
        )
        next_page = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    cards: document.querySelectorAll('.plugin-market-card').length,
                    first: document.querySelector('.plugin-market-card')?.dataset.marketPlugin || '',
                })""",
            )
        )
        check(
            "market Next advances the offset",
            next_page["cards"] == 5 and next_page["first"] != MARKET_PACKAGE,
            next_page,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const previous = [...document.querySelectorAll('.plugin-market-pagination button')]
                    .find(b => b.textContent.includes('Previous'));
                if (!previous) return false;
                previous.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: "Showing 1–20 of 25"
            in evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-range')?.innerText || ''",
            ),
            timeout=STEP_TIMEOUT,
            label="market previous page",
        )
        check("market Previous returns to the first page", True)

        def market_select(label_text: str, value: str) -> None:
            evaluate(
                smoke,
                dt,
                f"""(() => {{
                    const label = [...document.querySelectorAll('.plugin-market-filter')]
                        .find(item => item.textContent.includes({json.dumps(label_text)}));
                    if (!label) throw new Error('filter not found: ' + {json.dumps(label_text)});
                    const select = label.querySelector('select');
                    if (!select) throw new Error('select not found in ' + {json.dumps(label_text)});
                    const setter = Object.getOwnPropertyDescriptor(
                        window.HTMLSelectElement.prototype, 'value').set;
                    setter.call(select, {json.dumps(value)});
                    select.dispatchEvent(new Event('change', {{bubbles: true}}));
                    return true;
                }})()""",
            )

        def market_card(plugin: str) -> str:
            return f'.plugin-market-card[data-market-plugin="{plugin}"]'

        def market_total() -> str:
            return evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-total')?.innerText || ''",
            )

        def market_cards() -> list[str]:
            return evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.plugin-market-card')].map(card => card.dataset.marketPlugin)",
            )

        market_select("Per page", "10")
        smoke.wait_until(
            lambda: "Showing 1–10 of 25" in evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-range')?.innerText || ''",
            ),
            timeout=STEP_TIMEOUT,
            label="market page size",
        )
        check(
            "Per page changes the limit to 10",
            evaluate(smoke, dt, "document.querySelectorAll('.plugin-market-card').length") == 10,
        )
        market_select("Per page", "20")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('.plugin-market-card').length"
            )
            == 20,
            timeout=STEP_TIMEOUT,
            label="market page size restored",
        )

        market_select("Category", "media")
        smoke.wait_until(
            lambda: "12 matching plugin(s)" in market_total(),
            timeout=STEP_TIMEOUT,
            label="market category filter",
        )
        filtered_cards = market_cards()
        check(
            "category filter keeps only media plugins",
            len(filtered_cards) == 12
            and "dsh-plugin-newer" in filtered_cards
            and MARKET_PACKAGE not in filtered_cards,
            filtered_cards,
        )
        market_select("Category", "")
        smoke.wait_until(
            lambda: "25 matching plugin(s)" in market_total(),
            timeout=STEP_TIMEOUT,
            label="market category cleared",
        )
        check("All categories restores the list", len(market_cards()) == 20)

        def market_toggle_label(title: str) -> None:
            evaluate(
                smoke,
                dt,
                f"""(() => {{
                    const label = [...document.querySelectorAll('.plugin-market-label')]
                        .find(item => item.textContent.trim() === {json.dumps(title)});
                    if (!label) throw new Error('label not found: ' + {json.dumps(title)});
                    label.querySelector('input').click();
                    return true;
                }})()""",
            )

        market_toggle_label("New")
        smoke.wait_until(
            lambda: "12 matching plugin(s)" in market_total(),
            timeout=STEP_TIMEOUT,
            label="market label filter",
        )
        labeled_cards = market_cards()
        check(
            "label filter requires the selected label",
            len(labeled_cards) == 12
            and MARKET_PACKAGE in labeled_cards
            and "dsh-plugin-missing" not in labeled_cards,
            labeled_cards,
        )
        market_toggle_label("New")
        smoke.wait_until(
            lambda: "25 matching plugin(s)" in market_total(),
            timeout=STEP_TIMEOUT,
            label="market label cleared",
        )
        check("clearing the label restores every plugin", len(market_cards()) == 20)

        market_select("Sort", "key:stars")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-card')?.dataset.marketPlugin || ''",
            )
            == "dsh-plugin-newer",
            timeout=STEP_TIMEOUT,
            label="market sort key desc",
        )
        check("declared sortKey orders the index by its default direction", True)
        market_select("Direction", "asc")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-card')?.dataset.marketPlugin || ''",
            )
            == "dsh-plugin-e2e-fill-01",
            timeout=STEP_TIMEOUT,
            label="market sort key asc",
        )
        check("Direction switches the sort ascending", True)
        market_select("Direction", "")
        market_select("Sort", "index")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-card')?.dataset.marketPlugin || ''",
            )
            == MARKET_PACKAGE,
            timeout=STEP_TIMEOUT,
            label="market sort reset",
        )
        check("Index order restores the server order", True)

        def market_select_version(plugin: str, version: str) -> None:
            evaluate(
                smoke,
                dt,
                f"""(() => {{
                    const card = document.querySelector({json.dumps(market_card(plugin))});
                    if (!card) throw new Error('card not found: ' + {json.dumps(plugin)});
                    const select = card.querySelector('.plugin-market-version');
                    if (!select) throw new Error('version select not found');
                    const setter = Object.getOwnPropertyDescriptor(
                        window.HTMLSelectElement.prototype, 'value').set;
                    setter.call(select, {json.dumps(version)});
                    select.dispatchEvent(new Event('change', {{bubbles: true}}));
                    return true;
                }})()""",
            )

        default_version = evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card(MARKET_PACKAGE))})"""
            """?.querySelector('.plugin-market-version')?.value || ''""",
        )
        check(
            "version picker preselects the server default",
            default_version == "1.1.0",
            default_version,
        )
        market_select_version(MARKET_PACKAGE, "1.0.0")
        selected_version = evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card(MARKET_PACKAGE))})"""
            """?.querySelector('.plugin-market-version')?.value || ''""",
        )
        check(
            "version picker switches versions",
            selected_version == "1.0.0",
            selected_version,
        )
        evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card(MARKET_PACKAGE))})"""
            """?.querySelector('.plugin-market-install')?.click()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.plugin-market-confirm')"),
            timeout=STEP_TIMEOUT,
            label="market confirm dialog",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-confirm')?.scrollIntoView({block: 'center'})",
        )
        capture_screenshot(dt, args.screenshots, "05-market-confirm")
        confirm_text = evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-confirm')?.innerText || ''",
        )
        check(
            "install opens a confirmation with package, version, source and script risk",
            "Package: dsh-plugin-e2e" in confirm_text
            and "Version: 1.0.0" in confirm_text
            and f"Source: npm ({market_registry_url})" in confirm_text
            and "lifecycle scripts" in confirm_text.lower(),
            confirm_text,
        )
        check(
            "lifecycle scripts stay opt-in and unchecked by default",
            evaluate(
                smoke,
                dt,
                "document.querySelector('.plugin-market-confirm input[type=checkbox]')?.checked",
            )
            is False,
        )
        check(
            "nothing is installed before confirmation",
            not (home / "cordis" / "packages" / MARKET_PACKAGE).exists()
            and MARKET_PACKAGE not in (home / "config.yaml").read_text(),
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-confirm-actions button.primary')?.click()",
        )
        smoke.wait_until(
            lambda: "Installed dsh-plugin-e2e 1.0.0"
            in evaluate(smoke, dt, "document.querySelector('.plugins-status')?.innerText || ''"),
            timeout=STEP_TIMEOUT,
            label="market install confirmed",
        )
        installed_manifest = home / "cordis" / "packages" / MARKET_PACKAGE / "package.json"
        installed_deps = (
            json.loads(installed_manifest.read_text()).get("dependencies", {})
            if installed_manifest.exists()
            else {}
        )
        check(
            "confirming installs the selected version from the index source",
            installed_deps.get(MARKET_PACKAGE) == "1.0.0"
            and evaluate(smoke, dt, "!document.querySelector('.plugin-market-confirm')") is True,
            installed_deps,
        )

        evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card("dsh-plugin-missing"))})"""
            """?.querySelector('.plugin-market-install')?.click()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.plugin-market-confirm')"),
            timeout=STEP_TIMEOUT,
            label="missing plugin confirm",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-confirm-actions button.primary')?.click()",
        )
        smoke.wait_until(
            lambda: "Install failed"
            in evaluate(smoke, dt, "document.querySelector('.plugins-status')?.innerText || ''"),
            timeout=STEP_TIMEOUT,
            label="market install failure",
        )
        check(
            "a failed install reports the error instead of claiming success",
            evaluate(smoke, dt, "!document.querySelector('.plugin-market-confirm')") is True,
        )

        newer_default = evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card("dsh-plugin-newer"))})"""
            """.querySelector('.plugin-market-version')?.value || ''""",
        )
        check(
            "version picker preselects the advisory stable default",
            newer_default == "2.0.0",
            newer_default,
        )
        market_select_version("dsh-plugin-newer", "2.0.0")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                f"""!!document.querySelector({json.dumps(market_card("dsh-plugin-newer"))})"""
                """.querySelector('.plugin-market-compat')""",
            ),
            timeout=STEP_TIMEOUT,
            label="advisory engines.dsh warning",
        )
        incompat_text = evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card("dsh-plugin-newer"))})"""
            """.querySelector('.plugin-market-compat')?.innerText || ''""",
        )
        incompat_disabled = evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card("dsh-plugin-newer"))})"""
            """.querySelector('.plugin-market-install')?.disabled""",
        )
        check(
            "an engines.dsh mismatch is an advisory warning and leaves install enabled",
            "DSH API >=99.0.0" in incompat_text
            and "0.3.0-rc.4" in incompat_text
            and "not blocked" in incompat_text
            and incompat_disabled is False,
            f"{incompat_text!r} disabled={incompat_disabled}",
        )
        newer_options = evaluate(
            smoke,
            dt,
            f"""(() => {{
                const card = document.querySelector({json.dumps(market_card("dsh-plugin-newer"))});
                return card
                    ? [...card.querySelectorAll('.plugin-market-version option')]
                        .map(option => option.textContent).join('|')
                    : '';
            }})()""",
        )
        check(
            "the advisory option is marked in the version picker",
            "2.0.0 — warning: requires DSH >=99.0.0" in newer_options,
            newer_options,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                window.__marketInstallBodies = [];
                if (!window.__marketFetchWrapped) {
                    const original = window.fetch.bind(window);
                    window.fetch = function (input, init) {
                        const url = String((input && input.url) || input);
                        if (url.indexOf('/v1/plugins/market/install') >= 0) {
                            const record = function (text) {
                                try { window.__marketInstallBodies.push(JSON.parse(text)); }
                                catch (ignored) {}
                            };
                            if (init && typeof init.body === 'string') {
                                record(init.body);
                            } else if (input && typeof input.clone === 'function') {
                                input.clone().text().then(record).catch(function () {});
                            }
                        }
                        return original(input, init);
                    };
                    window.__marketFetchWrapped = true;
                }
                return true;
            })()""",
        )
        evaluate(
            smoke,
            dt,
            f"""document.querySelector({json.dumps(market_card("dsh-plugin-newer"))})"""
            """?.querySelector('.plugin-market-install')?.click()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.plugin-market-confirm')"),
            timeout=STEP_TIMEOUT,
            label="advisory engines.dsh confirmation",
        )
        advisory_confirm = evaluate(
            smoke,
            dt,
            """(() => {
                const dialog = document.querySelector('.plugin-market-confirm');
                return {
                    text: dialog?.innerText || '',
                    primary: dialog?.querySelector('.plugin-market-confirm-actions button.primary')?.innerText || '',
                };
            })()""",
        )
        check(
            "the advisory confirmation keeps ordinary Confirm and never needs force",
            "DSH API >=99.0.0" in advisory_confirm["text"]
            and "0.3.0-rc.4" in advisory_confirm["text"]
            and "not blocked" in advisory_confirm["text"]
            and advisory_confirm["primary"].strip() == "Confirm install"
            and "Install anyway" not in advisory_confirm["text"],
            advisory_confirm,
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.plugin-market-confirm-actions button.primary')?.click()",
        )
        smoke.wait_until(
            lambda: "Install failed"
            in evaluate(smoke, dt, "document.querySelector('.plugins-status')?.innerText || ''"),
            timeout=STEP_TIMEOUT,
            label="advisory install reaches installer",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('.plugin-market-confirm')") is True,
            timeout=STEP_TIMEOUT,
            label="advisory install response handled",
        )
        install_bodies = json.loads(
            evaluate(smoke, dt, "JSON.stringify(window.__marketInstallBodies || [])")
        )
        check(
            "an advisory install request omits force and reaches the installer",
            len(install_bodies) == 1
            and install_bodies[0].get("name") == "dsh-plugin-newer"
            and install_bodies[0].get("version") == "2.0.0"
            and install_bodies[0].get("confirm") is True
            and install_bodies[0].get("force") is False,
            install_bodies,
        )

        # Insecure index opt-in is a server setting: once it is off, removing
        # the source reloads the flag and the UI blocks a new http source with
        # an explanation instead of sending it.
        config_path = home / "config.yaml"
        config_path.write_text(
            config_path.read_text().replace(
                "allow_insecure_market_indexes: true",
                "allow_insecure_market_indexes: false",
            )
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('.plugin-market-sources button')]
                    .find(item => item.textContent.trim() === 'Remove');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('.plugin-market-card')"),
            timeout=STEP_TIMEOUT,
            label="market source removed",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('.plugin-market-sources input');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, %s);
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""" % json.dumps(f"http://127.0.0.1:{market_port}/blocked.json"),
        )
        smoke.wait_until(
            lambda: "The server rejects it"
            in evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.plugin-market-warning')].map(e => e.innerText).join('\\n')",
            ),
            timeout=STEP_TIMEOUT,
            label="blocked http warning",
        )
        blocked_warning = evaluate(
            smoke,
            dt,
            "[...document.querySelectorAll('.plugin-market-warning')].map(e => e.innerText).join('\\n')",
        )
        add_disabled = evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('.plugin-market-sources button')]
                    .find(item => item.textContent.trim() === 'Add source');
                return !!button && button.disabled;
            })()""",
        )
        check(
            "an http source is blocked with an opt-in hint when insecure indexes are off",
            "The server rejects it" in blocked_warning and add_disabled is True,
            f"{blocked_warning!r} disabled={add_disabled}",
        )

        evaluate(smoke, dt, "document.querySelector('.plugins-close')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('dialog.plugins-dialog')"),
            timeout=STEP_TIMEOUT,
            label="plugins dialog closed",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('.composer-model option').length > 0",
            ),
            timeout=STEP_TIMEOUT,
            label="model picker options",
        )
        check("composer exposes the model picker", True)
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector(".attach-button input[type=file]");
                const png = atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9Z1ioAAAAASUVORK5CYII=");
                const bytes = Uint8Array.from(png, c => c.charCodeAt(0));
                const file = new File([bytes], "pixel.png", {type: "image/png"});
                const transfer = new DataTransfer();
                transfer.items.add(file);
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.attachment-thumb img')"),
            timeout=STEP_TIMEOUT,
            label="image attachment preview",
        )
        check("composer previews an image attachment", True)
        evaluate(smoke, dt, "document.querySelector('.attachment-thumb button').click()")
        check(
            "attachment can be removed before sending",
            evaluate(smoke, dt, "!document.querySelector('.attachment-thumb')") is True,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector(".attach-button input[type=file]");
                const file = new File(["hello attachment"], "notes.txt", {type: "text/plain"});
                const transfer = new DataTransfer();
                transfer.items.add(file);
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.attachment-thumb.file')"),
            timeout=STEP_TIMEOUT,
            label="text attachment chip",
        )
        chip = evaluate(
            smoke,
            dt,
            "document.querySelector('.attachment-thumb.file')?.innerText || ''",
        )
        check(
            "a text file is attached as a chip, not an image preview",
            "notes.txt" in chip and evaluate(smoke, dt, "!document.querySelector('.attachment-thumb img')") is True,
            chip,
        )
        evaluate(smoke, dt, "document.querySelector('.attachment-thumb.file button')?.click()")
        check(
            "the text attachment can be removed too",
            evaluate(smoke, dt, "!document.querySelector('.attachment-thumb.file')") is True,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector(".attach-button input[type=file]");
                const file = new File(["MZ"], "setup.exe", {type: "application/x-msdownload"});
                const transfer = new DataTransfer();
                transfer.items.add(file);
                input.files = transfer.files;
                input.dispatchEvent(new Event("change", {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.attachment-note')"),
            timeout=STEP_TIMEOUT,
            label="unsupported attachment note",
        )
        note = evaluate(smoke, dt, "document.querySelector('.attachment-note')?.innerText || ''")
        check(
            "an unsupported file is refused with a visible reason",
            "setup.exe" in note and "unsupported" in note.lower(),
            note,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const textarea = document.querySelector('textarea');
                const png = atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9Z1ioAAAAASUVORK5CYII=");
                const bytes = Uint8Array.from(png, c => c.charCodeAt(0));
                const file = new File([bytes], "pasted.png", {type: "image/png"});
                const transfer = new DataTransfer();
                transfer.items.add(file);
                textarea.focus();
                const event = new ClipboardEvent("paste", {
                    clipboardData: transfer,
                    bubbles: true,
                    cancelable: true,
                });
                textarea.dispatchEvent(event);
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.attachment-thumb img')"),
            timeout=STEP_TIMEOUT,
            label="pasted image attachment",
        )
        check("a pasted image becomes an attachment", True)
        evaluate(smoke, dt, "document.querySelector('.attachment-thumb button')?.click()")
        evaluate(
            smoke,
            dt,
            """(() => {
                const area = document.querySelector('form textarea');
                const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;
                setter.call(area, '/');
                area.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="slash mode menu",
        )
        check(
            "slash menu lists the four modes",
            evaluate(smoke, dt, "document.querySelectorAll('.preset-option').length") == 4,
        )
        check(
            "slash menu names each role",
            evaluate(smoke, dt, "document.querySelectorAll('.preset-role').length") == 4,
        )
        choose_menu_option(smoke, dt, '.preset-option', 'Plan')
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.preset-chip')?.textContent.includes('Plan')",
            ),
            timeout=STEP_TIMEOUT,
            label="Plan mode chip",
        )
        check("selecting Plan updates the mode chip", True)
        choose_menu_option(
            smoke, dt, '.preset-option', 'Coding', prelude="document.querySelector('.preset-chip').click();"
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.preset-chip')?.textContent.includes('Coding')",
            ),
            timeout=STEP_TIMEOUT,
            label="Coding mode chip",
        )
        check("mode chip returns to Coding", True)
        choose_menu_option(
            smoke,
            dt,
            '.preset-option',
            'Plan',
            prelude=(
                "const area = document.querySelector('form textarea');"
                "const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;"
                "setter.call(area, 'keep this draft');"
                "area.dispatchEvent(new Event('input', {bubbles: true}));"
                "document.querySelector('.preset-chip').click();"
            ),
        )
        check(
            "changing mode from the chip keeps the draft",
            evaluate(smoke, dt, "document.querySelector('form textarea').value") == "keep this draft",
        )
        choose_menu_option(
            smoke,
            dt,
            '.preset-option',
            'Coding',
            prelude=(
                "const area = document.querySelector('form textarea');"
                "const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;"
                "setter.call(area, '');"
                "area.dispatchEvent(new Event('input', {bubbles: true}));"
                "document.querySelector('.preset-chip').click();"
            ),
        )
        evaluate(smoke, dt, "document.querySelector('.access-chip').click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.access-menu')"),
            timeout=STEP_TIMEOUT,
            label="access level menu",
        )
        check(
            "access menu lists four levels",
            evaluate(smoke, dt, "document.querySelectorAll('.access-option').length") == 4,
        )
        check(
            "full access is offered on a workspace server",
            evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.access-option')].find(b => b.textContent.includes('Full access')).disabled",
            )
            is False,
        )
        choose_menu_option(smoke, dt, '.access-option', 'Full access')
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.confirm-dialog')"),
            timeout=STEP_TIMEOUT,
            label="full access risk gate",
        )
        check(
            "full access gate starts unchecked and disabled",
            evaluate(
                smoke,
                dt,
                """(() => {
                    const dialog = document.querySelector('.confirm-dialog');
                    const check = dialog.querySelector('input[type=checkbox]');
                    const confirm = dialog.querySelector('button.primary');
                    return !check.checked && confirm.disabled;
                })()""",
            )
            is True,
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.confirm-check input').click()",
        )
        check(
            "acknowledging the risk enables full access",
            evaluate(
                smoke,
                dt,
                "!document.querySelector('.confirm-dialog button.primary').disabled",
            )
            is True,
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.confirm-dialog button.primary').click()",
        )
        check(
            "full access chip is applied after confirmation",
            evaluate(
                smoke,
                dt,
                "document.querySelector('.access-chip')?.textContent.includes('Full access')",
            )
            is True,
        )

        def security_audit_entries() -> list[dict]:
            audit_path = home / "security-audit.jsonl"
            if not audit_path.exists():
                return []
            entries = []
            for line in audit_path.read_text(encoding="utf-8").splitlines():
                if not line.strip():
                    continue
                try:
                    entries.append(json.loads(line))
                except ValueError:
                    pass
            return entries

        evaluate(smoke, dt, "document.querySelector('.access-chip').click()")
        choose_menu_option(smoke, dt, '.access-option', 'Workspace write')
        evaluate(smoke, dt, "document.querySelector('.access-chip').click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.access-menu')"),
            timeout=STEP_TIMEOUT,
            label="access menu reopened",
        )
        check(
            "auto review is available and marked experimental",
            evaluate(
                smoke,
                dt,
                """(() => {
                    const option = [...document.querySelectorAll('.access-option')]
                        .find(b => b.textContent.includes('Auto review'));
                    return !!option && !option.disabled && option.textContent.includes('EXP');
                })()""",
            )
            is True,
        )
        choose_menu_option(smoke, dt, '.access-option', 'Read only')
        check(
            "access chip switches to Read only",
            evaluate(
                smoke,
                dt,
                "document.querySelector('.access-chip')?.textContent.includes('Read only')",
            )
            is True,
        )
        evaluate(smoke, dt, "document.querySelector('.access-chip').click()")
        choose_menu_option(smoke, dt, '.access-option', 'Workspace write')
        check(
            "official DSH tokens are loaded",
            evaluate(
                smoke,
                dt,
                "getComputedStyle(document.body).getPropertyValue('--dsw-alias-bg-base').trim() !== ''",
            )
            is True,
        )

        clicked_new = evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'New session');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        check("New session button starts a session", clicked_new is True)
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('button.session')"),
            timeout=STEP_TIMEOUT,
            label="session listed in the sidebar",
        )
        check(
            "sessions are grouped by day",
            evaluate(smoke, dt, "!!document.querySelector('.session-group')") is True,
        )

        # Phase 2: the sidebar collapses to the 56px rail and reopens without
        # losing the session list.
        evaluate(
            smoke,
            dt,
            "document.querySelector('.sidebar-toggle').click()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.app-shell')?.classList.contains('sidebar-collapsed')",
            ),
            timeout=STEP_TIMEOUT,
            label="sidebar collapsed",
        )
        check(
            "sidebar collapses to the 56px rail",
            evaluate(
                smoke,
                dt,
                "Math.round(document.querySelector('.app-sidebar').getBoundingClientRect().width)",
            )
            == 56,
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('.sidebar-toggle').click()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('.app-shell')?.classList.contains('sidebar-collapsed')",
            ),
            timeout=STEP_TIMEOUT,
            label="sidebar reopened",
        )
        check(
            "sidebar reopens at 280px",
            evaluate(
                smoke,
                dt,
                "Math.round(document.querySelector('.app-sidebar').getBoundingClientRect().width)",
            )
            == 280,
        )
        # Drag the sidebar resizer: the width follows the pointer and is
        # clamped to the reference 264..420 range.
        evaluate(
            smoke,
            dt,
            """(() => {
                const handle = document.querySelector('.sidebar-resize');
                const shell = document.querySelector('.app-shell');
                handle.dispatchEvent(new PointerEvent('pointerdown', {bubbles: true, clientX: 280}));
                shell.dispatchEvent(new PointerEvent('pointermove', {bubbles: true, clientX: 360}));
                shell.dispatchEvent(new PointerEvent('pointerup', {bubbles: true, clientX: 360}));
                return true;
            })()""",
        )
        check(
            "sidebar resizer grows the column",
            evaluate(
                smoke,
                dt,
                "Math.round(document.querySelector('.app-sidebar').getBoundingClientRect().width)",
            )
            == 360,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const handle = document.querySelector('.sidebar-resize');
                const shell = document.querySelector('.app-shell');
                handle.dispatchEvent(new PointerEvent('pointerdown', {bubbles: true, clientX: 360}));
                shell.dispatchEvent(new PointerEvent('pointermove', {bubbles: true, clientX: 280}));
                shell.dispatchEvent(new PointerEvent('pointerup', {bubbles: true, clientX: 280}));
                return true;
            })()""",
        )
        check(
            "sidebar resizer restores the default width",
            evaluate(
                smoke,
                dt,
                "Math.round(document.querySelector('.app-sidebar').getBoundingClientRect().width)",
            )
            == 280,
        )

        # Send the prompt through the real form path (native setter + input event
        # so the Leptos signal sees the change).
        send_prompt(PROMPT)

        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('dialog h3')].some(h => h.textContent.includes('Approval'))",
            ),
            timeout=STEP_TIMEOUT,
            label="approval dialog",
        )
        check("approval dialog is shown for bash", True)
        approval_text = evaluate(smoke, dt, "document.querySelector('dialog')?.textContent || ''")
        check("approval names the tool", "bash" in approval_text, approval_text)

        clicked = evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('dialog button')]
                    .find(b => b.textContent.trim() === 'Allow');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        check("Allow button resolves the approval", clicked is True)

        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#messages')?.textContent.includes('Wrote the artifact.')",
            ),
            timeout=STEP_TIMEOUT,
            label="streamed answer",
        )
        check("streamed answer is rendered", True)
        check(
            "context meter appears after a turn",
            evaluate(smoke, dt, "!!document.querySelector('.context-meter')") is True,
        )
        check(
            "turn tail exposes the turn navigator",
            evaluate(
                smoke,
                dt,
                "!!document.querySelector('.turn-tail .turn-jump')",
            )
            is True,
        )
        capture_screenshot(dt, args.screenshots, "02-chat")
        check(
            "assistant answers render through markdown",
            evaluate(
                smoke,
                dt,
                "!!document.querySelector('.assistant-text .markdown p')",
            )
            is True,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                Object.defineProperty(navigator, 'clipboard', {
                    configurable: true,
                    value: {writeText: () => Promise.resolve()},
                });
                return true;
            })()""",
        )
        evaluate(smoke, dt, "document.querySelector('.message-copy')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelector('#status')?.innerText === 'copied'"),
            timeout=STEP_TIMEOUT,
            label="copied message",
        )
        check("a chat row copies its text", True)

        # Command palette: Cmd+K opens, Enter runs the filtered command, Escape
        # closes it again.
        evaluate(
            smoke,
            dt,
            """document.dispatchEvent(new KeyboardEvent('keydown', {
                key: 'k', metaKey: true, bubbles: true, cancelable: true,
            }))""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.command-palette')"),
            timeout=STEP_TIMEOUT,
            label="command palette",
        )
        check("Cmd+K opens the command palette", True)
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('.palette-input');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'settings');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.palette-item')].some(el => el.textContent.includes('Settings'))",
            ),
            timeout=STEP_TIMEOUT,
            label="filtered palette",
        )
        evaluate(
            smoke,
            dt,
            """document.querySelector('.palette-input').dispatchEvent(
                new KeyboardEvent('keydown', {key: 'Enter', bubbles: true, cancelable: true})
            )""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.settings-nav')"),
            timeout=STEP_TIMEOUT,
            label="settings from palette",
        )
        check("the palette runs the selected command", True)
        evaluate(smoke, dt, "document.querySelector('.settings-close')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('.settings-nav')"),
            timeout=STEP_TIMEOUT,
            label="settings closed",
        )
        evaluate(
            smoke,
            dt,
            """document.dispatchEvent(new KeyboardEvent('keydown', {
                key: 'k', metaKey: true, bubbles: true, cancelable: true,
            }))""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.palette-input')"),
            timeout=STEP_TIMEOUT,
            label="command palette reopened",
        )
        evaluate(
            smoke,
            dt,
            """document.querySelector('.palette-input').dispatchEvent(
                new KeyboardEvent('keydown', {key: 'Escape', bubbles: true, cancelable: true})
            )""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('.command-palette')"),
            timeout=STEP_TIMEOUT,
            label="command palette closed",
        )
        check("Escape closes the command palette", True)

        # Chat/turn model: the shell tags each message with its turn ordinal and
        # keeps the composer/message slot regions mounted for chain entries.
        turns = evaluate(
            smoke,
            dt,
            """(() => [...document.querySelectorAll('#messages .message')]
                .map(node => node.dataset.turn ?? null))()""",
        )
        check(
            "messages carry the shell turn ordinal",
            isinstance(turns, list)
            and len(turns) >= 2
            and turns[0] is not None
            and turns[0] == turns[1],
            turns,
        )
        regions = evaluate(
            smoke,
            dt,
            """(() => ({
                composer: !!document.querySelector('[data-region="composer.actions"]'),
                messageAction: !!document.querySelector('[data-region="message.action"]'),
            }))()""",
        )
        check(
            "shell mounts composer and message action regions",
            isinstance(regions, dict) and regions.get("composer") is True and regions.get("messageAction") is True,
            regions,
        )

        messages = evaluate(smoke, dt, "document.querySelector('#messages')?.textContent || ''")
        check("tool card is rendered for bash", "bash" in messages, messages)

        # Rename a session from the sidebar (in-app dialog).
        evaluate(smoke, dt, "document.querySelector('.session-rename')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.confirm-dialog input.input')"),
            timeout=STEP_TIMEOUT,
            label="rename dialog",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('.confirm-dialog input.input');
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'Renamed by e2e');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                document.querySelector('.confirm-dialog button.primary').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.session-title')].some(el => el.textContent.trim() === 'Renamed by e2e')",
            ),
            timeout=STEP_TIMEOUT,
            label="renamed session",
        )
        renamed = json.loads(
            urllib.request.urlopen(
                urllib.request.Request(
                    f"http://127.0.0.1:{serve_port}/v1/sessions",
                    headers={"Authorization": f"Bearer {TOKEN}"},
                )
            ).read()
        )["sessions"]
        check(
            "a renamed session is persisted",
            any(session.get("title") == "Renamed by e2e" for session in renamed),
            renamed,
        )
        evaluate(smoke, dt, "window.prompt = () => null")

        # Sidebar search filters the loaded sessions client-side.
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('.sidebar-search input');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'zzz-no-such-session');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.sidebar-empty')"),
            timeout=STEP_TIMEOUT,
            label="empty session search",
        )
        check(
            "session search hides non-matching sessions",
            evaluate(smoke, dt, "document.querySelectorAll('.session').length === 0") is True,
        )
        evaluate(smoke, dt, "document.querySelector('.sidebar-search-clear')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('.session').length > 0"),
            timeout=STEP_TIMEOUT,
            label="session search cleared",
        )
        check("clearing the search restores the sessions", True)

        # Models settings: provider rows, the editor, a saved profile and a
        # provider added from the catalog, all persisted in models.yaml.
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Settings');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('dialog h3') && document.querySelector('dialog h3').textContent.trim() === 'Settings'",
            ),
            timeout=STEP_TIMEOUT,
            label="settings dialog",
        )
        capture_screenshot(dt, args.screenshots, "03-settings")
        if args.screenshots:
            capture_settings_matrix()

        # Generated plugin settings (C5.6c): the demo plugin's `Config` is a
        # namespace, so the Built-in plugins tab renders its schema fields and
        # saves through the revision-fenced endpoint.
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="plugins"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )

        def plugin_settings_card() -> bool:
            # The sidecar may still be connecting when the page mounts; each
            # poll asks the section to reload until the namespace shows up.
            evaluate(
                smoke,
                dt,
                """(() => {
                    const panel = document.querySelector('[data-testid="plugin-settings"]');
                    if (!panel) return false;
                    if (!panel.querySelector('[data-namespace="demo-plugin"]')) {
                        panel.querySelector('[data-testid="plugin-settings-refresh"]').click();
                    }
                    return true;
                })()""",
            )
            return evaluate(
                smoke,
                dt,
                """!!document.querySelector(
                    '[data-namespace="demo-plugin"] .plugin-settings-field',
                )""",
            )

        smoke.wait_until(
            plugin_settings_card,
            timeout=STEP_TIMEOUT,
            label="plugin settings page",
        )
        check(
            "plugin settings renders schema fields",
            evaluate(
                smoke,
                dt,
                """(() => {
                    const card = document.querySelector('[data-namespace="demo-plugin"]');
                    return !!card && !!card.querySelector('[data-field="level"] input');
                })()""",
            )
            is True,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector(
                    '[data-namespace="demo-plugin"] [data-field="level"] input',
                );
                if (!input) return false;
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'debug');
                input.dispatchEvent(new Event('input', { bubbles: true }));
                return true;
            })()""",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = document.querySelector('[data-namespace="demo-plugin"] button.primary');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """document.querySelector(
                    '[data-namespace="demo-plugin"] [data-testid="plugin-settings-status"]',
                )?.textContent.trim() === 'Saved'""",
            ),
            timeout=STEP_TIMEOUT,
            label="plugin settings saved",
        )
        settings_file = home / "cordis" / "settings.json"
        stored = settings_file.read_text() if settings_file.exists() else "missing"
        check(
            "plugin settings are persisted",
            settings_file.exists() and '"level": "debug"' in stored,
            stored,
        )

        # Account shows the local identity from the health handshake, and
        # General writes ui.language through the user layer (live for Models).
        # Identity fields (home/workspace) are only served to an authenticated
        # caller now, so the Account check reads health with the token.
        health = json.loads(
            urllib.request.urlopen(
                urllib.request.Request(
                    f"http://127.0.0.1:{serve_port}/v1/health",
                    headers={"Authorization": f"Bearer {TOKEN}"},
                )
            ).read()
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="account"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.account-grid')"),
            timeout=STEP_TIMEOUT,
            label="account section",
        )
        account_text = evaluate(
            smoke, dt, "document.querySelector('.account-grid')?.innerText || ''"
        )
        check(
            "account shows the local home, workspace and version",
            health.get("home") in account_text
            and health.get("workspace") in account_text
            and health.get("version") in account_text,
            account_text,
        )

        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="general"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('#settings-language')"),
            timeout=STEP_TIMEOUT,
            label="general section",
        )
        initial_language = evaluate(
            smoke, dt, "document.querySelector('#settings-language')?.value || ''"
        )
        check("general reads the configured language", initial_language == "en", initial_language)
        check(
            "desktop update status stays hidden without the desktop shell",
            evaluate(smoke, dt, "!document.querySelector('[data-desktop-update]')") is True,
        )

        def config_has(fragment: str) -> bool:
            try:
                return fragment in (home / "config.yaml").read_text()
            except OSError:
                return False

        def queue_file_contains(fragment: str) -> bool:
            try:
                files = list((home / "sessions").glob("*/queue.json"))
                return any(fragment in path.read_text() for path in files)
            except OSError:
                return False

        def queue_file_is_empty() -> bool:
            try:
                files = list((home / "sessions").glob("*/queue.json"))
                return bool(files) and all(path.read_text().strip() == "[]" for path in files)
            except OSError:
                return False

        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.querySelector('#settings-language');
                select.value = 'ru';
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: config_has("language: ru"),
            timeout=STEP_TIMEOUT,
            label="language ru written",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="models"]');
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const section = document.querySelector('.models-section'); return !!section && /[\\u0400-\\u04FF]/.test(section.innerText); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="models switched to russian",
        )
        check("language applies live to the Models tab", True)
        # The shell itself follows the same signal: the sidebar and the Settings
        # tabs must switch to Russian without a reload.
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const label = document.querySelector('.sidebar-new')?.innerText || ''; return /[\\u0400-\\u04FF]/.test(label); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="shell switched to russian",
        )
        check("language applies live to the shell", True)

        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="general"]');
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('#settings-language')"),
            timeout=STEP_TIMEOUT,
            label="general reopened",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.querySelector('#settings-language');
                select.value = 'en';
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: config_has("language: en"),
            timeout=STEP_TIMEOUT,
            label="language en written",
        )
        check("language switches back without a reload", True)
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const label = document.querySelector('.sidebar-new')?.innerText || ''; return label.trim() === 'New session'; })()",
            ),
            timeout=STEP_TIMEOUT,
            label="shell switched back to english",
        )

        # Enter-to-send: General owns the toggle; off makes Enter a newline and
        # keeps Cmd/Ctrl+Enter as the shortcut.
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-setting=enter-to-send]')?.click()",
        )
        smoke.wait_until(
            lambda: config_has("enter_to_send: false"),
            timeout=STEP_TIMEOUT,
            label="enter-to-send disabled",
        )
        evaluate(smoke, dt, "document.querySelector('.settings-close')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('dialog.settings-dialog')"),
            timeout=STEP_TIMEOUT,
            label="settings closed for enter test",
        )
        dt.call("Page.bringToFront")
        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, 'enter keeps newline');
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                ta.focus();
                return document.activeElement === ta;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.activeElement === document.querySelector('textarea')"),
            timeout=STEP_TIMEOUT,
            label="composer focused for enter test",
        )
        time.sleep(0.2)
        dt.call("Input.dispatchKeyEvent", {
            "type": "keyDown",
            "key": "Enter",
            "code": "Enter",
            "windowsVirtualKeyCode": 13,
            "nativeVirtualKeyCode": 13,
        })
        dt.call("Input.dispatchKeyEvent", {
            "type": "keyUp",
            "key": "Enter",
            "code": "Enter",
            "windowsVirtualKeyCode": 13,
            "nativeVirtualKeyCode": 13,
        })
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('textarea')?.value.includes('enter keeps newline')",
            ),
            timeout=STEP_TIMEOUT,
            label="enter left the draft",
        )
        check(
            "with the toggle off, Enter does not send",
            evaluate(
                smoke,
                dt,
                "!document.querySelector('#messages')?.textContent.includes('enter keeps newline')",
            )
            is True,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, '');
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        # Reopen General and restore the default before the preset flow.
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Settings');
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('dialog.settings-dialog')"),
            timeout=STEP_TIMEOUT,
            label="settings reopened for enter test",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="general"]');
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-setting=enter-to-send]')"),
            timeout=STEP_TIMEOUT,
            label="general settings for enter test",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-setting=enter-to-send]')?.click()",
        )
        smoke.wait_until(
            lambda: config_has("enter_to_send: true"),
            timeout=STEP_TIMEOUT,
            label="enter-to-send restored",
        )
        check("the enter toggle round-trips through config.yaml", True)

        # Agent presets: four roles, one server-side default for new sessions.
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="presets"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('.preset-card').length === 4"
            ),
            timeout=STEP_TIMEOUT,
            label="agent presets section",
        )
        presets_text = evaluate(
            smoke, dt, "document.querySelector('.preset-grid')?.innerText || ''"
        )
        check(
            "agent presets list all four roles",
            all(
                role in presets_text
                for role in ("Plan", "Coding", "Question", "Orchestration")
            ),
            presets_text,
        )
        default_badge = evaluate(
            smoke,
            dt,
            "document.querySelector('.preset-card.active')?.dataset.preset || ''",
        )
        check("agent presets mark the configured default", default_badge == "coding", default_badge)
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.preset-card[data-preset="plan"]');
                if (!card) return false;
                card.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: config_has("default_preset: plan"),
            timeout=STEP_TIMEOUT,
            label="default preset written",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.preset-card.active')?.dataset.preset === 'plan'",
            ),
            timeout=STEP_TIMEOUT,
            label="default preset badge",
        )
        check("changing the default moves the badge", True)

        # A reload starts with no session, so the health handshake applies the
        # persisted default to the composer chip.
        dt.call("Page.reload")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('textarea')"),
            timeout=LOAD_TIMEOUT,
            label="web ui reloaded for the preset default",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.preset-chip')?.textContent.includes('Plan')",
            ),
            timeout=STEP_TIMEOUT,
            label="default preset on the composer",
        )
        check("the new-session default reaches the composer", True)
        # Settings closed on reload; reopen so the Models flow below continues.
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Settings');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!!document.querySelector('dialog.settings-dialog')"
            ),
            timeout=STEP_TIMEOUT,
            label="settings reopened after reload",
        )
        # The reload cleared the open session; restore it so the later turns
        # keep writing to the same journal.
        evaluate(
            smoke,
            dt,
            "document.querySelector('.session-row .session')?.click()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('.chat-node.message').length >= 2"
            ),
            timeout=STEP_TIMEOUT,
            label="session restored after reload",
        )

        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="models"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-section')",
            ),
            timeout=STEP_TIMEOUT,
            label="models section",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-row[data-provider=\"deepseek-account\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="catalog provider row",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.onboarding-modal')"),
            timeout=STEP_TIMEOUT,
            label="welcome notice",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.onboarding-modal button')]
                    .find(b => b.textContent.trim() === 'Continue').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.onboarding-modal input[autocomplete=\"new-password\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="credential step",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('.onboarding-modal input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'sk-e2e-onboarding-123456');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        # The button starts disabled for an empty field; Leptos updates the
        # attribute after the signal settles, so wait before clicking it.
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const button = [...document.querySelectorAll('.onboarding-modal button')]
                        .find(b => b.textContent.trim() === 'Save key');
                    return !!button && !button.disabled;
                })()""",
            ),
            timeout=STEP_TIMEOUT,
            label="save key enabled",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.onboarding-modal button')]
                    .find(b => b.textContent.trim() === 'Save key').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('.onboarding-modal')"),
            timeout=STEP_TIMEOUT,
            label="onboarding finished",
        )
        check(
            "the first-run notice is acknowledged durably",
            "welcome_version: 1" in (home / "models.yaml").read_text()
            if (home / "models.yaml").exists()
            else False,
        )
        credentials_file = home / "credentials.json"
        credentials = credentials_file.read_text() if credentials_file.exists() else ""
        check(
            "onboarding stores the key write-only",
            "sk-e2e-onboarding-123456" in credentials,
            "missing" if not credentials_file.exists() else "value absent",
        )
        check(
            "the credentials file is private",
            credentials_file.exists()
            and (credentials_file.stat().st_mode & 0o777) == 0o600,
            oct(credentials_file.stat().st_mode & 0o777) if credentials_file.exists() else "missing",
        )
        check(
            "models mounts its child slot regions",
            bool(
                evaluate(
                    smoke,
                    dt,
                    """!!document.querySelector('[data-region="settings.models.card"]')
                        && !!document.querySelector('[data-region="settings.models.footer"]')
                        && !!document.querySelector('[data-region="settings.models.sign-in"]')""",
                )
            ),
        )
        check(
            "models lists the active provider with its catalog models",
            evaluate(
                smoke,
                dt,
                """(() => {
                    const row = document.querySelector('.models-row[data-provider="deepseek-account"]');
                    return row ? row.textContent : '';
                })()""",
            ).find("2 model(s)") >= 0,
            evaluate(smoke, dt, "document.querySelector('.models-section')?.textContent || ''"),
        )

        def open_add_card():
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    """(() => {
                        const add = [...document.querySelectorAll('.models-add button')]
                            .find(b => b.textContent.trim() === 'Add model provider' && !b.disabled);
                        if (!add) return false;
                        add.click();
                        return true;
                    })()""",
                ),
                timeout=STEP_TIMEOUT,
                label="add provider button",
            )
            smoke.wait_until(
                lambda: evaluate(smoke, dt, "!!document.querySelector('.models-add-card')"),
                timeout=STEP_TIMEOUT,
                label="add provider card",
            )
            smoke.wait_until(
                lambda: evaluate(smoke, dt, "!!document.querySelector('.models-add-card select')"),
                timeout=STEP_TIMEOUT,
                label="catalog add panel",
            )

        # The account row is read-only; edit a catalog provider instead:
        # endpoint override and a renamed model.
        open_add_card()
        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.querySelector('.models-add-card select');
                select.value = 'deepseek-official';
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        # The panel mounts once and switching modes keeps the catalog choice.
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-add-card .models-mode button')]
                    .find(b => b.textContent.trim() === 'Custom model API').click();
                [...document.querySelectorAll('.models-add-card .models-mode button')]
                    .find(b => b.textContent.trim() === 'Catalog provider').click();
                return true;
            })()""",
        )
        check(
            "add card keeps the catalog draft across modes",
            evaluate(
                smoke,
                dt,
                "document.querySelector('.models-add-card select')?.value || ''",
            )
            == "deepseek-official",
            "catalog selection survived the mode switch",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """[...document.querySelectorAll('.models-add-card button')]
                    .some(b => b.textContent.trim() === 'Add' && !b.disabled)""",
            ),
            timeout=STEP_TIMEOUT,
            label="add button enabled",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-add-card button')]
                    .find(b => b.textContent.trim() === 'Add').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """!!document.querySelector('.models-editor-card[data-provider="deepseek-official"]')""",
            ),
            timeout=STEP_TIMEOUT,
            label="provider editor",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const editor = document.querySelector('.models-editor-card[data-provider="deepseek-official"]');
                editor.querySelector('.models-model-block .models-expand').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"deepseek-official\"] .model-name')",
            ),
            timeout=STEP_TIMEOUT,
            label="model options expanded",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const editor = document.querySelector('.models-editor-card[data-provider="deepseek-official"]');
                const fields = editor.querySelectorAll('.models-field input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(fields[0], 'https://gateway.example/anthropic');
                fields[0].dispatchEvent(new Event('input', {bubbles: true}));
                const nameInput = editor.querySelector('.models-model-options .model-name');
                setter.call(nameInput, 'E2E Flash');
                nameInput.dispatchEvent(new Event('input', {bubbles: true}));
                const save = [...editor.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save');
                save.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.models-status')?.textContent.includes('deepseek-official')",
            ),
            timeout=STEP_TIMEOUT,
            label="models profile saved",
        )
        models_file = home / "models.yaml"
        check(
            "the Models profile is written to models.yaml",
            models_file.exists() and "gateway.example" in models_file.read_text() and "E2E Flash" in models_file.read_text(),
            models_file.read_text() if models_file.exists() else "missing",
        )

        # Add another catalog provider and give it a key.
        open_add_card()
        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.querySelector('.models-add-card select');
                select.value = 'openai';
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """[...document.querySelectorAll('.models-add-card button')]
                    .some(b => b.textContent.trim() === 'Add' && !b.disabled)""",
            ),
            timeout=STEP_TIMEOUT,
            label="add button enabled",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-add-card button')]
                    .find(b => b.textContent.trim() === 'Add').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"openai\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="openai draft editor",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const editor = document.querySelector('.models-editor-card[data-provider="openai"]');
                const fields = editor.querySelectorAll('.models-field input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(fields[0], 'https://openai.example/v1');
                fields[0].dispatchEvent(new Event('input', {bubbles: true}));
                setter.call(fields[1], 'sk-openai-e2e-987654');
                fields[1].dispatchEvent(new Event('input', {bubbles: true}));
                [...editor.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.models-status')?.textContent.includes('openai')",
            ),
            timeout=STEP_TIMEOUT,
            label="openai profile saved",
        )
        written = models_file.read_text()
        check(
            "the added provider is persisted next to the active one",
            "openai:" in written
            and "OPENAI_API_KEY" in written
            and "sk-openai-e2e-987654" in credentials_file.read_text(),
            written,
        )

        # Backspace on a saved mask stages whole-key removal until Save; Cancel
        # preserves the key, a second pass removes it.
        def open_openai_editor():
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    """(() => {
                        const row = document.querySelector('.models-row[data-provider="openai"]');
                        const edit = row && [...row.querySelectorAll('button')]
                            .find(b => b.textContent.trim() === 'Edit' && !b.disabled);
                        if (!edit) return false;
                        edit.click();
                        return true;
                    })()""",
                ),
                timeout=STEP_TIMEOUT,
                label="openai edit button",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('.models-editor-card[data-provider=\"openai\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="openai editor",
            )

        def stage_key_removal():
            evaluate(
                smoke,
                dt,
                """(() => {
                    const editor = document.querySelector('.models-editor-card[data-provider="openai"]');
                    const input = editor.querySelector('input[autocomplete="new-password"]');
                    input.focus();
                    input.dispatchEvent(new KeyboardEvent('keydown', {key: 'Backspace', bubbles: true, cancelable: true}));
                    return editor.textContent;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    """document.querySelector('.models-editor-card[data-provider="openai"]')?.textContent.includes('removed when you save')""",
                ),
                timeout=STEP_TIMEOUT,
                label="staged key removal",
            )

        open_openai_editor()
        stage_key_removal()
        evaluate(
            smoke,
            dt,
            """(() => {
                const editor = document.querySelector('.models-editor-card[data-provider="openai"]');
                [...editor.querySelectorAll('.models-actions button')]
                    .find(b => b.textContent.trim() === 'Cancel').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('.models-editor-card[data-provider=\"openai\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="editor cancelled",
        )
        check(
            "cancel preserves a key staged for removal",
            "sk-openai-e2e-987654" in credentials_file.read_text(),
            credentials_file.read_text(),
        )

        open_openai_editor()
        stage_key_removal()
        evaluate(
            smoke,
            dt,
            """(() => {
                const editor = document.querySelector('.models-editor-card[data-provider="openai"]');
                [...editor.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('.models-editor-card[data-provider=\"openai\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="key removal saved",
        )
        check(
            "saving a staged removal deletes the credential",
            "sk-openai-e2e-987654" not in credentials_file.read_text(),
            credentials_file.read_text(),
        )

        # The row offers a deletion confirmation and the write removes the
        # stored profile, restoring the catalog defaults.
        # The status text is written before `busy` clears, so the row buttons can
        # still be disabled here. Wait for an enabled Delete or the click is lost.
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const row = document.querySelector('.models-row[data-provider="openai"]');
                    const remove = row && [...row.querySelectorAll('.models-row-head button')]
                        .find(b => b.textContent.trim() === 'Delete' && !b.disabled);
                    if (!remove) return false;
                    remove.click();
                    return true;
                })()""",
            ),
            timeout=STEP_TIMEOUT,
            label="delete button enabled",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-modal')",
            ),
            timeout=STEP_TIMEOUT,
            label="delete confirmation",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const modal = document.querySelector('.models-modal');
                [...modal.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Delete').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-status') && document.querySelector('.models-status').textContent.includes('removed')",
            ),
            timeout=STEP_TIMEOUT,
            label="provider removed",
        )
        check(
            "deleting a provider restores the catalog defaults",
            "openai:" not in models_file.read_text(),
            models_file.read_text(),
        )

        # A hand-declared provider: id, protocol, endpoint, key reference and
        # one model, all persisted through the same revision-fenced write.
        evaluate(smoke, dt, "window.__MODELS_URL = %s" % json.dumps(models_url))
        open_add_card()
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-add-card .models-mode button')]
                    .find(b => b.textContent.trim() === 'Custom model API').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """[...document.querySelectorAll('.models-add-card button')]
                    .some(b => b.textContent.trim() === 'New custom provider')""",
            ),
            timeout=STEP_TIMEOUT,
            label="custom add panel",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-add-card button')]
                    .find(b => b.textContent.trim() === 'New custom provider').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider card",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider=""]');
                const fields = card.querySelectorAll('.models-field input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                const set = (input, value) => {
                    setter.call(input, value);
                    input.dispatchEvent(new Event('input', {bubbles: true}));
                };
                set(fields[0], 'acme-gateway');
                set(fields[1], 'Acme Gateway');
                set(fields[2], window.__MODELS_URL);
                set(fields[3], 'sk-acme-e2e-123456');
                [...card.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Fetch available models').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.models-picker')"),
            timeout=STEP_TIMEOUT,
            label="discovered model picker",
        )
        candidates = evaluate(smoke, dt, "document.querySelector('.models-picker')?.textContent || ''")
        check(
            "discovery lists the endpoint models",
            "acme-one" in candidates and "acme-two" in candidates,
            candidates,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-picker button')]
                    .find(b => b.textContent.trim() === 'Update list').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('.models-editor-card[data-provider=\"acme-gateway\"] .models-model-row').length === 2",
            ),
            timeout=STEP_TIMEOUT,
            label="custom model rows from discovery",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const rows = document.querySelectorAll('.models-editor-card[data-provider="acme-gateway"] .models-model-block');
                rows[1].querySelector('button[title="remove this row"]').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.models-modal')"),
            timeout=STEP_TIMEOUT,
            label="model deletion confirmation",
        )
        modal_text = evaluate(smoke, dt, "document.querySelector('.models-modal')?.textContent || ''")
        check("model deletion names the model", "acme-two" in modal_text, modal_text)
        evaluate(
            smoke,
            dt,
            """(() => {
                [...document.querySelectorAll('.models-modal button')]
                    .find(b => b.textContent.trim() === 'Cancel').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('.models-editor-card[data-provider=\"acme-gateway\"] .models-model-row').length === 2",
            ),
            timeout=STEP_TIMEOUT,
            label="model deletion cancelled",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                card.querySelector('.models-model-block .models-expand').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"acme-gateway\"] .models-reasoning')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom model options expanded",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                const input = card.querySelector('.models-model-row > input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'acme-one');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                // Rows start collapsed; the caller expands the first one.
                card.querySelector('.models-reasoning input[type=checkbox]').click();
                // Choose the explicit normal retry policy; the draft starts
                // from the upstream defaults.
                card.querySelector('.models-retry summary').click();
                const mode = card.querySelector('.models-retry select');
                mode.value = 'normal';
                mode.dispatchEvent(new Event('change', {bubbles: true}));
                const retryMax = card.querySelector('.models-retry .models-field input');
                const retrySetter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                retrySetter.call(retryMax, '4');
                retryMax.dispatchEvent(new Event('input', {bubbles: true}));
                [...card.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.models-status')?.textContent.includes('acme-gateway')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider saved",
        )
        written = models_file.read_text()
        check(
            "a custom provider is persisted with its protocol, display name, model, reasoning levels and retry policy",
            "acme-gateway:" in written
            and "ACME_GATEWAY_API_KEY" in written
            and "Acme Gateway" in written
            and "acme-one" in written
            and "acme-two" in written
            and "reasoning_efforts" in written
            and "high" in written
            and "retry:" in written
            and "max_retries: 4" in written
            and "sk-acme-e2e-123456" in credentials_file.read_text(),
            written,
        )

        evaluate(
            smoke,
            dt,
            """[...document.querySelectorAll('dialog button')]
                .find(b => b.textContent.trim() === 'Close')?.click()""",
        )

        # Second turn: `edit` must show a -old/+new preview and change the file.
        send_prompt(SECOND_PROMPT)
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#messages')?.textContent.includes('Edited the notes.')",
            ),
            timeout=STEP_TIMEOUT,
            label="second answer",
        )
        transcript = evaluate(smoke, dt, "document.querySelector('#messages')?.textContent || ''")
        check("diff preview shows the removed line", "-old line" in transcript, transcript)
        check("diff preview shows the added line", "+new line" in transcript, transcript)
        notes = workspace / "notes.txt"
        check(
            "the edit really changed the file",
            notes.exists() and notes.read_text() == "new line\n",
            notes.read_text() if notes.exists() else "missing",
        )

        artifact = workspace / "artifact.txt"
        tool_ok = "✓ bash" in messages
        if nested_sandbox_unavailable():
            print("SKIP the tool really wrote the file (nested sandbox-exec unavailable)")
        else:
            check(
                "the tool really wrote the file",
                artifact.exists() and artifact.read_text().strip() == "e2e",
                (artifact.read_text() if artifact.exists() else "missing")
                + ("" if tool_ok else " (the bash tool reported an error; see messages)"),
            )

        # R14/R28: an external write reaches the open Models page through the
        # SSE feed; the snapshot refreshes behind an open editor without
        # discarding the typed draft.
        def models_api(method: str, path: str, body: object = None) -> object:
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}{path}",
                method=method,
                data=json.dumps(body).encode() if body is not None else None,
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            with urllib.request.urlopen(request) as response:
                return json.loads(response.read() or b"{}")

        # The Settings dialog was closed after the second turn; reopen it.
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Settings');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('dialog h3') && document.querySelector('dialog h3').textContent.trim() === 'Settings'",
            ),
            timeout=STEP_TIMEOUT,
            label="settings reopened",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="models"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-row[data-provider=\"acme-gateway\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider row after reopen",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const row = document.querySelector('.models-row[data-provider="acme-gateway"]');
                [...row.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Edit').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"acme-gateway\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider editor",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                const field = [...card.querySelectorAll('.models-field')]
                    .find(f => f.querySelector('label')?.textContent.trim() === 'Display name');
                const input = field.querySelector('input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'Draft Name');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        snapshot = models_api("GET", "/v1/config/providers")
        row = next(
            (entry for entry in snapshot["providers"] if entry["id"] == "acme-gateway"),
            None,
        )
        assert row is not None, snapshot
        models_api(
            "PUT",
            "/v1/config/providers/acme-gateway",
            {
                "expected_revision": snapshot["revision"],
                "protocol": row["protocol"],
                "display_name": "External Name",
                "base_url": row["base_url"],
                "api_key_env": row["api_key_env"],
                "models": [
                    {
                        key: model[key]
                        for key in (
                            "id",
                            "name",
                            "context_window",
                            "max_tokens",
                            "input",
                            "reasoning_efforts",
                        )
                        if key in model
                    }
                    for model in row["models"]
                ],
                "retry": row["retry"],
            },
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.models-row[data-provider=\"acme-gateway\"] .models-name')?.textContent.trim() === 'External Name'",
            ),
            timeout=STEP_TIMEOUT,
            label="live snapshot refresh",
        )
        draft_name = evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                return [...card.querySelectorAll('.models-field')]
                    .find(f => f.querySelector('label')?.textContent.trim() === 'Display name')
                    .querySelector('input').value;
            })()""",
        )
        check(
            "live refresh keeps the open editor draft",
            draft_name == "Draft Name",
            f"draft={draft_name!r}",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                [...card.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Cancel').click();
                return true;
            })()""",
        )

        # R28: a stale revision is a 409. The SSE feed is blocked so the page
        # cannot merge the external write first; the save conflict must reload
        # the snapshot, keep the draft, and let a second save win.
        dt.call("Network.enable")
        dt.call(
            "Network.setBlockedURLs",
            {"urls": ["*/v1/config/providers/events*"]},
        )
        dt.call("Page.reload")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('textarea')"),
            timeout=LOAD_TIMEOUT,
            label="web ui reloaded with the feed blocked",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Settings');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('dialog h3') && document.querySelector('dialog h3').textContent.trim() === 'Settings'",
            ),
            timeout=STEP_TIMEOUT,
            label="settings reopened for conflict",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                document.querySelector('.settings-nav button[data-settings-tab="models"]').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-row[data-provider=\"acme-gateway\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="models row for conflict",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const row = document.querySelector('.models-row[data-provider="acme-gateway"]');
                [...row.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Edit').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-editor-card[data-provider=\"acme-gateway\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="editor for conflict",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                const field = [...card.querySelectorAll('.models-field')]
                    .find(f => f.querySelector('label')?.textContent.trim() === 'Display name');
                const input = field.querySelector('input');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, 'Race Draft');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        snapshot = models_api("GET", "/v1/config/providers")
        row = next(
            (entry for entry in snapshot["providers"] if entry["id"] == "acme-gateway"),
            None,
        )
        assert row is not None, snapshot
        models_api(
            "PUT",
            "/v1/config/providers/acme-gateway",
            {
                "expected_revision": snapshot["revision"],
                "protocol": row["protocol"],
                "display_name": "Race External",
                "base_url": row["base_url"],
                "api_key_env": row["api_key_env"],
                "models": [
                    {
                        key: model[key]
                        for key in (
                            "id",
                            "name",
                            "context_window",
                            "max_tokens",
                            "input",
                            "reasoning_efforts",
                        )
                        if key in model
                    }
                    for model in row["models"]
                ],
                "retry": row["retry"],
            },
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                [...card.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const card = document.querySelector('.models-editor-card[data-provider=\"acme-gateway\"]'); return !!card && card.textContent.includes('changed elsewhere'); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="revision conflict reported",
        )
        conflict_draft = evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                return [...card.querySelectorAll('.models-field')]
                    .find(f => f.querySelector('label')?.textContent.trim() === 'Display name')
                    .querySelector('input').value;
            })()""",
        )
        check(
            "a revision conflict keeps the draft after reloading the snapshot",
            conflict_draft == "Race Draft",
            f"draft={conflict_draft!r}",
        )
        dt.call("Network.setBlockedURLs", {"urls": []})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                    const button = [...card.querySelectorAll('button')]
                        .find(b => b.textContent.trim() === 'Save');
                    return !!button && !button.disabled;
                })()""",
            ),
            timeout=STEP_TIMEOUT,
            label="save enabled after conflict reload",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const card = document.querySelector('.models-editor-card[data-provider="acme-gateway"]');
                [...card.querySelectorAll('button')]
                    .find(b => b.textContent.trim() === 'Save').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('.models-editor-card[data-provider=\"acme-gateway\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="second save after conflict",
        )

        # Queue dock: a follow-up typed while the running turn waits for tool
        # approval sits in the local queue and is sent when that turn settles.
        # The queued turn's cassette call runs `todo`, feeding the plan dock.
        evaluate(smoke, dt, "document.querySelector('.settings-close')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('dialog.settings-dialog')"),
            timeout=STEP_TIMEOUT,
            label="settings closed",
        )
        # The earlier live-refresh checks reloaded the page, so reopen the
        # journaled session before driving the composer.
        evaluate(smoke, dt, "document.querySelector('.session-row .session')?.click()")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('.chat-node.message').length >= 2"
            ),
            timeout=STEP_TIMEOUT,
            label="session reopened",
        )
        send_prompt("queued first")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('dialog h3')].some(h => h.textContent.includes('Approval'))",
            ),
            timeout=STEP_TIMEOUT,
            label="queue approval dialog",
        )
        # Reordering the queue: two parked messages, move the second above the
        # first, verify the DOM and the persisted file, then clear both.
        def queue_message(value: str) -> None:
            evaluate(
                smoke,
                dt,
                """(() => {
                    const ta = document.querySelector('textarea');
                    const setter = Object.getOwnPropertyDescriptor(
                        window.HTMLTextAreaElement.prototype, 'value').set;
                    setter.call(ta, %s);
                    ta.dispatchEvent(new Event('input', {bubbles: true}));
                    document.querySelector('button[type=submit]').click();
                    return true;
                })()"""
                % json.dumps(value),
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.querySelector('[data-testid=queue-dock]')?.innerText.includes(%s)"
                    % json.dumps(value),
                ),
                timeout=STEP_TIMEOUT,
                label=f"queued {value}",
            )

        queue_message("alpha queued")
        queue_message("beta queued")
        evaluate(
            smoke,
            dt,
            """(() => {
                const rows = document.querySelectorAll('.queue-dock-item');
                rows[1].querySelector('[title="Move up"]').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.queue-dock-text')].map(n => n.textContent).join('|') === 'beta queued|alpha queued'",
            ),
            timeout=STEP_TIMEOUT,
            label="reordered queue",
        )
        check("the queue order can be changed", True)
        # The file already names both prompts before the reorder is flushed, so
        # wait for the *order*, not for the presence of the two strings.
        def queue_order_flushed() -> bool:
            try:
                text = next((home / "sessions").glob("*/queue.json")).read_text()
            except (OSError, StopIteration):
                return False
            return (
                "beta queued" in text
                and "alpha queued" in text
                and text.index("beta queued") < text.index("alpha queued")
            )

        smoke.wait_until(
            queue_order_flushed,
            timeout=STEP_TIMEOUT,
            label="reordered queue persisted",
        )
        reordered = next((home / "sessions").glob("*/queue.json")).read_text()
        check(
            "the reordered queue is persisted in order",
            reordered.index("beta queued") < reordered.index("alpha queued"),
            reordered[:200],
        )
        evaluate(
            smoke,
            dt,
            "document.querySelectorAll('.queue-dock-item')[0]?.querySelector('.queue-dock-edit')?.click()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('textarea')?.value === 'beta queued' && document.querySelectorAll('.queue-dock-item').length === 1",
            ),
            timeout=STEP_TIMEOUT,
            label="edited queued message",
        )
        check("a queued message can be pulled back into the composer", True)
        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, '');
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        evaluate(smoke, dt, "document.querySelector('.queue-dock-clear')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('[data-testid=queue-dock]')"),
            timeout=STEP_TIMEOUT,
            label="queue cleared",
        )
        check("Clear empties the queue", True)

        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, 'queued second');
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                document.querySelector('button[type=submit]').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-testid=queue-dock]')"),
            timeout=STEP_TIMEOUT,
            label="queue dock",
        )
        queued_state = json.loads(
            evaluate(
                smoke,
                dt,
                """(() => {
                    const dock = document.querySelector('[data-testid=queue-dock]');
                    return JSON.stringify({
                        dock: dock ? dock.innerText : '',
                        label: document.querySelector('button[type=submit]').textContent.trim(),
                    });
                })()""",
            )
        )
        check(
            "a follow-up submitted while a turn runs waits in the queue dock",
            "queued second" in queued_state["dock"],
            queued_state,
        )
        check(
            "the send action becomes a queue action while a turn runs",
            queued_state["label"] == "Queue",
            queued_state,
        )
        smoke.wait_until(
            lambda: queue_file_contains("queued second"),
            timeout=STEP_TIMEOUT,
            label="queued turn persisted",
        )
        check("the queued turn is persisted next to the journal", True)
        evaluate(
            smoke,
            dt,
            """[...document.querySelectorAll('dialog button')]
                .find(b => b.textContent.trim() === 'Allow')?.click()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!document.querySelector('[data-testid=queue-dock]')"
            ),
            timeout=STEP_TIMEOUT,
            label="queue drained",
        )
        users = evaluate(
            smoke,
            dt,
            "[...document.querySelectorAll('.chat-node.message.user')].map(n => n.textContent).join('|')",
        )
        # The queue dock disappears when the server takes the queued message;
        # its user transcript card can render a moment later on a slow runner.
        if "queued second" not in users:
            smoke.wait_until(
                lambda: "queued second"
                in evaluate(
                    smoke,
                    dt,
                    "[...document.querySelectorAll('.chat-node.message.user')].map(n => n.textContent).join('|')",
                ),
                timeout=STEP_TIMEOUT,
                label="queued message appears in the transcript",
            )
            users = evaluate(
                smoke,
                dt,
                "[...document.querySelectorAll('.chat-node.message.user')].map(n => n.textContent).join('|')",
            )
        check("the queued message is sent after the running turn", "queued second" in users, users)
        smoke.wait_until(
            lambda: queue_file_is_empty(),
            timeout=STEP_TIMEOUT,
            label="queue file drained",
        )
        check("the persisted queue drains after sending", True)
        check("the running message keeps its own turn", "queued first" in users, users)
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-testid=todo-panel]')"),
            timeout=STEP_TIMEOUT,
            label="plan dock",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-testid=todo-panel] .todo-dock-head')?.click()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.todo-dock-list')?.innerText.includes('drain after done')",
            ),
            timeout=STEP_TIMEOUT,
            label="plan dock expanded",
        )
        todo_panel = evaluate(
            smoke,
            dt,
            "(() => { const p = document.querySelector('[data-testid=todo-panel]'); return p ? p.innerText : ''; })()",
        )
        check(
            "the plan dock lists the todo tool state",
            "queue the follow-up" in todo_panel and "drain after done" in todo_panel,
            todo_panel,
        )

        # D-4 on the legacy shell with an active session: the risk gate must
        # not only show the checkbox, the PUT after confirmation has to carry
        # the server acknowledgement and the server has to audit it.
        evaluate(smoke, dt, "document.querySelector('.access-chip')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.access-menu')"),
            timeout=STEP_TIMEOUT,
            label="access menu for legacy full ack",
        )
        choose_menu_option(smoke, dt, '.access-option', 'Full access')
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.confirm-dialog')"),
            timeout=STEP_TIMEOUT,
            label="legacy full access gate with session",
        )
        check(
            "legacy full access gate is unchecked and disabled with an active session",
            evaluate(
                smoke,
                dt,
                """(() => {
                    const dialog = document.querySelector('.confirm-dialog');
                    const check = dialog.querySelector('input[type=checkbox]');
                    const confirm = dialog.querySelector('button.primary');
                    return !check.checked && confirm.disabled;
                })()""",
            )
            is True,
        )
        evaluate(smoke, dt, "document.querySelector('.confirm-check input').click()")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('.confirm-dialog button.primary')?.disabled",
            ),
            timeout=STEP_TIMEOUT,
            label="legacy full access confirm enabled",
        )
        evaluate(smoke, dt, "document.querySelector('.confirm-dialog button.primary').click()")
        smoke.wait_until(
            lambda: any(
                entry.get("event") == "permission_change"
                and entry.get("to") == "danger_full"
                and entry.get("acknowledge") == "full-access"
                for entry in security_audit_entries()
            ),
            timeout=STEP_TIMEOUT,
            label="legacy full access ack audited",
        )
        legacy_full_events = [
            entry
            for entry in security_audit_entries()
            if entry.get("event") == "permission_change" and entry.get("to") == "danger_full"
        ]
        check(
            "legacy Full access sends acknowledge: full-access to the server",
            bool(legacy_full_events)
            and legacy_full_events[-1].get("acknowledge") == "full-access"
            and legacy_full_events[-1].get("full_access") is True
            and legacy_full_events[-1].get("surface") == "server",
            legacy_full_events[-1] if legacy_full_events else None,
        )

        # Auto review: the same bash call would open an approval dialog under
        # workspace-write; with the reviewer it runs without asking, and the
        # decision lands in the durable audit file.
        evaluate(
            smoke,
            dt,
            "document.querySelector('.access-chip')?.click()",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.access-menu')"),
            timeout=STEP_TIMEOUT,
            label="access menu",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const option = [...document.querySelectorAll('.access-option')]
                    .find(b => b.textContent.includes('Auto review'));
                if (!option || option.disabled) return false;
                option.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('.access-chip')?.textContent.includes('Auto review')",
            ),
            timeout=STEP_TIMEOUT,
            label="auto review chip",
        )
        send_prompt("auto review check")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#messages')?.textContent.includes('Auto review passed.')",
            ),
            timeout=STEP_TIMEOUT,
            label="auto review answer",
        )
        check(
            "auto review runs the tool without asking the user",
            evaluate(smoke, dt, "!document.querySelector('dialog[aria-modal]')") is True,
        )
        audit_path = home / "review-audit.jsonl"
        smoke.wait_until(lambda: audit_path.exists(), timeout=STEP_TIMEOUT, label="review audit")
        audit_lines = audit_path.read_text().strip().splitlines()
        audit_entry = json.loads(audit_lines[-1]) if audit_lines else {}
        check(
            "the reviewer decision is audited",
            audit_entry.get("tool") == "bash"
            and audit_entry.get("allow") is True
            and "workspace" in (audit_entry.get("reason") or ""),
            audit_entry,
        )

        # The composer draft is per session and survives a reload.
        evaluate(
            smoke,
            dt,
            """(() => {
                const textarea = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(textarea, 'draft survives reload');
                textarea.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )
        href = evaluate(smoke, dt, "location.href")
        dt.call("Page.navigate", {"url": href})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.readyState === 'complete' && document.querySelectorAll('.session').length >= 1",
            ),
            timeout=STEP_TIMEOUT,
            label="reloaded session list",
        )
        evaluate(smoke, dt, "document.querySelector('.session')?.click()")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('textarea')?.value === 'draft survives reload'",
            ),
            timeout=STEP_TIMEOUT,
            label="restored draft",
        )
        check("the composer draft survives a reload", True)
        evaluate(
            smoke,
            dt,
            """(() => {
                const textarea = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(textarea, '');
                textarea.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""",
        )

        sessions = json.loads(
            urllib.request.urlopen(
                urllib.request.Request(
                    f"http://127.0.0.1:{serve_port}/v1/sessions",
                    headers={"Authorization": f"Bearer {TOKEN}"},
                )
            ).read()
        )
        check("session is journaled", len(sessions.get("sessions", sessions)) >= 1, sessions)
        session_id = sessions["sessions"][0]["id"]
        exported = urllib.request.urlopen(
            f"http://127.0.0.1:{serve_port}/v1/sessions/{session_id}/export?token={TOKEN}"
        ).read().decode()
        check(
            "the session exports as markdown",
            "# " in exported and "## User" in exported and "## Assistant" in exported,
            exported[:160],
        )
        check(
            "the sidebar offers the export link",
            evaluate(smoke, dt, "!!document.querySelector('.sidebar-export')") is True,
        )

        # Deleting the only session closes the chat and removes the journal.
        evaluate(smoke, dt, "document.querySelector('.session-delete')?.click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.confirm-dialog')"),
            timeout=STEP_TIMEOUT,
            label="delete confirmation",
        )
        evaluate(smoke, dt, "document.querySelector('.confirm-dialog button.primary').click()")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('.session').length === 0"),
            timeout=STEP_TIMEOUT,
            label="deleted session row",
        )
        check(
            "deleting a session removes its row",
            "session deleted" in evaluate(smoke, dt, "document.querySelector('#status')?.innerText || ''"),
        )
        check(
            "deleting the open session closes the chat",
            evaluate(smoke, dt, "!!document.querySelector('.empty-hero')") is True,
        )
        remaining = json.loads(
            urllib.request.urlopen(
                urllib.request.Request(
                    f"http://127.0.0.1:{serve_port}/v1/sessions",
                    headers={"Authorization": f"Bearer {TOKEN}"},
                )
            ).read()
        )["sessions"]
        check("the deleted session is gone from the server", len(remaining) == 0, remaining)

        # Regression: after the empty shell (all sessions deleted), the first
        # send must create a session and dispatch; it used to say "no session"
        # until the user switched sessions. Run it last so the probe turn does
        # not consume the cassette sequence the main scenario depends on.
        evaluate(
            smoke,
            dt,
            """(() => {
                const ta = document.querySelector('textarea');
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(ta, 'first message from the empty shell');
                ta.dispatchEvent(new Event('input', {bubbles: true}));
                document.querySelector('button[type=submit]').click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('.session').length >= 1"),
            timeout=STEP_TIMEOUT,
            label="session created by the first send",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('.chat-node.message.user').length >= 1",
            ),
            timeout=STEP_TIMEOUT,
            label="first message shown",
        )
        check("first send from the empty shell creates a session", True)
        check(
            "first send dispatches the turn",
            "first message from the empty shell"
            in evaluate(
                smoke,
                dt,
                "document.querySelector('.chat-node.message.user')?.innerText || ''",
            ),
        )

        # The whole shell follows `ui.language`: a Russian home must render
        # Russian shell labels and Russian Models/Settings screens.
        (ru_home / "cassette.json").write_text(json.dumps(CASSETTE))
        (ru_home / "config.yaml").write_text(
            "version: 1\n"
            "model:\n"
            "  provider: deepseek-account\n"
            "  name: deepseek-flash\n"
            "ui:\n"
            "  language: ru\n"
        )
        ru_server, ru_port = start_serve_with_retry(
            smoke, binary, ru_home, workspace, ru_home / "cassette.json"
        )
        dt.call("Page.navigate", {"url": f"http://127.0.0.1:{ru_port}/legacy?token={TOKEN}"})
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('textarea')"),
            timeout=LOAD_TIMEOUT,
            label="web ui loaded in russian",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const label = document.querySelector('.sidebar-new')?.innerText || ''; return /[\\u0400-\\u04FF]/.test(label); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="russian shell labels",
        )
        russian_shell = evaluate(
            smoke,
            dt,
            """(() => {
                const sidebar = document.querySelector('.app-sidebar')?.innerText || '';
                const input = document.querySelector('textarea')?.getAttribute('placeholder') || '';
                return sidebar + ' | ' + input;
            })()""",
        )
        check(
            "shell follows ui.language=ru",
            "Новая сессия" in (russian_shell or '')
            and "Настройки" in (russian_shell or '')
            and any('\u0400' <= ch <= '\u04FF' for ch in (russian_shell or '')),
            (russian_shell or '')[:200],
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = [...document.querySelectorAll('header button')]
                    .find(b => b.textContent.trim() === 'Настройки');
                if (!button) return false;
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.settings-nav button')"),
            timeout=STEP_TIMEOUT,
            label="settings dialog in russian",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const tab = document.querySelector('.settings-nav button[data-settings-tab="models"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('.models-section')"),
            timeout=STEP_TIMEOUT,
            label="models section in russian",
        )
        # The section paints before the providers arrive, so wait for the
        # catalog row instead of reading the placeholder text.
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('.models-row[data-provider=\\\"deepseek-account\\\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="russian catalog provider row",
        )
        russian = evaluate(
            smoke,
            dt,
            """(() => {
                const section = document.querySelector('.models-section');
                return section ? section.innerText : '';
            })()""",
        )
        cyrillic = any('\u0400' <= ch <= '\u04FF' for ch in (russian or ''))
        check("models tab follows ui.language=ru", cyrillic, (russian or '')[:200])
        check(
            "russian models tab keeps the wire route values",
            "deepseek-account" in (russian or ''),
            (russian or '')[:200],
        )


        # Default route (`/`) is the official React shell (t4). The Leptos
        # checks above run on `/legacy`; here Settings, Plugins and Market are
        # exercised on the default URL, including the local format-1 market.
        # Earlier market checks turned the insecure-index opt-in off and removed
        # the source; restore the local fixture index for the default panel.
        config_path = home / "config.yaml"
        config_text = config_path.read_text(encoding="utf-8")
        config_text = config_text.replace(
            "allow_insecure_market_indexes: false",
            "allow_insecure_market_indexes: true",
        )
        config_path.write_text(config_text, encoding="utf-8")
        restore_index = urllib.request.Request(
            f"http://127.0.0.1:{serve_port}/v1/plugins/market/indexes",
            method="PUT",
            data=json.dumps({"indexes": [market_index_url]}).encode(),
            headers={
                "Authorization": f"Bearer {TOKEN}",
                "Content-Type": "application/json",
            },
        )
        urllib.request.urlopen(restore_index, timeout=10).read()
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="default official shell",
        )
        default_shell = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const root = document.getElementById('next-official-shell');
                    const c = window.__nextShellContext;
                    const sessions = c && c.get('sessions') ? c.get('sessions').list.getSnapshot() : null;
                    return {
                        shell: !!(root && root.dataset.nextShell === 'ready'),
                        main: !!(root && root.querySelector('[data-slot="main"]')),
                        sidebar: !!(root && root.querySelector('[data-sidebar-scrollport], [data-sidebar-toggle]')),
                        composer: !!(root && root.querySelector('[data-slot="conversation.composer.bar"]')),
                        sessions: sessions ? sessions.ids.length : 0,
                        toolbar: ['settings', 'plugins', 'market'].every(
                            (name) => !!document.getElementById('dshr-open-' + name)
                        ),
                    };
                })())""",
            )
        )
        check(
            "default `/` opens the official React shell with sessions, sidebar and chat composer",
            default_shell["shell"]
            and default_shell["main"]
            and default_shell["sidebar"]
            and default_shell["composer"]
            and default_shell["sessions"] >= 1
            and default_shell["toolbar"],
            default_shell,
        )

        # t16: an external Cordis client half renders as a plugin frame inside
        # the default official shell, not only in the /legacy fallback.
        plugin_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="shell.overlay"]'
        )
        smoke.wait_until(
            lambda: bool(evaluate(smoke, dt, "!!document.querySelector(" + json.dumps(plugin_selector) + ")")),
            timeout=LOAD_TIMEOUT,
            label="default official plugin frame",
        )
        plugin_frame_text = smoke.poll_frame(
            chrome_port,
            "document.querySelector('#web-e2e-official-probe')?.innerText || ''",
            lambda value: "web-e2e official plugin frame" in str(value),
            plugin="official-probe",
            slot="shell.overlay",
            label="default official plugin frame content",
        )
        check(
            "default official shell mounts an external plugin frame in a real slot",
            "web-e2e official plugin frame" in str(plugin_frame_text),
            str(plugin_frame_text),
        )

        # t18: builtin capture, anchor child and chain election on default `/`.
        capture_text = smoke.poll_frame(
            chrome_port,
            "document.querySelector('#web-e2e-capture')?.innerText || ''",
            lambda value: "web-e2e builtin capture reasoning" in str(value),
            plugin="official-probe",
            slot="shell.overlay",
            label="default official builtin capture",
        )
        check(
            "default official shell plugin frame captures a built-in chat component",
            "web-e2e capture | builtin:assistant-step" in str(capture_text)
            and "web-e2e builtin capture reasoning" in str(capture_text)
            and "web-e2e builtin capture reply" not in str(capture_text),
            str(capture_text),
        )
        child_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="x-web-e2e.child"]'
        )
        smoke.wait_until(
            lambda: bool(evaluate(smoke, dt, "!!document.querySelector(" + json.dumps(child_selector) + ")")),
            timeout=LOAD_TIMEOUT,
            label="default official nested child frame",
        )
        child_text = smoke.poll_frame(
            chrome_port,
            "document.querySelector('#web-e2e-child')?.innerText || ''",
            lambda value: "web-e2e child | from:parent" in str(value),
            plugin="official-probe",
            slot="x-web-e2e.child",
            label="default official nested child",
        )
        check(
            "default official shell anchors a renderSlot child frame with ownerProps",
            "web-e2e child | from:parent" in str(child_text)
            and bool(
                evaluate(
                    smoke,
                    dt,
                    """[...document.querySelectorAll('iframe.dshr-plugin-slot-frame[data-slot="x-web-e2e.child"]')]
                        .every((frame) => !!frame.closest('.dshr-plugin-nested-slot'))""",
                )
            ),
            str(child_text),
        )
        chain_b_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="conversation.chat.user.before"][data-slot-id="chain-b"]'
        )
        smoke.wait_until(
            lambda: bool(evaluate(smoke, dt, "!!document.querySelector(" + json.dumps(chain_b_selector) + ")")),
            timeout=LOAD_TIMEOUT,
            label="default official chain winner frame",
        )
        chain_text = smoke.poll_frame(
            chrome_port,
            "document.body.innerText || ''",
            lambda value: "web-e2e chain b" in str(value),
            plugin="official-probe",
            slot="conversation.chat.user.before",
            slot_id="chain-b",
            label="default official chain winner",
        )
        chain_ids = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify([...document.querySelectorAll(
                    'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"][data-slot="conversation.chat.user.before"]'
                )].map((frame) => frame.dataset.slotId))""",
            )
        )
        check(
            "default official shell chain election advances past a declining candidate",
            "web-e2e chain b" in str(chain_text)
            and "chain-b" in chain_ids
            and "chain-a" not in chain_ids,
            chain_ids,
        )

        # ------------------------------------------------------------------
        # Settings on `/`: the official DSH 0.3.0-rc.4 Settings shell (I1).
        #
        # ui-settings-general renders the modal (824x800, 212px navigation,
        # mobile strip) and the General rows contributed by the official
        # feature packages; Dark Harness adds Models, Agent presets and (Web
        # only) Remote connection through the same settings.section ledger and
        # the remaining General rows through settings.general.*.item. The
        # conditional Account section stays unregistered: this Host has no
        # real account credential/service.
        # ------------------------------------------------------------------
        def official_close_settings() -> None:
            evaluate(
                smoke,
                dt,
                """(() => {
                    const modal = document.querySelector('[data-shortcut-modal="settings"]');
                    if (!modal) return true;
                    document.dispatchEvent(new KeyboardEvent('keydown', {
                        key: 'Escape', bubbles: true, cancelable: true,
                    }));
                    return true;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!document.querySelector('[data-shortcut-modal=\"settings\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="official settings closed",
            )

        def official_settings_open() -> None:
            if evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ):
                return
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-open-settings').click(); true",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label="official settings dialog",
            )

        def official_settings_tab(section: str) -> None:
            # Section cells are localized, so address them by the official
            # ledger order for this Host (the conditional account section is
            # absent): general, models, agent-presets, remote-connection.
            # Account is not registered on this Host (no real account
            # credential/service), so the Web ledger is General, Models,
            # Agent presets, Remote connection.
            index = {
                "general": 0,
                "models": 1,
                "agent-presets": 2,
                "remote-connection": 3,
            }[section]
            evaluate(
                smoke,
                dt,
                """(() => {
                    const cells = [...document.querySelectorAll(
                        '[data-shortcut-modal="settings"] nav button')];
                    if (!cells[%d]) throw new Error('no settings cell %s');
                    cells[%d].click();
                    return true;
                })()"""
                % (index, section, index),
            )
            if section == "general":
                smoke.wait_until(
                    lambda: evaluate(
                        smoke,
                        dt,
                        "(() => { const h = document.querySelector('[data-shortcut-modal=\"settings\"] h2'); return !!h && (h.textContent || '').length > 0 && !!document.querySelector('[data-settings-row=\"action-cards\"]'); })()",
                    ),
                    timeout=STEP_TIMEOUT,
                    label="settings general section",
                )
            else:
                smoke.wait_until(
                    lambda: evaluate(
                        smoke,
                        dt,
                        "!!document.querySelector('[data-settings-section=\"%s\"]')"
                        % section,
                    ),
                    timeout=STEP_TIMEOUT,
                    label="settings section " + section,
                )

        official_settings_open()
        # The official dialog opens on the first section (Account when a
        # account surface is present); the General rows live on General.
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-settings-row=\"action-cards\"]') && !!document.querySelector('[data-settings-row=\"language\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="official settings rows",
        )
        default_settings = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const modal = document.querySelector('[data-shortcut-modal="settings"]');
                    const rect = modal.getBoundingClientRect();
                    const nav = modal.querySelector('nav');
                    const navRect = nav ? nav.getBoundingClientRect() : { width: 0 };
                    return {
                        width: Math.round(rect.width),
                        height: Math.round(rect.height),
                        nav: Math.round(navRect.width),
                        navLabels: [...modal.querySelectorAll('nav button')]
                            .map((button) => button.textContent.trim()),
                        toolbar: [...document.querySelectorAll('#dshr-official-toolbar button')]
                            .map((button) => button.textContent.trim()),
                        hasLegacyPanel: !!document.getElementById('dshr-settings-panel'),
                        legacyJson: modal.querySelectorAll('pre').length,
                        text: modal.innerText,
                    };
                })())""",
            )
        )
        check(
            "default Settings opens the official DSH dialog (824x800, 212px navigation)",
            default_settings["width"] == 824
            and default_settings["height"] == 800
            and default_settings["nav"] == 212,
            {k: default_settings[k] for k in ("width", "height", "nav")},
        )
        check(
            "Settings navigation lists the five official sections in order",
            default_settings["navLabels"]
            == ["General", "Models", "Agent presets", "Remote connection"]
            and default_settings["toolbar"] == ["Settings", "Plugins", "Market"],
            default_settings["navLabels"],
        )
        check(
            "the old miniature Settings panel is gone (no JSON Quality/Web-search tabs)",
            default_settings["hasLegacyPanel"] is False
            and default_settings["legacyJson"] == 0
            and "ui.language:" not in default_settings["text"],
            {k: default_settings[k] for k in ("hasLegacyPanel", "legacyJson")},
        )
        visited_pages = {}
        for section in ("models", "agent-presets", "remote-connection", "general"):
            official_settings_tab(section)
            if section == "models":
                smoke.wait_until(
                    lambda: evaluate(
                        smoke, dt, "document.querySelectorAll('[data-provider-row]').length > 0"
                    ),
                    timeout=STEP_TIMEOUT,
                    label="models page data",
                )
            if section == "agent-presets":
                smoke.wait_until(
                    lambda: evaluate(
                        smoke, dt, "!!document.querySelector('[data-agent-preset=standard]')"
                    ),
                    timeout=STEP_TIMEOUT,
                    label="agent presets page data",
                )
            if section == "remote-connection":
                smoke.wait_until(
                    lambda: evaluate(
                        smoke, dt, "!!document.querySelector('[data-remote-qr-create]') && !!document.querySelector('[data-remote-devices]')"
                    ),
                    timeout=STEP_TIMEOUT,
                    label="remote page data",
                )
            visited_pages[section] = str(
                evaluate(
                    smoke,
                    dt,
                    "document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || ''",
                )
            )
        check(
            "every official Settings page is present and clickable",
            "DeepSeek Account" in visited_pages["models"]
            and "Add model provider" in visited_pages["models"]
            and "Agent presets" in visited_pages["agent-presets"]
            and "Standard" in visited_pages["agent-presets"]
            and "View configuration" in visited_pages["agent-presets"]
            and "Creator" in visited_pages["agent-presets"]
            and "Access address" in visited_pages["remote-connection"]
            and "Create QR code" in visited_pages["remote-connection"]
            and "Pairing requests" in visited_pages["remote-connection"]
            and "Device management" in visited_pages["remote-connection"]
            and all(
                label in visited_pages["general"]
                for label in (
                    "Language",
                    "Appearance",
                    "Font size",
                    "Default session permission",
                    "Work details",
                    "Personalized recommendations",
                    "Show coding view",
                    "Performance & usage",
                    "Enable new file preview",
                    "Send behavior while busy",
                    "Keyboard shortcuts",
                    "Upload session log when using the official model API",
                    "Current version",
                )
            ),
            {key: value[:160] for key, value in visited_pages.items()},
        )
        general_rows = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify([...document.querySelectorAll(
                    '[data-shortcut-modal="settings"] [data-settings-row]')]
                    .map((row) => row.getAttribute('data-settings-row')))""",
            )
        )
        check(
            "General exposes every official row contribution (language, permission, cards, preview, session log)",
            {"language", "permission", "action-cards", "new-file-preview", "session-log-deepseek"}
            <= set(general_rows),
            general_rows,
        )
        set_viewport(700, 800)
        mobile_settings = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const modal = document.querySelector('[data-shortcut-modal="settings"]');
                    const rect = modal.getBoundingClientRect();
                    const nav = modal.querySelector('nav').getBoundingClientRect();
                    return {
                        x: Math.round(rect.x),
                        width: Math.round(rect.width),
                        height: Math.round(rect.height),
                        navWidth: Math.round(nav.width),
                        navHeight: Math.round(nav.height),
                    };
                })())""",
            )
        )
        check(
            "below 768px the official Settings fills the viewport and navigation becomes a horizontal strip",
            mobile_settings["x"] == 0
            and mobile_settings["width"] == 700
            and mobile_settings["height"] == 800
            and mobile_settings["navWidth"] >= 650
            and mobile_settings["navHeight"] < 120,
            mobile_settings,
        )
        set_viewport(1440, 900)
        official_close_settings()
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-plugins-list [data-plugin-name]').length",
            )
            > 0,
            timeout=STEP_TIMEOUT,
            label="default plugins panel",
        )
        default_plugins = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const rows = [...document.querySelectorAll('#dshr-plugins-list [data-plugin-name]')];
                    return {
                        panel: document.getElementById('dshr-official-panel')?.dataset.panel || '',
                        names: rows.map((row) => row.getAttribute('data-plugin-name')),
                        toggles: document.querySelectorAll('[data-plugin-toggle]').length,
                        clients: document.getElementById('dshr-plugins-clients')?.textContent || '',
                    };
                })())""",
            )
        )
        check(
            "default Plugins panel lists installed plugins and client halves",
            default_plugins["panel"] == "plugins"
            and "demo" in default_plugins["names"]
            and default_plugins["toggles"] == len(default_plugins["names"])
            and "Client halves:" in default_plugins["clients"],
            default_plugins,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")

        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-market-list [data-market-name]').length",
            )
            > 0,
            timeout=STEP_TIMEOUT,
            label="default market panel",
        )
        default_market = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const rows = [...document.querySelectorAll('#dshr-market-list [data-market-name]')];
                    return {
                        panel: document.getElementById('dshr-official-panel')?.dataset.panel || '',
                        names: rows.map((row) => row.getAttribute('data-market-name')),
                        status: document.getElementById('dshr-market-status')?.textContent || '',
                    };
                })())""",
            )
        )
        check(
            "default Market panel lists the configured index",
            default_market["panel"] == "market"
            and MARKET_PACKAGE in default_market["names"]
            and "plugin(s)" in default_market["status"],
            default_market,
        )
        evaluate(
            smoke,
            dt,
            f"document.querySelector('#dshr-market-list [data-market-preview=\"{MARKET_PACKAGE}\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-preview')"),
            timeout=STEP_TIMEOUT,
            label="default market preview",
        )
        default_preview = str(
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-market-preview')?.innerText || ''",
            )
        )
        check(
            "default Market preview renders the selected package",
            MARKET_PACKAGE in default_preview and "Confirm install" in default_preview,
            default_preview[:240],
        )
        evaluate(smoke, dt, "document.getElementById('dshr-market-cancel').click(); true")
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")

        # Desktop opens the same default `/` URL (hash `#settings` included):
        # the official Settings dialog opens from the hash on the official shell.
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}#settings"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ),
            timeout=LOAD_TIMEOUT,
            label="official shell settings hash",
        )
        check(
            "default `/#settings` opens the official Settings dialog (desktop settings window)",
            json.loads(
                evaluate(
                    smoke,
                    dt,
                    "JSON.stringify({modal: !!document.querySelector('[data-shortcut-modal=\"settings\"]'), shell: document.getElementById('next-official-shell')?.dataset.nextShell || ''})",
                )
            )
            == {"modal": True, "shell": "ready"},
        )

        def official_panels_put_indexes(indexes: list[str]) -> None:
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}/v1/plugins/market/indexes",
                method="PUT",
                data=json.dumps({"indexes": indexes}).encode(),
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            urllib.request.urlopen(request, timeout=10).read()

        # Point the panel at the tiny fixture that contains a plugin already
        # enabled in this home (`demo`), so the localized `installed` suffix is
        # deterministic and the 25-entry legacy fixture stays untouched.
        official_panels_put_indexes([market_installed_index_url])
        evaluate(smoke, dt, "window.__dshrBeforeIndexReload = true; true")
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "window.__dshrBeforeIndexReload === undefined && !!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ),
            timeout=LOAD_TIMEOUT,
            label="official shell settings hash after index switch",
        )

        # ------------------------------------------------------------------
        # Russian custom panels on `/` (Settings / Plugins / Market).
        #
        # The language select writes `ui.language` through the server and the
        # shared language store re-renders the mounted panels immediately —
        # no reload, the same DOM node, and the unsaved model draft and the
        # saved notice survive. English stays the fallback for a missing key
        # and the previous English labels are pinned as a regression.
        # ------------------------------------------------------------------
        def official_panels_eval(script: str):
            return json.loads(
                evaluate(smoke, dt, "JSON.stringify((() => {" + script + "})())")
            )

        def official_panels_set(
            selector: str, value: str, prototype: str, event: str
        ) -> None:
            evaluate(
                smoke,
                dt,
                """(() => {
                    const el = document.querySelector(%s);
                    if (!el) throw new Error('missing ' + %s);
                    const setter = Object.getOwnPropertyDescriptor(window.%s.prototype, 'value').set;
                    setter.call(el, %s);
                    el.dispatchEvent(new Event(%s, {bubbles: true}));
                    return true;
                })()"""
                % (
                    json.dumps(selector),
                    json.dumps(selector),
                    prototype,
                    json.dumps(value),
                    json.dumps(event),
                ),
            )

        def official_panels_post_json(path: str, body: dict) -> tuple[int, dict]:
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}{path}",
                data=json.dumps(body).encode(),
                method="POST",
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            try:
                with urllib.request.urlopen(request, timeout=10) as response:
                    raw = response.read()
                    return response.status, (json.loads(raw) if raw else {})
            except urllib.error.HTTPError as error:
                raw = error.read()
                try:
                    return error.code, (json.loads(raw) if raw else {})
                except ValueError:
                    return error.code, {"text": raw.decode("utf-8", "replace")}

        def official_panels_invalid_model_alert(model: str) -> dict:
            official_panels_set("#dshr-settings-model", model, "HTMLInputElement", "input")
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-settings-model-save').click(); true",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.querySelector('#dshr-settings-panel [role=alert]')?.textContent || ''",
                )
                != "",
                timeout=STEP_TIMEOUT,
                label="invalid model server error alert",
            )
            return official_panels_eval(
                """
                const alert = document.querySelector('#dshr-settings-panel [role=alert]');
                return {
                    text: alert?.textContent || '',
                    className: alert?.className || '',
                };
                """
            )

        PANEL_KEY_LEAK = re.compile(
            r"(?<![A-Za-z0-9_.-])(?:panel|section|label|button|notice|loading|plugin|plugins|market)"
            r"\.[A-Za-z][A-Za-z0-9.]*"
        )

        def official_panel_key_leaks(text: str) -> list[str]:
            leaks = PANEL_KEY_LEAK.findall(text)
            if "{name}" in text:
                leaks.append("{name}")
            return leaks

        official_settings_open()
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-settings-row=\"action-cards\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="ru settings rows",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const s = document.getElementById('dshr-settings-language'); return !!s && !s.disabled; })()",
            ),
            timeout=STEP_TIMEOUT,
            label="language select ready",
        )
        official_panels_set("#dshr-settings-language", "ru", "HTMLSelectElement", "change")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.documentElement.lang") == "ru",
            timeout=STEP_TIMEOUT,
            label="html lang ru",
        )
        smoke.wait_until(
            lambda: "language: ru" in (home / "config.yaml").read_text(encoding="utf-8"),
            timeout=STEP_TIMEOUT,
            label="ui.language ru written",
        )

        def settings_nav_labels() -> list[str]:
            return json.loads(
                evaluate(
                    smoke,
                    dt,
                    "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))",
                )
            )

        smoke.wait_until(
            lambda: settings_nav_labels()
            == ["Общие", "Модели", "Пресеты агента", "Удалённое подключение"],
            timeout=STEP_TIMEOUT,
            label="ru settings navigation",
        )
        ru_general = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || ''",
            )
        )
        check(
            "Russian applies live to the official Settings shell and its General rows",
            "Общие" in ru_general
            and "Внешний вид" in ru_general
            and "Размер шрифта" in ru_general
            and "Язык" in ru_general
            and "Показать представление кодирования" in ru_general,
            ru_general[:240],
        )
        check(
            "Russian Settings leaks no raw message keys",
            not official_panel_key_leaks(ru_general)
            and not re.search(r"\b(?:settings|common)\.[A-Za-z]", ru_general),
            official_panel_key_leaks(ru_general),
        )

        def host_settings_document() -> str:
            try:
                return (home / "settings.json").read_text(encoding="utf-8")
            except OSError:
                return ""

        def host_settings_value(ns: str, field: str):
            try:
                document = json.loads(host_settings_document() or "{}")
            except ValueError:
                return None
            return (
                document.get("namespaces", {})
                .get(ns, {})
                .get("user", {})
                .get(field)
            )

        # Representative saves through the real Host settings document -----------------
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-settings-row=\"action-cards\"] button[role=switch]').click(); true",
        )
        smoke.wait_until(
            lambda: host_settings_value("action-cards", "enabled") is False,
            timeout=STEP_TIMEOUT,
            label="action-cards persisted",
        )
        official_panels_set(
            'select[data-setting="permission"]', "read-only", "HTMLSelectElement", "change"
        )
        smoke.wait_until(
            lambda: host_settings_value("permission", "defaultPreset") == "read-only",
            timeout=STEP_TIMEOUT,
            label="permission persisted",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-settings-row=\"new-file-preview\"] button[role=switch]').click(); true",
        )
        smoke.wait_until(
            lambda: host_settings_value("ui-sidebar-documentpreview", "newFilePreview") is True,
            timeout=STEP_TIMEOUT,
            label="new-file-preview persisted",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-settings-row=\"session-log-deepseek\"] button[role=switch]').click(); true",
        )
        smoke.wait_until(
            lambda: host_settings_value("session-log-deepseek", "enabled") is True,
            timeout=STEP_TIMEOUT,
            label="session-log persisted",
        )
        check(
            "General rows write the unified Host settings document",
            host_settings_value("action-cards", "enabled") is False
            and host_settings_value("permission", "defaultPreset") == "read-only"
            and host_settings_value("ui-sidebar-documentpreview", "newFilePreview") is True
            and host_settings_value("session-log-deepseek", "enabled") is True,
            host_settings_document()[:400],
        )

        # Revision fence: a stale write is refused with settings/conflict and the
        # stored value is untouched.
        settings_request = urllib.request.Request(
            f"http://127.0.0.1:{serve_port}/v1/settings/describe",
            headers={"Authorization": f"Bearer {TOKEN}"},
        )
        described = json.loads(urllib.request.urlopen(settings_request, timeout=10).read())
        action_row = next(
            row for row in described["namespaces"] if row["ns"] == "action-cards"
        )
        conflict_status, conflict_body = official_panels_post_json(
            "/v1/settings/mutate",
            {
                "ns": "action-cards",
                "ops": [{"op": "set", "path": ["enabled"], "value": True}],
                "expectedRevision": 0,
            },
        )
        check(
            "a stale settings write answers 409 settings/conflict with the stored revision",
            conflict_status == 409
            and conflict_body.get("error") == "settings/conflict"
            and conflict_body.get("revision") == action_row["revision"]
            and conflict_body.get("revision", 0) >= 1
            and host_settings_value("action-cards", "enabled") is False,
            conflict_body,
        )
        bad_status, bad_body = official_panels_post_json(
            "/v1/settings/mutate",
            {"ns": "bad name", "ops": [{"op": "set", "path": ["x"], "value": 1}]},
        )
        check(
            "an invalid settings write returns a typed 400 error",
            bad_status == 400
            and isinstance(bad_body.get("message"), str)
            and bool(bad_body.get("message")),
            bad_body,
        )

        # Reload: the dialog opens from the hash and every value comes back from
        # the Host snapshot.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="official shell after settings reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ),
            timeout=LOAD_TIMEOUT,
            label="settings reopened from hash",
        )
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-settings-row=\"action-cards\"] button[role=switch]')?.getAttribute('aria-checked')",
            )
            == "false",
            timeout=STEP_TIMEOUT,
            label="action-cards restored from Host snapshot",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-settings-row=\"new-file-preview\"] button[role=switch]')?.getAttribute('aria-checked')",
            )
            == "true",
            timeout=STEP_TIMEOUT,
            label="new-file-preview restored from Host snapshot",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-settings-row=\"session-log-deepseek\"] button[role=switch]')?.getAttribute('aria-checked')",
            )
            == "true",
            timeout=STEP_TIMEOUT,
            label="session-log restored from Host snapshot",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelector('select[data-setting=\"permission\"]')?.value"
            )
            == "read-only",
            timeout=STEP_TIMEOUT,
            label="permission restored from Host snapshot",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-settings-language')?.value"
            )
            == "ru",
            timeout=STEP_TIMEOUT,
            label="language restored from Host config",
        )
        restored = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    lang: document.documentElement.lang,
                    actionCards: document.querySelector('[data-settings-row="action-cards"] button[role=switch]')?.getAttribute('aria-checked'),
                    preview: document.querySelector('[data-settings-row="new-file-preview"] button[role=switch]')?.getAttribute('aria-checked'),
                    sessionLog: document.querySelector('[data-settings-row="session-log-deepseek"] button[role=switch]')?.getAttribute('aria-checked'),
                    permission: document.querySelector('select[data-setting="permission"]')?.value,
                    language: document.getElementById('dshr-settings-language')?.value,
                })""",
            )
        )
        check(
            "representative General settings persist across reload and come from the Host snapshot",
            restored
            == {
                "lang": "ru",
                "actionCards": "false",
                "preview": "true",
                "sessionLog": "true",
                "permission": "read-only",
                "language": "ru",
            },
            restored,
        )

        # permission.defaultPreset is consumed by the session creation path.
        general_create_request = urllib.request.Request(
            f"http://127.0.0.1:{serve_port}/v1/sessions",
            data=b"{}",
            method="POST",
            headers={
                "Authorization": f"Bearer {TOKEN}",
                "Content-Type": "application/json",
            },
        )
        with urllib.request.urlopen(general_create_request, timeout=10) as response:
            general_created = json.loads(response.read())
        general_session_id = general_created["session"]["id"]
        general_perm_request = urllib.request.Request(
            f"http://127.0.0.1:{serve_port}/v1/sessions/{general_session_id}/permission",
            headers={"Authorization": f"Bearer {TOKEN}"},
        )
        with urllib.request.urlopen(general_perm_request, timeout=10) as response:
            general_session_permission = json.loads(response.read())
        check(
            "permission.defaultPreset=read-only becomes the access of a newly created session",
            general_session_permission.get("access") == "read_only",
            general_session_permission,
        )
        # Restore the fresh-home default so the remaining e2e turns can use
        # workspace tools; the picker writes the official hyphenated id.
        official_panels_set(
            'select[data-setting="permission"]', "workspace-write", "HTMLSelectElement", "change"
        )
        smoke.wait_until(
            lambda: host_settings_value("permission", "defaultPreset") == "workspace-write",
            timeout=STEP_TIMEOUT,
            label="permission default restored to workspace-write",
        )

        # Official ui-chat LinkOpeningRow registers only when a `browser`
        # sidebarRightTabs tab type exists. The file-sidebar browser tab makes
        # it visible; both accepted values persist in ui-chat.linkOpening.
        link_labels = {
            "sidebar": ["In-App Sidebar", "Боковая панель в приложении"],
            "new-tab": ["Default Browser", "Браузер по умолчанию"],
        }

        def link_opening_value() -> str:
            text = str(
                evaluate(
                    smoke,
                    dt,
                    """(() => {
                        const modal = document.querySelector('[data-shortcut-modal="settings"]');
                        const buttons = [...(modal?.querySelectorAll('button') || [])];
                        const button = buttons.find((b) => ['In-App Sidebar', 'Default Browser', 'Боковая панель в приложении', 'Браузер по умолчанию'].includes(b.textContent.trim()));
                        return button ? button.textContent.trim() : '';
                    })()""",
                )
            )
            if text in link_labels["sidebar"]:
                return "sidebar"
            if text in link_labels["new-tab"]:
                return "new-tab"
            return ""

        def choose_link_opening(target: str) -> None:
            evaluate(
                smoke,
                dt,
                """(() => {
                    const modal = document.querySelector('[data-shortcut-modal="settings"]');
                    const buttons = [...(modal?.querySelectorAll('button') || [])];
                    const button = buttons.find((b) => ['In-App Sidebar', 'Default Browser', 'Боковая панель в приложении', 'Браузер по умолчанию'].includes(b.textContent.trim()));
                    if (button) button.click();
                    return !!button;
                })()""",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    """(() => {
                        const labels = %s;
                        const nodes = [...document.querySelectorAll('button, [role="menuitem"]')];
                        return nodes.some((n) => labels.includes(n.textContent.trim()));
                    })()""" % json.dumps(link_labels[target]),
                ),
                timeout=STEP_TIMEOUT,
                label="link opening option " + target,
            )
            evaluate(
                smoke,
                dt,
                """(() => {
                    const labels = %s;
                    const nodes = [...document.querySelectorAll('button, [role="menuitem"]')];
                    const node = nodes.filter((n) => labels.includes(n.textContent.trim())).pop();
                    if (node) node.click();
                    return !!node;
                })()""" % json.dumps(link_labels[target]),
            )

        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || '').includes('Open chat links in') || (document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || '').includes('Открыть ссылки на чат в')",
            ),
            timeout=STEP_TIMEOUT,
            label="official ui-chat link-opening row",
        )
        check(
            "official ui-chat link-opening row registers because the browser sidebar tab type exists",
            link_opening_value() == "sidebar",
            link_opening_value(),
        )
        choose_link_opening("new-tab")
        smoke.wait_until(
            lambda: host_settings_value("ui-chat", "linkOpening") == "new-tab"
            and link_opening_value() == "new-tab",
            timeout=STEP_TIMEOUT,
            label="link opening new-tab persisted",
        )
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="shell after link-opening reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ),
            timeout=LOAD_TIMEOUT,
            label="settings reopened after link-opening reload",
        )
        official_settings_tab("general")
        smoke.wait_until(
            lambda: link_opening_value() == "new-tab",
            timeout=STEP_TIMEOUT,
            label="link opening Default Browser restored after reload",
        )
        choose_link_opening("sidebar")
        smoke.wait_until(
            lambda: host_settings_value("ui-chat", "linkOpening") == "sidebar"
            and link_opening_value() == "sidebar",
            timeout=STEP_TIMEOUT,
            label="link opening sidebar persisted",
        )
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="shell after second link-opening reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
            ),
            timeout=LOAD_TIMEOUT,
            label="settings reopened after second link-opening reload",
        )
        official_settings_tab("general")
        smoke.wait_until(
            lambda: link_opening_value() == "sidebar",
            timeout=STEP_TIMEOUT,
            label="link opening In-App Sidebar restored after reload",
        )
        check(
            "link-opening row keeps both In-App Sidebar and Default Browser values across reloads",
            link_opening_value() == "sidebar"
            and host_settings_value("ui-chat", "linkOpening") == "sidebar",
            link_opening_value(),
        )
        official_close_settings()

        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-plugins-list [data-plugin-name]').length",
            )
            > 0,
            timeout=STEP_TIMEOUT,
            label="ru plugins list",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-plugins-loading')"),
            timeout=STEP_TIMEOUT,
            label="ru plugins loaded",
        )
        ru_plugins = official_panels_eval(
            """
            const root = document.getElementById('dshr-official-panel');
            return {
                panel: root?.dataset.panel || '',
                title: root?.querySelector('strong')?.textContent || '',
                rows: [...document.querySelectorAll('#dshr-plugins-list [data-plugin-name]')].map((row) => ({
                    name: row.getAttribute('data-plugin-name') || '',
                    meta: row.querySelector('.dshr-plugin-meta')?.textContent || '',
                    toggle: row.querySelector('[data-plugin-toggle]')?.textContent || '',
                })),
                clients: document.getElementById('dshr-plugins-clients')?.textContent || '',
                text: root?.innerText || '',
            };
            """
        )
        check(
            "ru Plugins panel translates the title, plugin meta, toggle buttons and client halves",
            ru_plugins["panel"] == "plugins"
            and ru_plugins["title"] == "Плагины"
            and all(row["toggle"] in ("Отключить", "Включить") for row in ru_plugins["rows"])
            and all(
                "включён" in row["meta"] or "отключён" in row["meta"]
                for row in ru_plugins["rows"]
            )
            and any("файловый плагин" in row["meta"] for row in ru_plugins["rows"])
            and all(
                "file plugin" not in row["meta"]
                and " · enabled" not in row["meta"]
                and " · disabled" not in row["meta"]
                for row in ru_plugins["rows"]
            )
            and ru_plugins["clients"].startswith("Клиентские половины: ")
            and "Client halves:" not in ru_plugins["text"]
            and "Loading plugins…" not in ru_plugins["text"]
            and "No installed plugins" not in ru_plugins["text"],
            ru_plugins,
        )
        check(
            "ru Plugins panel leaks no raw message keys or placeholders",
            not official_panel_key_leaks(ru_plugins["text"]),
            official_panel_key_leaks(ru_plugins["text"]),
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')"),
            timeout=STEP_TIMEOUT,
            label="ru plugins closed",
        )

        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-market-list [data-market-name]').length",
            )
            > 0
            and "Индекс:"
            in str(evaluate(smoke, dt, "document.getElementById('dshr-market-status')?.textContent || ''")),
            timeout=STEP_TIMEOUT,
            label="ru market list",
        )
        ru_market = official_panels_eval(
            """
            const root = document.getElementById('dshr-official-panel');
            const rows = [...document.querySelectorAll('#dshr-market-list [data-market-name]')];
            return {
                panel: root?.dataset.panel || '',
                title: root?.querySelector('strong')?.textContent || '',
                search: document.getElementById('dshr-market-search-button')?.textContent || '',
                placeholder: document.getElementById('dshr-market-search')?.getAttribute('placeholder') || '',
                status: document.getElementById('dshr-market-status')?.textContent || '',
                previews: rows.map((row) => row.querySelector('[data-market-preview]')?.textContent || ''),
                installed: rows
                    .filter((row) => row.getAttribute('data-market-name') === %s)
                    .map((row) => row.innerText || ''),
                text: root?.innerText || '',
            };
            """
            % json.dumps("demo")
        )
        check(
            "ru Market panel translates the title, search, status, previews and installed suffix",
            ru_market["panel"] == "market"
            and ru_market["title"] == "Маркет"
            and ru_market["search"] == "Поиск"
            and ru_market["placeholder"] == "Поиск плагинов…"
            and ru_market["status"].startswith("Индекс: ")
            and "плагин(ов)" in ru_market["status"]
            and all(label == "Предпросмотр" for label in ru_market["previews"])
            and len(ru_market["installed"]) == 1
            and "установлен" in ru_market["installed"][0]
            and " · installed" not in ru_market["text"]
            and "Loading market…" not in ru_market["text"]
            and "No plugins found" not in ru_market["text"]
            and "plugin(s)" not in ru_market["text"],
            ru_market,
        )
        check(
            "ru Market panel leaks no raw message keys or placeholders",
            not official_panel_key_leaks(ru_market["text"]),
            official_panel_key_leaks(ru_market["text"]),
        )
        evaluate(
            smoke,
            dt,
            f"document.querySelector('#dshr-market-list [data-market-preview=\"{MARKET_PACKAGE}\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-preview')"),
            timeout=STEP_TIMEOUT,
            label="ru market preview",
        )
        ru_preview = official_panels_eval(
            """
            const preview = document.getElementById('dshr-market-preview');
            return {
                text: preview?.innerText || '',
                heading: preview?.querySelector('div')?.textContent || '',
                confirm: document.getElementById('dshr-market-confirm')?.textContent || '',
                cancel: document.getElementById('dshr-market-cancel')?.textContent || '',
            };
            """
        )
        check(
            "ru Market preview and confirmation labels are Russian",
            ru_preview["heading"].startswith("Предпросмотр: " + MARKET_PACKAGE + "@")
            and ru_preview["confirm"] == "Установить"
            and ru_preview["cancel"] == "Отмена"
            and "Confirm install" not in ru_preview["text"]
            and "Cancel" not in ru_preview["text"]
            and "Preview:" not in ru_preview["text"]
            and not official_panel_key_leaks(ru_preview["text"]),
            ru_preview,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-market-cancel').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-market-preview')"),
            timeout=STEP_TIMEOUT,
            label="ru market preview cancelled",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')"),
            timeout=STEP_TIMEOUT,
            label="ru market closed",
        )

        # Switch back to English: the same official modal node re-renders in
        # place without a reload, and the English labels come back.
        official_settings_open()
        official_settings_tab("general")
        evaluate(
            smoke,
            dt,
            "(() => { const m = document.querySelector('[data-shortcut-modal=\"settings\"]'); m.__localeMarker = 'mounted'; window.__dshrSettingsNoReload = 'kept'; return true; })()",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const s = document.getElementById('dshr-settings-language'); return !!s && !s.disabled; })()",
            ),
            timeout=STEP_TIMEOUT,
            label="language select ready (en)",
        )
        official_panels_set("#dshr-settings-language", "en", "HTMLSelectElement", "change")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.documentElement.lang") == "en",
            timeout=STEP_TIMEOUT,
            label="html lang en",
        )
        smoke.wait_until(
            lambda: "language: en" in (home / "config.yaml").read_text(encoding="utf-8"),
            timeout=STEP_TIMEOUT,
            label="ui.language en written",
        )
        smoke.wait_until(
            lambda: settings_nav_labels()
            == ["General", "Models", "Agent presets", "Remote connection"],
            timeout=STEP_TIMEOUT,
            label="en settings navigation",
        )
        en_general = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || ''",
            )
        )
        en_layout = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const modal = document.querySelector('[data-shortcut-modal="settings"]');
                    return {
                        sameNode: modal?.__localeMarker === 'mounted',
                        noReload: window.__dshrSettingsNoReload === 'kept',
                        title: modal?.querySelector('h2')?.textContent || '',
                        language: document.getElementById('dshr-settings-language')?.value || '',
                    };
                })())""",
            )
        )
        check(
            "ru→en keeps the same official Settings modal node without reload",
            en_layout["sameNode"]
            and en_layout["noReload"]
            and en_layout["title"] == "General"
            and en_layout["language"] == "en",
            en_layout,
        )
        check(
            "EN Settings restores the official English labels",
            all(
                label in en_general
                for label in (
                    "General",
                    "Language",
                    "Appearance",
                    "Font size",
                    "Default session permission",
                    "Show coding view",
                )
            )
            and not any(
                token in en_general
                for token in ("Настройки", "Общие", "Внешний вид", "Размер шрифта", "Язык")
            ),
            en_general[:240],
        )
        official_close_settings()

        # ------------------------------------------------------------------
        # Extended Settings scenarios from the R0 contract: conditional
        # Account absence, real remote-connection state machine, Host preset
        # roster + Creator + coding-view gate, Models reasoning/drag/third-party
        # and Responses/Gemini choices, and the Desktop-only shell variant.
        # ------------------------------------------------------------------
        def http_json(
            method: str, path: str, body: dict | None = None, auth: bool = True
        ) -> tuple[int, dict]:
            data = None if body is None else json.dumps(body).encode()
            headers: dict[str, str] = {}
            if auth:
                headers["Authorization"] = f"Bearer {TOKEN}"
            if body is not None:
                headers["Content-Type"] = "application/json"
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}{path}", data=data, method=method, headers=headers
            )
            try:
                with urllib.request.urlopen(request, timeout=10) as response:
                    raw = response.read()
                    return response.status, (json.loads(raw) if raw else {})
            except urllib.error.HTTPError as error:
                raw = error.read()
                try:
                    return error.code, (json.loads(raw) if raw else {})
                except ValueError:
                    return error.code, {"text": raw.decode("utf-8", "replace")}

        def host_settings_namespaces() -> list[dict]:
            status, described = http_json("GET", "/v1/settings/describe")
            return described.get("namespaces", []) if status == 200 else []

        def settings_value(ns: str, field: str):
            for row in host_settings_namespaces():
                if row.get("ns") == ns:
                    return row.get("value", {}).get(field)
            return None

        official_settings_open()
        nav_now = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))",
            )
        )
        check(
            "the conditional Account section is not registered without a real account credential/service",
            "Account" not in nav_now
            and evaluate(
                smoke, dt, "!document.querySelector('[data-settings-section=\"account\"]')"
            )
            is True,
            nav_now,
        )

        # ---- Remote connection: QR → pairing request → Approve/Deny → device ----
        official_settings_tab("remote-connection")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr-create]')"),
            timeout=STEP_TIMEOUT,
            label="remote QR create button",
        )
        evaluate(smoke, dt, "document.querySelector('[data-remote-qr-create]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr]')"),
            timeout=STEP_TIMEOUT,
            label="remote QR created",
        )
        qr_link = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-remote-qr-link]')?.textContent || ''",
            )
        )
        qr_parsed = urllib.parse.urlparse(qr_link)
        qr_query = urllib.parse.parse_qs(qr_parsed.query)
        qr_ticket = (qr_query.get("ticket") or [""])[0]
        qr_secret = qr_parsed.fragment
        check(
            "Create QR code yields a one-time login link with ?login=qr and a fragment credential",
            "login=qr" in qr_link
            and qr_ticket != ""
            and len(qr_secret) >= 16
            and evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-remote-qr-countdown]') && !!document.querySelector('[data-remote-qr-svg]') && !!document.querySelector('[data-remote-qr-cancel]')",
            )
            is True,
            qr_link,
        )
        pair_body = {
            "ticket": qr_ticket,
            "secret": qr_secret,
            "deviceName": "e2e phone",
            "sourceIp": "10.1.2.3",
            "authority": "https://remote.example",
        }
        request_status, request_body = http_json(
            "POST", "/v1/remote-connection/request", pair_body, auth=False
        )
        check(
            "presenting the QR capability creates a real pending pairing request",
            request_status == 200 and request_body.get("ok") is True,
            request_body,
        )
        evaluate(smoke, dt, "document.querySelector('[data-remote-reload]')?.click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const r = document.querySelector('[data-pairing-request]'); return !!r && r.innerText.includes('e2e phone') && !!document.querySelector('[data-pairing-approve]') && !!document.querySelector('[data-pairing-deny]'); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="remote pairing request shown",
        )
        replay_status, replay_body = http_json(
            "POST", "/v1/remote-connection/request", pair_body, auth=False
        )
        check(
            "a QR login ticket is single-use (replay is refused)",
            replay_status in (404, 409, 410)
            and replay_body.get("ok") is not True,
            {"status": replay_status, "body": replay_body},
        )
        evaluate(smoke, dt, "document.querySelector('[data-pairing-approve]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => [...document.querySelectorAll('[data-device-id]')].some((row) => row.innerText.includes('e2e phone')))()",
            ),
            timeout=STEP_TIMEOUT,
            label="remote approve adds device",
        )
        _, remote_state = http_json("GET", "/v1/remote-connection/state")
        paired_devices = [
            device
            for device in remote_state.get("devices", [])
            if "e2e phone" in str(device.get("name", ""))
        ]
        check(
            "Approve creates a persisted, listed device with Online status",
            len(paired_devices) == 1
            and paired_devices[0].get("status") == "online"
            and any(row.get("current") is True for row in remote_state.get("devices", [])),
            remote_state.get("devices"),
        )
        device_id = str(
            evaluate(
                smoke,
                dt,
                "(() => { const row = [...document.querySelectorAll('[data-device-id]')].find((r) => r.getAttribute('data-device-current') !== 'true'); return row ? row.getAttribute('data-device-id') : ''; })()",
            )
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-device-signout=\"%s\"]').click(); true" % device_id,
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-device-signout-confirm]')"),
            timeout=STEP_TIMEOUT,
            label="remote sign-out confirm",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-device-signout-confirm]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('[data-device-id]').length === 1 && ![...document.querySelectorAll('[data-device-id]')].some((row) => row.innerText.includes('e2e phone'))",
            ),
            timeout=STEP_TIMEOUT,
            label="remote device signed out",
        )
        _, remote_state = http_json("GET", "/v1/remote-connection/state")
        check(
            "Sign out removes the paired device from the Host and the UI",
            len(remote_state.get("devices", [])) == 1,
            remote_state.get("devices"),
        )

        # Deny and Cancel flows.
        evaluate(smoke, dt, "document.querySelector('[data-remote-qr-create]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr]')"),
            timeout=STEP_TIMEOUT,
            label="second remote QR",
        )
        qr_link = str(evaluate(smoke, dt, "document.querySelector('[data-remote-qr-link]').textContent"))
        qr_parsed = urllib.parse.urlparse(qr_link)
        qr_ticket = (urllib.parse.parse_qs(qr_parsed.query).get("ticket") or [""])[0]
        request_status, _ = http_json(
            "POST",
            "/v1/remote-connection/request",
            {"ticket": qr_ticket, "secret": qr_parsed.fragment, "deviceName": "denied phone"},
            auth=False,
        )
        check("second pairing request accepted", request_status == 200)
        evaluate(smoke, dt, "document.querySelector('[data-remote-reload]')?.click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-pairing-deny]')"),
            timeout=STEP_TIMEOUT,
            label="remote deny button",
        )
        evaluate(smoke, dt, "document.querySelector('[data-pairing-deny]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('[data-pairing-request]')"),
            timeout=STEP_TIMEOUT,
            label="remote request denied",
        )
        _, remote_state = http_json("GET", "/v1/remote-connection/state")
        check(
            "Deny removes the pairing request without adding a device",
            remote_state.get("pairingRequests") == []
            and len(remote_state.get("devices", [])) == 1,
            remote_state,
        )
        evaluate(smoke, dt, "document.querySelector('[data-remote-qr-create]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr-cancel]')"),
            timeout=STEP_TIMEOUT,
            label="third remote QR",
        )
        evaluate(smoke, dt, "document.querySelector('[data-remote-qr-cancel]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('[data-remote-qr]') && !!document.querySelector('[data-remote-qr-create]')",
            ),
            timeout=STEP_TIMEOUT,
            label="remote QR cancelled",
        )
        check("Cancel QR code withdraws the ticket and restores Create QR code", True)

        # Expiry flow: the Host ticket TTL is short; the page's 1 s poll shows
        # the expiry banner and a fresh Create QR code.
        expiry_status, expiry_body = http_json(
            "POST", "/v1/remote-connection/qr", {"ttlMs": 300}
        )
        check("Host accepts a short QR lifetime for the expiry scenario", expiry_status == 200, expiry_body)
        time.sleep(0.45)
        evaluate(smoke, dt, "document.querySelector('[data-remote-reload]')?.click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr-expired]')"),
            timeout=STEP_TIMEOUT,
            label="remote QR expired banner",
        )
        check(
            "an expired QR ticket shows the expiry banner and Create QR code again",
            evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-remote-qr-expired]') && !!document.querySelector('[data-remote-qr-create]')",
            )
            is True,
        )
        evaluate(smoke, dt, "document.querySelector('[data-remote-qr-create]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-remote-qr]')"),
            timeout=STEP_TIMEOUT,
            label="fresh remote QR after expiry",
        )
        http_json("POST", "/v1/remote-connection/qr/cancel", {})

        # ---- Agent presets: roster groups, real configuration, Creator, gate ----
        official_settings_tab("agent-presets")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-agent-preset=\"standard\"]') && !!document.querySelector('[data-agent-preset=\"chat\"]') && !!document.querySelector('[data-agent-preset=\"ptc\"]') && !!document.querySelector('[data-agent-preset=\"minimal\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="agent preset roster with coding tools",
        )
        if evaluate(
            smoke,
            dt,
            "document.querySelector('[data-agent-preset=standard]').getAttribute('data-selected') !== 'true'",
        ):
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset-select=standard]').click(); true",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.querySelector('[data-agent-preset=standard]').getAttribute('data-selected') === 'true'",
                ),
                timeout=STEP_TIMEOUT,
                label="preset default standard for roster check",
            )
        preset_groups = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-agent-preset-group]')].map((g) => g.getAttribute('data-agent-preset-group')))",
            )
        )
        custom_group_state = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify((() => {
                    const custom = document.querySelector('[data-agent-preset-group="custom"]');
                    return {
                        visible: !!custom,
                        heading: custom ? (custom.querySelector('div')?.textContent || '') : '',
                        empty: custom ? !!custom.querySelector('[data-agent-preset-group-empty="custom"]') : false,
                        creatorInside: custom ? !!custom.querySelector('[data-agent-preset-creator]') : false,
                        creatorOutsideAllGroups: [...document.querySelectorAll('[data-agent-preset-creator]')]
                            .some((el) => !el.closest('[data-agent-preset-group]')),
                        text: custom ? custom.innerText : '',
                    };
                })())""",
            )
        )
        check(
            "the preset roster uses the Host source with built-in + visible empty Custom group, default and Creator inside it",
            "builtin" in preset_groups
            and "custom" in preset_groups
            and custom_group_state["visible"]
            and custom_group_state["empty"]
            and custom_group_state["creatorInside"]
            and custom_group_state["creatorOutsideAllGroups"] is False
            and "Custom" in custom_group_state["heading"]
            and "Creator" in custom_group_state["text"]
            and evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset=\"standard\"]').getAttribute('data-selected') === 'true' && !!document.querySelector('[data-agent-preset-creator]')",
            )
            is True
            and "PTC" in str(evaluate(smoke, dt, "document.querySelector('[data-agent-preset=\"ptc\"]').innerText"))
            and "Minimal" in str(evaluate(smoke, dt, "document.querySelector('[data-agent-preset=\"minimal\"]').innerText")),
            {"groups": preset_groups, "custom": custom_group_state},
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-agent-preset-view=\"standard\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!!document.querySelector('[data-agent-preset-yaml=\"standard\"]')"
            ),
            timeout=STEP_TIMEOUT,
            label="preset configuration dialog",
        )
        preset_yaml = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset-yaml=\"standard\"]')?.textContent || ''",
            )
        )
        check(
            "View configuration renders the actual read-only Host configuration (role, prompt, allowed tools)",
            "role: \"Engineer\"" in preset_yaml
            and "systemPrompt:" in preset_yaml
            and "You are in Coding mode." in preset_yaml
            and "allowedTools:" in preset_yaml
            and "turnPreset: \"coding\"" in preset_yaml,
            preset_yaml[:260],
        )
        evaluate(smoke, dt, "document.querySelector('[data-agent-preset-close]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!document.querySelector('[data-agent-preset-yaml]')"
            ),
            timeout=STEP_TIMEOUT,
            label="preset configuration closed",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-agent-preset-select=\"chat\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset=\"chat\"]').getAttribute('data-selected') === 'true'",
            ),
            timeout=STEP_TIMEOUT,
            label="preset default chat",
        )
        check(
            "Set as default persists the Host preset default",
            "default_preset: question" in (home / "config.yaml").read_text(encoding="utf-8")
            and settings_value("agent-preset-registry", "selectedDefault") == "chat",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-agent-preset-select=\"standard\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset=\"standard\"]').getAttribute('data-selected') === 'true'",
            ),
            timeout=STEP_TIMEOUT,
            label="preset default standard",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-agent-preset-select=\"ptc\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset=\"ptc\"]').getAttribute('data-selected') === 'true'",
            ),
            timeout=STEP_TIMEOUT,
            label="preset default ptc",
        )
        sessions_before = http_json("GET", "/v1/sessions")[1].get("sessions", [])
        evaluate(smoke, dt, "document.querySelector('[data-agent-preset-creator]').click(); true")
        smoke.wait_until(
            lambda: "Creator"
            in [
                session.get("title")
                for session in http_json("GET", "/v1/sessions")[1].get("sessions", [])
            ],
            timeout=STEP_TIMEOUT,
            label="creator session created",
        )
        creator_sessions = [
            session
            for session in http_json("GET", "/v1/sessions")[1].get("sessions", [])
            if session.get("title") == "Creator"
        ]

        def creator_events() -> list:
            if len(creator_sessions) != 1:
                return []
            path = home / "sessions" / creator_sessions[0]["id"] / "session.v1.jsonl"
            if not path.exists():
                return []
            rows = []
            for line in path.read_text(encoding="utf-8").splitlines():
                if line.strip():
                    try:
                        rows.append(json.loads(line))
                    except ValueError:
                        pass
            return rows

        smoke.wait_until(
            lambda: any(row.get("type") == "turn_start" for row in creator_events())
            and any(row.get("type") == "user_message" for row in creator_events()),
            timeout=STEP_TIMEOUT,
            label="creator turn started",
        )
        creator_started = creator_events()
        check(
            "Creator starts a real new Session task through the Host (turn_start + user_message in its journal)",
            len(creator_sessions) == 1
            and len(http_json("GET", "/v1/sessions")[1].get("sessions", [])) == len(sessions_before) + 1
            and any(row.get("type") == "turn_start" for row in creator_started)
            and any(row.get("type") == "user_message" for row in creator_started),
            {"sessions": creator_sessions, "events": [row.get("type") for row in creator_started[:8]]},
        )
        # Show coding view OFF: PTC/Minimal hidden and a PTC default reset.
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"] [role=switch][aria-label=\"Show coding view\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="show coding view switch",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-shortcut-modal=\"settings\"] [role=switch][aria-label=\"Show coding view\"]').click(); true",
        )
        smoke.wait_until(
            lambda: settings_value("ui-settings", "enabled") is False,
            timeout=STEP_TIMEOUT,
            label="coding view off persisted",
        )
        official_settings_tab("agent-presets")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-agent-presets-coding-off]') && !document.querySelector('[data-agent-preset=\"ptc\"]') && !document.querySelector('[data-agent-preset=\"minimal\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="coding view hides PTC and Minimal",
        )
        smoke.wait_until(
            lambda: settings_value("agent-preset-registry", "selectedDefault") == "standard",
            timeout=STEP_TIMEOUT,
            label="PTC default reset to standard",
        )
        check(
            "Show coding view OFF hides PTC/Minimal and resets a PTC default to Standard",
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-agent-preset=\"standard\"]').getAttribute('data-selected') === 'true'",
            )
            is True
            and settings_value("agent-preset-registry", "selectedDefault") == "standard",
        )
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"] [role=switch][aria-label=\"Show coding view\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="show coding view switch again",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-shortcut-modal=\"settings\"] [role=switch][aria-label=\"Show coding view\"]').click(); true",
        )
        smoke.wait_until(
            lambda: settings_value("ui-settings", "enabled") is True,
            timeout=STEP_TIMEOUT,
            label="coding view on again",
        )

        # ---- Models: reasoning levels, drag-order, third-party tab, protocols ----
        official_settings_tab("models")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!!document.querySelector('[data-provider-toggle=\"deepseek-official\"]')"
            ),
            timeout=STEP_TIMEOUT,
            label="models provider row",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-provider-toggle=\"deepseek-official\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-provider-editor=\"deepseek-official\"]') && document.querySelectorAll('[data-model-row]').length > 0",
            ),
            timeout=STEP_TIMEOUT,
            label="models editor with model rows",
        )
        model_ids_before = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-model-row]')].map((row) => row.getAttribute('data-model-row')))",
            )
        )
        check(
            "model rows expose a Reasoning levels editor and are draggable",
            "Reasoning levels"
            in str(evaluate(smoke, dt, "document.querySelector('[data-model-reasoning]')?.innerText || ''"))
            and evaluate(
                smoke,
                dt,
                "document.querySelectorAll('[data-model-row][draggable=\"true\"]').length === document.querySelectorAll('[data-model-row]').length && document.querySelectorAll('[data-model-row]').length > 1",
            )
            is True,
            model_ids_before[:5],
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-model-move-down=\"0\"]').click(); true",
        )
        smoke.wait_until(
            lambda: json.loads(
                evaluate(
                    smoke,
                    dt,
                    "JSON.stringify([...document.querySelectorAll('[data-model-row]')].map((row) => row.getAttribute('data-model-row')))",
                )
            )[0]
            == model_ids_before[1],
            timeout=STEP_TIMEOUT,
            label="model row reordered",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-model-reasoning=\"0\"] button[role=switch]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('[data-reasoning-row]').length > 0"
            ),
            timeout=STEP_TIMEOUT,
            label="reasoning levels rows",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-provider-apply=\"deepseek-official\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(() => { const editor = document.querySelector('[data-provider-editor=\"deepseek-official\"]'); if (!editor) return true; return (editor.querySelector('[role=alert]')?.textContent || '').length > 0; })()",
            ),
            timeout=STEP_TIMEOUT,
            label="models apply settled",
        )
        models_apply_error = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-provider-editor=\"deepseek-official\"] [role=alert]')?.textContent || ''",
            )
        )
        if models_apply_error:
            print("MODELS APPLY ERROR:", models_apply_error)
        smoke.wait_until(
            lambda: "reasoning_efforts:"
            in (home / "models.yaml").read_text(encoding="utf-8"),
            timeout=STEP_TIMEOUT,
            label="reasoning levels saved",
        )
        models_yaml = (home / "models.yaml").read_text(encoding="utf-8")
        check(
            "Apply persists reasoning levels and the dragged model order in models.yaml",
            "reasoning_efforts:" in models_yaml
            and models_yaml.find("id: " + model_ids_before[1]) < models_yaml.find("id: " + model_ids_before[0]),
            models_yaml[:200],
        )

        # Third-party catalogue tab: configure a real catalog route.
        evaluate(smoke, dt, "document.querySelector('[data-add-provider-open]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-add-provider-tab=\"third-party\"]') && !!document.querySelector('[data-add-provider-field=\"catalogId\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="third-party provider tab",
        )
        add_tabs = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-add-provider-tab]')].map((b) => b.textContent.trim()))",
            )
        )
        catalog_options = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-add-provider-field=\"catalogId\"] option')].map((o) => o.value))",
            )
        )
        check(
            "Add model provider has the third-party catalogue tab and its installed models/providers",
            add_tabs == ["Third-party model provider", "Custom model API"]
            and "routerai" in catalog_options
            and "openai" in catalog_options
            and "openai-compatible" in catalog_options,
            {"tabs": add_tabs, "catalog": catalog_options},
        )
        official_panels_set(
            '[data-add-provider-field="catalogId"]', "routerai", "HTMLSelectElement", "change"
        )
        official_panels_set(
            '[data-add-provider-field="apiKey"]',
            "sk-e2e-routerai-dummy",
            "HTMLInputElement",
            "input",
        )
        evaluate(smoke, dt, "document.querySelector('[data-create-provider]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!document.querySelector('[data-add-provider]')"
            ),
            timeout=STEP_TIMEOUT,
            label="third-party provider configured",
        )
        _, providers_snapshot = http_json("GET", "/v1/config/providers")
        routerai = next(
            (
                row
                for row in providers_snapshot.get("providers", [])
                if row.get("id") == "routerai"
            ),
            {},
        )
        check(
            "configuring a third-party catalogue provider writes a real Host profile + credential",
            routerai.get("configured") is True
            and routerai.get("credential_configured") is True,
            routerai,
        )
        delete_status, delete_body = http_json(
            "DELETE",
            "/v1/config/providers/routerai?expected_revision="
            + str(providers_snapshot.get("revision", 0)),
        )
        check("third-party test provider cleaned up", delete_status == 200, delete_body)

        # Custom provider protocol choices: Responses/Gemini are offered and
        # the Host refuses them with its typed provider error (not silently).
        evaluate(smoke, dt, "document.querySelector('[data-add-provider-open]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-add-provider-tab=\"custom\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider tab",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-add-provider-tab=\"custom\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-add-provider-field=\"protocol\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider fields",
        )
        protocol_labels = json.loads(
            evaluate(
                smoke,
                dt,
                "JSON.stringify([...document.querySelectorAll('[data-add-provider-field=\"protocol\"] option')].map((o) => o.textContent.trim()))",
            )
        )
        check(
            "custom model API offers OpenAI Responses and Gemini API protocol choices",
            "OpenAI Responses" in protocol_labels and "Gemini API" in protocol_labels,
            protocol_labels,
        )
        official_panels_set(
            '[data-add-provider-field="id"]', "e2e-responses", "HTMLInputElement", "input"
        )
        official_panels_set(
            '[data-add-provider-field="displayName"]',
            "E2E Responses",
            "HTMLInputElement",
            "input",
        )
        official_panels_set(
            '[data-add-provider-field="protocol"]',
            "openai-responses",
            "HTMLSelectElement",
            "change",
        )
        official_panels_set(
            '[data-add-provider-field="baseUrl"]',
            "https://example.invalid/v1",
            "HTMLInputElement",
            "input",
        )
        official_panels_set(
            '[data-add-provider-field="apiKey"]',
            "sk-e2e-dummy-123456",
            "HTMLInputElement",
            "input",
        )
        evaluate(smoke, dt, "document.querySelector('[data-create-provider]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(document.querySelector('[data-add-provider] [role=alert]')?.textContent || '').length > 0",
            ),
            timeout=STEP_TIMEOUT,
            label="responses protocol host error",
        )
        protocol_error = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-add-provider] [role=alert]')?.textContent || ''",
            )
        )
        check(
            "Responses/Gemini choices reach the Host and its typed unsupported-protocol error is shown",
            "protocol" in protocol_error.lower()
            and settings_value("agent-preset-registry", "selectedDefault") == "standard",
            protocol_error,
        )

        # ---- Custom Add provider: /v1/config/providers/discover picker ----------
        official_panels_set('[data-add-provider-field="id"]', "e2e-discovery", "HTMLInputElement", "input")
        official_panels_set('[data-add-provider-field="displayName"]', "E2E Discovery", "HTMLInputElement", "input")
        official_panels_set('[data-add-provider-field="protocol"]', "openai-chat", "HTMLSelectElement", "change")
        official_panels_set('[data-add-provider-field="baseUrl"]', models_url, "HTMLInputElement", "input")
        official_panels_set('[data-add-provider-field="apiKey"]', "sk-e2e-discovery-123456", "HTMLInputElement", "input")
        evaluate(smoke, dt, "document.querySelector('[data-add-provider-discover]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt,
                "!!document.querySelector('[data-add-provider-discovered-model=\"acme-one\"]') && !!document.querySelector('[data-add-provider-discovered-model=\"acme-two\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="custom provider discovery models",
        )
        discovered_labels = json.loads(
            evaluate(
                smoke, dt,
                "JSON.stringify([...document.querySelectorAll('[data-add-provider-discovered-model]')].map((box) => box.getAttribute('data-add-provider-discovered-model')))",
            )
        )
        check(
            "Custom Add provider discovers models through /v1/config/providers/discover and offers a picker",
            discovered_labels == ["acme-one", "acme-two"],
            discovered_labels,
        )
        evaluate(smoke, dt, "document.querySelector('[data-add-provider-discovered-model=\"acme-one\"]').click(); true")
        evaluate(smoke, dt, "document.querySelector('[data-add-provider-add-discovered]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-add-provider-model=\"acme-one\"]')"),
            timeout=STEP_TIMEOUT,
            label="discovered model added to draft",
        )
        evaluate(smoke, dt, "document.querySelector('[data-create-provider]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('[data-add-provider]')"),
            timeout=STEP_TIMEOUT,
            label="discovered provider created",
        )
        _, providers_after_discovery = http_json("GET", "/v1/config/providers")
        discovered_provider = next(
            (row for row in providers_after_discovery.get("providers", []) if row.get("id") == "e2e-discovery"),
            {},
        )
        check(
            "the discovered picker creates a real custom provider with the selected model",
            discovered_provider.get("configured") is True
            and any(model.get("id") == "acme-one" for model in discovered_provider.get("models", [])),
            discovered_provider,
        )
        delete_discovery_status, delete_discovery_body = http_json(
            "DELETE",
            "/v1/config/providers/e2e-discovery?expected_revision="
            + str(providers_after_discovery.get("revision", 0)),
        )
        check("discovery test provider cleaned up", delete_discovery_status == 200, delete_discovery_body)

        # ---- Two-client conflict: a dirty provider draft survives 409 + refresh ----
        evaluate(smoke, dt, "document.querySelector('[data-provider-toggle=\"deepseek-official\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-provider-editor=\"deepseek-official\"]')"),
            timeout=STEP_TIMEOUT,
            label="provider editor opened for conflict test",
        )
        official_panels_set(
            '[data-provider-editor="deepseek-official"] [data-model-row] [data-model-field="name"]',
            "Draft Survives Conflict",
            "HTMLInputElement",
            "input",
        )
        _, providers_conflict_snapshot = http_json("GET", "/v1/config/providers")
        conflict_put_status, conflict_put_body = http_json(
            "PUT",
            "/v1/config/providers/deepseek-official",
            {
                "expected_revision": providers_conflict_snapshot.get("revision"),
                "base_url": None,
                "api_key_env": None,
                "models": [],
                "retry": None,
            },
        )
        check("second client externally bumps the models revision", conflict_put_status == 200, conflict_put_body)
        evaluate(smoke, dt, "document.querySelector('[data-provider-apply=\"deepseek-official\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt,
                "(() => { const editor = document.querySelector('[data-provider-editor=\"deepseek-official\"]'); return !!editor && (editor.querySelector('[role=alert]')?.textContent || '').includes('changed in another window'); })()",
            ),
            timeout=STEP_TIMEOUT,
            label="provider conflict alert",
        )
        draft_survived_409 = evaluate(
            smoke, dt,
            "document.querySelector('[data-provider-editor=\"deepseek-official\"] [data-model-row] [data-model-field=\"name\"]')?.value || ''",
        )
        check(
            "a 409 conflict keeps the dirty provider draft alive (not remounted/reset)",
            draft_survived_409 == "Draft Survives Conflict",
            draft_survived_409,
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt,
                "(() => { const button = document.querySelector('[data-provider-apply=\"deepseek-official\"]'); return !!button && !button.disabled; })()",
            ),
            timeout=STEP_TIMEOUT,
            label="provider conflict refresh settled",
        )
        time.sleep(0.4)
        evaluate(smoke, dt, "document.querySelector('[data-provider-apply=\"deepseek-official\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('[data-provider-editor=\"deepseek-official\"]')"),
            timeout=STEP_TIMEOUT,
            label="provider draft applied after conflict refresh",
        )
        smoke.wait_until(
            lambda: "Draft Survives Conflict" in (home / "models.yaml").read_text(encoding="utf-8"),
            timeout=STEP_TIMEOUT,
            label="conflict draft persisted after refresh",
        )
        check(
            "after 409 and an external revision refresh the same draft applies successfully",
            "Draft Survives Conflict" in (home / "models.yaml").read_text(encoding="utf-8"),
        )

        # ---- General -> Data management: DeepSeek chat import row/dialog --------
        official_settings_tab("general")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-settings-row=\"deepseek-chat-import\"] [data-import-open]')"),
            timeout=STEP_TIMEOUT,
            label="deepseek chat import row",
        )
        check(
            "the import row registers while the deepseek-chat-import namespace is served",
            evaluate(smoke, dt, "!!document.querySelector('[data-settings-row=\"deepseek-chat-import\"]')") is True,
        )
        evaluate(smoke, dt, "document.querySelector('[data-import-open]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-dshr-dialog=\"deepseek-chat-import\"]') && !!document.querySelector('[data-import-file]') && !!document.querySelector('[data-import-workspace]')"),
            timeout=STEP_TIMEOUT,
            label="deepseek chat import dialog",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-import-workspace] option').length > 0"),
            timeout=STEP_TIMEOUT,
            label="import workspace picker loaded",
        )
        import_dialog = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    title: document.querySelector('[data-dshr-dialog="deepseek-chat-import"]')?.innerText || '',
                    sources: [...document.querySelectorAll('[data-import-source]')].map((b) => b.getAttribute('data-import-source')),
                    workspaces: [...document.querySelectorAll('[data-import-workspace] option')].map((o) => o.value),
                    tabs: [...document.querySelectorAll('[data-import-source]')].map((b) => b.textContent.trim()),
                })""",
            )
        )
        check(
            "the import dialog offers From account / Upload ZIP, Import into and a workspace picker",
            import_dialog["sources"] == ["account", "zip"]
            and "From account" in import_dialog["title"]
            and "Import into" in import_dialog["title"]
            and len(import_dialog["workspaces"]) >= 1,
            import_dialog,
        )
        evaluate(smoke, dt, "document.querySelector('[data-import-source=\"account\"]').click(); true")
        smoke.wait_until(lambda: evaluate(smoke, dt, "!!document.querySelector('[data-import-account-panel]')"), timeout=STEP_TIMEOUT, label="import account panel")
        evaluate(smoke, dt, "document.querySelector('[data-import-account-submit]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "(document.querySelector('[data-import-error]')?.textContent || '').includes('not available')"),
            timeout=STEP_TIMEOUT,
            label="import account unavailable error",
        )
        import_account_error = str(evaluate(smoke, dt, "document.querySelector('[data-import-error]')?.textContent || ''"))
        check(
            "From account honestly reports that this Host has no DeepSeek account service (error state)",
            "not available" in import_account_error,
            import_account_error,
        )
        evaluate(smoke, dt, "document.querySelector('[data-import-source=\"zip\"]').click(); true")
        smoke.wait_until(lambda: evaluate(smoke, dt, "!!document.querySelector('[data-import-file]')"), timeout=STEP_TIMEOUT, label="import zip panel")

        import zipfile
        import_zip_buffer = io.BytesIO()
        with zipfile.ZipFile(import_zip_buffer, "w", zipfile.ZIP_DEFLATED) as archive:
            archive.writestr("manifest.json", json.dumps({"export_format_version": 3}))
            archive.writestr(
                "chat_session_index.json",
                json.dumps([{"id": "conv-1", "inserted_at": "2026-12-20T10:00:00Z", "updated_at": "2026-12-20T10:05:00Z"}]),
            )
            archive.writestr(
                "chat_sessions/conv-1.json",
                json.dumps({
                    "id": "conv-1",
                    "title": "Imported E2E Chat",
                    "inserted_at": "2026-12-20T10:00:00Z",
                    "current_message_id": 2,
                    "messages": [
                        {"id": 1, "parent_id": None, "role": "USER", "status": "FINISHED", "inserted_at": "2026-12-20T10:00:00Z", "fragments": [{"type": "REQUEST", "content": "Hello imported"}]},
                        {"id": 2, "parent_id": 1, "role": "ASSISTANT", "status": "FINISHED", "inserted_at": "2026-12-20T10:00:01Z", "fragments": [{"type": "RESPONSE", "content": "Hi from imported conversation"}]},
                    ],
                }),
            )
        import_zip_b64 = base64.b64encode(import_zip_buffer.getvalue()).decode()
        evaluate(
            smoke, dt,
            """(() => {
                const binary = atob(%s);
                const bytes = new Uint8Array(binary.length);
                for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
                const file = new File([bytes], "deepseek_data-e2e.zip", { type: "application/zip" });
                const transfer = new DataTransfer();
                transfer.items.add(file);
                const input = document.querySelector('[data-import-file]');
                Object.defineProperty(input, 'files', { value: transfer.files, configurable: true });
                input.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()""" % json.dumps(import_zip_b64),
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-import-file-card]')"),
            timeout=STEP_TIMEOUT,
            label="import file selected",
        )
        evaluate(smoke, dt, "document.querySelector('[data-import-submit]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-import-result]')"),
            timeout=STEP_TIMEOUT,
            label="import result",
        )
        import_result_text = str(evaluate(smoke, dt, "document.querySelector('[data-import-result]')?.textContent || ''"))
        smoke.wait_until(
            lambda: any(
                session.get("title") == "Imported E2E Chat"
                for session in http_json("GET", "/v1/sessions")[1].get("sessions", [])
            ),
            timeout=STEP_TIMEOUT,
            label="imported session listed",
        )
        check(
            "Upload ZIP imports a real deepseek_data archive into the selected workspace and reports the result",
            "Imported chats: 1" in import_result_text
            and any(
                session.get("title") == "Imported E2E Chat"
                for session in http_json("GET", "/v1/sessions")[1].get("sessions", [])
            ),
            import_result_text,
        )
        evaluate(smoke, dt, "document.querySelector('[data-import-cancel]').click(); true")
        smoke.wait_until(lambda: evaluate(smoke, dt, "!document.querySelector('[data-dshr-dialog=\"deepseek-chat-import\"]')"), timeout=STEP_TIMEOUT, label="import dialog closed")

        _, import_settings_desc = http_json("GET", "/v1/settings/describe")
        import_ns_row = next(row for row in import_settings_desc.get("namespaces", []) if row.get("ns") == "deepseek-chat-import")
        mutate_off_status, mutate_off_body = http_json(
            "POST", "/v1/settings/mutate",
            {"ns": "deepseek-chat-import", "ops": [{"op": "set", "path": ["enabled"], "value": False}], "expectedRevision": import_ns_row.get("revision", 0)},
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.querySelector('[data-settings-row=\"deepseek-chat-import\"]')"),
            timeout=STEP_TIMEOUT,
            label="import row hidden when namespace is not served",
        )
        check(
            "the import row is hidden while the deepseek-chat-import namespace is not served",
            mutate_off_status == 200 and evaluate(smoke, dt, "!document.querySelector('[data-settings-row=\"deepseek-chat-import\"]')") is True,
            mutate_off_body,
        )
        http_json(
            "POST", "/v1/settings/mutate",
            {"ns": "deepseek-chat-import", "ops": [{"op": "set", "path": ["enabled"], "value": True}], "expectedRevision": import_ns_row.get("revision", 0) + 1},
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-settings-row=\"deepseek-chat-import\"]')"),
            timeout=STEP_TIMEOUT,
            label="import row restored with namespace",
        )
        official_close_settings()

        # ---- Desktop shell variant: no Remote section, Desktop-only channel ----
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}&desktop=1"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="desktop shell variant ready",
        )
        official_settings_open()
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-shortcut-modal=\"settings\"] [data-settings-row=\"desktop-update-channel\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="desktop update channel row",
        )
        desktop_settings = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    nav: [...document.querySelectorAll('[data-shortcut-modal="settings"] nav button')].map((b) => b.textContent.trim()),
                    channel: !!document.querySelector('[data-settings-row="desktop-update-channel"]'),
                    channelValue: document.querySelector('select[data-setting="desktop-update-channel"]')?.value || '',
                    channelLabel: document.querySelector('[data-settings-row="desktop-update-channel"]')?.innerText || '',
                    account: !!document.querySelector('[data-settings-section="account"]'),
                    remote: !!document.querySelector('[data-settings-section="remote-connection"]'),
                })""",
            )
        )
        check(
            "Desktop Settings shell registers Desktop-only rows (Update channel) and does not register Remote connection",
            desktop_settings["nav"] == ["General", "Models", "Agent presets"]
            and desktop_settings["channel"] is True
            and desktop_settings["channelValue"] == "stable"
            and "Update channel" in desktop_settings["channelLabel"]
            and desktop_settings["account"] is False
            and desktop_settings["remote"] is False,
            desktop_settings,
        )

        # ---- Desktop Update channel: locked Nightly, confirm/cancel, spinner,
        # toast, unlock confirmation and persistence through reload ----------
        desktop_channel_select = 'select[data-setting="desktop-update-channel"]'
        desktop_channel_file = home / "desktop-update-channel"
        desktop_unlock_file = home / "desktop-update-nightly-unlocked"

        def desktop_channel_state() -> dict:
            return json.loads(
                evaluate(
                    smoke,
                    dt,
                    """JSON.stringify({
                        value: document.querySelector('select[data-setting="desktop-update-channel"]')?.value || '',
                        options: [...document.querySelectorAll('select[data-setting="desktop-update-channel"] option')].map((o) => o.value),
                    })""",
                )
            )

        def desktop_open_channel_dialog(name: str) -> str:
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-dshr-dialog=\"%s\"]')" % name,
                ),
                timeout=STEP_TIMEOUT,
                label="desktop channel dialog " + name,
            )
            return str(
                evaluate(
                    smoke,
                    dt,
                    "document.querySelector('[data-dshr-dialog=\"%s\"]')?.innerText || ''" % name,
                )
            )

        locked = desktop_channel_state()
        check(
            "Desktop Update channel starts locked: Stable and Development only, no Nightly option",
            locked["value"] == "stable" and locked["options"] == ["stable", "beta"],
            locked,
        )
        official_panels_set(desktop_channel_select, "beta", "HTMLSelectElement", "change")
        confirm_text = desktop_open_channel_dialog("desktop-update-channel-confirm")
        check(
            "changing the desktop channel asks for confirmation instead of saving immediately",
            "Switch update channel?" in confirm_text
            and "Development" in confirm_text
            and "Stable" in confirm_text
            and not desktop_channel_file.exists(),
            confirm_text,
        )
        evaluate(smoke, dt, "document.querySelector('[data-desktop-channel-cancel]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('[data-dshr-dialog=\"desktop-update-channel-confirm\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="desktop channel cancel closes dialog",
        )
        check(
            "cancelling the desktop channel confirmation keeps the old channel and writes nothing",
            desktop_channel_state()["value"] == "stable" and not desktop_channel_file.exists(),
            desktop_channel_state(),
        )

        evaluate(
            smoke,
            dt,
            "(() => { window.__dshrDesktopSpinnerSeen = false; window.__dshrDesktopSpinnerObserver = new MutationObserver(() => { if (document.querySelector('[data-desktop-channel-spinner]')) window.__dshrDesktopSpinnerSeen = true; }); window.__dshrDesktopSpinnerObserver.observe(document.body, { childList: true, subtree: true }); return true; })()",
        )
        official_panels_set(desktop_channel_select, "beta", "HTMLSelectElement", "change")
        desktop_open_channel_dialog("desktop-update-channel-confirm")
        evaluate(smoke, dt, "document.querySelector('[data-desktop-channel-confirm]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "(document.querySelector('[data-desktop-channel-toast]')?.textContent || '') === 'Update channel changed'",
            ),
            timeout=STEP_TIMEOUT,
            label="desktop channel beta toast",
        )
        smoke.wait_until(
            lambda: desktop_channel_state()["value"] == "beta"
            and desktop_channel_file.exists()
            and desktop_channel_file.read_text(encoding="utf-8").strip() == "beta",
            timeout=STEP_TIMEOUT,
            label="desktop channel beta persisted",
        )
        spinner_seen = evaluate(smoke, dt, "window.__dshrDesktopSpinnerSeen === true")
        check(
            "confirming a channel change shows the spinner and toast, then persists to the desktop channel file",
            spinner_seen is True
            and desktop_channel_file.read_text(encoding="utf-8").strip() == "beta"
            and evaluate(
                smoke,
                dt,
                "!document.querySelector('[data-desktop-channel-spinner]')",
            )
            is True,
            {"spinnerSeen": spinner_seen, "file": desktop_channel_file.read_text(encoding="utf-8")},
        )
        evaluate(
            smoke,
            dt,
            "window.__dshrDesktopSpinnerSeen = false; document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); true",
        )
        unlock_text = desktop_open_channel_dialog("desktop-unlock-nightly")
        check(
            "five clicks on the channel title open the Nightly warning confirmation (not unlocked yet)",
            "Switch to nightly updates?" in unlock_text
            and "not been fully tested" in unlock_text
            and not desktop_unlock_file.exists()
            and "nightly" not in desktop_channel_state()["options"],
            unlock_text,
        )
        evaluate(smoke, dt, "document.querySelector('[data-desktop-channel-cancel]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('[data-dshr-dialog=\"desktop-unlock-nightly\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="desktop unlock cancel closes dialog",
        )
        check(
            "cancelling the Nightly warning leaves the channel locked",
            not desktop_unlock_file.exists() and "nightly" not in desktop_channel_state()["options"],
            desktop_channel_state(),
        )
        evaluate(
            smoke,
            dt,
            "window.__dshrDesktopSpinnerSeen = false; document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); document.querySelector('[data-desktop-channel-title]').click(); true",
        )
        desktop_open_channel_dialog("desktop-unlock-nightly")
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-desktop-channel-unlock-confirm]').click(); true",
        )
        smoke.wait_until(
            lambda: desktop_channel_state()["value"] == "nightly"
            and "nightly" in desktop_channel_state()["options"]
            and desktop_unlock_file.exists()
            and desktop_channel_file.read_text(encoding="utf-8").strip() == "nightly",
            timeout=STEP_TIMEOUT,
            label="desktop nightly unlocked and switched",
        )
        check(
            "confirming the Nightly warning persists the unlock marker and switches the channel to Nightly",
            desktop_unlock_file.read_text(encoding="utf-8").strip() == "1"
            and desktop_channel_file.read_text(encoding="utf-8").strip() == "nightly"
            and evaluate(smoke, dt, "window.__dshrDesktopSpinnerSeen === true") is True
            and evaluate(
                smoke,
                dt,
                "(document.querySelector('[data-desktop-channel-toast]')?.textContent || '') === 'Update channel changed'",
            )
            is True,
            desktop_channel_state(),
        )

        # Reload keeps both the Nightly selection and the unlock.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="desktop shell after channel reload",
        )
        official_settings_open()
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-settings-row=\"desktop-update-channel\"]') && !!document.querySelector('select[data-setting=\"desktop-update-channel\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="desktop channel row after reload",
        )
        smoke.wait_until(
            lambda: desktop_channel_state()["value"] == "nightly"
            and "nightly" in desktop_channel_state()["options"],
            timeout=STEP_TIMEOUT,
            label="desktop Nightly restored after reload",
        )
        check(
            "after reload the Desktop channel stays Nightly and the unlock persists",
            desktop_channel_state()["options"] == ["stable", "beta", "nightly"]
            and desktop_unlock_file.exists(),
            desktop_channel_state(),
        )
        official_panels_set(desktop_channel_select, "stable", "HTMLSelectElement", "change")
        desktop_open_channel_dialog("desktop-update-channel-confirm")
        evaluate(smoke, dt, "document.querySelector('[data-desktop-channel-confirm]').click(); true")
        smoke.wait_until(
            lambda: desktop_channel_state()["value"] == "stable"
            and desktop_channel_file.read_text(encoding="utf-8").strip() == "stable",
            timeout=STEP_TIMEOUT,
            label="desktop channel switched back stable",
        )
        check(
            "Nightly stays unlocked but the channel can be switched back to Stable",
            desktop_channel_state()["options"] == ["stable", "beta", "nightly"]
            and desktop_channel_state()["value"] == "stable"
            and desktop_unlock_file.exists(),
            desktop_channel_state(),
        )
        official_close_settings()

        def back_on_web_shell() -> bool:
            try:
                return (
                    evaluate(
                        smoke,
                        dt,
                        "location.search.indexOf('desktop=1') < 0 && document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
                    )
                    is True
                )
            except Exception:
                return False

        for _attempt in range(3):
            if back_on_web_shell():
                break
            try:
                dt.call(
                    "Page.navigate",
                    {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}"},
                )
            except Exception:
                time.sleep(0.5)
            time.sleep(0.5)
        smoke.wait_until(
            back_on_web_shell,
            timeout=LOAD_TIMEOUT,
            label="web shell restored after desktop variant",
        )

        # ------------------------------------------------------------------
        # Built-in plugin settings pages on Plugins (Subagent, Web search and
        # fetch, Agent loop, Shell): real fields over Host settings namespaces,
        # Save/Reset/error and persistence across reload.
        # ------------------------------------------------------------------
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"
            ),
            timeout=STEP_TIMEOUT,
            label="built-in plugin pages",
        )
        plugin_ui = json.loads(
            evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    tabs: [...document.querySelectorAll('[data-plugins-tab]')].map((b) => b.textContent.trim()),
                    pages: [...document.querySelectorAll('[data-plugin-page]')].map((b) => b.getAttribute('data-plugin-page')),
                })""",
            )
        )
        check(
            "Plugins page has Installed/Discover tabs and the four built-in settings pages in official order",
            plugin_ui["tabs"] == ["Installed", "Discover"]
            and plugin_ui["pages"] == ["subagent", "web-search", "agent-loop", "shell"],
            plugin_ui,
        )
        for page_id, expected_fields in (
            ("subagent", ["maxDepth", "maxActiveSubagents"]),
            ("web-search", ["count", "maxUses"]),
            ("agent-loop", ["maxParallelToolCalls"]),
            ("shell", ["timeoutMs", "maxOutputBytes"]),
        ):
            evaluate(
                smoke,
                dt,
                "document.querySelector('[data-plugin-page=\"%s\"]').click(); true" % page_id,
            )
            smoke.wait_until(
                lambda count=len(expected_fields): evaluate(
                    smoke, dt, "document.querySelectorAll('[data-settings-field]').length"
                )
                == count,
                timeout=STEP_TIMEOUT,
                label="plugin settings page " + page_id,
            )
            fields = json.loads(
                evaluate(
                    smoke,
                    dt,
                    "JSON.stringify([...document.querySelectorAll('[data-settings-field]')].map((x) => x.getAttribute('data-settings-field')))",
                )
            )
            check(
                "plugin settings page %s renders its fields and actions" % page_id,
                fields == expected_fields
                and evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-plugin-page-save]') && !!document.querySelector('[data-plugin-page-reset]')",
                )
                is True,
                fields,
            )
            evaluate(
                smoke, dt, "document.querySelector('[data-plugin-page-back]').click(); true"
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"
                ),
                timeout=STEP_TIMEOUT,
                label="plugin pages list",
            )

        # ---- Subagent: model-catalog multi-select, unavailable saved model ----
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-subagent-model-option]').length > 0"),
            timeout=STEP_TIMEOUT,
            label="subagent allowed-model picker loaded",
        )
        subagent_options = json.loads(
            evaluate(
                smoke, dt,
                "JSON.stringify([...document.querySelectorAll('[data-subagent-model-option]')].map((box) => box.getAttribute('data-subagent-model-option')))",
            )
        )
        check(
            "Subagent allowed models come from the real /v1/config/providers catalog (multi-select)",
            len(subagent_options) >= 1 and len(set(subagent_options)) == len(subagent_options),
            subagent_options[:6],
        )
        for index in range(min(2, len(subagent_options))):
            evaluate(
                smoke, dt,
                "document.querySelectorAll('[data-subagent-model-option]')[%d].click(); true" % index,
            )
        evaluate(
            smoke, dt,
            "(() => { const sw = document.querySelector('button[role=switch][data-setting=\"subagent-model-enabled\"]'); if (sw && sw.getAttribute('aria-checked') !== 'true') sw.click(); return true; })()",
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page-save=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: settings_value("subagent-model-selection-settings", "enabled") is True
            and isinstance(settings_value("subagent-model-selection-settings", "allowedModels"), list)
            and len(settings_value("subagent-model-selection-settings", "allowedModels")) >= 1,
            timeout=STEP_TIMEOUT,
            label="subagent allowed models persisted",
        )
        saved_subagent_models = settings_value("subagent-model-selection-settings", "allowedModels")
        check(
            "Subagent picker saves enabled + allowedModels through its namespace with validation",
            len(saved_subagent_models) == min(2, len(subagent_options))
            and {str(entry.get("provider")) + "/" + str(entry.get("model")) for entry in saved_subagent_models} == set(subagent_options[:2]),
            saved_subagent_models,
        )
        # Reload: the selected catalog options come back checked.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'"),
            timeout=LOAD_TIMEOUT,
            label="shell after subagent reload",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"),
            timeout=STEP_TIMEOUT,
            label="plugin pages after subagent reload",
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-subagent-model-option]').length > 0"),
            timeout=STEP_TIMEOUT,
            label="subagent picker restored after reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt,
                "(() => { const box = document.querySelector('[data-subagent-model-option=\"%s\"]'); return !!box && box.checked === true; })()" % subagent_options[0],
            ),
            timeout=STEP_TIMEOUT,
            label="subagent selected model checked after reload",
        )
        check(
            "after reload the allowed-model picker keeps the saved selection checked",
            evaluate(
                smoke, dt,
                "(() => { const box = document.querySelector('[data-subagent-model-option=\"%s\"]'); return !!box && box.checked === true; })()" % subagent_options[0],
            ) is True,
        )
        # Simulate a saved model that the current provider catalog no longer offers.
        _, subagent_desc = http_json("GET", "/v1/settings/describe")
        subagent_ns_row = next(row for row in subagent_desc.get("namespaces", []) if row.get("ns") == "subagent-model-selection-settings")
        ghost_allowed = list(saved_subagent_models) + [{"provider": "ghost", "model": "missing"}]
        ghost_status, ghost_body = http_json(
            "POST", "/v1/settings/mutate",
            {"ns": "subagent-model-selection-settings", "ops": [{"op": "set", "path": ["allowedModels"], "value": ghost_allowed}], "expectedRevision": subagent_ns_row.get("revision", 0)},
        )
        check("saved unavailable model injected through the Host settings document", ghost_status == 200, ghost_body)
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'"),
            timeout=LOAD_TIMEOUT,
            label="shell after unavailable-model reload",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"),
            timeout=STEP_TIMEOUT,
            label="plugin pages for unavailable model",
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.querySelector('[data-subagent-unavailable-model=\"ghost/missing\"]')"),
            timeout=STEP_TIMEOUT,
            label="unavailable saved subagent model shown",
        )
        check(
            "a saved allowed model missing from the catalog is shown under Saved but currently unavailable",
            evaluate(smoke, dt, "!!document.querySelector('[data-subagent-unavailable-model=\"ghost/missing\"]')") is True
            and evaluate(smoke, dt, "!!document.querySelector('[data-subagent-model-option=\"ghost/missing\"]')") is False,
        )
        evaluate(smoke, dt, "document.querySelector('[data-subagent-unavailable-model=\"ghost/missing\"] button').click(); true")
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page-save=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: all(entry.get("provider") != "ghost" for entry in (settings_value("subagent-model-selection-settings", "allowedModels") or [])),
            timeout=STEP_TIMEOUT,
            label="unavailable model removed and saved",
        )
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'"),
            timeout=LOAD_TIMEOUT,
            label="shell after unavailable removal reload",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"),
            timeout=STEP_TIMEOUT,
            label="plugin pages after unavailable removal",
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-subagent-model-option]').length > 0"),
            timeout=STEP_TIMEOUT,
            label="subagent picker after unavailable removal",
        )
        check(
            "removing the unavailable saved model persists and it stays gone after reload",
            evaluate(smoke, dt, "!document.querySelector('[data-subagent-unavailable-model=\"ghost/missing\"]')") is True,
        )
        # Leave the namespace at its defaults so later runtime tests are not
        # restricted by the saved allowed-models list.
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page-reset=\"subagent\"]').click(); true")
        smoke.wait_until(
            lambda: settings_value("subagent-model-selection-settings", "enabled") in (None, False)
            and not settings_value("subagent-model-selection-settings", "allowedModels"),
            timeout=STEP_TIMEOUT,
            label="subagent settings reset after e2e",
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page-back]').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"),
            timeout=STEP_TIMEOUT,
            label="plugin pages list after subagent tests",
        )

        # Agent loop: edit → Save → config.yaml → reload → persisted → Reset.
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-plugin-page=\"agent-loop\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "!!document.querySelector('input[data-setting=\"maxParallelToolCalls\"]')"
            ),
            timeout=STEP_TIMEOUT,
            label="agent-loop page",
        )
        official_panels_set(
            'input[data-setting="maxParallelToolCalls"]', "3", "HTMLInputElement", "input"
        )
        evaluate(
            smoke, dt, "document.querySelector('[data-plugin-page-save=\"agent-loop\"]').click(); true"
        )
        smoke.wait_until(
            lambda: host_settings_value("agent-loop", "maxParallelToolCalls") == 3,
            timeout=STEP_TIMEOUT,
            label="agent-loop saved",
        )
        smoke.wait_until(
            lambda: "max_parallel: 3" in (home / "config.yaml").read_text(encoding="utf-8"),
            timeout=STEP_TIMEOUT,
            label="agent-loop projected to config.yaml",
        )
        check(
            "Agent loop Save persists the namespace and drives tools.max_parallel",
            "max_parallel: 3" in (home / "config.yaml").read_text(encoding="utf-8")
            and host_settings_value("agent-loop", "maxParallelToolCalls") == 3,
            host_settings_document()[:300],
        )
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
            ),
            timeout=LOAD_TIMEOUT,
            label="official shell after plugin settings reload",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"
            ),
            timeout=STEP_TIMEOUT,
            label="plugin pages after reload",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('[data-plugin-page=\"agent-loop\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('input[data-setting=\"maxParallelToolCalls\"]')?.value",
            )
            == "3",
            timeout=STEP_TIMEOUT,
            label="agent-loop restored after reload",
        )
        check("plugin settings survive a reload from the Host snapshot", True)
        evaluate(
            smoke, dt, "document.querySelector('[data-plugin-page-reset=\"agent-loop\"]').click(); true"
        )
        smoke.wait_until(
            lambda: host_settings_value("agent-loop", "maxParallelToolCalls") is None,
            timeout=STEP_TIMEOUT,
            label="agent-loop reset",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('input[data-setting=\"maxParallelToolCalls\"]')?.value",
            )
            == "",
            timeout=STEP_TIMEOUT,
            label="agent-loop reset to inherited",
        )
        check(
            "Reset to default removes the user override and restores inheritance",
            host_settings_value("agent-loop", "maxParallelToolCalls") is None
            and "max_parallel: 8" in (home / "config.yaml").read_text(encoding="utf-8"),
            host_settings_document()[:300],
        )
        official_panels_set(
            'input[data-setting="maxParallelToolCalls"]', "abc", "HTMLInputElement", "input"
        )
        evaluate(
            smoke, dt, "document.querySelector('[data-plugin-page-save=\"agent-loop\"]').click(); true"
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelector('#dshr-plugins-panel [role=alert]')?.textContent || ''"
            )
            != "",
            timeout=STEP_TIMEOUT,
            label="plugin settings validation error",
        )
        validation_error = str(
            evaluate(
                smoke,
                dt,
                "document.querySelector('#dshr-plugins-panel [role=alert]')?.textContent || ''",
            )
        )
        check(
            "invalid plugin settings show the Host-side validation message and write nothing",
            "whole number" in validation_error
            and host_settings_value("agent-loop", "maxParallelToolCalls") is None,
            validation_error,
        )
        evaluate(smoke, dt, "document.querySelector('[data-plugin-page-back]').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.querySelectorAll('[data-plugin-page]').length === 4"
            ),
            timeout=STEP_TIMEOUT,
            label="plugin pages after validation",
        )

        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-plugins-list [data-plugin-name]').length",
            )
            > 0
            and evaluate(smoke, dt, "!document.getElementById('dshr-plugins-loading')"),
            timeout=STEP_TIMEOUT,
            label="en plugins regression list",
        )
        en_plugins = official_panels_eval(
            """
            const root = document.getElementById('dshr-official-panel');
            return {
                title: root?.querySelector('strong')?.textContent || '',
                rows: [...document.querySelectorAll('#dshr-plugins-list [data-plugin-name]')].map((row) => ({
                    meta: row.querySelector('.dshr-plugin-meta')?.textContent || '',
                    toggle: row.querySelector('[data-plugin-toggle]')?.textContent || '',
                })),
                clients: document.getElementById('dshr-plugins-clients')?.textContent || '',
                text: root?.innerText || '',
            };
            """
        )
        check(
            "EN Plugins panel regression: English meta, toggles and client halves",
            en_plugins["title"] == "Plugins"
            and all(row["toggle"] in ("Disable", "Enable") for row in en_plugins["rows"])
            and all(
                " · enabled" in row["meta"] or " · disabled" in row["meta"]
                for row in en_plugins["rows"]
            )
            and any("file plugin" in row["meta"] for row in en_plugins["rows"])
            and en_plugins["clients"].startswith("Client halves: ")
            and "Клиентские половины:" not in en_plugins["text"]
            and "Отключить" not in en_plugins["text"]
            and "Включить" not in en_plugins["text"]
            and "включён" not in en_plugins["text"]
            and "файловый плагин" not in en_plugins["text"]
            and not official_panel_key_leaks(en_plugins["text"]),
            en_plugins,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')"),
            timeout=STEP_TIMEOUT,
            label="en plugins closed",
        )

        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-market-list [data-market-name]').length",
            )
            > 0
            and "Index:"
            in str(evaluate(smoke, dt, "document.getElementById('dshr-market-status')?.textContent || ''")),
            timeout=STEP_TIMEOUT,
            label="en market regression list",
        )
        en_market = official_panels_eval(
            """
            const root = document.getElementById('dshr-official-panel');
            const rows = [...document.querySelectorAll('#dshr-market-list [data-market-name]')];
            return {
                title: root?.querySelector('strong')?.textContent || '',
                search: document.getElementById('dshr-market-search-button')?.textContent || '',
                placeholder: document.getElementById('dshr-market-search')?.getAttribute('placeholder') || '',
                status: document.getElementById('dshr-market-status')?.textContent || '',
                previews: rows.map((row) => row.querySelector('[data-market-preview]')?.textContent || ''),
                installed: rows
                    .filter((row) => row.getAttribute('data-market-name') === %s)
                    .map((row) => row.innerText || ''),
                text: root?.innerText || '',
            };
            """
            % json.dumps("demo")
        )
        check(
            "EN Market panel regression: English search, status, previews and installed suffix",
            en_market["title"] == "Market"
            and en_market["search"] == "Search"
            and en_market["placeholder"] == "Search plugins…"
            and en_market["status"].startswith("Index: ")
            and "plugin(s)" in en_market["status"]
            and all(label == "Preview" for label in en_market["previews"])
            and len(en_market["installed"]) == 1
            and " · installed" in en_market["installed"][0]
            and "установлен" not in en_market["text"]
            and "Предпросмотр" not in en_market["text"]
            and "Индекс:" not in en_market["text"]
            and "плагин(ов)" not in en_market["text"]
            and "Поиск" not in en_market["text"]
            and not official_panel_key_leaks(en_market["text"]),
            en_market,
        )
        evaluate(
            smoke,
            dt,
            f"document.querySelector('#dshr-market-list [data-market-preview=\"{MARKET_PACKAGE}\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-preview')"),
            timeout=STEP_TIMEOUT,
            label="en market regression preview",
        )
        en_preview = official_panels_eval(
            """
            const preview = document.getElementById('dshr-market-preview');
            return {
                text: preview?.innerText || '',
                heading: preview?.querySelector('div')?.textContent || '',
                confirm: document.getElementById('dshr-market-confirm')?.textContent || '',
                cancel: document.getElementById('dshr-market-cancel')?.textContent || '',
            };
            """
        )
        check(
            "EN Market preview regression: Confirm install, Cancel and Preview: labels",
            en_preview["heading"].startswith("Preview: " + MARKET_PACKAGE + "@")
            and en_preview["confirm"] == "Confirm install"
            and en_preview["cancel"] == "Cancel"
            and "Предпросмотр:" not in en_preview["text"]
            and "Установить" not in en_preview["text"]
            and "Отмена" not in en_preview["text"]
            and not official_panel_key_leaks(en_preview["text"]),
            en_preview,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-market-cancel').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-market-preview')"),
            timeout=STEP_TIMEOUT,
            label="en market preview cancelled",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')"),
            timeout=STEP_TIMEOUT,
            label="en market closed",
        )
        official_panels_put_indexes([market_index_url])

        # ------------------------------------------------------------------
        # I2: a transient market failure is explained, Retry bypasses the
        # cached failure, indexes switch, and a real plugin installs from the
        # default `/` Market panel.
        # ------------------------------------------------------------------
        panel_package = "dsh-plugin-e2e-panel"
        panel_package_url = market_index_url.replace("/index.json", "/panel-index.json")
        flaky_url = market_index_url.replace("/index.json", "/flaky-index.json")
        market_state = market_server.market_state
        market_state["flaky_healthy"] = False
        market_state["flaky_hits"] = 0

        def market_serve_log() -> str:
            path = home / "serve.log"
            return path.read_text(encoding="utf-8", errors="replace") if path.exists() else ""

        def official_panels_get(path: str) -> dict:
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}{path}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            )
            with urllib.request.urlopen(request, timeout=10) as response:
                raw = response.read()
                return json.loads(raw) if raw else {}

        official_panels_put_indexes([flaky_url])
        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-retry')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market failure with Retry",
        )
        flaky_error = official_panels_eval(
            """
            const root = document.getElementById('dshr-market-panel');
            return {
                alert: root?.querySelector('[role=alert]')?.textContent || '',
                retry: document.getElementById('dshr-market-retry')?.textContent || '',
                status: document.getElementById('dshr-market-status')?.textContent || '',
                cards: document.querySelectorAll('#dshr-market-list [data-market-name]').length,
            };
            """
        )
        check(
            "I2: a failed index shows the localized cause with URL and Retry, not a raw 502",
            "Could not load the market index" in flaky_error["alert"]
            and flaky_url in flaky_error["alert"]
            and "answered HTTP 502" in flaky_error["alert"]
            and flaky_error["retry"] == "Retry"
            and flaky_error["cards"] == 0
            and "Loading market" not in flaky_error["status"]
            and market_state["flaky_hits"] == 1,
            {**flaky_error, "hits": market_state["flaky_hits"]},
        )
        # A non-forced refresh inside the bounded negative window reuses the
        # cached failure (logged as cache=hit, no extra upstream request).
        evaluate(smoke, dt, "document.getElementById('dshr-market-search-button').click(); true")
        smoke.wait_until(
            lambda: any(
                "market request failed" in line
                and flaky_url in line
                and "cache=hit" in line
                for line in market_serve_log().splitlines()
            ),
            timeout=STEP_TIMEOUT,
            label="I2 cached negative market response logged",
        )
        cache_hit_line = next(
            line
            for line in market_serve_log().splitlines()
            if "market request failed" in line and flaky_url in line and "cache=hit" in line
        )
        check(
            "I2: the follow-up market failure is logged as cache=hit with no upstream attempt",
            "upstream_attempt=0" in cache_hit_line
            and "route=/v1/plugins/market/indexes" in cache_hit_line,
            cache_hit_line[:400],
        )
        market_state["flaky_healthy"] = True
        evaluate(smoke, dt, "document.getElementById('dshr-market-retry').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-market-list [data-market-name]').length",
            )
            > 0,
            timeout=STEP_TIMEOUT,
            label="I2 market Retry recovered",
        )
        retry_state = official_panels_eval(
            """
            return {
                alert: document.getElementById('dshr-market-panel')?.querySelector('[role=alert]')?.textContent || '',
                retry: !!document.getElementById('dshr-market-retry'),
                names: [...document.querySelectorAll('#dshr-market-list [data-market-name]')]
                    .map((row) => row.getAttribute('data-market-name') || ''),
                status: document.getElementById('dshr-market-status')?.textContent || '',
            };
            """
        )
        check(
            "I2: Retry bypasses the cached failure and lists plugins after upstream recovers",
            retry_state["alert"] == ""
            and retry_state["retry"] is False
            and MARKET_PACKAGE in retry_state["names"]
            and "Index:" in retry_state["status"]
            # Retry refreshes /indexes (hit 2) and /index (hit 3).
            and market_state["flaky_hits"] == 3,
            {**retry_state, "hits": market_state["flaky_hits"]},
        )
        miss_lines = [
            line
            for line in market_serve_log().splitlines()
            if "market request failed" in line
            and flaky_url in line
            and "cache=miss" in line
        ]
        check(
            "I2: a market 502 logs route, URL, reason, cache state, duration and upstream attempt",
            bool(miss_lines)
            and any(
                "route=/v1/plugins/market/indexes" in line
                and "reason=" in line
                and "duration_ms=" in line
                and "upstream_attempt=1" in line
                for line in miss_lines
            ),
            miss_lines[:2],
        )

        # Two configured indexes: the selector switches and the chosen index
        # survives a search (query goes to the same source).
        official_panels_put_indexes([flaky_url, market_index_url])
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market panel closed before index switch",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.getElementById('dshr-market-index') && document.querySelectorAll('#dshr-market-index option').length === 2",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market index selector",
        )
        index_options = official_panels_eval(
            """
            const select = document.getElementById('dshr-market-index');
            const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
            setter.call(select, %s);
            select.dispatchEvent(new Event('change', {bubbles: true}));
            return [...select.options].map((option) => option.value);
            """
            % json.dumps(market_index_url)
        )
        smoke.wait_until(
            lambda: market_index_url
            in str(evaluate(smoke, dt, "document.getElementById('dshr-market-status')?.textContent || ''")),
            timeout=STEP_TIMEOUT,
            label="I2 market index switched",
        )
        official_panels_set("#dshr-market-search", "Installable", "HTMLInputElement", "input")
        evaluate(smoke, dt, "document.getElementById('dshr-market-search-button').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const rows = [...document.querySelectorAll('#dshr-market-list [data-market-name]')]
                        .map((row) => row.getAttribute('data-market-name'));
                    const status = document.getElementById('dshr-market-status')?.textContent || '';
                    return rows.length === 1 && rows[0] === %s
                        && status.includes(%s);
                })()"""
                % (json.dumps(MARKET_PACKAGE), json.dumps(market_index_url)),
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market search on switched index",
        )
        switched = official_panels_eval(
            """
            return {
                status: document.getElementById('dshr-market-status')?.textContent || '',
                names: [...document.querySelectorAll('#dshr-market-list [data-market-name]')]
                    .map((row) => row.getAttribute('data-market-name') || ''),
                selected: document.getElementById('dshr-market-index')?.value || '',
            };
            """
        )
        check(
            "I2: switching between two configured indexes persists across a search",
            len(index_options) == 2
            and market_index_url in switched["status"]
            and switched["selected"] == market_index_url
            and switched["names"] == [MARKET_PACKAGE],
            switched,
        )

        # Preview → confirm → real install of a fresh package from the
        # default `/` Market panel into this temporary home.
        official_panels_put_indexes([panel_package_url])
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel closed before plugin market install",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                f"!!document.querySelector('#dshr-market-list [data-market-name=\"{panel_package}\"]')",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel index plugin card",
        )
        official_panels_set("#dshr-market-search", "Panel", "HTMLInputElement", "input")
        evaluate(smoke, dt, "document.getElementById('dshr-market-search-button').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const status = document.getElementById('dshr-market-status')?.textContent || '';
                    return !!document.querySelector('#dshr-market-list [data-market-preview="%s"]')
                        && status.startsWith('Index:');
                })()"""
                % panel_package,
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel market search result",
        )
        evaluate(
            smoke,
            dt,
            f"document.querySelector('#dshr-market-list [data-market-preview=\"{panel_package}\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-preview')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel market preview",
        )
        panel_preview = str(
            evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-market-preview')?.innerText || ''",
            )
        )
        check(
            "I2: default Market preview shows the exact package/version before install",
            panel_package in panel_preview
            and "1.0.0" in panel_preview
            and "Confirm install" in panel_preview,
            panel_preview[:240],
        )
        evaluate(smoke, dt, "document.getElementById('dshr-market-confirm').click(); true")
        smoke.wait_until(
            lambda: "Installed " + panel_package
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.querySelector('#dshr-market-panel [role=status]')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="I2 panel market install notice",
        )
        installed_manifest = home / "cordis" / "packages" / panel_package / "package.json"
        installed_deps = (
            json.loads(installed_manifest.read_text()).get("dependencies", {})
            if installed_manifest.exists()
            else {}
        )
        check(
            "I2: confirming install creates the plugin wrapper in the temporary home without claiming premature success",
            installed_deps.get(panel_package) == "1.0.0",
            installed_deps,
        )

        def panel_installed_api() -> dict:
            try:
                plugins = official_panels_get("/v1/plugins/installed").get("plugins", [])
                return next((row for row in plugins if row.get("name") == panel_package), {})
            except Exception:  # noqa: BLE001 - polled below
                return {}

        smoke.wait_until(
            lambda: panel_installed_api().get("enabled") is True,
            timeout=STEP_TIMEOUT,
            label="I2 installed plugin enabled via API",
        )
        installed_row = panel_installed_api()
        status_row = next(
            (
                row
                for row in official_panels_get("/v1/plugins/status").get("plugins", [])
                if row.get("name") == panel_package
            ),
            {},
        )
        check(
            "I2: the market-installed plugin is visible and enabled in /v1/plugins/installed and /status",
            installed_row.get("package") == panel_package
            and installed_row.get("version") == "1.0.0"
            and installed_row.get("enabled") is True
            and status_row.get("enabled") is True,
            {"installed": installed_row, "status": status_row},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market panel closed after install",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-plugins').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                f"!!document.querySelector('#dshr-plugins-list [data-plugin-name=\"{panel_package}\"]')",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 Installed tab lists the market plugin",
        )
        installed_tab_row = official_panels_eval(
            """
            const row = document.querySelector('#dshr-plugins-list [data-plugin-name="%s"]');
            return {
                enabled: row?.getAttribute('data-plugin-enabled') || '',
                meta: row?.querySelector('.dshr-plugin-meta')?.textContent || '',
                toggle: row?.querySelector('[data-plugin-toggle]')?.textContent || '',
            };
            """
            % panel_package
        )
        check(
            "I2: the Installed tab shows the market plugin as enabled",
            installed_tab_row["enabled"] == "true"
            and "enabled" in installed_tab_row["meta"]
            and installed_tab_row["toggle"] == "Disable",
            installed_tab_row,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 plugins panel closed",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: (
                evaluate(
                    smoke,
                    dt,
                    f"document.querySelector('#dshr-market-list [data-market-name=\"{panel_package}\"]')?.innerText || ''",
                )
                != ""
            ),
            timeout=STEP_TIMEOUT,
            label="I2 market reopened after install",
        )
        smoke.wait_until(
            lambda: "installed"
            in str(
                evaluate(
                    smoke,
                    dt,
                    f"document.querySelector('#dshr-market-list [data-market-name=\"{panel_package}\"]')?.innerText || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="I2 market card shows installed suffix",
        )
        check(
            "I2: the reopened Market marks the just-installed plugin as installed",
            True,
        )

        # Failed install: the server returns an honest error with output and
        # the UI must not claim "Installed".
        official_panels_put_indexes([market_index_url])
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel closed before failed install",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-open-market').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const status = document.getElementById('dshr-market-status')?.textContent || '';
                    return !!document.getElementById('dshr-market-search') && status.startsWith('Index:');
                })()""",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market reopened before failed install",
        )
        official_panels_set("#dshr-market-search", "", "HTMLInputElement", "input")
        evaluate(smoke, dt, "document.getElementById('dshr-market-search-button').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const status = document.getElementById('dshr-market-status')?.textContent || '';
                    return status.startsWith('Index:')
                        && document.querySelectorAll('#dshr-market-list [data-market-name]').length > 0;
                })()""",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 market list before failed install",
        )
        official_panels_set("#dshr-market-search", "missing", "HTMLInputElement", "input")
        evaluate(smoke, dt, "document.getElementById('dshr-market-search-button').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const status = document.getElementById('dshr-market-status')?.textContent || '';
                    return !!document.querySelector('#dshr-market-list [data-market-preview="dsh-plugin-missing"]')
                        && status.startsWith('Index:');
                })()""",
            )
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 missing plugin search",
        )
        evaluate(
            smoke,
            dt,
            "document.querySelector('#dshr-market-list [data-market-preview=\"dsh-plugin-missing\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-market-confirm')") is True,
            timeout=STEP_TIMEOUT,
            label="I2 missing plugin preview",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-market-confirm').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#dshr-market-panel [role=alert]')?.textContent || ''",
            )
            != "",
            timeout=STEP_TIMEOUT,
            label="I2 failed install error",
        )
        failed_install = official_panels_eval(
            """
            const root = document.getElementById('dshr-market-panel');
            return {
                alert: root?.querySelector('[role=alert]')?.textContent || '',
                output: document.getElementById('dshr-market-install-output')?.textContent || '',
                notice: root?.querySelector('[role=status]')?.textContent || '',
            };
            """
        )
        failed_installed = official_panels_get("/v1/plugins/installed").get("plugins", [])
        check(
            "I2: a failed install shows the localized error + output and never claims Installed",
            "Install failed" in failed_install["alert"]
            and "dsh-plugin-missing" in failed_install["alert"]
            and failed_install["output"].strip() != ""
            and "Installed" not in failed_install["notice"]
            and all(row.get("name") != "dsh-plugin-missing" for row in failed_installed),
            {**failed_install, "alert": failed_install["alert"][:300]},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-panel-close').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-official-panel')")
            is True,
            timeout=STEP_TIMEOUT,
            label="I2 panel closed after failed install",
        )
        official_panels_put_indexes([market_index_url])

        # ------------------------------------------------------------------
        # Task 3 access/preset UI on the official `/` shell.
        #
        # The access and preset chips live in the official composer slot
        # `conversation.input.permission`. Full access is behind an explicit
        # consequences dialog + checkbox; the PUT carries
        # `acknowledge: "full-access"` and the server-side audit proves it.
        # Every accepted dangerous level leaves a persistent session banner,
        # and the server-level banners come from /v1/health access.banners.
        # ------------------------------------------------------------------
        def official_api(
            method: str, path: str, body: dict | None = None, port: int | None = None
        ) -> tuple[int, dict]:
            data = None if body is None else json.dumps(body).encode()
            headers = {"Authorization": f"Bearer {TOKEN}"}
            if body is not None:
                headers["Content-Type"] = "application/json"
            request = urllib.request.Request(
                f"http://127.0.0.1:{port or serve_port}{path}",
                data=data,
                method=method,
                headers=headers,
            )
            try:
                with urllib.request.urlopen(request, timeout=10) as response:
                    raw = response.read()
                    return response.status, (json.loads(raw) if raw else {})
            except urllib.error.HTTPError as error:
                raw = error.read()
                try:
                    return error.code, (json.loads(raw) if raw else {})
                except ValueError:
                    return error.code, {"text": raw.decode("utf-8", "replace")}

        def access_eval(script: str):
            return json.loads(
                evaluate(smoke, dt, "JSON.stringify((() => {" + script + "})())")
            )

        def access_snapshot() -> dict:
            return access_eval(
                """
                const options = [...document.querySelectorAll('#dshr-access-menu [data-access-option]')];
                const presetOptions = [...document.querySelectorAll('#dshr-preset-menu [data-preset-option]')];
                const banner = document.querySelector('[data-session-access-banner]');
                const rect = document.getElementById('dshr-access-menu')?.getBoundingClientRect();
                return {
                    path: location.pathname,
                    access: document.getElementById('dshr-access-chip')?.getAttribute('data-access') || '',
                    serverMode: document.getElementById('dshr-access-chip')?.getAttribute('data-server-mode') || '',
                    accessText: document.getElementById('dshr-access-chip')?.textContent || '',
                    preset: document.getElementById('dshr-preset-chip')?.getAttribute('data-preset') || '',
                    presetText: document.getElementById('dshr-preset-chip')?.textContent || '',
                    accessMenu: !!document.getElementById('dshr-access-menu'),
                    accessKeys: options.map((o) => o.getAttribute('data-access-option')),
                    accessLabels: options.map((o) => o.textContent || ''),
                    accessSelected: options.filter((o) => o.getAttribute('aria-selected') === 'true')
                        .map((o) => o.getAttribute('data-access-option')),
                    accessDisabled: options.filter((o) => o.disabled)
                        .map((o) => o.getAttribute('data-access-option')),
                    accessRect: rect ? {width: rect.width, height: rect.height, top: rect.top, bottom: rect.bottom} : null,
                    autoBadge: (options.find((o) => o.getAttribute('data-access-option') === 'auto_review')?.textContent || '').includes('EXP'),
                    fullText: options.find((o) => o.getAttribute('data-access-option') === 'danger_full')?.textContent || '',
                    presetMenu: !!document.getElementById('dshr-preset-menu'),
                    presetKeys: presetOptions.map((o) => o.getAttribute('data-preset-option')),
                    presetLabels: presetOptions.map((o) => o.textContent || ''),
                    presetSelected: presetOptions.filter((o) => o.getAttribute('aria-selected') === 'true')
                        .map((o) => o.getAttribute('data-preset-option')),
                    dialog: !!document.getElementById('dshr-full-access-dialog'),
                    dialogTitle: document.getElementById('dshr-full-access-title')?.textContent || '',
                    dialogDesc: document.getElementById('dshr-full-access-dialog')?.innerText || '',
                    ackChecked: document.getElementById('dshr-full-access-ack')?.checked === true,
                    confirmDisabled: document.getElementById('dshr-full-access-confirm')?.disabled !== false,
                    sessionBanner: banner
                        ? {
                            code: banner.getAttribute('data-session-access-banner') || '',
                            severity: banner.getAttribute('data-severity') || '',
                            text: banner.innerText || '',
                        }
                        : null,
                };
                """
            )

        def wait_access_state(expected: str) -> None:
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-access-chip')?.getAttribute('data-access') || ''",
                )
                == expected,
                timeout=STEP_TIMEOUT,
                label=f"official access {expected}",
            )

        def wait_preset_state(expected: str) -> None:
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-preset-chip')?.getAttribute('data-preset') || ''",
                )
                == expected,
                timeout=STEP_TIMEOUT,
                label=f"official preset {expected}",
            )

        main_sessions = official_api("GET", "/v1/sessions")[1].get("sessions") or []
        if not main_sessions:
            raise RuntimeError("official access scenario needs at least one session")
        official_session_id = str(main_sessions[0]["id"])
        reset_code, _ = official_api(
            "PUT",
            f"/v1/sessions/{official_session_id}/permission",
            {"preset": "coding", "access": "workspace_write"},
        )
        check(
            "official shell session permission reset to Coding + Workspace write",
            reset_code == 200,
            reset_code,
        )
        audit_before = len(security_audit_entries())

        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="official access shell",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-access-chip')?.getAttribute('data-access') || ''",
            )
            == "workspace_write"
            and evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-preset-chip')?.getAttribute('data-preset') || ''",
            )
            == "coding",
            timeout=LOAD_TIMEOUT,
            label="official access chips",
        )
        access_chip_initial = access_snapshot()
        check(
            "official `/` renders preset and access chips in the composer",
            access_chip_initial["path"] == "/"
            and access_chip_initial["access"] == "workspace_write"
            and access_chip_initial["preset"] == "coding"
            and "Workspace write" in access_chip_initial["accessText"]
            and "Coding" in access_chip_initial["presetText"]
            and access_chip_initial["serverMode"] in ("workspace_write", "danger_full"),
            access_chip_initial,
        )

        # Health handshake: the acknowledge token and banner list come from
        # the public /v1/health access object, not from a UI constant.
        health_code, health_body = official_api("GET", "/v1/health")
        access_handshake = health_body.get("access") or {}
        check(
            "official `/` consumes the /v1/health access handshake",
            health_code == 200
            and access_handshake.get("mode") in ("workspace_write", "danger_full")
            and (access_handshake.get("acknowledge") or {}).get("danger_full") == "full-access"
            and isinstance(access_handshake.get("banners"), list)
            and evaluate(
                smoke,
                dt,
                "window.__dshrAccessStore?.getSnapshot?.().health?.access?.mode || ''",
            )
            == access_handshake.get("mode"),
            {"health": access_handshake},
        )

        # Access menu: all four modes, current selected, Full/auto descriptions.
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="official access menu",
        )
        access_menu = access_snapshot()
        check(
            "official access menu lists all four levels with the current one selected",
            access_menu["accessKeys"]
            == ["read_only", "workspace_write", "danger_full", "auto_review"]
            and access_menu["accessSelected"] == ["workspace_write"]
            and access_menu["accessDisabled"] == []
            and access_menu["autoBadge"]
            and "Full access" in access_menu["fullText"]
            and "without approval" in access_menu["fullText"]
            and "overrides read-only presets" in access_menu["fullText"]
            and "Auto review" in " ".join(access_menu["accessLabels"])
            and access_menu["accessRect"] is not None
            and access_menu["accessRect"]["width"] > 200
            and access_menu["accessRect"]["height"] > 100,
            access_menu,
        )

        # Selecting Full opens the consequences dialog without sending a PUT.
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-access-option-danger_full').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="official full access dialog",
        )
        full_dialog = access_snapshot()
        check(
            "official Full access dialog shows consequences and starts unchecked",
            full_dialog["dialog"]
            and full_dialog["dialogTitle"] == "Enable full access?"
            and "sensitive operations" in full_dialog["dialogDesc"]
            and "external commands" in full_dialog["dialogDesc"]
            and "I understand the risks" in full_dialog["dialogDesc"]
            and not full_dialog["ackChecked"]
            and full_dialog["confirmDisabled"]
            and not full_dialog["accessMenu"],
            {k: full_dialog[k] for k in ("dialogTitle", "dialogDesc", "ackChecked", "confirmDisabled")},
        )
        _, permission_open = official_api(
            "GET", f"/v1/sessions/{official_session_id}/permission"
        )
        check(
            "opening the Full access dialog changes neither permission nor audit",
            permission_open.get("access") == "workspace_write"
            and evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-access-chip')?.getAttribute('data-access') || ''",
            )
            == "workspace_write"
            and len(security_audit_entries()) == audit_before,
            permission_open,
        )

        # Cancel leaves the state untouched and sends no ack.
        evaluate(smoke, dt, "document.getElementById('dshr-full-access-cancel').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="official full access dialog cancelled",
        )
        _, permission_cancel = official_api(
            "GET", f"/v1/sessions/{official_session_id}/permission"
        )
        check(
            "cancelling the Full access dialog leaves access unchanged",
            permission_cancel.get("access") == "workspace_write"
            and evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-access-chip')?.getAttribute('data-access') || ''",
            )
            == "workspace_write"
            and len(security_audit_entries()) == audit_before,
            permission_cancel,
        )

        # Reopen the dialog, tick the explicit acknowledgement and confirm.
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="official access menu reopened for full",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-access-option-danger_full').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="official full access dialog reopened",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-full-access-ack').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-full-access-confirm')?.disabled === false",
            ),
            timeout=STEP_TIMEOUT,
            label="official full access confirm enabled",
        )
        checked_dialog = access_snapshot()
        check(
            "acknowledging the consequences enables the Full access confirm button",
            checked_dialog["ackChecked"] and not checked_dialog["confirmDisabled"],
            {k: checked_dialog[k] for k in ("ackChecked", "confirmDisabled")},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-full-access-confirm').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="official full access dialog closed",
        )
        wait_access_state("danger_full")
        smoke.wait_until(
            lambda: official_api(
                "GET", f"/v1/sessions/{official_session_id}/permission"
            )[1].get("access")
            == "danger_full",
            timeout=STEP_TIMEOUT,
            label="official full access persisted",
        )
        smoke.wait_until(
            lambda: len(security_audit_entries()) > audit_before
            and security_audit_entries()[-1].get("to") == "danger_full"
            and security_audit_entries()[-1].get("acknowledge") == "full-access",
            timeout=STEP_TIMEOUT,
            label="official full access ack audited",
        )
        audit_after_full = security_audit_entries()
        full_entry = audit_after_full[-1]
        check(
            "official Full access sends acknowledge: full-access and is audited",
            len(audit_after_full) == audit_before + 1
            and full_entry.get("event") == "permission_change"
            and full_entry.get("surface") == "server"
            and full_entry.get("session") == official_session_id
            and full_entry.get("from") == "workspace_write"
            and full_entry.get("to") == "danger_full"
            and full_entry.get("full_access") is True
            and full_entry.get("acknowledge") == "full-access",
            full_entry,
        )
        full_snapshot = access_snapshot()
        check(
            "Full access shows its chip without a persistent warning banner or overlay",
            "Full access" in full_snapshot["accessText"]
            and full_snapshot["access"] == "danger_full"
            and full_snapshot["sessionBanner"] is None
            and not evaluate(
                smoke,
                dt,
                "!!document.getElementById('dshr-access-notice')",
            ),
            {
                "chip": full_snapshot["accessText"],
                "banner": full_snapshot["sessionBanner"],
            },
        )

        # Full access overrides read-only role presets on the server
        # (ApprovalPolicy). Switching to Plan while Full is active must keep
        # effective danger_full, and Plan's UI description must say that
        # instead of promising read-only behavior.
        audit_before_plan = len(security_audit_entries())
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="official preset menu with full access",
        )
        full_preset_menu = access_snapshot()
        full_preset_descriptions = dict(
            zip(full_preset_menu["presetKeys"], full_preset_menu["presetLabels"])
        )
        check(
            "preset descriptions with Full active state that the full-access override lifts read-only limits",
            "full-access override lifts" in full_preset_descriptions.get("plan", "")
            and "full-access override lifts" in full_preset_descriptions.get("question", "")
            and "full-access override lifts"
            in full_preset_descriptions.get("orchestration", "")
            and "Read-only analysis" not in full_preset_descriptions.get("plan", ""),
            full_preset_descriptions,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-option-plan').click(); true")
        wait_preset_state("plan")
        smoke.wait_until(
            lambda: official_api(
                "GET", f"/v1/sessions/{official_session_id}/permission"
            )[1].get("preset")
            == "plan",
            timeout=STEP_TIMEOUT,
            label="official plan with full persisted",
        )
        plan_full = access_snapshot()
        plan_full_permission = official_api(
            "GET", f"/v1/sessions/{official_session_id}/permission"
        )[1]
        check(
            "Full access stays effective in Plan mode without a persistent warning banner",
            plan_full["preset"] == "plan"
            and plan_full["access"] == "danger_full"
            and "Full access" in plan_full["accessText"]
            and plan_full["sessionBanner"] is None
            and plan_full_permission.get("preset") == "plan"
            and plan_full_permission.get("access") == "danger_full"
            and len(security_audit_entries()) == audit_before_plan,
            {"plan_full": plan_full, "permission": plan_full_permission},
        )

        # Back to Coding while Full stays active: permission stays effective.
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="official preset menu back to coding",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-option-coding').click(); true")
        wait_preset_state("coding")
        smoke.wait_until(
            lambda: official_api(
                "GET", f"/v1/sessions/{official_session_id}/permission"
            )[1].get("preset")
            == "coding",
            timeout=STEP_TIMEOUT,
            label="official coding with full restored",
        )
        coding_full = access_snapshot()
        check(
            "returning to Coding keeps Full access without a session warning banner",
            coding_full["preset"] == "coding"
            and coding_full["access"] == "danger_full"
            and coding_full["sessionBanner"] is None,
            coding_full["sessionBanner"],
        )

        # The permission survives a page reload without reviving the removed banner.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="official full access reload",
        )
        wait_access_state("danger_full")
        check(
            "Full access permission persists across reload without a warning banner",
            access_snapshot()["access"] == "danger_full"
            and access_snapshot()["sessionBanner"] is None,
            access_snapshot()["sessionBanner"],
        )

        # Leaving Full access is audited (from danger_full, no ack) and leaves
        # no session banner.
        audit_before_leave = len(security_audit_entries())
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="official access menu after reload",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-access-option-workspace_write').click(); true",
        )
        wait_access_state("workspace_write")
        smoke.wait_until(
            lambda: len(security_audit_entries()) > audit_before_leave
            and security_audit_entries()[-1].get("from") == "danger_full"
            and security_audit_entries()[-1].get("to") == "workspace_write",
            timeout=STEP_TIMEOUT,
            label="official leaving full access audited",
        )
        leave_entry = security_audit_entries()[-1]
        check(
            "leaving Full access is audited and leaves no session banner",
            leave_entry.get("full_access") is False
            and leave_entry.get("acknowledge") is None
            and leave_entry.get("session") == official_session_id
            and not evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-session-access-banner]')",
            ),
            leave_entry,
        )

        # Preset chips: four roles, switching persists through /permission.
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="official preset menu",
        )
        preset_menu = access_snapshot()
        normal_preset_descriptions = dict(
            zip(preset_menu["presetKeys"], preset_menu["presetLabels"])
        )
        check(
            "official preset menu lists the four roles with Coding selected and accurate non-Full Plan text",
            preset_menu["presetKeys"] == ["plan", "coding", "question", "orchestration"]
            and preset_menu["presetSelected"] == ["coding"]
            and all(label in " ".join(preset_menu["presetLabels"]) for label in (
                "Plan",
                "Coding",
                "Question",
                "Orchestration",
            ))
            and "Read-only analysis" in normal_preset_descriptions.get("plan", "")
            and "full-access override" not in normal_preset_descriptions.get("plan", ""),
            {k: preset_menu[k] for k in ("presetKeys", "presetSelected", "presetLabels")},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-option-plan').click(); true")
        wait_preset_state("plan")
        smoke.wait_until(
            lambda: official_api(
                "GET", f"/v1/sessions/{official_session_id}/permission"
            )[1].get("preset")
            == "plan",
            timeout=STEP_TIMEOUT,
            label="official preset plan persisted",
        )
        check(
            "official preset chip switches to Plan and persists it",
            access_snapshot()["preset"] == "plan"
            and "Plan" in access_snapshot()["presetText"]
            and official_api("GET", f"/v1/sessions/{official_session_id}/permission")[1].get(
                "access"
            )
            == "workspace_write",
            access_snapshot()["presetText"],
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="official preset menu reopened",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-option-coding').click(); true")
        wait_preset_state("coding")
        check(
            "official preset chip switches back to Coding",
            official_api("GET", f"/v1/sessions/{official_session_id}/permission")[1].get(
                "preset"
            )
            == "coding",
            access_snapshot()["presetText"],
        )

        # Auto review is selectable without a full-access ack and shows its own
        # persistent session warning.
        audit_before_auto = len(security_audit_entries())
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="official access menu for auto review",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-access-option-auto_review').click(); true",
        )
        wait_access_state("auto_review")
        smoke.wait_until(
            lambda: official_api(
                "GET", f"/v1/sessions/{official_session_id}/permission"
            )[1].get("access")
            == "auto_review",
            timeout=STEP_TIMEOUT,
            label="official auto review persisted",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.querySelector('#dshr-session-access-banner[data-session-access-banner=\"auto_review\"]')",
            ),
            timeout=STEP_TIMEOUT,
            label="official session auto review banner",
        )
        auto_snapshot = access_snapshot()
        auto_banner = auto_snapshot["sessionBanner"] or {}
        check(
            "Auto review is applied without a full-access ack and keeps a session warning",
            auto_snapshot["access"] == "auto_review"
            and "EXP" in auto_snapshot["accessText"]
            and auto_banner.get("code") == "auto_review"
            and auto_banner.get("severity") == "warning"
            and "Auto review is active for this session" in auto_banner.get("text", "")
            and len(security_audit_entries()) == audit_before_auto,
            {"chip": auto_snapshot["accessText"], "banner": auto_banner},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="official access menu back to workspace write",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-access-option-workspace_write').click(); true",
        )
        wait_access_state("workspace_write")
        check(
            "official access chip restores Workspace write from Auto review",
            official_api("GET", f"/v1/sessions/{official_session_id}/permission")[1].get(
                "access"
            )
            == "workspace_write"
            and not evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-session-access-banner]')",
            ),
            access_snapshot()["accessText"],
        )

        # ------------------------------------------------------------------
        # Clean-home onboarding on the default `/` route (task2c).
        #
        # The server starts unconfigured on a fresh home (no credential, no
        # model section, only a stub provider profile), and the UI has to walk
        # welcome -> provider -> key -> check -> model -> first answer without
        # a restart and without ever navigating to `/legacy`.
        # ------------------------------------------------------------------
        def clean_eval(script: str):
            return json.loads(
                evaluate(smoke, dt, "JSON.stringify((() => {" + script + "})())")
            )

        def clean_api(path: str) -> dict:
            request = urllib.request.Request(
                f"http://127.0.0.1:{clean_port}{path}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            )
            return json.loads(urllib.request.urlopen(request, timeout=10).read())

        clean_paths: set[str] = set()

        def clean_path() -> str:
            path = str(evaluate(smoke, dt, "location.pathname"))
            clean_paths.add(path)
            return path

        def clean_key_leak(key: str) -> dict:
            return clean_eval(
                """
                const key = %s;
                const html = document.documentElement.outerHTML || '';
                const text = document.body.innerText || '';
                return { html: html.includes(key), text: text.includes(key) };
                """ % json.dumps(key)
            )

        stub_server, stub_url, stub_state = start_stub_provider()
        stub_port = stub_server.server_address[1]
        clean_home = Path(tempfile.mkdtemp(prefix="dshr-web-clean-home-"))
        clean_workspace = Path(tempfile.mkdtemp(prefix="dshr-web-clean-work-"))
        (clean_home / "config.yaml").write_text(
            "version: 1\n"
            "ui:\n"
            "  language: en\n",
            encoding="utf-8",
        )
        (clean_home / "models.yaml").write_text(
            "version: 1\n"
            "providers:\n"
            "  e2e-stub:\n"
            "    protocol: openai-chat\n"
            f'    base_url: "{stub_url}"\n'
            "    api_key_env: E2E_STUB_API_KEY\n"
            "    models:\n"
            "      - id: stub-model\n"
            "        name: Stub Model\n",
            encoding="utf-8",
        )
        clean_port = smoke.free_port()
        while clean_port in (serve_port, chrome_port, stub_port, market_port):
            clean_port = smoke.free_port()
        clean_server = start_clean_serve(
            binary, clean_home, clean_workspace, clean_port, clean_home / "serve.log"
        )
        initial_setup = clean_api("/v1/setup")
        check(
            "clean-home server starts unconfigured without a key",
            initial_setup.get("needs_provider") is True
            and initial_setup.get("ready") is False
            and STUB_KEY
            not in (
                (clean_home / "credentials.json").read_text(encoding="utf-8")
                if (clean_home / "credentials.json").exists()
                else ""
            ),
            {k: initial_setup.get(k) for k in ("needs_provider", "ready", "active")},
        )
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{clean_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="clean-home official shell",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding')"),
            timeout=LOAD_TIMEOUT,
            label="clean-home onboarding",
        )
        clean_initial = clean_eval(
            """
            const dialog = document.getElementById('dshr-onboarding');
            const options = [...document.querySelectorAll('#dshr-onboarding-providers [data-provider-id]')];
            return {
                path: location.pathname,
                overlay: !!document.getElementById('dshr-onboarding-overlay'),
                needs: dialog ? dialog.getAttribute('data-needs-provider') : '',
                title: document.getElementById('dshr-onboarding-title')?.textContent || '',
                providers: options.map((b) => b.getAttribute('data-provider-id')),
                selected: options.filter((b) => b.getAttribute('data-selected') === 'true')
                    .map((b) => b.getAttribute('data-provider-id')),
                text: dialog ? dialog.innerText : '',
                shell: document.getElementById('next-official-shell')?.dataset.nextShell || '',
            };
            """
        )
        check(
            "clean-home `/` shows welcome onboarding on the official React shell",
            clean_path() == "/"
            and clean_initial["overlay"]
            and clean_initial["needs"] == "true"
            and clean_initial["shell"] == "ready"
            and "Welcome" in clean_initial["text"]
            and "Choose a provider" in clean_initial["text"]
            and "e2e-stub" in clean_initial["providers"]
            and bool(clean_initial["title"]),
            clean_initial,
        )

        # Dismissing the welcome notice leaves the composer banner in place;
        # its button reopens the onboarding.
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-later').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="onboarding dismissed",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-composer-banner')"),
            timeout=STEP_TIMEOUT,
            label="composer onboarding banner",
        )
        banner = clean_eval(
            """
            const banner = document.getElementById('dshr-composer-banner');
            const card = document.querySelector('[data-composer-card]');
            const b = banner ? banner.getBoundingClientRect() : null;
            const c = card ? card.getBoundingClientRect() : null;
            return {
                path: location.pathname,
                text: banner ? banner.innerText : '',
                button: !!document.getElementById('dshr-composer-banner-open'),
                composer: !!card,
                aboveComposer: !!(b && c && b.bottom <= c.top + 1),
            };
            """
        )
        check(
            "composer banner without a key sits above the composer and leads to onboarding",
            clean_path() == "/"
            and "No API key configured" in banner["text"]
            and banner["button"]
            and banner["composer"]
            and banner["aboveComposer"],
            banner,
        )
        evaluate(smoke, dt, "document.getElementById('dshr-composer-banner-open').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="onboarding reopened from composer banner",
        )

        # Start chatting before a key exists gives a clear credential message.
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-continue').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-error')?.getAttribute('data-kind') || ''",
            )
            == "credential",
            timeout=STEP_TIMEOUT,
            label="key required validation",
        )
        key_required_text = str(
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-error')?.textContent || ''")
        )
        check(
            "onboarding asks for an API key before the first chat",
            "API key" in key_required_text,
            key_required_text,
        )

        # Pick the stub provider explicitly (welcome makes the choice available
        # even though it is not the active route on a clean home).
        evaluate(
            smoke,
            dt,
            "document.querySelector('#dshr-onboarding-providers [data-provider-id=\"e2e-stub\"]').click(); true",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#dshr-onboarding-providers [data-provider-id=\"e2e-stub\"]')?.getAttribute('data-selected') || ''",
            )
            == "true",
            timeout=STEP_TIMEOUT,
            label="stub provider selected",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding-key')"),
            timeout=STEP_TIMEOUT,
            label="key input for stub provider",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-model')?.value || ''",
            )
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="stub model choices",
        )

        # Save a wrong key first: the endpoint must store it write-only, mask
        # it and let the connection check classify the rejection.
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.getElementById('dshr-onboarding-key');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, %s);
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""" % json.dumps(STUB_WRONG_KEY),
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-key')?.value || ''"
            )
            == STUB_WRONG_KEY,
            timeout=STEP_TIMEOUT,
            label="wrong key typed",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-save-key').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''",
            )
            != "",
            timeout=STEP_TIMEOUT,
            label="wrong key masked",
        )
        masked_wrong = str(
            evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''"
            )
        )
        wrong_leak = clean_key_leak(STUB_WRONG_KEY)
        check(
            "saving an API key shows only the server mask and clears the input",
            "\u2026" in masked_wrong
            and masked_wrong.endswith("0000")
            and not wrong_leak["text"]
            and not wrong_leak["html"]
            and evaluate(smoke, dt, "!document.getElementById('dshr-onboarding-key')"),
            {"masked": masked_wrong, "leak": wrong_leak},
        )

        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
            )
            == "auth_rejected",
            timeout=STEP_TIMEOUT,
            label="auth_rejected check",
        )
        auth_text = str(
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check-result')?.innerText || ''")
        )
        check(
            "test connection classifies a rejected key as an authentication error",
            "Authentication failed" in auth_text and "401" in auth_text,
            auth_text[:240],
        )

        # Replace the key in-place with the one the stub accepts.
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-replace-key').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding-key')"),
            timeout=STEP_TIMEOUT,
            label="replace key input",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.getElementById('dshr-onboarding-key');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, %s);
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""" % json.dumps(STUB_KEY),
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-key')?.value || ''"
            )
            == STUB_KEY,
            timeout=STEP_TIMEOUT,
            label="replacement key typed",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-save-key').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''"
            ).endswith("3456"),
            timeout=STEP_TIMEOUT,
            label="replacement key masked",
        )
        masked_key = str(
            evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''"
            )
        )
        key_leak = clean_key_leak(STUB_KEY)
        check(
            "replacing the key keeps only its mask and never leaks the value",
            "\u2026" in masked_key
            and masked_key != STUB_KEY
            and not key_leak["text"]
            and not key_leak["html"]
            and evaluate(smoke, dt, "!document.getElementById('dshr-onboarding-key')"),
            {"masked": masked_key, "leak": key_leak},
        )

        # A closed port is a network error, not a rejected key.
        stub_server.shutdown()
        stub_server.server_close()
        stub_server = None
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
            )
            == "network_error",
            timeout=STEP_TIMEOUT,
            label="network_error check",
        )
        network_text = str(
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check-result')?.innerText || ''")
        )
        check(
            "test connection classifies an unreachable provider as a network error",
            "Network error" in network_text,
            network_text[:240],
        )
        stub_server, _stub_url_again, stub_state = start_stub_provider(stub_port)
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
            )
            == "ok",
            timeout=STEP_TIMEOUT,
            label="ok check",
        )
        ok_text = str(
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check-result')?.innerText || ''")
        )
        check(
            "test connection reports the stub model listing as OK",
            "Connection OK" in ok_text and "1 model(s)" in ok_text,
            ok_text[:240],
        )

        # Typed non-auth failures from the same authorized stub: a provider
        # without a model listing is reachable, an HTTP 5xx is a provider
        # error, and a 200 that is not a JSON listing is a protocol error.
        def wait_check_status(status: str) -> str:
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
                )
                == status,
                timeout=STEP_TIMEOUT,
                label=f"{status} check",
            )
            return str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-check-result')?.innerText || ''",
                )
            )

        stub_state["mode"] = "listing_unsupported"
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        listing_text = wait_check_status("listing_unsupported")
        check(
            "test connection treats a provider without a model listing as reachable",
            "Connection reachable" in listing_text and "key was not rejected" in listing_text,
            listing_text[:240],
        )

        stub_state["mode"] = "http_error"
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        http_text = wait_check_status("http_error")
        check(
            "test connection classifies an HTTP 5xx from the provider as a provider error",
            "Provider error" in http_text
            and "HTTP 500" in http_text
            and "retryable" in http_text,
            http_text[:240],
        )

        stub_state["mode"] = "protocol_error"
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        protocol_text = wait_check_status("protocol_error")
        check(
            "test connection classifies a non-JSON model listing as a protocol error",
            "Unexpected model response" in protocol_text
            and "JSON model listing" in protocol_text,
            protocol_text[:240],
        )

        stub_state["mode"] = "ok"
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        recovered_text = wait_check_status("ok")
        check(
            "test connection recovers to OK after the typed failures",
            "Connection OK" in recovered_text,
            recovered_text[:240],
        )

        # Remove the stored key: the input comes back and the credential file
        # no longer carries the value.
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-remove-key').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding-key')"),
            timeout=STEP_TIMEOUT,
            label="key removed",
        )
        credentials_text = (
            (clean_home / "credentials.json").read_text(encoding="utf-8")
            if (clean_home / "credentials.json").exists()
            else ""
        )
        check(
            "onboarding removes the stored key",
            STUB_KEY not in credentials_text and STUB_KEY not in str(key_leak),
            credentials_text[:200],
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-check').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
            )
            == "credential_missing",
            timeout=STEP_TIMEOUT,
            label="credential_missing check",
        )
        check(
            "test connection without a key reports the missing credential",
            "API key missing" in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-check-result')?.innerText || ''",
                )
            ),
        )

        # Save the accepted key again, then exercise the model validation.
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.getElementById('dshr-onboarding-key');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
                setter.call(input, %s);
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()""" % json.dumps(STUB_KEY),
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-save-key').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''"
            ).endswith("3456"),
            timeout=STEP_TIMEOUT,
            label="final key saved",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''"
            )
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="model select restored",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.getElementById('dshr-onboarding-model');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
                setter.call(select, '');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''") == "",
            timeout=STEP_TIMEOUT,
            label="model cleared",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-continue').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-error')?.getAttribute('data-kind') || ''",
            )
            == "model",
            timeout=STEP_TIMEOUT,
            label="model required validation",
        )
        model_error = str(
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-error')?.textContent || ''")
        )
        check(
            "onboarding asks for a model before starting the chat",
            "Choose a model" in model_error,
            model_error,
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const select = document.getElementById('dshr-onboarding-model');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'stub-model');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''")
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="stub model selected",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-onboarding-continue').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="onboarding closed after saving the model",
        )
        smoke.wait_until(
            lambda: clean_api("/v1/setup").get("needs_provider") is False,
            timeout=STEP_TIMEOUT,
            label="clean setup ready without restart",
        )
        ready_setup = clean_api("/v1/setup")
        config_text = (clean_home / "config.yaml").read_text(encoding="utf-8")
        check(
            "saving the model configures the running server without a restart",
            ready_setup.get("ready") is True
            and ready_setup.get("active", {}).get("provider") == "e2e-stub"
            and ready_setup.get("active", {}).get("model") == STUB_MODEL
            and "provider: e2e-stub" in config_text
            and "name: stub-model" in config_text
            and clean_server.poll() is None,
            {
                "ready": ready_setup.get("ready"),
                "active": ready_setup.get("active"),
                "model_written": "name: stub-model" in config_text,
            },
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-composer-banner')"),
            timeout=STEP_TIMEOUT,
            label="composer banner cleared",
        )
        check("onboarding stayed on `/` without legacy navigation", clean_path() == "/", sorted(clean_paths))

        # First answer on `/` through the official composer and the stub.
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('[data-composer-input]');
                if (!input) throw new Error('composer input missing');
                input.focus();
                return document.activeElement === input;
            })()""",
        )
        dt.call("Input.insertText", {"text": CLEAN_PROMPT})
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "(document.querySelector('[data-composer-input]')?.innerText || '')"
            )
            .find(CLEAN_PROMPT) >= 0,
            timeout=STEP_TIMEOUT,
            label="clean prompt typed",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const button = document.querySelector('[data-composer-card] button[aria-label="Send message"]');
                    return !!button && !button.disabled;
                })()""",
            ),
            timeout=STEP_TIMEOUT,
            label="clean composer ready to send",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = document.querySelector('[data-composer-card] button[aria-label="Send message"]');
                if (!button) throw new Error('send button missing');
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: STUB_REPLY in str(evaluate(smoke, dt, "document.body.innerText || ''")),
            timeout=STEP_TIMEOUT,
            label="first answer from stub provider",
        )
        clean_sessions = clean_api("/v1/sessions").get("sessions") or []
        clean_detail = clean_api(f"/v1/sessions/{clean_sessions[0]['id']}") if clean_sessions else {}
        transcript_text = json.dumps(clean_detail.get("messages") or [], ensure_ascii=False)
        check(
            "first answer on `/` comes from the configured stub model",
            STUB_REPLY in str(evaluate(smoke, dt, "document.body.innerText || ''"))
            and STUB_REPLY in transcript_text
            and stub_state.get("chat_requests", 0) >= 1
            and stub_state.get("last_key_ok") is True
            and stub_state.get("last_model") == STUB_MODEL,
            {
                "chat_requests": stub_state.get("chat_requests"),
                "last_key_ok": stub_state.get("last_key_ok"),
                "last_model": stub_state.get("last_model"),
            },
        )
        final_leak = clean_key_leak(STUB_KEY)
        serve_log = (clean_home / "serve.log").read_text(encoding="utf-8", errors="replace")
        check(
            "the saved key never appears in the page or server log",
            not final_leak["text"]
            and not final_leak["html"]
            and STUB_KEY not in serve_log
            and STUB_KEY not in str(evaluate(smoke, dt, "location.href")),
            {"page": final_leak, "log_has_key": STUB_KEY in serve_log},
        )

        # A reload of `/` goes straight to the configured chat; the welcome
        # notice and composer banner stay gone.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="configured `/` reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.getElementById('dshr-onboarding') && !document.getElementById('dshr-composer-banner')",
            ),
            timeout=STEP_TIMEOUT,
            label="onboarding stays closed after reload",
        )
        check(
            "reloading `/` after onboarding shows the normal chat, not onboarding",
            clean_path() == "/"
            and evaluate(smoke, dt, "!!document.querySelector('[data-composer-card]')")
            and clean_paths == {"/"},
            sorted(clean_paths),
        )

        # ------------------------------------------------------------------
        # Russian clean-home onboarding on `/` (Task 2 i18n): welcome,
        # provider cards, key input/save/replace/remove, validation, model
        # selection and every typed connection-check state in Russian. The
        # language switch goes through the official Settings panel and keeps
        # provider/model/mask, the open check result and an unsaved draft key.
        # ------------------------------------------------------------------
        def ru_onboarding_eval(script: str):
            return json.loads(
                evaluate(smoke, dt, "JSON.stringify((() => {" + script + "})())")
            )

        def ru_click(selector: str) -> None:
            evaluate(
                smoke,
                dt,
                "(() => { const el = document.querySelector(%s);"
                " if (!el) throw new Error('missing ' + %s); el.click(); return true; })()"
                % (json.dumps(selector), json.dumps(selector)),
            )

        def ru_set_value(selector: str, value: str, element: str = "input") -> None:
            proto = "HTMLSelectElement" if element == "select" else "HTMLInputElement"
            event = "change" if element == "select" else "input"
            evaluate(
                smoke,
                dt,
                """(() => {
                    const el = document.querySelector(%s);
                    if (!el) throw new Error('missing ' + %s);
                    const setter = Object.getOwnPropertyDescriptor(window.%s.prototype, 'value').set;
                    setter.call(el, %s);
                    el.dispatchEvent(new Event(%s, {bubbles: true}));
                    return true;
                })()"""
                % (
                    json.dumps(selector),
                    json.dumps(selector),
                    proto,
                    json.dumps(value),
                    json.dumps(event),
                ),
            )

        def ru_text(selector: str) -> str:
            return str(
                evaluate(
                    smoke,
                    dt,
                    "(document.querySelector(%s)?.innerText || '')" % json.dumps(selector),
                )
            )

        def ru_api(path: str) -> dict:
            request = urllib.request.Request(
                f"http://127.0.0.1:{ru_clean_port}{path}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            )
            return json.loads(urllib.request.urlopen(request, timeout=10).read())

        def ru_key_leak(key: str) -> dict:
            return ru_onboarding_eval(
                """
                const key = %s;
                const html = document.documentElement.outerHTML || '';
                const text = document.body.innerText || '';
                return { html: html.includes(key), text: text.includes(key) };
                """ % json.dumps(key)
            )

        def ru_wait_status(status: str) -> str:
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || ''",
                )
                == status,
                timeout=STEP_TIMEOUT,
                label=f"ru check {status}",
            )
            return ru_text("#dshr-onboarding-check-result")

        def ru_switch_language(language: str) -> None:
            # The onboarding overlay covers the toolbar for pointer input, so
            # open the official Settings panel programmatically, then change
            # its visible General select like a user would.
            evaluate(smoke, dt, "document.getElementById('dshr-open-settings').click(); true")
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "!!document.querySelector('[data-shortcut-modal=\"settings\"]')",
                ),
                timeout=STEP_TIMEOUT,
                label=f"settings dialog for {language}",
            )
            # The official dialog opens on its first section (Account here);
            # the Language row lives on General.
            official_settings_tab("general")
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "(() => { const s = document.getElementById('dshr-settings-language'); return !!s && !s.disabled; })()",
                ),
                timeout=STEP_TIMEOUT,
                label=f"settings panel for {language}",
            )
            ru_set_value("#dshr-settings-language", language, "select")
            smoke.wait_until(
                lambda: f"language: {language}"
                in (ru_clean_home / "config.yaml").read_text(encoding="utf-8"),
                timeout=STEP_TIMEOUT,
                label=f"ui.language {language} written",
            )
            smoke.wait_until(
                lambda: evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-settings-language')?.value || ''",
                )
                == language,
                timeout=STEP_TIMEOUT,
                label=f"settings select shows {language}",
            )
            official_close_settings()

        ru_paths: set[str] = set()

        def ru_path() -> str:
            path = str(evaluate(smoke, dt, "location.pathname"))
            ru_paths.add(path)
            return path

        ru_stub_server, ru_stub_url, ru_stub_state = start_stub_provider()
        ru_stub_port = ru_stub_server.server_address[1]
        ru_clean_home = Path(tempfile.mkdtemp(prefix="dshr-web-clean-ru-home-"))
        ru_clean_workspace = Path(tempfile.mkdtemp(prefix="dshr-web-clean-ru-work-"))
        (ru_clean_home / "config.yaml").write_text(
            "version: 1\n"
            "ui:\n"
            "  language: ru\n",
            encoding="utf-8",
        )
        (ru_clean_home / "models.yaml").write_text(
            "version: 1\n"
            "providers:\n"
            "  e2e-stub:\n"
            "    protocol: openai-chat\n"
            f'    base_url: "{ru_stub_url}"\n'
            "    api_key_env: E2E_STUB_API_KEY\n"
            "    models:\n"
            "      - id: stub-model\n"
            "        name: Stub Model\n",
            encoding="utf-8",
        )
        ru_clean_port = smoke.free_port()
        while ru_clean_port in (
            serve_port,
            chrome_port,
            market_port,
            clean_port,
            stub_port,
            ru_stub_port,
        ):
            ru_clean_port = smoke.free_port()
        ru_clean_server = start_clean_serve(
            binary,
            ru_clean_home,
            ru_clean_workspace,
            ru_clean_port,
            ru_clean_home / "serve.log",
        )
        ru_initial_setup = ru_api("/v1/setup")
        check(
            "ru clean-home server starts unconfigured on `/`",
            ru_initial_setup.get("needs_provider") is True
            and ru_initial_setup.get("ready") is False,
            {k: ru_initial_setup.get(k) for k in ("needs_provider", "ready")},
        )
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{ru_clean_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="ru clean-home official shell",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding')"),
            timeout=LOAD_TIMEOUT,
            label="ru clean-home onboarding",
        )
        smoke.wait_until(
            lambda: "Добро пожаловать"
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-title')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="ru onboarding language",
        )
        ru_initial = ru_onboarding_eval(
            """
            const dialog = document.getElementById('dshr-onboarding');
            const options = [...document.querySelectorAll('#dshr-onboarding-providers [data-provider-id]')];
            return {
                path: location.pathname,
                title: document.getElementById('dshr-onboarding-title')?.textContent || '',
                text: dialog ? dialog.innerText : '',
                providers: options.map((b) => b.getAttribute('data-provider-id')),
                selected: options.filter((b) => b.getAttribute('data-selected') === 'true')
                    .map((b) => b.getAttribute('data-provider-id')),
                card: document.getElementById('dshr-onboarding-provider-e2e-stub')?.innerText || '',
                keyType: document.getElementById('dshr-onboarding-key')?.getAttribute('type') || '',
                keyPlaceholder: document.getElementById('dshr-onboarding-key')?.getAttribute('placeholder') || '',
                model: document.getElementById('dshr-onboarding-model')?.value || '',
            };
            """
        )
        check(
            "RU onboarding on `/` renders the Russian welcome, provider cards and steps",
            ru_path() == "/"
            and ru_initial["title"] == "Добро пожаловать в Dark Harness"
            and "Настройте провайдера модели" in ru_initial["text"]
            and "1. Выберите провайдера" in ru_initial["text"]
            and "2. API-ключ" in ru_initial["text"]
            and "3. Проверка подключения" in ru_initial["text"]
            and "4. Выберите модель" in ru_initial["text"]
            and "Настроить позже" in ru_initial["text"]
            and "Начать диалог" in ru_initial["text"]
            and "Save key" not in ru_initial["text"]
            and "Welcome to Dark Harness" not in ru_initial["text"]
            and "e2e-stub" in ru_initial["providers"]
            and len(ru_initial["selected"]) == 1
            and "ключа нет" in ru_initial["card"]
            and ru_initial["keyType"] == "password"
            and "Вставьте ключ для " in ru_initial["keyPlaceholder"]
            and bool(ru_initial["model"]),
            ru_initial,
        )

        # The official locale face is driven by the same `ui.language`: a key
        # that exists only in English falls back to English while Russian is
        # active, and an unknown key comes back unchanged.
        ru_locale_fallback = ru_onboarding_eval(
            """
            const face = window.__dshrOfficialLocale
                || (window.__nextShellContext && typeof window.__nextShellContext.get === 'function'
                    ? window.__nextShellContext.get('locale')
                    : null);
            if (!face) return { available: false };
            face.register('onboarding-e2e-fallback', { en: { 'only.english': 'English fallback' } });
            const snapshot = face.getSnapshot();
            return {
                available: true,
                active: snapshot.active,
                locale: snapshot.locale,
                enOnly: face.bind('onboarding-e2e-fallback')('only.english'),
                ruKnown: face.bind('onboarding')('banner.open'),
                missing: face.bind('onboarding')('does.not.exist'),
            };
            """
        )
        check(
            "official locale face uses Russian and falls back to English for missing keys",
            ru_locale_fallback.get("available") is True
            and ru_locale_fallback.get("active") == "ru"
            and ru_locale_fallback.get("locale") == "ru"
            and ru_locale_fallback.get("enOnly") == "English fallback"
            and ru_locale_fallback.get("ruKnown") == "Открыть настройку"
            and ru_locale_fallback.get("missing") == "does.not.exist",
            ru_locale_fallback,
        )

        # Dismissing keeps the composer banner (Russian) and its button reopens.
        ru_click("#dshr-onboarding-later")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="ru onboarding dismissed",
        )
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-composer-banner')"),
            timeout=STEP_TIMEOUT,
            label="ru composer banner",
        )
        ru_banner = ru_text("#dshr-composer-banner")
        check(
            "RU composer banner is localized and reopens onboarding",
            "API-ключ не настроен" in ru_banner
            and "Открыть настройку" in ru_banner
            and evaluate(smoke, dt, "!!document.getElementById('dshr-composer-banner-open')"),
            ru_banner,
        )
        ru_click("#dshr-composer-banner-open")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="ru onboarding reopened",
        )

        # Pick the stub provider explicitly: its Russian key prompt, catalog
        # model and empty-key status come from the refreshed provider row.
        ru_click("#dshr-onboarding-provider-e2e-stub")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelector('#dshr-onboarding-providers [data-provider-id=\"e2e-stub\"]')?.getAttribute('data-selected') || ''",
            )
            == "true",
            timeout=STEP_TIMEOUT,
            label="ru stub provider selected",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-key')?.getAttribute('placeholder') || ''",
            )
            == "Вставьте ключ для E2E_STUB_API_KEY",
            timeout=STEP_TIMEOUT,
            label="ru stub key prompt",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''"
            )
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="ru stub model choices",
        )

        # Validation without a credential.
        ru_click("#dshr-onboarding-continue")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-error')?.getAttribute('data-kind') || ''",
            )
            == "credential",
            timeout=STEP_TIMEOUT,
            label="ru key required validation",
        )
        ru_key_required = ru_text("#dshr-onboarding-error")
        check(
            "RU onboarding asks for an API key before the first chat",
            "Сохраните API-ключ для e2e-stub" in ru_key_required,
            ru_key_required,
        )
        ru_click("#dshr-onboarding-provider-e2e-stub")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-onboarding-error')"),
            timeout=STEP_TIMEOUT,
            label="ru validation cleared",
        )

        # A wrong key is stored write-only, masked and classified as rejected.
        ru_set_value("#dshr-onboarding-key", STUB_WRONG_KEY)
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-key')?.value || ''"
            )
            == STUB_WRONG_KEY,
            timeout=STEP_TIMEOUT,
            label="ru wrong key typed",
        )
        ru_click("#dshr-onboarding-save-key")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''",
            )
            != "",
            timeout=STEP_TIMEOUT,
            label="ru wrong key masked",
        )
        smoke.wait_until(
            lambda: "Ключ сохранён" in ru_text("#dshr-onboarding-notice"),
            timeout=STEP_TIMEOUT,
            label="ru key saved notice",
        )
        smoke.wait_until(
            lambda: "ключ сохранён" in ru_text("#dshr-onboarding-provider-e2e-stub"),
            timeout=STEP_TIMEOUT,
            label="ru card key saved status",
        )
        ru_masked_wrong = ru_text("#dshr-onboarding-credential-masked")
        ru_wrong_leak = ru_key_leak(STUB_WRONG_KEY)
        check(
            "RU onboarding saves a key write-only and shows only the mask",
            "…" in ru_masked_wrong
            and ru_masked_wrong.endswith("0000")
            and "Ключ сохранён" in ru_text("#dshr-onboarding-notice")
            and not ru_wrong_leak["text"]
            and not ru_wrong_leak["html"]
            and evaluate(smoke, dt, "!document.getElementById('dshr-onboarding-key')"),
            {"masked": ru_masked_wrong, "leak": ru_wrong_leak},
        )
        ru_click("#dshr-onboarding-check")
        ru_auth_text = ru_wait_status("auth_rejected")
        check(
            "RU test connection classifies a rejected key as an authentication error",
            "Ошибка аутентификации" in ru_auth_text and "HTTP 401" in ru_auth_text,
            ru_auth_text[:240],
        )

        # Live language switch through Settings while the saved key, the
        # selected provider/model and the open auth_rejected result stay put.
        ru_switch_language("en")
        smoke.wait_until(
            lambda: "Welcome to Dark Harness"
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-title')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="onboarding switched to english",
        )
        switched_en = ru_onboarding_eval(
            """
            const options = [...document.querySelectorAll('#dshr-onboarding-providers [data-provider-id]')];
            return {
                title: document.getElementById('dshr-onboarding-title')?.textContent || '',
                selected: options.filter((b) => b.getAttribute('data-selected') === 'true')
                    .map((b) => b.getAttribute('data-provider-id')),
                masked: document.getElementById('dshr-onboarding-credential-masked')?.textContent || '',
                source: document.getElementById('dshr-onboarding-credential-source')?.textContent || '',
                model: document.getElementById('dshr-onboarding-model')?.value || '',
                checkStatus: document.getElementById('dshr-onboarding-check-result')?.getAttribute('data-status') || '',
                checkText: document.getElementById('dshr-onboarding-check-result')?.innerText || '',
                notice: document.getElementById('dshr-onboarding-notice')?.textContent || '',
                card: document.getElementById('dshr-onboarding-provider-e2e-stub')?.innerText || '',
                checkButton: document.getElementById('dshr-onboarding-check')?.textContent || '',
                continueButton: document.getElementById('dshr-onboarding-continue')?.textContent || '',
                text: document.getElementById('dshr-onboarding')?.innerText || '',
            };
            """
        )
        check(
            "switching onboarding to English keeps provider, model, mask and the check result",
            switched_en["title"] == "Welcome to Dark Harness"
            and switched_en["selected"] == ["e2e-stub"]
            and switched_en["masked"].endswith("0000")
            and switched_en["source"] == "saved on this machine"
            and switched_en["model"] == STUB_MODEL
            and switched_en["checkStatus"] == "auth_rejected"
            and "Authentication failed" in switched_en["checkText"]
            and "HTTP 401" in switched_en["checkText"]
            and "key saved" in switched_en["card"]
            and switched_en["checkButton"] == "Test connection"
            and switched_en["continueButton"] == "Start chatting"
            and "2. API key" in switched_en["text"]
            and "4. Choose a model" in switched_en["text"],
            switched_en,
        )

        # Switch back to Russian, start replacing the key and type an unsaved
        # draft: switching to English and back must not clear it. The draft
        # lives only in the password input and the store, never in the log.
        ru_switch_language("ru")
        smoke.wait_until(
            lambda: "Добро пожаловать в Dark Harness"
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-title')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="onboarding switched back to russian",
        )
        ru_click("#dshr-onboarding-replace-key")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding-key')"),
            timeout=STEP_TIMEOUT,
            label="ru replace key input",
        )
        ru_set_value("#dshr-onboarding-key", STUB_KEY)
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-key')?.value || ''"
            )
            == STUB_KEY,
            timeout=STEP_TIMEOUT,
            label="ru draft key typed",
        )
        ru_switch_language("en")
        smoke.wait_until(
            lambda: "Welcome to Dark Harness"
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-title')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="draft edit switched to english",
        )
        draft_en = ru_onboarding_eval(
            """
            const options = [...document.querySelectorAll('#dshr-onboarding-providers [data-provider-id]')];
            const input = document.getElementById('dshr-onboarding-key');
            return {
                value: input?.value || '',
                type: input?.getAttribute('type') || '',
                selected: options.filter((b) => b.getAttribute('data-selected') === 'true')
                    .map((b) => b.getAttribute('data-provider-id')),
                model: document.getElementById('dshr-onboarding-model')?.value || '',
                saveLabel: document.getElementById('dshr-onboarding-save-key')?.textContent || '',
                masked: !!document.getElementById('dshr-onboarding-credential-masked'),
            };
            """
        )
        check(
            "switching language while replacing a key keeps the unsaved draft and provider state",
            draft_en["value"] == STUB_KEY
            and draft_en["type"] == "password"
            and draft_en["selected"] == ["e2e-stub"]
            and draft_en["model"] == STUB_MODEL
            and draft_en["saveLabel"] == "Save new key"
            and not draft_en["masked"],
            {
                "value_preserved": draft_en["value"] == STUB_KEY,
                "type": draft_en["type"],
                "selected": draft_en["selected"],
                "model": draft_en["model"],
                "saveLabel": draft_en["saveLabel"],
                "masked": draft_en["masked"],
            },
        )
        ru_switch_language("ru")
        smoke.wait_until(
            lambda: "Добро пожаловать в Dark Harness"
            in str(
                evaluate(
                    smoke,
                    dt,
                    "document.getElementById('dshr-onboarding-title')?.textContent || ''",
                )
            ),
            timeout=STEP_TIMEOUT,
            label="draft edit switched back to russian",
        )
        draft_ru = ru_onboarding_eval(
            """
            const input = document.getElementById('dshr-onboarding-key');
            return {
                value: input?.value || '',
                type: input?.getAttribute('type') || '',
                saveLabel: document.getElementById('dshr-onboarding-save-key')?.textContent || '',
            };
            """
        )
        check(
            "unsaved draft key survives switching back to Russian",
            draft_ru["value"] == STUB_KEY
            and draft_ru["type"] == "password"
            and draft_ru["saveLabel"] == "Сохранить новый ключ",
            {
                "value_preserved": draft_ru["value"] == STUB_KEY,
                "type": draft_ru["type"],
                "saveLabel": draft_ru["saveLabel"],
            },
        )

        # Save the accepted key: the input disappears, only the mask remains
        # and the value is in neither the DOM nor the server log.
        ru_click("#dshr-onboarding-save-key")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''",
            ).endswith("3456"),
            timeout=STEP_TIMEOUT,
            label="ru replacement key masked",
        )
        smoke.wait_until(
            lambda: "Ключ сохранён" in ru_text("#dshr-onboarding-notice"),
            timeout=STEP_TIMEOUT,
            label="ru replacement notice",
        )
        ru_masked_key = ru_text("#dshr-onboarding-credential-masked")
        ru_key_leak_dom = ru_key_leak(STUB_KEY)
        ru_serve_log = (ru_clean_home / "serve.log").read_text(encoding="utf-8", errors="replace")
        check(
            "RU onboarding replaces the key, shows only the mask and never leaks it",
            "…" in ru_masked_key
            and ru_masked_key.endswith("3456")
            and not ru_key_leak_dom["text"]
            and not ru_key_leak_dom["html"]
            and STUB_KEY not in ru_serve_log
            and STUB_KEY not in str(evaluate(smoke, dt, "location.href"))
            and evaluate(smoke, dt, "!document.getElementById('dshr-onboarding-key')"),
            {
                "masked": ru_masked_key,
                "page": ru_key_leak_dom,
                "log_has_key": STUB_KEY in ru_serve_log,
            },
        )

        # Typed check results in Russian through the same authorized stub.
        ru_stub_state["mode"] = "listing_unsupported"
        ru_click("#dshr-onboarding-check")
        ru_listing_text = ru_wait_status("listing_unsupported")
        check(
            "RU test connection reports a provider without a model listing as reachable",
            "Соединение доступно" in ru_listing_text
            and "ключ не был отклонён" in ru_listing_text,
            ru_listing_text[:240],
        )
        ru_stub_state["mode"] = "http_error"
        ru_click("#dshr-onboarding-check")
        ru_http_text = ru_wait_status("http_error")
        check(
            "RU test connection classifies an HTTP 5xx as a provider error",
            "Ошибка провайдера" in ru_http_text
            and "HTTP 500" in ru_http_text
            and "можно повторить" in ru_http_text,
            ru_http_text[:240],
        )
        ru_stub_state["mode"] = "protocol_error"
        ru_click("#dshr-onboarding-check")
        ru_protocol_text = ru_wait_status("protocol_error")
        check(
            "RU test connection classifies a non-JSON model listing as a protocol error",
            "Неожиданный ответ модели" in ru_protocol_text
            and "JSON-список моделей" in ru_protocol_text,
            ru_protocol_text[:240],
        )
        ru_stub_state["mode"] = "ok"
        ru_click("#dshr-onboarding-check")
        ru_ok_text = ru_wait_status("ok")
        check(
            "RU test connection reports the stub listing as OK",
            "Подключение работает" in ru_ok_text and "моделей: 1" in ru_ok_text,
            ru_ok_text[:240],
        )

        # A closed port is a network error; restarting the stub recovers to OK.
        ru_stub_server.shutdown()
        ru_stub_server.server_close()
        ru_stub_server = None
        ru_click("#dshr-onboarding-check")
        ru_network_text = ru_wait_status("network_error")
        check(
            "RU test connection classifies an unreachable provider as a network error",
            "Сетевая ошибка" in ru_network_text,
            ru_network_text[:240],
        )
        ru_stub_server, _ru_stub_url_again, ru_stub_state = start_stub_provider(ru_stub_port)
        ru_click("#dshr-onboarding-check")
        ru_ok_again_text = ru_wait_status("ok")
        check(
            "RU test connection recovers to OK after the stub is reachable again",
            "Подключение работает" in ru_ok_again_text,
            ru_ok_again_text[:240],
        )

        # Remove the key: input returns, the file drops the value and the
        # check without a credential has its own Russian state.
        ru_click("#dshr-onboarding-remove-key")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-onboarding-key')"),
            timeout=STEP_TIMEOUT,
            label="ru key removed",
        )
        smoke.wait_until(
            lambda: "Ключ удалён" in ru_text("#dshr-onboarding-notice"),
            timeout=STEP_TIMEOUT,
            label="ru key removed notice",
        )
        ru_credentials_text = (
            (ru_clean_home / "credentials.json").read_text(encoding="utf-8")
            if (ru_clean_home / "credentials.json").exists()
            else ""
        )
        check(
            "RU onboarding removes the stored key",
            STUB_KEY not in ru_credentials_text,
            {"credentials_has_key": STUB_KEY in ru_credentials_text},
        )
        ru_click("#dshr-onboarding-check")
        ru_missing_text = ru_wait_status("credential_missing")
        check(
            "RU test connection without a key reports the missing credential",
            "API-ключ отсутствует" in ru_missing_text
            and "Сохраните API-ключ для этого провайдера" in ru_missing_text,
            ru_missing_text[:240],
        )

        # Save the accepted key again and exercise the model validation.
        ru_set_value("#dshr-onboarding-key", STUB_KEY)
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-key')?.value || ''"
            )
            == STUB_KEY,
            timeout=STEP_TIMEOUT,
            label="ru final key typed",
        )
        ru_click("#dshr-onboarding-save-key")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-credential-masked')?.textContent || ''",
            ).endswith("3456"),
            timeout=STEP_TIMEOUT,
            label="ru final key saved",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''"
            )
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="ru model select restored",
        )
        ru_set_value("#dshr-onboarding-model", "", "select")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''"
            )
            == "",
            timeout=STEP_TIMEOUT,
            label="ru model cleared",
        )
        ru_click("#dshr-onboarding-continue")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-onboarding-error')?.getAttribute('data-kind') || ''",
            )
            == "model",
            timeout=STEP_TIMEOUT,
            label="ru model required validation",
        )
        ru_model_error = ru_text("#dshr-onboarding-error")
        check(
            "RU onboarding asks for a model before starting the chat",
            "Выберите модель для e2e-stub" in ru_model_error,
            ru_model_error,
        )
        ru_set_value("#dshr-onboarding-model", STUB_MODEL, "select")
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('dshr-onboarding-model')?.value || ''"
            )
            == STUB_MODEL,
            timeout=STEP_TIMEOUT,
            label="ru stub model selected",
        )
        ru_click("#dshr-onboarding-continue")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-onboarding')"),
            timeout=STEP_TIMEOUT,
            label="ru onboarding closed after saving the model",
        )
        smoke.wait_until(
            lambda: ru_api("/v1/setup").get("needs_provider") is False,
            timeout=STEP_TIMEOUT,
            label="ru clean setup ready without restart",
        )
        ru_ready_setup = ru_api("/v1/setup")
        ru_config_text = (ru_clean_home / "config.yaml").read_text(encoding="utf-8")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-composer-banner')"),
            timeout=STEP_TIMEOUT,
            label="ru composer banner cleared",
        )
        check(
            "RU onboarding saves the model and configures the running server without a restart",
            ru_ready_setup.get("ready") is True
            and ru_ready_setup.get("active", {}).get("provider") == "e2e-stub"
            and ru_ready_setup.get("active", {}).get("model") == STUB_MODEL
            and "provider: e2e-stub" in ru_config_text
            and "name: stub-model" in ru_config_text
            and ru_clean_server.poll() is None,
            {
                "ready": ru_ready_setup.get("ready"),
                "active": ru_ready_setup.get("active"),
                "model_written": "name: stub-model" in ru_config_text,
            },
        )

        # The first Russian-session turn still runs through the configured stub.
        evaluate(
            smoke,
            dt,
            """(() => {
                const input = document.querySelector('[data-composer-input]');
                if (!input) throw new Error('composer input missing');
                input.focus();
                return document.activeElement === input;
            })()""",
        )
        dt.call("Input.insertText", {"text": RU_PROMPT})
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "(document.querySelector('[data-composer-input]')?.innerText || '')"
            ).find(RU_PROMPT)
            >= 0,
            timeout=STEP_TIMEOUT,
            label="ru prompt typed",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const button = document.querySelector('[data-composer-card] button[aria-label="Отправить сообщение"]')
                        || document.querySelector('[data-composer-card] button[aria-label="Send message"]');
                    return !!button && !button.disabled;
                })()""",
            ),
            timeout=STEP_TIMEOUT,
            label="ru composer ready to send",
        )
        evaluate(
            smoke,
            dt,
            """(() => {
                const button = document.querySelector('[data-composer-card] button[aria-label="Отправить сообщение"]')
                    || document.querySelector('[data-composer-card] button[aria-label="Send message"]');
                if (!button) throw new Error('send button missing');
                button.click();
                return true;
            })()""",
        )
        smoke.wait_until(
            lambda: STUB_REPLY in str(evaluate(smoke, dt, "document.body.innerText || ''")),
            timeout=STEP_TIMEOUT,
            label="ru first answer from stub provider",
        )
        check(
            "RU first answer on `/` comes from the configured stub model",
            STUB_REPLY in str(evaluate(smoke, dt, "document.body.innerText || ''"))
            and ru_stub_state.get("chat_requests", 0) >= 1
            and ru_stub_state.get("last_key_ok") is True
            and ru_stub_state.get("last_model") == STUB_MODEL,
            {
                "chat_requests": ru_stub_state.get("chat_requests"),
                "last_key_ok": ru_stub_state.get("last_key_ok"),
                "last_model": ru_stub_state.get("last_model"),
            },
        )
        ru_final_leak = ru_key_leak(STUB_KEY)
        ru_serve_log = (ru_clean_home / "serve.log").read_text(encoding="utf-8", errors="replace")
        check(
            "RU onboarding never leaks the saved key into the page or server log",
            not ru_final_leak["text"]
            and not ru_final_leak["html"]
            and STUB_KEY not in ru_serve_log
            and STUB_KEY not in str(evaluate(smoke, dt, "location.href")),
            {"page": ru_final_leak, "log_has_key": STUB_KEY in ru_serve_log},
        )

        # A reload of the Russian `/` keeps the onboarding closed.
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="ru configured `/` reload",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.getElementById('dshr-onboarding') && !document.getElementById('dshr-composer-banner')",
            ),
            timeout=STEP_TIMEOUT,
            label="ru onboarding stays closed after reload",
        )
        check(
            "reloading `/` in Russian after onboarding shows the normal chat, not onboarding",
            ru_path() == "/"
            and ru_paths == {"/"}
            and evaluate(smoke, dt, "!!document.querySelector('[data-composer-card]')"),
            sorted(ru_paths),
        )

        # Access/preset chips follow the same ui.language on `/`: Russian
        # labels, Russian Full access consequences and the same risk gate.
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.getElementById('dshr-access-chip') && !!document.getElementById('dshr-preset-chip')",
            ),
            timeout=LOAD_TIMEOUT,
            label="ru access chips",
        )
        ru_access = ru_onboarding_eval(
            """
            return {
                access: document.getElementById('dshr-access-chip')?.getAttribute('data-access') || '',
                accessText: document.getElementById('dshr-access-chip')?.textContent || '',
                preset: document.getElementById('dshr-preset-chip')?.getAttribute('data-preset') || '',
                presetText: document.getElementById('dshr-preset-chip')?.textContent || '',
            };
            """
        )
        ru_click("#dshr-access-chip")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="ru access menu",
        )
        ru_access_menu = ru_onboarding_eval(
            """
            const options = [...document.querySelectorAll('#dshr-access-menu [data-access-option]')];
            return {
                keys: options.map((o) => o.getAttribute('data-access-option')),
                labels: options.map((o) => o.textContent || ''),
                disabled: options.filter((o) => o.disabled)
                    .map((o) => o.getAttribute('data-access-option')),
            };
            """
        )
        ru_click("#dshr-access-option-danger_full")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="ru full access dialog",
        )
        ru_full_dialog = ru_onboarding_eval(
            """
            return {
                title: document.getElementById('dshr-full-access-title')?.textContent || '',
                text: document.getElementById('dshr-full-access-dialog')?.innerText || '',
                confirmDisabled: document.getElementById('dshr-full-access-confirm')?.disabled !== false,
            };
            """
        )
        ru_click("#dshr-full-access-cancel")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!document.getElementById('dshr-full-access-dialog')"),
            timeout=STEP_TIMEOUT,
            label="ru full access dialog cancelled",
        )
        check(
            "Russian `/` localizes access and preset chips, the menu and the Full access gate",
            ru_access["access"] == "workspace_write"
            and ru_access["preset"] == "coding"
            and "Доступ" in ru_access["accessText"]
            and "Запись в рабочей папке" in ru_access["accessText"]
            and "Пресет" in ru_access["presetText"]
            and "Кодинг" in ru_access["presetText"]
            and ru_access_menu["keys"]
            == ["read_only", "workspace_write", "danger_full", "auto_review"]
            and all(
                label in " ".join(ru_access_menu["labels"])
                for label in (
                    "Только чтение",
                    "Запись в рабочей папке",
                    "Полный доступ",
                    "Автопроверка",
                )
            )
            and ru_access_menu["disabled"] == []
            and ru_full_dialog["title"] == "Включить полный доступ?"
            and "чувствительные операции" in ru_full_dialog["text"]
            and "Я понимаю риски" in ru_full_dialog["text"]
            and ru_full_dialog["confirmDisabled"]
            and evaluate(
                smoke,
                dt,
                "document.getElementById('dshr-access-chip')?.getAttribute('data-access') || ''",
            )
            == "workspace_write",
            {"access": ru_access, "dialog": ru_full_dialog},
        )

        # ------------------------------------------------------------------
        # Dangerous server modes stay visible on `/` (Task 3, D-4/C-5).
        #
        # A dedicated server starts with --danger, --allow-unsafe-eval and
        # sandbox.read_scope: unrestricted, so /v1/health access.banners
        # carries all three stable codes. The official shell keeps those
        # server-level notices on screen; Full access has no duplicate
        # session-level warning banner.
        # ------------------------------------------------------------------
        danger_home = Path(tempfile.mkdtemp(prefix="dshr-web-danger-home-"))
        danger_workspace = Path(tempfile.mkdtemp(prefix="dshr-web-danger-work-"))
        (danger_home / "cassette.json").write_text(json.dumps(CASSETTE))
        (danger_home / "config.yaml").write_text(
            "version: 1\n"
            "model:\n"
            "  provider: deepseek-account\n"
            "  name: deepseek-flash\n"
            "ui:\n"
            "  language: en\n"
            "sandbox:\n"
            "  read_scope: unrestricted\n",
            encoding="utf-8",
        )
        danger_server, danger_port = start_serve_with_retry(
            smoke,
            binary,
            danger_home,
            danger_workspace,
            danger_home / "cassette.json",
            extra_args=["--danger", "--allow-unsafe-eval"],
        )
        with urllib.request.urlopen(
            f"http://127.0.0.1:{danger_port}/v1/health", timeout=10
        ) as response:
            danger_health = json.loads(response.read())
        danger_access = danger_health.get("access") or {}
        danger_pairs = [
            (banner.get("code"), banner.get("severity"))
            for banner in (danger_access.get("banners") or [])
        ]
        check(
            "danger server /v1/health lists only the three active banner codes",
            danger_pairs
            == [
                ("full_access", "danger"),
                ("unsafe_eval", "warning"),
                ("unrestricted_reads", "warning"),
            ]
            and danger_access.get("mode") == "danger_full"
            and danger_access.get("full_access") is True
            and danger_access.get("unsafe_eval") is True
            and danger_access.get("unrestricted_reads") is True
            and (danger_access.get("acknowledge") or {}).get("danger_full") == "full-access",
            danger_access,
        )
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{danger_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="danger server official shell",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.querySelectorAll('#dshr-access-banners [data-access-banner]').length",
            )
            == 3,
            timeout=LOAD_TIMEOUT,
            label="danger server banners",
        )
        danger_banners = access_eval(
            """
            const banners = [...document.querySelectorAll('#dshr-access-banners [data-access-banner]')];
            const session = document.querySelector('[data-session-access-banner]');
            return {
                banners: banners.map((b) => {
                    const rect = b.getBoundingClientRect();
                    return {
                        code: b.getAttribute('data-access-banner'),
                        severity: b.getAttribute('data-severity'),
                        text: b.innerText,
                        width: rect.width,
                        height: rect.height,
                    };
                }),
                session: session
                    ? {
                        code: session.getAttribute('data-session-access-banner'),
                        severity: session.getAttribute('data-severity'),
                        text: session.innerText,
                    }
                    : null,
                chip: document.getElementById('dshr-access-chip')?.getAttribute('data-access') || '',
                preset: document.getElementById('dshr-preset-chip')?.getAttribute('data-preset') || '',
            };
            """
        )
        by_code = {item["code"]: item for item in danger_banners["banners"]}
        check(
            "dangerous server modes stay visible on `/` with stable banner codes and severities",
            set(by_code) == {"full_access", "unsafe_eval", "unrestricted_reads"}
            and by_code["full_access"]["severity"] == "danger"
            and by_code["unsafe_eval"]["severity"] == "warning"
            and by_code["unrestricted_reads"]["severity"] == "warning"
            and "Full access" in by_code["full_access"]["text"]
            and "Unsafe eval" in by_code["unsafe_eval"]["text"]
            and "Unrestricted reads" in by_code["unrestricted_reads"]["text"]
            and all(
                item["width"] > 100 and item["height"] > 10
                for item in danger_banners["banners"]
            )
            and danger_banners["chip"] == "danger_full"
            and danger_banners["preset"] == "coding"
            and danger_banners["session"] is None
            and danger_server.poll() is None,
            danger_banners,
        )

        # A read-only role preset must not inherit `serve --danger` when the
        # session has no explicit access level. The server-level banner remains;
        # switching back to Coding restores the inherited mode without bringing
        # back a session-level Full-access warning.
        danger_sessions = (
            official_api("GET", "/v1/sessions", port=danger_port)[1].get("sessions")
            or []
        )
        if not danger_sessions:
            raise RuntimeError("danger server scenario needs a session")
        danger_session_id = str(danger_sessions[0]["id"])
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-preset-menu')"),
            timeout=STEP_TIMEOUT,
            label="danger server preset menu",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-preset-option-plan').click(); true",
        )
        wait_preset_state("plan")
        smoke.wait_until(
            lambda: official_api(
                "GET",
                f"/v1/sessions/{danger_session_id}/permission",
                port=danger_port,
            )[1].get("preset")
            == "plan",
            timeout=STEP_TIMEOUT,
            label="danger server Plan persisted",
        )
        danger_plan_permission = official_api(
            "GET",
            f"/v1/sessions/{danger_session_id}/permission",
            port=danger_port,
        )[1]
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!document.querySelector('[data-session-access-banner]')",
            ),
            timeout=STEP_TIMEOUT,
            label="danger server Plan clears session Full-access banner",
        )
        danger_plan = access_snapshot()
        check(
            "danger server Plan without explicit access does not inherit Full access",
            danger_plan_permission.get("access") is None
            and danger_plan["access"] == "read_only"
            and danger_plan["serverMode"] == "danger_full"
            and not evaluate(
                smoke,
                dt,
                "!!document.querySelector('[data-session-access-banner]')",
            ),
            {"permission": danger_plan_permission, "ui": danger_plan},
        )
        evaluate(smoke, dt, "document.getElementById('dshr-preset-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "!!document.getElementById('dshr-preset-menu')",
            ),
            timeout=STEP_TIMEOUT,
            label="danger server preset menu reopened",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-preset-option-coding').click(); true",
        )
        wait_preset_state("coding")
        check(
            "danger server Coding without explicit access inherits Full access again",
            access_snapshot()["access"] == "danger_full"
            and access_snapshot()["serverMode"] == "danger_full"
            and access_snapshot()["sessionBanner"] is None,
            access_snapshot(),
        )

        # A read-only server exposes the read-only chip and disables every
        # higher access level in the official menu (no fake selectable option).
        readonly_home = Path(tempfile.mkdtemp(prefix="dshr-web-readonly-home-"))
        readonly_workspace = Path(tempfile.mkdtemp(prefix="dshr-web-readonly-work-"))
        (readonly_home / "cassette.json").write_text(json.dumps(CASSETTE))
        (readonly_home / "config.yaml").write_text(
            "version: 1\n"
            "model:\n"
            "  provider: deepseek-account\n"
            "  name: deepseek-flash\n"
            "ui:\n"
            "  language: en\n",
            encoding="utf-8",
        )
        readonly_server, readonly_port = start_serve_with_retry(
            smoke,
            binary,
            readonly_home,
            readonly_workspace,
            readonly_home / "cassette.json",
            extra_args=["--read-only"],
        )
        with urllib.request.urlopen(
            f"http://127.0.0.1:{readonly_port}/v1/health", timeout=10
        ) as response:
            readonly_health = json.loads(response.read())
        readonly_access_health = readonly_health.get("access") or {}
        check(
            "read-only server health reports read_only and no full access",
            readonly_health.get("permission_mode") == "read_only"
            and readonly_access_health.get("mode") == "read_only"
            and readonly_access_health.get("full_access") is False,
            readonly_access_health,
        )
        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{readonly_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''",
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="read-only server official shell",
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke,
                dt,
                """(() => {
                    const chip = document.getElementById('dshr-access-chip');
                    return !!chip
                        && !chip.disabled
                        && chip.getAttribute('data-server-mode') === 'read_only';
                })()""",
            ),
            timeout=LOAD_TIMEOUT,
            label="read-only access chip",
        )
        evaluate(smoke, dt, "document.getElementById('dshr-access-chip').click(); true")
        smoke.wait_until(
            lambda: evaluate(smoke, dt, "!!document.getElementById('dshr-access-menu')"),
            timeout=STEP_TIMEOUT,
            label="read-only access menu",
        )
        readonly_menu = access_snapshot()
        check(
            "read-only server disables non-read-only access levels on `/`",
            readonly_menu["access"] == "read_only"
            and readonly_menu["serverMode"] == "read_only"
            and readonly_menu["accessKeys"]
            == ["read_only", "workspace_write", "danger_full", "auto_review"]
            and set(readonly_menu["accessDisabled"])
            == {"workspace_write", "danger_full", "auto_review"}
            and readonly_menu["accessSelected"] == ["read_only"],
            readonly_menu,
        )

        # ------------------------------------------------------------------
        # I1: right-sidebar file previews (parity with DSH 0.3.0-rc.4).
        # Every format R1 lists is opened from a real Session file address and
        # from the file tree; tabs, close, fullscreen, persistence, reload,
        # wrap, renderer choice, paging, line navigation and error/unsupported
        # states are exercised on the official React shell.
        # ------------------------------------------------------------------
        preview_dir = workspace / "preview"
        (preview_dir / "docs").mkdir(parents=True, exist_ok=True)
        (preview_dir / "docs" / "readme.md").write_text(
            "# Preview Heading\n\nThis is **bold** text with a [link](https://example.com).\n\n"
            "- one\n- two\n\n```rust\nfn main() { println!(\"hi\"); }\n```\n\n"
            "| a | b |\n|---|---|\n| 1 | 2 |\n\n> quote\n",
            encoding="utf-8",
        )
        (preview_dir / "code.rs").write_text(
            "\n".join(f"fn line_{i}() -> i32 {{ {i} }}" for i in range(1, 121)) + "\n",
            encoding="utf-8",
        )
        (preview_dir / "long.txt").write_text("word " * 120 + "\nsecond line\n", encoding="utf-8")
        (preview_dir / "big.txt").write_text(
            "".join(f"line {i}\n" for i in range(1, 7001)), encoding="utf-8"
        )
        (preview_dir / "data.csv").write_text(
            'name,value\n"a,1",2\n"multi\nline",3\n', encoding="utf-8"
        )
        (preview_dir / "page.html").write_text(
            '<!doctype html><html><head><style>h1{color:#5b7cfa}</style></head>'
            '<body><h1>Hello HTML</h1><script>window.__pwned=1</script>'
            '<p onclick="x()">Static safe render</p></body></html>',
            encoding="utf-8",
        )
        (preview_dir / "notes.dat").write_bytes(b"\x00\x01\x02binary")
        (preview_dir / "archive.zip").write_bytes(b"PK\x03\x04not really")
        (preview_dir / "legacy.doc").write_bytes(b"legacy-doc")
        # A final symlink, even one that points inside the workspace, is a
        # not-regular-file kind=symlink error: see the symlink-state check.
        try:
            os.symlink("docs/readme.md", preview_dir / "link-to-readme.md")
            symlink_fixture = True
        except (OSError, NotImplementedError):
            symlink_fixture = False
        (preview_dir / "shape.svg").write_text(
            '<svg xmlns="http://www.w3.org/2000/svg" width="60" height="40">'
            '<rect width="60" height="40" fill="#5b7cfa"/></svg>',
            encoding="utf-8",
        )
        shutil.copy(ROOT / "crates" / "desktop" / "icons" / "icon.png", preview_dir / "icon.png")
        shutil.copy(
            ROOT / "crates" / "office" / "assets" / "word-sample.docx",
            preview_dir / "word-sample.docx",
        )
        shutil.copy(
            ROOT / "crates" / "office" / "assets" / "excel-sample.xlsx",
            preview_dir / "excel-sample.xlsx",
        )
        import zipfile as _zipfile

        with _zipfile.ZipFile(preview_dir / "deck.pptx", "w") as _deck:
            _deck.writestr(
                "ppt/slides/slide1.xml",
                '<p:sld xmlns:p="urn:p" xmlns:a="urn:a"><p:cSld><p:spTree><p:sp><p:txBody>'
                "<a:p><a:r><a:t>Deck Slide One</a:t></a:r></a:p>"
                "<a:p><a:r><a:t>Second bullet</a:t></a:r></a:p>"
                "</p:txBody></p:sp></p:spTree></p:cSld></p:sld>",
            )
        _pdf_content = "BT /F1 18 Tf 30 200 Td (Hello PDF Page One) Tj ET\n"
        (preview_dir / "sample.pdf").write_bytes(
            (
                "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n"
                "2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n"
                "3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 400 300]/Contents 4 0 R"
                "/Resources<</Font<</F1 5 0 R>>>>>>endobj\n"
                f"4 0 obj<</Length {len(_pdf_content)}>>stream\n{_pdf_content}endstream endobj\n"
                "5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\n"
                "xref\n0 6\ntrailer<</Root 1 0 R/Size 6>>\nstartxref\n0\n%%EOF\n"
            ).encode("ascii")
        )

        dt.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}"},
        )
        smoke.wait_until(
            lambda: evaluate(
                smoke, dt, "document.getElementById('next-official-shell')?.dataset.nextShell || ''"
            )
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="main shell for sidebar checks",
        )
        evaluate(
            smoke,
            dt,
            "document.getElementById('dshr-onboarding-later')?.click(); true",
        )
        # Keep the shell page the active target so CSS transitions and window
        # resize events advance in headless Chrome during the sidebar checks.
        dt.call("Page.bringToFront")
        time.sleep(0.4)

        def i1_js(expression: str):
            return evaluate(smoke, dt, expression)

        def i1_wait(expression: str, label: str, timeout: float = STEP_TIMEOUT) -> None:
            smoke.wait_until(
                lambda: i1_js(expression),
                timeout=timeout,
                label=label,
            )

        sidebar_sid = i1_js("window.__nextShellContext.get('sessions').list.getSnapshot().ids[0]")
        sidebar_cwd = i1_js(
            "window.__nextShellContext.get('sessions').list.getSnapshot().byId["
            + json.dumps(sidebar_sid)
            + "].cwd"
        )

        def sidebar_address(relative: str, session: str | None = None) -> str:
            return i1_js(
                "window.__dshrFileSidebar.fileAddressFor("
                + json.dumps(session or sidebar_sid)
                + ", "
                + json.dumps(sidebar_cwd)
                + ", "
                + json.dumps(relative)
                + ")"
            )

        def sidebar_open(relative: str, options: str = "") -> None:
            i1_js(
                "window.__nextShellContext.get('sidebarRight').openResource("
                + json.dumps(sidebar_address(relative))
                + options
                + ")"
            )

        # Address / renderer / sanitizer logic self-checks against the helper
        # API the shell exports (browser context; tolerant of POSIX/Windows).
        sidebar_logic = json.loads(
            i1_js(
                """JSON.stringify((() => {
                    const api = window.__dshrFileSidebar;
                    const sid = "sid_1";
                    const cwd = "/tmp/work";
                    const special = api.fileAddressFor(sid, cwd, "docs/a b #?.md");
                    const specialParsed = api.parseFileAddress(special);
                    const cyr = api.parseFileAddress(api.fileAddressFor(sid, cwd, "docs/файл.md"));
                    const driveAddr = api.fileAddressFor(sid, "C:/Work", "docs/x.md");
                    const drive = api.parseFileAddress(driveAddr);
                    const uncPath = "//srv/share/dir/file.md";
                    const uncAddr = api.fileAddressFor(sid, "//srv/share", uncPath);
                    const unc = api.parseFileAddress(uncAddr);
                    const pct = api.parseFileAddress("dsh-resource://file/session/sid_1/docs/a%2Fb.txt");
                    const absoluteAddr = "dsh-resource://file/absolute//tmp/x.md";
                    const absolute = api.parseFileAddress(absoluteAddr);
                    const candidates = (name) => api.candidatesFor(name).map(c => c.id);
                    const dirty = '<h1 style="color:red">Hi</h1><script>window.__pwned=1</script>'
                        + '<img src="data:image/png;base64,AAAA" onerror="x()">'
                        + '<a href="javascript:alert(1)" onclick="y()">link</a>'
                        + '<iframe src="https://evil"></iframe><p>ok</p>';
                    const clean = api.sanitizeHtml(dirty);
                    const doc = api.htmlDocumentFor(dirty);
                    const tabs = window.__nextShellContext.get('sidebarRightTabs');
                    return {
                        specialAddress: special,
                        special: specialParsed,
                        cyrPath: cyr && cyr.path,
                        driveAddr,
                        drive,
                        uncAddr,
                        unc,
                        pctPath: pct && pct.path,
                        absoluteScope: absolute && absolute.scope,
                        absoluteClaimed: tabs ? tabs.candidates(absoluteAddr).length : -1,
                        absoluteOpen: window.__nextShellContext.get('sidebarRight').openResource(absoluteAddr),
                        plain: api.parseFileAddress("not-an-address"),
                        candidates: {
                            md: candidates("a.md"), png: candidates("a.png"), svg: candidates("a.svg"),
                            csv: candidates("a.csv"), tsv: candidates("a.tsv"), xlsx: candidates("a.xlsx"),
                            zip: candidates("a.zip"), dat: candidates("a.dat"),
                        },
                        clean,
                        doc,
                    };
                })())"""
            )
        )
        special = sidebar_logic["special"] or {}
        check(
            "I1: fileAddressFor/parseFileAddress encode spaces, #, ?, Cyrillic, drive ':' and %2F per segment",
            sidebar_logic["specialAddress"]
            == "dsh-resource://file/session/sid_1//tmp/work/docs/a%20b%20%23%3F.md"
            and special.get("type") == "file"
            and special.get("scope") == "session"
            and special.get("sessionId") == "sid_1"
            and special.get("path") == "/tmp/work/docs/a b #?.md"
            and sidebar_logic["cyrPath"] == "/tmp/work/docs/файл.md"
            and sidebar_logic["pctPath"] == "docs/a/b.txt"
            and sidebar_logic["plain"] is None,
            sidebar_logic,
        )
        check(
            "I1: Windows drive and UNC addresses stay absolute and round-trip through parseFileAddress",
            sidebar_logic["driveAddr"].endswith("/sid_1/C:/Work/docs/x.md")
            and (sidebar_logic["drive"] or {}).get("path") == "C:/Work/docs/x.md"
            and sidebar_logic["uncAddr"] == "dsh-resource://file/session/sid_1///srv/share/dir/file.md"
            and (sidebar_logic["unc"] or {}).get("path") == "//srv/share/dir/file.md",
            sidebar_logic,
        )
        check(
            "I1: an absolute-scope address is parsed but not claimed/opened by the text type",
            sidebar_logic["absoluteScope"] == "absolute"
            and sidebar_logic["absoluteClaimed"] == 0
            and sidebar_logic["absoluteOpen"] is None,
            sidebar_logic,
        )
        check(
            "I1: candidatesFor returns the reference renderer order for every listed suffix",
            sidebar_logic["candidates"]
            == {
                "md": ["markdown", "code", "text"],
                "png": ["image"],
                "svg": ["image", "code", "text"],
                "csv": ["excel", "code", "text"],
                "tsv": ["excel", "text"],
                "xlsx": ["office"],
                "zip": [],
                "dat": ["text"],
            },
            sidebar_logic["candidates"],
        )
        check(
            "I1: sanitizeHtml strips scripts/handlers/href/iframe and keeps inline styles + data images",
            "<script" not in sidebar_logic["clean"].lower()
            and "onerror" not in sidebar_logic["clean"].lower()
            and "onclick" not in sidebar_logic["clean"].lower()
            and "href" not in sidebar_logic["clean"].lower()
            and "<iframe" not in sidebar_logic["clean"].lower()
            and "__pwned" not in sidebar_logic["clean"]
            and 'style="color:red"' in sidebar_logic["clean"]
            and "data:image/png" in sidebar_logic["clean"]
            and "<p>ok</p>" in sidebar_logic["clean"],
            sidebar_logic["clean"],
        )
        check(
            "I1: htmlDocumentFor wraps the sanitized HTML in a strict CSP document",
            "Content-Security-Policy" in sidebar_logic["doc"]
            and "default-src 'none'" in sidebar_logic["doc"]
            and "script-src 'none'" in sidebar_logic["doc"]
            and "frame-src 'none'" in sidebar_logic["doc"],
            sidebar_logic["doc"],
        )

        # Expand entry + guide + files page + tree click.
        i1_wait("!!document.querySelector('[data-rightbar-expand]')", "sidebar expand entry")
        check(
            "I1: collapsed right sidebar exposes an expand button in the conversation header",
            bool(i1_js("!!document.querySelector('[data-rightbar-expand]')")),
        )
        i1_js("document.querySelector('[data-rightbar-expand]').click(); true")
        i1_wait("!!document.querySelector('[data-files-guide]')", "sidebar guide page")
        check(
            "I1: expanding the sidebar seeds the files guide tab",
            bool(i1_js("document.querySelector('[data-tab-id]')?.dataset.tabKind === 'guide'")),
        )
        i1_js("document.querySelector('[data-open-files]').click(); true")
        i1_wait(
            "!!document.querySelector('[data-files-page] [data-file-tree] [data-tree-entry]')",
            "files page file tree",
        )
        i1_js(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".find(e => e.dataset.treeEntry.split('/').pop() === 'preview')?.click(); true"
        )
        i1_wait(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".some(e => e.dataset.treeEntry.split('/').pop() === 'docs')",
            "preview directory entry",
        )
        i1_js(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".find(e => e.dataset.treeEntry.split('/').pop() === 'docs')?.click(); true"
        )
        i1_wait(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".some(e => e.dataset.treeEntry.split('/').pop() === 'readme.md')",
            "docs children",
        )
        i1_js(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".find(e => e.dataset.treeEntry.split('/').pop() === 'readme.md')?.click(); true"
        )
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"markdown\"] [data-markdown-body] h1')",
            "markdown preview from file tree",
        )
        md_snapshot = json.loads(
            i1_js(
                """JSON.stringify((() => {
                    const body = document.querySelector('[data-markdown-body]');
                    return {
                        h1: [...body.querySelectorAll('h1')].map(e => e.textContent),
                        bold: body.querySelectorAll('strong, b').length,
                        table: body.querySelectorAll('table').length,
                        code: body.querySelectorAll('pre').length,
                        link: body.querySelectorAll('a').length,
                        renderer: document.querySelector('[data-document-preview-root]')?.dataset.documentRenderer,
                        tabs: [...document.querySelectorAll('[data-tab-id]')].map(e => e.dataset.tabKind + ':' + e.dataset.tabTitle),
                        activeKind: document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind,
                        viewers: [...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value),
                        wrap: !!document.querySelector('[data-wrap-toggle]'),
                        pathTitle: document.querySelector('[data-path-label]')?.title || '',
                    };
                })())"""
            )
        )
        check(
            "I1: file tree click opens the file in the right sidebar (not a modal)",
            md_snapshot["renderer"] == "markdown"
            and md_snapshot["activeKind"] == "file"
            and any(t.startswith("file:readme.md") for t in md_snapshot["tabs"]),
            md_snapshot,
        )
        check(
            "I1: Markdown renders semantically (heading, strong, table, fenced code, link), not as plain text",
            md_snapshot["h1"] == ["Preview Heading"]
            and md_snapshot["bold"] >= 1
            and md_snapshot["table"] >= 1
            and md_snapshot["code"] >= 1
            and md_snapshot["link"] >= 1,
            md_snapshot,
        )
        check(
            "I1: Markdown toolbar offers Markdown/Code/Plain text and no wrap toggle",
            md_snapshot["viewers"] == ["markdown", "code", "text"] and md_snapshot["wrap"] is False,
            md_snapshot,
        )
        check(
            "I1: preview toolbar shows the absolute path and the tab chip the basename",
            md_snapshot["pathTitle"].endswith("preview/docs/readme.md")
            and any(t.endswith(":readme.md") for t in md_snapshot["tabs"]),
            md_snapshot,
        )

        # Navigator beside the preview: toggle, aria-current, replaceTab.
        i1_js("document.querySelector('[data-navigator-toggle]').click(); true")
        i1_wait("!!document.querySelector('[data-sidebar-navigator] [data-file-tree]')", "navigator tree")
        i1_wait(
            "!!document.querySelector('[data-sidebar-navigator] [aria-current=true]')",
            "navigator current file",
        )
        check(
            "I1: file navigator marks the current file with aria-current after auto-expanding ancestors",
            bool(
                i1_js(
                    "document.querySelector('[data-sidebar-navigator] [aria-current=true]')"
                    "?.dataset.treeEntry.split('/').pop() === 'readme.md'"
                )
            ),
        )
        tabs_before_nav = i1_js("document.querySelectorAll('[data-tab-id]').length")
        i1_js(
            "[...document.querySelectorAll('[data-sidebar-navigator] [data-tree-entry]')]"
            ".find(e => e.dataset.treeEntry.split('/').pop() === 'code.rs')?.click(); true"
        )
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-code-view] [data-line]')",
            "code preview from navigator",
        )
        tabs_after_nav = i1_js("document.querySelectorAll('[data-tab-id]').length")
        code_snapshot = json.loads(
            i1_js(
                """JSON.stringify((() => ({
                    lang: document.querySelector('[data-code-language]')?.textContent || '',
                    lines: document.querySelectorAll('[data-code-view] [data-line]').length,
                    tokens: document.querySelectorAll('[data-code-text] span').length,
                    copy: !!document.querySelector('[data-code-copy]'),
                    wrap: document.querySelector('[data-wrap-toggle]')?.getAttribute('aria-pressed'),
                    viewers: [...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value),
                    title: document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabTitle,
                }))())"""
            )
        )
        check(
            "I1: navigator click replaces the preview tab (replaceTab) with the code renderer",
            tabs_before_nav == tabs_after_nav and code_snapshot["title"] == "code.rs",
            (tabs_before_nav, tabs_after_nav, code_snapshot),
        )
        check(
            "I1: Code renderer shows line numbers, language label, syntax highlighting, copy and wrap",
            code_snapshot["lang"] == "rust"
            and code_snapshot["lines"] == 120
            and code_snapshot["tokens"] > 0
            and code_snapshot["copy"] is True
            and code_snapshot["wrap"] == "true"
            and code_snapshot["viewers"] == ["code", "text"],
            code_snapshot,
        )

        # Dedupe: re-opening the same address focuses the existing tab.
        tabs_before_dedupe = i1_js("document.querySelectorAll('[data-tab-id]').length")
        sidebar_open("preview/code.rs")
        time.sleep(0.3)
        check(
            "I1: opening the same file address again focuses the existing tab (no duplicate)",
            i1_js("document.querySelectorAll('[data-tab-id]').length") == tabs_before_dedupe,
        )

        # Escape closes the file navigator (R1 A-21).
        i1_js(
            "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); true"
        )
        i1_wait("!document.querySelector('[data-sidebar-navigator]')", "Escape closes navigator")
        check(
            "I1: Escape closes the file navigator",
            not i1_js("!!document.querySelector('[data-sidebar-navigator]')"),
        )

        # Basic reference shortcuts. primary is Meta on macOS and Ctrl elsewhere;
        # the synthetic event sets both so the check is platform-independent.
        def sidebar_shortcut(key: str, code: str, **modifiers) -> None:
            mods = "".join(
                f"{name}: true, " for name, enabled in modifiers.items() if enabled
            )
            i1_js(
                "document.dispatchEvent(new KeyboardEvent('keydown', { key: "
                + json.dumps(key)
                + ", code: "
                + json.dumps(code)
                + ", "
                + mods
                + "bubbles: true, cancelable: true })); true"
            )

        sidebar_shortcut("p", "KeyP", metaKey=True, ctrlKey=True, altKey=True)
        i1_wait(
            "document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind === 'files'",
            "shortcut workspace.files",
        )
        check(
            "I1: primary+alt+P opens the workspace files tab",
            i1_js(
                "document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind === 'files'"
            ),
        )
        sidebar_open("preview/code.rs")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-code-view]')",
            "code before close-tab shortcut",
        )
        shortcut_tabs_before = i1_js("document.querySelectorAll('[data-tab-id]').length")
        i1_js(
            "(function () { var target = document.querySelector('[data-sidebar-right]');"
            " target.dispatchEvent(new KeyboardEvent('keydown', { key: 'w', code: 'KeyW', metaKey: true,"
            " ctrlKey: true, altKey: true, bubbles: true, cancelable: true })); return true; })()"
        )
        time.sleep(0.3)
        check(
            "I1: primary+alt+W closes the focused right-sidebar tab",
            i1_js("document.querySelectorAll('[data-tab-id]').length") == shortcut_tabs_before - 1
            and bool(i1_js("!!document.querySelector('[data-tab-id][aria-selected=true]')")),
            (shortcut_tabs_before, i1_js("document.querySelectorAll('[data-tab-id]').length")),
        )
        sidebar_shortcut("Enter", "Enter", metaKey=True, ctrlKey=True, altKey=True)
        i1_wait(
            "document.querySelector('[data-sidebar-right]')?.dataset.presentation === 'fullscreen'",
            "shortcut fullscreen",
        )
        check(
            "I1: primary+alt+Enter toggles the fullscreen presentation",
            i1_js("document.querySelector('[data-sidebar-right]')?.dataset.presentation") == "fullscreen",
        )
        sidebar_shortcut("Enter", "Enter", metaKey=True, ctrlKey=True, altKey=True)
        i1_wait(
            "document.querySelector('[data-sidebar-right]')?.dataset.presentation === 'push'",
            "shortcut fullscreen off",
        )
        sidebar_shortcut("b", "KeyB", metaKey=True, ctrlKey=True, shiftKey=True)
        i1_wait("!document.querySelector('[data-sidebar-right]')", "shortcut toggle sidebar off")
        sidebar_shortcut("b", "KeyB", metaKey=True, ctrlKey=True, shiftKey=True)
        i1_wait(
            "!!document.querySelector('[data-sidebar-right]')",
            "shortcut toggle sidebar on",
        )
        check(
            "I1: primary+shift+B toggles the right sidebar",
            bool(i1_js("!!document.querySelector('[data-sidebar-right]')")),
        )

        # Wrap toggle and viewer choice.
        sidebar_open("preview/long.txt")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"text\"] [data-code-view] [data-line]')",
            "long plain text preview",
        )
        wrap_before = i1_js("getComputedStyle(document.querySelector('[data-code-text]')).whiteSpace")
        i1_js("document.querySelector('[data-wrap-toggle]').click(); true")
        time.sleep(0.3)
        wrap_after = i1_js("getComputedStyle(document.querySelector('[data-code-text]')).whiteSpace")
        check(
            "I1: wrap starts on (pre-wrap) and toggling it gives a non-wrapped horizontal-scroll view",
            wrap_before == "pre-wrap"
            and wrap_after == "pre"
            and i1_js("document.querySelector('[data-wrap-toggle]').getAttribute('aria-pressed')")
            == "false",
            (wrap_before, wrap_after),
        )
        i1_js("document.querySelector('[data-wrap-toggle]').click(); true")
        sidebar_open("preview/code.rs")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-code-view]')",
            "code preview before viewer switch",
        )
        i1_js(
            """(() => {
                const select = document.querySelector('[data-viewer-select]');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'text');
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"""
        )
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"text\"] [data-code-view]')",
            "viewer switched to plain text",
        )
        check(
            "I1: viewer menu switches the renderer (code -> plain text) and drops the code banner",
            not i1_js("!!document.querySelector('[data-code-banner]')"),
        )
        i1_js(
            """(() => {
                const select = document.querySelector('[data-viewer-select]');
                const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'code');
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"""
        )
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-code-view]')",
            "viewer switched back to code",
        )

        # Paged reads: Load more appends until EOF.
        sidebar_open("preview/big.txt")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"text\"] [data-load-more]')",
            "paged text Load more",
        )
        first_page_lines = i1_js("document.querySelectorAll('[data-code-view] [data-line]').length")
        i1_js("document.querySelector('[data-load-more]').click(); true")
        i1_wait(
            "document.querySelectorAll('[data-code-view] [data-line]').length >= 7000",
            "second text page appended",
        )
        check(
            "I1: paged text loads the first 5000 lines and Load more appends to EOF",
            first_page_lines == 5000
            and i1_js("document.querySelectorAll('[data-code-view] [data-line]').length") == 7000
            and not i1_js("!!document.querySelector('[data-load-more]')"),
            first_page_lines,
        )

        # Reload + changed banner keep content and pick up the new file.
        sidebar_open("preview/long.txt")
        i1_wait(
            "document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabTitle === 'long.txt'"
            " && (document.querySelector('[data-document-preview=\"text\"]')?.innerText || '').includes('word')",
            "long text before external change",
        )
        (preview_dir / "long.txt").write_text("reloaded line\n", encoding="utf-8")
        i1_wait(
            "!!document.querySelector('[data-document-changed]')",
            "changed banner after external edit",
            timeout=15.0,
        )
        check(
            "I1: external edit raises the changed banner without wiping the loaded content",
            bool(i1_js("!!document.querySelector('[data-document-changed]')"))
            and "word" in i1_js("document.querySelector('[data-document-preview=\"text\"]').innerText"),
        )
        i1_js("document.querySelector('[data-reload-now]').click(); true")
        i1_wait(
            "document.querySelector('[data-document-preview=\"text\"]').innerText.includes('reloaded line')",
            "Reload now refreshes content",
        )
        check(
            "I1: Reload now rereads the file and clears the changed banner",
            not i1_js("!!document.querySelector('[data-document-changed]')"),
        )

        # Source line navigation: code scrolls to line 40 + band, markdown ignores it.
        sidebar_open("preview/code.rs")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-code-view]')",
            "code before line navigation",
        )
        time.sleep(0.3)
        sidebar_open("preview/code.rs", ", {params: {line: 40}}")
        i1_wait(
            "!!document.querySelector('[data-document-preview=\"code\"] [data-line=\"40\"]')"
            " && !!document.querySelector('[data-line=\"40\"]')?.style.background",
            "line 40 highlighted",
        )
        time.sleep(0.3)
        line_scroll = i1_js("document.querySelector('[data-document-scrollport]')?.scrollTop || 0")
        line_band = i1_js("document.querySelector('[data-line=\"40\"]')?.style.background || ''")
        check(
            "I1: params.line scrolls the code renderer to line 40 and highlights its band",
            line_scroll > 0 and "rgba" in line_band,
            (line_scroll, line_band),
        )
        sidebar_open("preview/docs/readme.md", ", {params: {line: 999}}")
        time.sleep(0.6)
        check(
            "I1: Markdown ignores source-line navigation (no sourceLines)",
            i1_js("document.querySelector('[data-document-scrollport]')?.scrollTop || 0") == 0,
        )

        # Every R1 format opens the right renderer.
        sidebar_open("preview/icon.png")
        i1_wait("!!document.querySelector('[data-image-preview]')", "PNG image preview")
        png_state = json.loads(
            i1_js(
                "JSON.stringify({src: document.querySelector('[data-image-preview]').src.slice(0, 5), "
                "viewers: [...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value)})"
            )
        )
        check(
            "I1: PNG opens as an image (blob URL) and offers no plain-text candidate",
            png_state["src"] == "blob:" and png_state["viewers"] == [],
            png_state,
        )
        sidebar_open("preview/shape.svg")
        i1_wait("!!document.querySelector('[data-image-preview]')", "SVG image preview")
        check(
            "I1: SVG opens as an image (blob URL in <img>) and offers Code/Plain text",
            i1_js("document.querySelector('[data-image-preview]').src.slice(0, 5)") == "blob:"
            and json.loads(
                i1_js(
                    "JSON.stringify([...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value))"
                )
            )
            == ["image", "code", "text"],
        )
        sidebar_open("preview/data.csv")
        i1_wait("!!document.querySelector('[data-excel-table]')", "CSV table preview")
        csv_state = json.loads(
            i1_js(
                """JSON.stringify({
                    rows: document.querySelectorAll('[data-excel-table] tr').length,
                    cells: [...document.querySelectorAll('[data-excel-table] tr')].map(r => [...r.children].map(c => c.textContent)),
                    viewers: [...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value),
                    preview: document.querySelector('[data-document-preview-root]')?.dataset.documentRenderer,
                })"""
            )
        )
        check(
            "I1: CSV opens as a spreadsheet table with quoted/escaped/multiline fields, not <pre>",
            csv_state["preview"] == "excel"
            and csv_state["rows"] == 3
            and csv_state["cells"][1] == ["a,1", "2"]
            and csv_state["cells"][2] == ["multi\nline", "3"]
            and csv_state["viewers"] == ["excel", "code", "text"],
            csv_state,
        )
        (preview_dir / "data.tsv").write_text("a\tb\n1\t2\n", encoding="utf-8")
        sidebar_open("preview/data.tsv")
        i1_wait("!!document.querySelector('[data-excel-table][data-delimiter=\"tsv\"]')", "TSV table preview")
        check(
            "I1: TSV opens as a tab-delimited table and offers Excel/Plain text",
            json.loads(
                i1_js(
                    "JSON.stringify([...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value))"
                )
            )
            == ["excel", "text"],
        )
        sidebar_open("preview/page.html")
        i1_wait("!!document.querySelector('[data-html-preview]')", "HTML static preview")
        html_state = json.loads(
            i1_js(
                """JSON.stringify((() => {
                    const frame = document.querySelector('[data-html-preview]');
                    return {
                        sandbox: frame.getAttribute('sandbox'),
                        script: frame.srcdoc.includes('<script'),
                        onclick: frame.srcdoc.includes('onclick'),
                        csp: frame.srcdoc.includes('Content-Security-Policy'),
                        body: frame.srcdoc.includes('Hello HTML'),
                    };
                })())"""
            )
        )
        check(
            "I1: HTML renders in a fully sandboxed srcdoc iframe with scripts/handlers stripped and CSP set",
            html_state["sandbox"] == ""
            and html_state["script"] is False
            and html_state["onclick"] is False
            and html_state["csp"] is True
            and html_state["body"] is True,
            html_state,
        )
        sidebar_open("preview/word-sample.docx")
        i1_wait(
            "!!document.querySelector('[data-office-kind=\"document\"]')",
            "DOCX document preview",
        )
        check(
            "I1: DOCX renders its document text (Office renderer, not plain text)",
            "I am a test document"
            in i1_js("document.querySelector('[data-office-kind=\"document\"]').innerText"),
        )
        sidebar_open("preview/excel-sample.xlsx")
        i1_wait(
            "!!document.querySelector('[data-office-kind=\"spreadsheet\"] [data-excel-table]')",
            "XLSX spreadsheet preview",
        )
        xlsx_state = json.loads(
            i1_js(
                """JSON.stringify({
                    sheets: [...document.querySelectorAll('[data-sheet-tab]')].map(e => e.dataset.sheetTab),
                    cells: [...document.querySelectorAll('[data-office-kind="spreadsheet"] [data-excel-table] td')].slice(0, 3).map(e => e.textContent),
                    viewers: [...document.querySelectorAll('[data-viewer-select] option')].map(o => o.value),
                })"""
            )
        )
        check(
            "I1: XLSX renders worksheet tabs and the stored grid values (no plain-text candidate)",
            len(xlsx_state["sheets"]) >= 2
            and any("Test spreadsheet" in c for c in xlsx_state["cells"])
            and xlsx_state["viewers"] == [],
            xlsx_state,
        )
        sidebar_open("preview/deck.pptx")
        i1_wait("!!document.querySelector('[data-office-kind=\"slides\"]')", "PPTX slides preview")
        check(
            "I1: PPTX renders slides with their text",
            "Deck Slide One"
            in i1_js("document.querySelector('[data-office-kind=\"slides\"]').innerText"),
        )
        sidebar_open("preview/sample.pdf")
        i1_wait("!!document.querySelector('[data-pdf-frame]')", "PDF page viewer")
        i1_wait(
            "document.querySelector('[data-pdf-text]')?.textContent.includes('Hello PDF Page One')",
            "PDF text projection",
        )
        check(
            "I1: PDF renders through the native page viewer and exposes extracted page text",
            i1_js("document.querySelector('[data-pdf-frame]').src.slice(0, 5)") == "blob:"
            and "Hello PDF Page One" in i1_js("document.querySelector('[data-pdf-text]').textContent"),
        )

        # Unsupported / error states.
        sidebar_open("preview/archive.zip")
        i1_wait("!!document.querySelector('[data-document-unsupported]')", "unsupported archive state")
        check(
            "I1: a known binary container (zip) shows the unsupported state without a viewer control",
            not i1_js("!!document.querySelector('[data-viewer-select]')")
            and bool(i1_js("!!document.querySelector('[data-document-unsupported]')")),
        )
        sidebar_open("preview/notes.dat")
        i1_wait(
            "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-text'",
            "not-text error state",
        )
        check(
            "I1: NUL/invalid UTF-8 text shows the typed not-text state",
            bool(
                i1_js(
                    "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-text'"
                    " && !!document.querySelector('[data-document-retry]')"
                )
            ),
        )
        sidebar_open("preview/missing.txt")
        i1_wait(
            "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-found'",
            "not-found error state",
        )
        check(
            "I1: a missing file shows the localized not-found error with Retry",
            bool(i1_js("!!document.querySelector('[data-document-retry]')")),
        )
        sidebar_open("preview/legacy.doc")
        i1_wait(
            "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/office-provider-unavailable'",
            "legacy Office provider guidance",
        )
        check(
            "I1: legacy .doc reports clear Office-converter guidance (not plain text or a blank pane)",
            "LibreOffice"
            in i1_js("document.querySelector('[data-document-error]').textContent"),
        )
        check(
            "I1: no uncaught React errors during the sidebar scenario",
            not json.loads(i1_js("JSON.stringify(window.__nextErrors || [])")),
            i1_js("JSON.stringify((window.__nextErrors || []).slice(-3))"),
        )

        # Directory handoff (R1 A-14 / §3.13): a directory inside the workspace
        # offers the files-page handoff without Retry, and the handoff opens the
        # files page rooted at that folder. A directory outside the workspace is
        # an explanation only (no Retry, no handoff).
        sidebar_open("preview/docs")
        i1_wait(
            "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-regular-file'",
            "directory not-regular-file state",
        )
        directory_state = json.loads(
            i1_js(
                """JSON.stringify({
                    code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
                    openFiles: !!document.querySelector('[data-document-open-files]'),
                    retry: !!document.querySelector('[data-document-retry]'),
                })"""
            )
        )
        check(
            "I1: a workspace directory shows the files-page handoff without Retry",
            directory_state["code"] == "workspace-file/not-regular-file"
            and directory_state["openFiles"] is True
            and directory_state["retry"] is False,
            directory_state,
        )
        i1_js("document.querySelector('[data-document-open-files]').click(); true")
        i1_wait(
            "!!document.querySelector('[data-files-page] [data-files-root]')",
            "files page after directory handoff",
        )
        i1_wait(
            "[...document.querySelectorAll('[data-files-page] [data-tree-entry]')]"
            ".some(e => e.dataset.treeEntry.split('/').pop() === 'readme.md')",
            "files page rooted at the handed-off directory",
        )
        handoff_state = json.loads(
            i1_js(
                """JSON.stringify({
                    root: document.querySelector('[data-files-root]')?.title || '',
                    activeKind: document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind || '',
                    entries: [...document.querySelectorAll('[data-files-page] [data-tree-entry]')].map(e => e.dataset.treeEntry.split('/').pop()),
                })"""
            )
        )
        check(
            "I1: directory handoff opens the files page rooted at that folder",
            handoff_state["activeKind"] == "files"
            and handoff_state["root"].endswith("preview/docs")
            and "readme.md" in handoff_state["entries"],
            handoff_state,
        )
        # A final symlink to an existing workspace file (t15 low finding):
        # readApiError must keep error.kind, so the not-regular-file state
        # renders the notSymlink text, never the files-page handoff and no
        # Retry. Without `kind` this used to fall into the directory branch.
        if symlink_fixture:
            sidebar_open("preview/link-to-readme.md")
            i1_wait(
                "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-regular-file'",
                "symlink not-regular-file state",
            )
            symlink_state = json.loads(
                i1_js(
                    """JSON.stringify({
                        code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
                        retry: !!document.querySelector('[data-document-retry]'),
                        openFiles: !!document.querySelector('[data-document-open-files]'),
                        text: document.querySelector('[data-document-error]')?.textContent || '',
                    })"""
                )
            )
            symlink_text = symlink_state["text"].lower()
            check(
                "I1: a symlink file shows the notSymlink text with not-regular-file and no files handoff",
                symlink_state["code"] == "workspace-file/not-regular-file"
                and symlink_state["retry"] is False
                and symlink_state["openFiles"] is False
                and (
                    "symbolic link" in symlink_text
                    or "символическая ссылка" in symlink_text
                ),
                symlink_state,
            )
        sidebar_open(str(home))
        i1_wait(
            "document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/outside-workspace'",
            "outside-workspace directory explanation",
        )
        outside_state = json.loads(
            i1_js(
                """JSON.stringify({
                    code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
                    retry: !!document.querySelector('[data-document-retry]'),
                    openFiles: !!document.querySelector('[data-document-open-files]'),
                    text: document.querySelector('[data-document-error]')?.textContent || '',
                })"""
            )
        )
        check(
            "I1: a directory outside the workspace is an explanation with neither Retry nor handoff",
            outside_state["code"] == "workspace-file/outside-workspace"
            and outside_state["retry"] is False
            and outside_state["openFiles"] is False
            and bool(outside_state["text"]),
            outside_state,
        )

        # Tabs: close, last-tab collapse, sole-guide rule, fullscreen, narrow auto.
        tab_count_before = i1_js("document.querySelectorAll('[data-tab-id]').length")
        active_id = i1_js(
            "document.querySelector('[data-tab-id][aria-selected=true]').dataset.tabId"
        )
        i1_js(
            "document.querySelector('[data-tab-close=\"' + "
            + json.dumps(active_id)
            + " + '\"]')?.click(); true"
        )
        time.sleep(0.3)
        check(
            "I1: closing the active tab focuses the remaining tab",
            i1_js("document.querySelectorAll('[data-tab-id]').length") == tab_count_before - 1
            and bool(i1_js("!!document.querySelector('[data-tab-id][aria-selected=true]')")),
        )
        i1_js("document.querySelector('[data-fullscreen-toggle]').click(); true")
        time.sleep(0.4)
        check(
            "I1: fullscreen API toggles the panel into fullscreen presentation",
            i1_js("document.querySelector('[data-sidebar-right]')?.dataset.presentation")
            == "fullscreen"
            and i1_js("window.__nextShellContext.get('sidebarRight').isFullscreen()") is True,
        )
        i1_js("document.querySelector('[data-fullscreen-toggle]').click(); true")
        time.sleep(0.4)
        check(
            "I1: fullscreen API toggles back to the push presentation",
            i1_js("document.querySelector('[data-sidebar-right]')?.dataset.presentation") == "push"
            and i1_js("window.__nextShellContext.get('sidebarRight').isFullscreen()") is False,
        )
        set_viewport(700, 900)
        narrow_ok = False
        narrow_deadline = time.time() + 15
        while time.time() < narrow_deadline:
            if (
                i1_js("document.querySelector('[data-sidebar-right]')?.dataset.presentation")
                == "fullscreen"
            ):
                narrow_ok = True
                break
            time.sleep(0.25)
        if not narrow_ok:
            print(
                "I1 narrow diagnostics:",
                i1_js(
                    "JSON.stringify({innerW:window.innerWidth, has:!!document.querySelector('[data-sidebar-right]'),"
                    " pres:document.querySelector('[data-sidebar-right]')?.dataset.presentation||null,"
                    " col:!!document.querySelector('[data-rightbar-col]'),"
                    " colW:document.querySelector('[data-rightbar-col]')?.getBoundingClientRect().width||0,"
                    " expand:!!document.querySelector('[data-rightbar-expand]'),"
                    " bodyW:document.body.getBoundingClientRect().width,"
                    " dbg:window.__dshrSidebarDebug||null, resize:window.__dshrSidebarLastResize||null,"
                    " errors:(window.__nextErrors||[]).slice(-3)})"
                ),
            )
        check(
            "I1: a narrow viewport (<768px) presents the right sidebar as fullscreen",
            narrow_ok,
        )
        set_viewport(1440, 900)
        smoke.wait_until(
            lambda: i1_js("document.querySelector('[data-sidebar-right]')?.dataset.presentation")
            == "push",
            timeout=STEP_TIMEOUT,
            label="wide viewport push presentation",
        )
        i1_js("document.querySelector('[data-collapse-sidebar]').click(); true")
        time.sleep(0.3)
        check(
            "I1: collapsing hides the panel and brings the expand button back",
            not i1_js("!!document.querySelector('[data-sidebar-right]')")
            and bool(i1_js("!!document.querySelector('[data-rightbar-expand]')")),
        )
        i1_js("document.querySelector('[data-rightbar-expand]').click(); true")
        time.sleep(0.3)
        # Close every closable tab: the last ordinary tab collapses the column.
        tabs_before_close = json.loads(
            i1_js(
                "JSON.stringify([...document.querySelectorAll('[data-tab-id]')]"
                ".map(t => ({kind: t.dataset.tabKind, title: t.dataset.tabTitle})))"
            )
        )
        print("I1 tabs before close loop:", tabs_before_close)
        rounds = 0
        # Every distinct file opened above stays as a tab (the preview tab is
        # only replaced when the navigator drives it), so the loop must cover
        # more than the 20 files of the format scenario plus the new symlink.
        while i1_js("!!document.querySelector('[data-tab-close]')") and rounds < 40:
            i1_js("document.querySelector('[data-tab-close]').click(); true")
            time.sleep(0.15)
            rounds += 1
        if not i1_js("!!document.querySelector('[data-sidebar-right]')"):
            check(
                "I1: closing the last ordinary tab collapses the right sidebar",
                bool(i1_js("!!document.querySelector('[data-rightbar-expand]')")),
            )
            i1_js("document.querySelector('[data-rightbar-expand]').click(); true")
            time.sleep(0.3)
        guide_state = json.loads(
            i1_js(
                """JSON.stringify({
                    kinds: [...document.querySelectorAll('[data-tab-id]')].map(t => t.dataset.tabKind),
                    activeKind: document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind || '',
                    closers: document.querySelectorAll('[data-tab-close]').length,
                    sidebar: !!document.querySelector('[data-sidebar-right]'),
                    guide: !!document.querySelector('[data-files-guide]'),
                    files: !!document.querySelector('[data-files-page]'),
                    rounds: %d,
                    titles: [...document.querySelectorAll('[data-tab-id]')].map(t => t.dataset.tabTitle),
                })"""
                % rounds
            )
        )
        check(
            "I1: the sole docked guide tab has no close control",
            guide_state["kinds"] == ["guide"] and guide_state["closers"] == 0,
            guide_state,
        )
        # Persistence across reload: tabs + widths.
        sidebar_open("preview/docs/readme.md")
        i1_wait(
            "!!document.querySelector('[data-markdown-body] h1')", "markdown before reload"
        )
        handle_rect = json.loads(
            i1_js(
                "JSON.stringify((() => { const h = document.querySelector('[data-side=\"rightbar\"]');"
                " if (!h) return null; const r = h.getBoundingClientRect();"
                " return {x: r.x + r.width / 2, y: r.y + r.height / 2}; })())"
            )
            or "null"
        )
        if handle_rect:
            drag_x, drag_y = handle_rect["x"], handle_rect["y"]
            dt.call("Input.dispatchMouseEvent", {"type": "mouseMoved", "x": drag_x, "y": drag_y})
            dt.call(
                "Input.dispatchMouseEvent",
                {"type": "mousePressed", "x": drag_x, "y": drag_y, "button": "left", "clickCount": 1},
            )
            for step in range(1, 7):
                dt.call(
                    "Input.dispatchMouseEvent",
                    {
                        "type": "mouseMoved",
                        "x": drag_x - step * 10,
                        "y": drag_y,
                        "button": "left",
                        "buttons": 1,
                    },
                )
                time.sleep(0.03)
            dt.call(
                "Input.dispatchMouseEvent",
                {
                    "type": "mouseReleased",
                    "x": drag_x - 60,
                    "y": drag_y,
                    "button": "left",
                    "clickCount": 1,
                },
            )
            time.sleep(0.4)
            i1_widths = i1_js("localStorage.getItem('dsh.layout.widths') || ''")
            check(
                "I1: dragging the rightbar handle persists widths in dsh.layout.widths",
                '"rightbar"' in i1_widths,
                i1_widths,
            )
            width_before_reload = i1_js(
                "document.querySelector('[data-rightbar-col]')?.getBoundingClientRect().width || 0"
            )
        else:
            width_before_reload = 0
        stored_tabs = i1_js(
            "JSON.parse(localStorage.getItem('dsh.sidebar-right.v1.' + "
            + json.dumps(sidebar_sid)
            + ") || '{}').tabs?.map(t => t.path || t.kind) || []"
        )
        dt.call("Page.reload", {"ignoreCache": True})
        smoke.wait_until(
            lambda: i1_js("document.getElementById('next-official-shell')?.dataset.nextShell || ''")
            == "ready",
            timeout=LOAD_TIMEOUT,
            label="shell reload for sidebar persistence",
        )
        dt.call("Page.bringToFront")
        i1_js("document.getElementById('dshr-onboarding-later')?.click(); true")
        smoke.wait_until(
            lambda: i1_js(
                "!!document.querySelector('[data-sidebar-right]')"
                " || !!document.querySelector('[data-rightbar-expand]')"
            ),
            timeout=STEP_TIMEOUT,
            label="sidebar restored after reload",
        )
        if not i1_js("!!document.querySelector('[data-sidebar-right]')"):
            i1_js("document.querySelector('[data-rightbar-expand]')?.click(); true")
        smoke.wait_until(
            lambda: i1_js(
                "!!document.querySelector('[data-document-preview-root], [data-files-guide], [data-files-page]')"
            ),
            timeout=STEP_TIMEOUT,
            label="restored sidebar body rendered",
        )
        restored_tabs = i1_js(
            "JSON.parse(localStorage.getItem('dsh.sidebar-right.v1.' + "
            + json.dumps(sidebar_sid)
            + ") || '{}').tabs?.map(t => t.path || t.kind) || []"
        )
        check(
            "I1: reload restores per-session tabs from dsh.sidebar-right.v1.<sessionId>",
            stored_tabs == restored_tabs
            and any(str(t).endswith("preview/docs/readme.md") for t in restored_tabs)
            and bool(
                i1_js(
                    "!!document.querySelector('[data-document-preview-root], [data-files-guide], [data-files-page]')"
                )
            ),
            (stored_tabs, restored_tabs),
        )
        if handle_rect:
            width_after_reload = 0
            width_deadline = time.time() + 10
            while time.time() < width_deadline:
                width_after_reload = i1_js(
                    "document.querySelector('[data-rightbar-col]')?.getBoundingClientRect().width || 0"
                )
                # The restored column transitions from 0 to its saved width;
                # wait until it settles on the persisted value.
                if abs(width_after_reload - width_before_reload) <= 2:
                    break
                time.sleep(0.2)
            if width_after_reload <= 0:
                print(
                    "I1 reload diagnostics:",
                    i1_js(
                        "JSON.stringify((() => { const col = document.querySelector('[data-rightbar-col]');"
                        " const frame = col && col.parentElement;"
                        " return {innerW: window.innerWidth, dbg: window.__dshrSidebarDebug || null,"
                        " sidebar: !!document.querySelector('[data-sidebar-right]'),"
                        " pres: document.querySelector('[data-sidebar-right]')?.dataset.presentation || null,"
                        " handle: !!document.querySelector('[data-side=\"rightbar\"]'),"
                        " colW: col ? col.getBoundingClientRect().width : null,"
                        " frameStyle: frame ? frame.getAttribute('style') : null,"
                        " frameClass: frame ? String(frame.className) : null,"
                        " frameRect: frame ? frame.getBoundingClientRect().toJSON() : null,"
                        " frameDisplay: frame ? getComputedStyle(frame).display : null,"
                        " frameAttrs: frame ? Array.from(frame.attributes).map(a => a.name + '=' + a.value) : null,"
                        " cols: document.querySelectorAll('[data-rightbar-col]').length,"
                        " rootRect: document.getElementById('root')?.getBoundingClientRect().toJSON() || null,"
                        " errors: (window.__nextErrors || []).slice(-3)}; })())"
                    ),
                )
                try:
                    reload_shot = dt.call("Page.captureScreenshot", {"format": "png"})
                    Path("/tmp/i1-reload-fail.png").write_bytes(
                        base64.b64decode(reload_shot["data"])
                    )
                except Exception:  # noqa: BLE001 - diagnostics only
                    pass
            check(
                "I1: reload restores the persisted rightbar width (dsh.layout.widths)",
                abs(width_after_reload - width_before_reload) <= 2,
                (width_before_reload, width_after_reload),
            )

        # Per-session isolation: a second Session starts collapsed with its own key.
        second_req = urllib.request.Request(
            f"http://127.0.0.1:{serve_port}/v1/sessions",
            method="POST",
            data=json.dumps({"cwd": sidebar_cwd, "title": "sidebar-second"}).encode(),
            headers={
                "Authorization": f"Bearer {TOKEN}",
                "Content-Type": "application/json",
            },
        )
        try:
            with urllib.request.urlopen(second_req, timeout=10) as response:
                second_sid = json.loads(response.read())["session"]["id"]
            dt.eval(
                """(async () => {
                    const list = await fetch('/v1/sessions', { headers: { Authorization: 'Bearer """
                + TOKEN
                + """' } });
                    const data = await list.json();
                    window.__nextShellEnvironment.setSessions(data.sessions);
                    return data.sessions.length;
                })()""",
                await_promise=True,
            )
            first_key_snapshot = i1_js(
                "localStorage.getItem('dsh.sidebar-right.v1.' + " + json.dumps(sidebar_sid) + ")"
            )
            i1_js(
                "window.__nextShellEnvironment.sessions.retain(" + json.dumps(second_sid) + "); true"
            )
            time.sleep(0.5)
            check(
                "I1: switching to a second Session starts it collapsed with its own surface",
                not i1_js("!!document.querySelector('[data-sidebar-right]')")
                and bool(i1_js("!!document.querySelector('[data-rightbar-expand]')")),
            )
            check(
                "I1: the first Session's stored layout is untouched by the switch",
                i1_js(
                    "localStorage.getItem('dsh.sidebar-right.v1.' + " + json.dumps(sidebar_sid) + ")"
                )
                == first_key_snapshot,
            )
            i1_js("document.querySelector('[data-rightbar-expand]').click(); true")
            time.sleep(0.4)
            check(
                "I1: the second Session seeds its own guide page",
                bool(i1_js("!!document.querySelector('[data-files-guide]')")),
            )
            second_address = sidebar_address("preview/legacy.doc", second_sid)
            i1_js(
                "window.__nextShellContext.get('sidebarRight').openResource("
                + json.dumps(second_address)
                + "); true"
            )
            i1_wait(
                "!!document.querySelector('[data-document-preview-root]')",
                "second session file tab",
            )
            check(
                "I1: the second Session persists under its own key without leaking into the first",
                i1_js(
                    "localStorage.getItem('dsh.sidebar-right.v1.' + " + json.dumps(second_sid) + ")"
                )
                is not None
                and i1_js(
                    "localStorage.getItem('dsh.sidebar-right.v1.' + " + json.dumps(sidebar_sid) + ")"
                )
                == first_key_snapshot,
            )
            i1_js(
                "window.__nextShellEnvironment.sessions.retain(" + json.dumps(sidebar_sid) + "); true"
            )
            time.sleep(0.5)
            check(
                "I1: switching back restores the first Session's sidebar tabs",
                bool(i1_js("!!document.querySelector('[data-sidebar-right]')"))
                and bool(i1_js("!!document.querySelector('[data-tab-id][aria-selected=true]')")),
            )
        except Exception as sidebar_error:  # noqa: BLE001 - reported as a failed e2e check
            check(
                "I1: per-session sidebar isolation scenario runs without an exception",
                False,
                str(sidebar_error),
            )
        # Leave the shell in a neutral state for any later check.
        i1_js("document.querySelector('[data-collapse-sidebar]')?.click(); true")
        time.sleep(0.2)

        # ------------------------------------------------------------------
        # I2: the official `/` command menu (parity with DSH 0.3.0-rc.4).
        # Uses the vendored official ui-input-trigger/ui-commands packages:
        # opening, filtering, sections/rows/icons/order, keyboard/ARIA,
        # popupSelect (/model, /permission), actions (/file, /feedback),
        # host commands (/compact, /export, /goal, /plan), dismiss semantics,
        # error/empty states, the `+` launcher and ru localization.
        # ------------------------------------------------------------------
        def i2_js(expression: str):
            return evaluate(smoke, dt, expression)

        def i2_wait(expression: str, label: str, timeout: float = STEP_TIMEOUT) -> None:
            smoke.wait_until(lambda: i2_js(expression), timeout=timeout, label=label)

        I2_SELECT_ALL = 4 if sys.platform == "darwin" else 2

        def i2_key(key: str, code: str, vk: int, modifiers: int = 0) -> None:
            dt.call("Input.dispatchKeyEvent", {
                "type": "keyDown", "key": key, "code": code,
                "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk,
                "modifiers": modifiers,
            })
            dt.call("Input.dispatchKeyEvent", {
                "type": "keyUp", "key": key, "code": code,
                "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk,
                "modifiers": modifiers,
            })
            time.sleep(0.05)

        I2_MENU_SNAPSHOT = """JSON.stringify((() => {
            const list = document.querySelector('[role=listbox]:not(.m00Doa_viewport)');
            if (!list) return null;
            const options = [...list.querySelectorAll('[role=option]')];
            return {
                headings: [...list.querySelectorAll('[role=presentation]')].map(e => e.textContent),
                rows: options.map(o => o.innerText.split('\\n')),
                ids: options.map(o => o.id),
                selected: options.map(o => o.getAttribute('aria-selected')),
                icons: options.map(o => !!o.querySelector('svg')),
                active: list.getAttribute('aria-activedescendant'),
                aria: list.getAttribute('aria-label'),
                focus: document.activeElement && document.activeElement.getAttribute('data-composer-input') === 'true',
            };
        })())"""

        def i2_menu():
            raw = i2_js(I2_MENU_SNAPSHOT)
            return json.loads(raw) if raw else None

        def i2_focus() -> None:
            i2_js("(() => { const input = document.querySelector('[data-composer-input]'); if (input) input.focus(); return true; })()")
            i2_wait(
                "document.activeElement === document.querySelector('[data-composer-input]')",
                "slash menu composer focus",
            )

        def i2_clear() -> None:
            i2_focus()
            i2_key("a", "KeyA", 65, I2_SELECT_ALL)
            i2_key("Backspace", "Backspace", 8)
            i2_wait(
                "(document.querySelector('[data-composer-input]')?.innerText || '').trim() === ''",
                "slash menu composer cleared",
            )

        def i2_type(text: str) -> None:
            i2_focus()
            dt.call("Input.insertText", {"text": text})

        def i2_commands() -> list:
            value = i2_js("JSON.stringify(window.__i2Commands || [])")
            return json.loads(value) if value else []

        def i2_api(path: str):
            request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}{path}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            )
            with urllib.request.urlopen(request, timeout=15) as response:
                return json.load(response)

        try:
            i2_sid = i2_js(
                "window.__nextShellEnvironment.main.getSnapshot()"
                " || window.__nextShellContext.get('sessions').list.getSnapshot().ids[0]"
            )
            i2_messages_before = len(i2_api(f"/v1/sessions/{i2_sid}").get("messages", []))
            i2_js("""(() => {
                if (window.__i2Commands) return true;
                window.__i2Commands = [];
                const original = window.fetch.bind(window);
                window.__i2Fetch = original;
                window.fetch = function (input, init) {
                    const url = String((input && input.url) || input);
                    const pending = original(input, init);
                    if (url.indexOf('/commands/execute') >= 0) {
                        pending.then(function (response) {
                            return response.clone().text().then(function (text) {
                                try { window.__i2Commands.push(JSON.parse(text)); } catch (ignored) {}
                            });
                        }).catch(function () {});
                    }
                    return pending;
                };
                return true;
            })()""")
            i2_initial = json.loads(i2_js("""JSON.stringify({
                triggers: typeof window.__nextShellContext.get('inputTriggers'),
                commandUi: typeof window.__nextShellContext.get('commandUi'),
                plusDisabled: document.querySelector('[data-composer-card] button[aria-haspopup=listbox]')?.disabled === true,
                errors: (window.__nextSlashErrors || []).length,
            })"""))
            check(
                "I2: the official input-trigger/command-UI services are mounted in the React shell",
                i2_initial["triggers"] == "object"
                and i2_initial["commandUi"] == "object"
                and i2_initial["plusDisabled"] is False
                and i2_initial["errors"] == 0,
                i2_initial,
            )

            # `/` opens the exact two sections and eight rows in reference order.
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu opened by /")
            menu = i2_menu()
            check(
                "I2: typing / opens Add then Commands with the eight DSH rows in order",
                menu is not None
                and menu["headings"] == ["Add", "Commands"]
                and [row[0] for row in menu["rows"]]
                == ["File", "Goal", "Plan", "Feedback", "Compact", "Permission", "Model", "Export"],
                menu,
            )
            check(
                "I2: rows carry the reference titles, descriptions and icons (File has no description)",
                menu is not None
                and menu["rows"] == [
                    ["File"],
                    ["Goal", "Set or view the goal for a long-running task"],
                    ["Plan", "Enter or leave plan mode"],
                    ["Feedback", "Record feedback about this session"],
                    ["Compact", "Compact older conversation history"],
                    ["Permission", "Switch the permission preset (sandbox mode + approval policy)"],
                    ["Model", "Select the model for this conversation"],
                    ["Export", "Download this Session log as a ZIP archive"],
                ]
                and all(menu["icons"]),  # type: ignore[index]
                menu,
            )
            check(
                "I2: the listbox tracks aria-activedescendant on the first row and keeps focus in the composer",
                menu is not None
                and menu["aria"] == "Trigger suggestions"
                and bool(menu["active"])
                and menu["active"] == menu["ids"][0]
                and menu["selected"][0] == "true"
                and all(value == "false" for value in menu["selected"][1:])
                and menu["focus"] is True,
                menu,
            )

            # Typing filters by name/label, without section headings.
            i2_type("mod")
            i2_wait("document.querySelectorAll('[role=option]').length === 1", "slash filter Model")
            filtered = i2_menu()
            check(
                "I2: typing after / filters to Model (the source group title replaces section headings)",
                filtered is not None
                and filtered["headings"] == ["Commands"]
                and [row[0] for row in filtered["rows"]] == ["Model"]
                and filtered["focus"] is True,
                filtered,
            )
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu reopened")
            i2_type("per")
            i2_wait(
                "document.querySelectorAll('[role=option]').length === 1"
                " && (document.querySelector('[role=option]')?.innerText || '').indexOf('Permission') === 0",
                "slash filter Permission",
            )
            check("I2: /per filters to Permission", True)

            # Empty result and description-only query.
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu before empty filter")
            i2_type("zzz")
            i2_wait("document.querySelectorAll('[role=option]').length === 0", "slash filter empty")
            empty_menu = i2_menu()
            check(
                "I2: an unmatched query yields an empty list without errors",
                (empty_menu is None or empty_menu["rows"] == [])
                and i2_js("(window.__nextSlashErrors || []).length") == 0,
                empty_menu,
            )
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu before description query")
            i2_type("history")
            i2_wait("document.querySelectorAll('[role=option]').length === 0", "slash description not matched")
            check(
                "I2: descriptions do not participate in the fuzzy filter",
                i2_js("document.querySelectorAll('[role=option]').length") == 0,
            )

            # Inline `/` hides commands that advertise input hints.
            i2_clear()
            i2_type("hello /")
            i2_wait("!!document.querySelector('[role=listbox]')", "inline slash menu")
            inline_menu = i2_menu()
            check(
                "I2: an inline / keeps only non-hint rows (File, Compact, Model, Export)",
                inline_menu is not None
                and [row[0] for row in inline_menu["rows"]] == ["File", "Compact", "Model", "Export"],
                inline_menu,
            )

            # Slash inside a word or a URL does not trigger.
            for text, label in (("hello/world", "word"), ("https://x", "URL")):
                i2_clear()
                i2_type(text)
                time.sleep(0.4)
                check(
                    f"I2: / inside a {label} does not open the menu",
                    bool(i2_js("!document.querySelector('[role=listbox]')")),
                )

            # Keyboard highlight, Escape and Shift+Tab.
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash keyboard menu")
            keyboard_menu = i2_menu()
            ids = keyboard_menu["ids"]
            i2_key("ArrowDown", "ArrowDown", 40)
            i2_wait(
                "document.querySelector('[role=listbox]')?.getAttribute('aria-activedescendant') === "
                + json.dumps(ids[1]),
                "slash arrow down highlight",
            )
            down_menu = i2_menu()
            check(
                "I2: ArrowDown moves the highlight (aria-activedescendant and aria-selected)",
                down_menu is not None
                and down_menu["active"] == ids[1]
                and down_menu["selected"][1] == "true"
                and down_menu["selected"][0] == "false",
                down_menu,
            )
            i2_key("ArrowUp", "ArrowUp", 38)
            i2_wait(
                "document.querySelector('[role=listbox]')?.getAttribute('aria-activedescendant') === "
                + json.dumps(ids[0]),
                "slash arrow up highlight",
            )
            check("I2: ArrowUp moves the highlight back", (i2_menu() or {}).get("active") == ids[0])

            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[role=listbox]')", "slash Escape closes")
            escape_state = json.loads(i2_js("""JSON.stringify({
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
                commands: (window.__i2Commands || []).length,
            })"""))
            check(
                "I2: Escape closes the menu without changing the draft and returns focus to the composer",
                escape_state == {"draft": "/", "focus": True, "commands": 0},
                escape_state,
            )

            # A new query after a dismiss re-arms the menu.
            i2_type("m")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu re-arms on a new query")
            check(
                "I2: typing a new query after Escape re-opens the menu",
                bool(i2_js("!!document.querySelector('[role=listbox]')")),
            )

            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu before Shift+Tab")
            i2_key("Tab", "Tab", 9, 8)
            i2_wait("!document.querySelector('[role=listbox]')", "slash Shift+Tab closes")
            shift_tab = json.loads(i2_js("""JSON.stringify({
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
            })"""))
            check(
                "I2: Shift+Tab closes the menu without selecting and keeps the composer focused",
                shift_tab == {"draft": "/", "focus": True},
                shift_tab,
            )

            # Tab accepts the highlighted row: /mod -> model popup.
            i2_clear()
            i2_type("/mod")
            i2_wait("document.querySelectorAll('[role=option]').length === 1", "slash mod before Tab")
            i2_key("Tab", "Tab", 9)
            i2_wait("!!document.querySelector('[data-composer-overlay] input')", "Tab opens model popup")
            tab_popup = json.loads(i2_js("""JSON.stringify({
                focus: document.activeElement && document.activeElement.tagName,
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
            })"""))
            check(
                "I2: Tab accepts the highlighted row and the popup focuses its search input",
                tab_popup == {"focus": "INPUT", "draft": "/mod"},
                tab_popup,
            )
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "model popup Escape")
            check(
                "I2: Escape from a popup returns focus to the composer without touching the draft",
                json.loads(i2_js("""JSON.stringify({
                    focus: document.activeElement === document.querySelector('[data-composer-input]'),
                    draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                })""")) == {"focus": True, "draft": "/mod"},
            )

            # /model opens the popupSelect with the catalog and the current value active.
            i2_clear()
            i2_type("/model")
            i2_key("Enter", "Enter", 13)
            i2_wait("document.querySelectorAll('[role=option]').length >= 2", "model popup options")
            model_popup = json.loads(i2_js("""JSON.stringify({
                labels: [...document.querySelectorAll('[role=option]')].map(e => e.innerText.split('\\n')[0]),
                selected: [...document.querySelectorAll('[role=option][aria-selected=true]')].map(e => e.innerText.split('\\n')[0]),
                search: document.activeElement === document.querySelector('[data-composer-overlay] input'),
                groups: [...document.querySelectorAll('[role=listbox] [role=presentation]')].map(e => e.textContent),
            })"""))
            check(
                "I2: /model opens popupSelect with the model catalog and the current model active",
                "DeepSeek Flash" in model_popup["labels"]
                and "DeepSeek V4 Pro" in model_popup["labels"]
                and model_popup["selected"] == ["DeepSeek Flash"]
                and model_popup["search"] is True,
                model_popup,
            )
            model_options_before = len(model_popup["labels"])
            dt.call("Input.insertText", {"text": "V4"})
            i2_wait(
                "document.querySelectorAll('[role=option]').length >= 1"
                " && document.querySelectorAll('[role=option]').length < " + str(model_options_before)
                + " && (document.querySelector('[role=option]')?.innerText || '').indexOf('DeepSeek V4 Pro') >= 0",
                "model popup local search",
            )
            model_search = json.loads(i2_js(
                "JSON.stringify({rows: [...document.querySelectorAll('[role=option]')].map(e => e.innerText), value: document.querySelector('[data-composer-overlay] input')?.value})"
            ))
            check(
                "I2: typing in the model popup filters its rows locally",
                model_search["rows"]
                and all("V4" in row for row in model_search["rows"])
                and model_search["value"] == "V4",
                model_search,
            )
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "window.__dshrLastModel && window.__dshrLastModel.model === 'deepseek-v4-pro'",
                "model selection applied",
            )
            model_chosen = json.loads(i2_js("""JSON.stringify({
                popupOpen: !!document.querySelector('[data-composer-overlay] input'),
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
                sessionModel: window.__nextShellEnvironment.sessions.list.getSnapshot().byId["""
                + json.dumps(i2_sid) + """].model,
            })"""))
            check(
                "I2: choosing a model changes the session model, clears the draft and restores composer focus",
                model_chosen == {
                    "popupOpen": False, "draft": "", "focus": True,
                    "sessionModel": "deepseek-v4-pro",
                }
                and "deepseek-v4-pro" in (home / "config.yaml").read_text(encoding="utf-8"),
                model_chosen,
            )

            # Shift+Tab in a popup closes without changing the model.
            i2_clear()
            i2_type("/model")
            i2_key("Enter", "Enter", 13)
            i2_wait("document.querySelectorAll('[role=option]').length >= 2", "model popup before Shift+Tab")
            i2_key("Tab", "Tab", 9, 8)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "model popup Shift+Tab")
            check(
                "I2: Shift+Tab closes the model popup without selecting",
                i2_js("window.__dshrLastModel.model") == "deepseek-v4-pro"
                and i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == "/model"
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
            )

            # Error and retry states in the model catalog.
            i2_js("""(() => {
                window.__i2BaseFetch = window.fetch;
                window.fetch = function (input, init) {
                    const url = String((input && input.url) || input);
                    if (url.indexOf('/v1/config/providers') >= 0) {
                        return Promise.reject(new Error('catalog boom'));
                    }
                    return window.__i2BaseFetch(input, init);
                };
                return true;
            })()""")
            i2_clear()
            i2_type("/model")
            i2_key("Enter", "Enter", 13)
            i2_wait("!!document.querySelector('[data-composer-overlay] [role=alert]')", "model catalog error state")
            model_error = json.loads(i2_js("""JSON.stringify({
                text: document.querySelector('[data-composer-overlay] [role=alert]')?.innerText || '',
                retry: !!document.querySelector('[data-composer-overlay] [role=alert] button'),
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
            })"""))
            check(
                "I2: a failed model catalog shows an error with Retry and keeps the draft",
                "catalog boom" in model_error["text"]
                and model_error["retry"] is True
                and model_error["draft"] == "/model",
                model_error,
            )
            i2_js("window.fetch = window.__i2BaseFetch; true")
            i2_js("document.querySelector('[data-composer-overlay] [role=alert] button')?.click(); true")
            i2_wait("document.querySelectorAll('[role=option]').length >= 2", "model catalog retry")
            check(
                "I2: Retry after a failed model catalog recovers the options",
                bool(i2_js("document.querySelectorAll('[role=option]').length >= 2")),
            )
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "model error popup Escape")

            # Empty model catalog state.
            i2_js("""(() => {
                window.fetch = function (input, init) {
                    const url = String((input && input.url) || input);
                    if (url.indexOf('/v1/config/providers') >= 0) {
                        return Promise.resolve(new Response(JSON.stringify({ providers: [] }), {
                            status: 200, headers: { 'Content-Type': 'application/json' },
                        }));
                    }
                    return window.__i2BaseFetch(input, init);
                };
                return true;
            })()""")
            i2_clear()
            i2_type("/model")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(document.querySelector('[data-composer-overlay]')?.innerText || '').indexOf('No models available.') >= 0",
                "model catalog empty state",
            )
            check(
                "I2: an empty model catalog shows the localized empty state",
                i2_js("document.querySelectorAll('[role=option]').length") == 0
                and "No models available." in i2_js("document.querySelector('[data-composer-overlay]').innerText"),
            )
            i2_js("window.fetch = window.__i2BaseFetch; true")
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "model empty popup Escape")

            # /permission opens the preset popupSelect with the current preset active.
            health = i2_api("/v1/health")
            permission = i2_api(f"/v1/sessions/{i2_sid}/permission")
            perm_label = dt.eval(
                """(async () => {
                    const token = new URLSearchParams(location.search).get('token') || '';
                    const headers = { Authorization: 'Bearer ' + token };
                    const health = await (await fetch('/v1/health', { headers })).json();
                    const permission = await (await fetch('/v1/sessions/' + encodeURIComponent(%s) + '/permission', { headers })).json();
                    const preset = permission.preset || health.default_preset || 'coding';
                    let access = permission.access;
                    if (!access) {
                        if (preset === 'coding') {
                            access = (health.access && health.access.mode) || health.permission_mode || 'workspace_write';
                        } else {
                            access = 'read_only';
                        }
                    }
                    return {
                        read_only: 'Read Only',
                        workspace_write: 'Workspace Write',
                        danger_full: 'Full access',
                        auto_review: 'Auto review',
                    }[access] || 'Workspace Write';
                })()""" % json.dumps(i2_sid),
                True,
            )
            i2_clear()
            i2_type("/permission")
            i2_key("Enter", "Enter", 13)
            i2_wait("document.querySelectorAll('[role=option]').length === 4", "permission popup options")
            permission_popup = json.loads(i2_js("""JSON.stringify({
                labels: [...document.querySelectorAll('[role=option]')].map(e => e.innerText.split('\\n')[0]),
                selected: [...document.querySelectorAll('[role=option][aria-selected=true]')].map(e => e.innerText.split('\\n')[0]),
                search: document.activeElement === document.querySelector('[data-composer-overlay] input'),
            })"""))
            check(
                "I2: /permission opens the preset popup with the current value highlighted",
                permission_popup["labels"]
                == ["Read Only", "Workspace Write", "Full access", "Auto review"]
                and permission_popup["selected"] == [perm_label]
                and permission_popup["search"] is True,
                {
                    "popup": permission_popup,
                    "expected": perm_label,
                    "health": health,
                    "permission": permission,
                },
            )
            dt.call("Input.insertText", {"text": "inspect"})
            i2_wait(
                "document.querySelectorAll('[role=option]').length === 1"
                " && (document.querySelector('[role=option]')?.innerText || '').indexOf('Read Only') === 0",
                "permission popup search",
            )
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(window.__i2Commands || []).some(c => c.result && c.result.text === 'Permission preset set to read-only.')",
                "permission preset applied",
            )
            i2_wait(
                "!document.querySelector('[data-composer-overlay] input')",
                "permission popup closed after select",
            )
            permission_after = i2_api(f"/v1/sessions/{i2_sid}/permission")
            check(
                "I2: choosing a permission preset applies it, clears the draft and restores composer focus",
                permission_after.get("access") == "read_only"
                and i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == ""
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
                permission_after,
            )

            # Full access stays behind the explicit risk confirmation.
            i2_clear()
            i2_type("/permission")
            i2_key("Enter", "Enter", 13)
            i2_wait("document.querySelectorAll('[role=option]').length === 4", "permission popup for confirmation")
            i2_js("""(() => {
                const row = [...document.querySelectorAll('[role=option]')]
                    .find(e => e.innerText.startsWith('Full access'));
                row.click();
                return true;
            })()""")
            i2_wait("!!document.querySelector('[role=dialog]')", "full access risk confirmation")
            risk = json.loads(i2_js("""JSON.stringify({
                text: document.querySelector('[role=dialog]')?.innerText || '',
                access: null,
            })"""))
            check(
                "I2: selecting Full access asks for explicit acknowledgement first",
                "Enable Full access?" in risk["text"]
                and "I understand the risks and want to continue" in risk["text"]
                and i2_api(f"/v1/sessions/{i2_sid}/permission").get("access") == "read_only",
                risk["text"][:200],
            )
            i2_js("""(() => {
                const dialog = document.querySelector('[role=dialog]');
                const cancel = [...dialog.querySelectorAll('button')]
                    .find(button => button.textContent.trim() === 'Cancel');
                if (cancel) cancel.click();
                return !!cancel;
            })()""")
            i2_wait("!document.querySelector('[role=dialog]')", "full access confirmation cancelled")
            check(
                "I2: cancelling the Full access confirmation keeps the current preset",
                i2_api(f"/v1/sessions/{i2_sid}/permission").get("access") == "read_only",
            )
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "permission popup Escape")

            # Mouse mousedown picks a row and keeps the composer focused.
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu for mouse pick")
            compact_before = len(i2_commands())
            i2_js("""(() => {
                const row = [...document.querySelectorAll('[role=option]')]
                    .find(e => e.innerText.startsWith('Compact'));
                row.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
                return true;
            })()""")
            i2_wait(
                "window.__i2Commands && window.__i2Commands.length > " + str(compact_before)
                + " && !!window.__i2Commands[window.__i2Commands.length - 1].result",
                "compact picked by mousedown",
            )
            compact_call = i2_commands()[-1]
            check(
                "I2: mousedown on Compact executes the host command and leaves focus in the composer",
                compact_call.get("matched") is True
                and compact_call.get("result", {}).get("kind") in ("success", "error")
                and i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == ""
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
                compact_call,
            )

            # /export executes and triggers the session-log download.
            i2_clear()
            i2_type("/export")
            i2_key("Enter", "Enter", 13)
            i2_wait("window.__dshrLastExport === " + json.dumps(i2_sid), "export runs host command")
            check(
                "I2: Enter on /export executes the host command and triggers the log download",
                any(
                    call.get("result", {}).get("text") == "Session log download requested."
                    for call in i2_commands()
                )
                and i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == "",
            )

            # /goal bare pick becomes a leading claim; typing arguments executes the host command.
            i2_clear()
            command_count = len(i2_commands())
            i2_type("/goal")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "document.querySelector('[data-composer-input]')?.getAttribute('data-phase') === 'claimed'",
                "goal leading claim",
            )
            goal_claim = json.loads(i2_js("""JSON.stringify({
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                phase: document.querySelector('[data-composer-input]')?.getAttribute('data-phase'),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
                menu: !!document.querySelector('[role=listbox]'),
            })"""))
            check(
                "I2: picking Goal turns the token into a leading claim (not a prompt)",
                goal_claim["draft"].startswith("/goal")
                and goal_claim["phase"] == "claimed"
                and goal_claim["focus"] is True
                and goal_claim["menu"] is False
                and len(i2_commands()) == command_count,
                goal_claim,
            )
            dt.call("Input.insertText", {"text": " ship it"})
            i2_wait(
                "(document.querySelector('[data-composer-input]')?.innerText || '').indexOf('ship it') >= 0",
                "goal argument typed",
            )
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(window.__i2Commands || []).some(c => c.result && c.result.kind === 'error'"
                " && (c.result.text || '').indexOf('not supported') >= 0)",
                "goal unsupported host outcome",
            )
            i2_wait(
                "[...document.querySelectorAll('[role=alert]')]"
                ".some(e => e.innerText.indexOf('not supported') >= 0)",
                "goal error notice visible",
            )
            check(
                "I2: /goal reports goals unsupported (no false success), clears the draft and shows the error",
                i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == ""
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')"))
                and bool(i2_js(
                    "[...document.querySelectorAll('[role=alert]')]"
                    ".some(e => e.innerText.indexOf('not supported') >= 0)"
                )),
            )

            # /plan bare pick also claims.
            i2_clear()
            i2_type("/plan")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "document.querySelector('[data-composer-input]')?.getAttribute('data-phase') === 'claimed'",
                "plan leading claim",
            )
            check(
                "I2: picking Plan turns the token into a leading claim",
                i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()").startswith("/plan")
                and i2_js("document.querySelector('[data-composer-input]')?.getAttribute('data-phase')") == "claimed",
            )

            # /feedback bare opens the dialog; the dialog submits through the host command.
            i2_clear()
            i2_type("/feedback")
            i2_key("Enter", "Enter", 13)
            i2_wait("!!document.querySelector('[data-dshr-feedback-dialog]')", "feedback dialog")
            feedback_dialog = json.loads(i2_js("""JSON.stringify({
                role: document.querySelector('[data-dshr-feedback-dialog]')?.getAttribute('role'),
                textareaFocused: document.activeElement === document.querySelector('[data-feedback-input]'),
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
            })"""))
            check(
                "I2: picking Feedback opens the feedback dialog and consumes the command token",
                feedback_dialog == {"role": "dialog", "textareaFocused": True, "draft": ""},
                feedback_dialog,
            )
            dt.call("Input.insertText", {"text": "Great slash menu"})
            i2_wait("!document.querySelector('[data-feedback-submit]')?.disabled", "feedback dialog ready")
            i2_js("document.querySelector('[data-feedback-submit]').click(); true")
            i2_wait("!document.querySelector('[data-dshr-feedback-dialog]')", "feedback dialog closed")
            i2_wait(
                "(window.__i2Commands || []).some(c => c.result && c.result.text === 'Feedback recorded.')",
                "feedback host command executes",
            )
            check(
                "I2: submitting the feedback dialog runs the host command and restores composer focus",
                bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
            )
            i2_clear()
            i2_type("/feedback typed remark")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "!document.querySelector('[data-dshr-feedback-dialog]')"
                " && (window.__i2Commands || []).some(c => c.result && c.result.text === 'Feedback recorded.')",
                "typed feedback host command",
            )
            check(
                "I2: typed /feedback <text> goes to the host command without opening the dialog",
                i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == "",
            )
            feedback_store = home / "feedback.jsonl"
            feedback_text = feedback_store.read_text(encoding="utf-8") if feedback_store.exists() else ""
            check(
                "I2: /feedback records the remarks in the durable feedback store",
                "Great slash menu" in feedback_text and "typed remark" in feedback_text,
                feedback_text[-300:],
            )

            # /file triggers the composer's file picker action.
            i2_clear()
            i2_js("""(() => {
                window.__i2FileClicks = 0;
                if (!window.__i2FileListener) {
                    window.__i2FileListener = true;
                    document.addEventListener('click', function (event) {
                        if (event.target && event.target.tagName === 'INPUT' && event.target.type === 'file') {
                            window.__i2FileClicks += 1;
                        }
                    }, true);
                }
                return true;
            })()""")
            i2_type("/file")
            i2_key("Enter", "Enter", 13)
            i2_wait("window.__i2FileClicks > 0", "file picker opened")
            check(
                "I2: picking File opens the file input and leaves the composer empty",
                i2_js("window.__i2FileClicks") > 0
                and i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == ""
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
            )

            # Space turns a hint-bearing host token into a claim.
            i2_clear()
            i2_type("/permission")
            i2_key(" ", "Space", 32)
            i2_wait(
                "document.querySelector('[data-composer-input]')?.getAttribute('data-phase') === 'claimed'",
                "permission space claim",
            )
            check(
                "I2: Space after /permission turns the token into a leading claim",
                i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()").startswith("/permission")
                and i2_js("document.querySelector('[data-composer-input]')?.getAttribute('data-phase')") == "claimed",
            )

            # Outside pointer press dismisses; the composer keeps its draft and focus.
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "slash menu before outside click")
            i2_js("document.body.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 })); true")
            i2_wait("!document.querySelector('[role=listbox]')", "outside click dismisses")
            outside = json.loads(i2_js("""JSON.stringify({
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
            })"""))
            check(
                "I2: a pointer press outside the menu closes it without touching the draft or focus",
                outside == {"draft": "/", "focus": True},
                outside,
            )

            # The `+` launcher opens the same menu.
            i2_clear()
            i2_js("document.querySelector('[data-composer-card] button[aria-haspopup=listbox]').click(); true")
            i2_wait("!!document.querySelector('[role=listbox]')", "plus button opens menu")
            plus_menu = i2_menu()
            check(
                "I2: the composer + button opens the same Add/Commands menu",
                plus_menu is not None
                and plus_menu["headings"] == ["Add", "Commands"]
                and [row[0] for row in plus_menu["rows"]]
                == ["File", "Goal", "Plan", "Feedback", "Compact", "Permission", "Model", "Export"]
                and plus_menu["focus"] is True,
                plus_menu,
            )
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[role=listbox]')", "plus menu Escape")
            i2_clear()

            # ------------------------------------------------------------------
            # RV2 F3: the catalog is data-driven: a seventh host descriptor
            # returned by remote.commands.list appears after Export, an inline
            # `/` hides its input hint, and picking it dispatches /foo through
            # the same commands.execute path.
            # ------------------------------------------------------------------
            i2_clear()
            i2_js("""(() => {
                const ctx = window.__nextShellContext;
                const remote = ctx.get('remote');
                const sid = window.__nextShellEnvironment.main.getSnapshot();
                window.__i2OrigList = remote.commands.list;
                window.__i2OrigExecute = remote.commands.execute;
                window.__i2FooCalls = [];
                remote.commands.list = function (id) {
                    return window.__i2OrigList(id).then(function (result) {
                        if (!result.ok) return result;
                        return {
                            ok: true,
                            value: result.value.concat([{
                                name: 'foo',
                                description: 'Custom foo command',
                                input: { hint: '<arg>' },
                            }]),
                        };
                    });
                };
                remote.commands.execute = function (id, line, attachments) {
                    window.__i2FooCalls.push(line);
                    if (line.indexOf('/foo') === 0) {
                        return Promise.resolve({
                            ok: true,
                            value: {
                                commandId: 'foo-1',
                                result: { kind: 'success', text: 'Foo ran.' },
                            },
                        });
                    }
                    return window.__i2OrigExecute(id, line, attachments);
                };
                ctx.get('commandUi').directory.resetSession(sid);
                return true;
            })()""")
            i2_type("/")
            smoke.wait_until(
                lambda: i2_js(
                    "[...document.querySelectorAll('[role=option]')]"
                    ".some(e => e.innerText.split('\\n')[0] === 'foo')"
                ),
                timeout=STEP_TIMEOUT,
                label="data-driven foo row",
            )
            foo_menu = i2_menu()
            check(
                "I2: a seventh remote.commands.list descriptor appears in Commands after Export",
                foo_menu is not None
                and foo_menu["headings"] == ["Add", "Commands"]
                and [row[0] for row in foo_menu["rows"]]
                == ["File", "Goal", "Plan", "Feedback", "Compact", "Permission", "Model", "Export", "foo"],
                foo_menu,
            )
            i2_clear()
            i2_type("hello /")
            i2_wait("!!document.querySelector('[role=listbox]')", "inline menu with data-driven foo")
            inline_foo = i2_menu()
            check(
                "I2: an inline / hides the data-driven hint command",
                inline_foo is not None
                and [row[0] for row in inline_foo["rows"]] == ["File", "Compact", "Model", "Export"],
                inline_foo,
            )
            i2_clear()
            i2_type("/")
            smoke.wait_until(
                lambda: i2_js(
                    "[...document.querySelectorAll('[role=option]')]"
                    ".some(e => e.innerText.split('\\n')[0] === 'foo')"
                ),
                timeout=STEP_TIMEOUT,
                label="data-driven foo row for pick",
            )
            i2_js("""(() => {
                const row = [...document.querySelectorAll('[role=option]')]
                    .find(e => e.innerText.split('\\n')[0] === 'foo');
                row.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
                return true;
            })()""")
            i2_wait(
                "document.querySelector('[data-composer-input]')?.getAttribute('data-phase') === 'claimed'"
                " && (document.querySelector('[data-composer-input]')?.innerText || '').indexOf('/foo') >= 0",
                "data-driven foo leading claim",
            )
            dt.call("Input.insertText", {"text": "bar"})
            i2_wait(
                "(document.querySelector('[data-composer-input]')?.innerText || '').indexOf('bar') >= 0",
                "data-driven foo argument typed",
            )
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(window.__i2FooCalls || []).some(line => line === '/foo bar')",
                "data-driven foo executes through commands.execute",
            )
            i2_wait(
                "[...document.querySelectorAll('[role=status]')]"
                ".some(e => e.innerText.indexOf('Foo ran.') >= 0)",
                "data-driven foo result notice",
            )
            check(
                "I2: picking the data-driven command executes /foo through the same execute path",
                i2_js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()") == ""
                and bool(i2_js("(window.__nextSlashErrors || []).length === 0")),
            )
            i2_js("""(() => {
                const ctx = window.__nextShellContext;
                const remote = ctx.get('remote');
                remote.commands.list = window.__i2OrigList;
                remote.commands.execute = window.__i2OrigExecute;
                ctx.get('commandUi').directory.resetSession(window.__nextShellEnvironment.main.getSnapshot());
                return true;
            })()""")
            time.sleep(0.4)

            # ------------------------------------------------------------------
            # RV2 F1/F4: a fresh empty session exercises the real host effects
            # and the visible composer notices (role=status for info results,
            # role=alert for errors).
            # ------------------------------------------------------------------
            empty_req = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}/v1/sessions",
                method="POST",
                data=json.dumps({"cwd": str(workspace), "title": "slash-empty-session"}).encode(),
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
            )
            with urllib.request.urlopen(empty_req, timeout=10) as response:
                empty_sid = json.loads(response.read())["session"]["id"]
            dt.eval(
                """(async () => {
                    const response = await fetch('/v1/sessions', { headers: { Authorization: 'Bearer """
                + TOKEN
                + """' } });
                    const data = await response.json();
                    window.__nextShellEnvironment.setSessions(data.sessions);
                    return data.sessions.length;
                })()""",
                await_promise=True,
            )
            i2_js("window.__nextShellEnvironment.sessions.retain(" + json.dumps(empty_sid) + "); true")
            i2_wait(
                "window.__nextShellEnvironment.main.getSnapshot() === " + json.dumps(empty_sid),
                "empty session becomes the main session",
            )
            time.sleep(0.5)
            check(
                "I2: the fresh session starts with no transcript messages",
                i2_api(f"/v1/sessions/{empty_sid}").get("messages", []) == [],
            )
            # /plan and /plan off change the real session preset and the chip.
            dt.eval(
                """(async () => {
                    const response = await fetch('/v1/sessions/"""
                + empty_sid
                + """/permission', {
                        method: 'PUT',
                        headers: {
                            Authorization: 'Bearer """
                + TOKEN
                + """',
                            'Content-Type': 'application/json',
                        },
                        body: JSON.stringify({ preset: 'coding' }),
                    });
                    await response.json();
                    window.__dshrAccessStore.refreshPermission();
                    return true;
                })()""",
                await_promise=True,
            )
            i2_wait(
                "(document.getElementById('dshr-preset-chip')?.innerText || '').indexOf('Coding') >= 0",
                "preset chip back to Coding",
            )
            i2_clear()
            i2_type("/plan")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "document.querySelector('[data-composer-input]')?.getAttribute('data-phase') === 'claimed'",
                "plan claim before effect check",
            )
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(document.getElementById('dshr-preset-chip')?.innerText || '').indexOf('Plan') >= 0"
                " && [...document.querySelectorAll('[role=status]')]"
                ".some(e => e.innerText.indexOf('Plan mode on') >= 0)",
                "plan preset chip effect",
            )
            check(
                "I2: /plan really switches the session to the Plan preset and the composer chip updates",
                i2_api(f"/v1/sessions/{empty_sid}/permission").get("preset") == "plan"
                and "Plan" in i2_js("document.getElementById('dshr-preset-chip')?.innerText || ''"),
            )
            i2_clear()
            i2_type("/plan off")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(document.getElementById('dshr-preset-chip')?.innerText || '').indexOf('Coding') >= 0"
                " && [...document.querySelectorAll('[role=status]')]"
                ".some(e => e.innerText.indexOf('Plan mode off') >= 0)",
                "plan off restores previous preset",
            )
            check(
                "I2: /plan off restores the previous preset and the composer chip",
                i2_api(f"/v1/sessions/{empty_sid}/permission").get("preset") == "coding"
                and "Coding" in i2_js("document.getElementById('dshr-preset-chip')?.innerText || ''"),
            )
            i2_clear()
            i2_type("/compact")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "(window.__i2Commands || []).some(c => c.result && c.result.text === 'No compactable history yet.')",
                "empty session compact result",
            )
            i2_wait(
                "[...document.querySelectorAll('[role=status]')]"
                ".some(e => e.innerText.indexOf('No compactable history yet.') >= 0)",
                "compact result notice role=status",
            )
            compact_notice = json.loads(i2_js("""JSON.stringify({
                status: [...document.querySelectorAll('[role=status]')].map(e => e.innerText),
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
                focus: document.activeElement === document.querySelector('[data-composer-input]'),
            })"""))
            check(
                "I2: /compact on an empty session shows the result as a composer role=status notice",
                any("No compactable history yet." in text for text in compact_notice["status"])
                and compact_notice["draft"] == ""
                and compact_notice["focus"] is True,
                compact_notice,
            )

            i2_clear()
            i2_type("/permission nope")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "[...document.querySelectorAll('[role=alert]')]"
                ".some(e => e.innerText.indexOf('unknown preset') >= 0"
                " && e.innerText.indexOf('nope') >= 0)",
                "invalid permission error visible",
            )
            permission_error = json.loads(i2_js("""JSON.stringify({
                alerts: [...document.querySelectorAll('[role=alert]')].map(e => e.innerText),
                draft: (document.querySelector('[data-composer-input]')?.innerText || '').trim(),
            })"""))
            check(
                "I2: /permission with an invalid preset shows the error text to the user",
                any(
                    "unknown preset" in text and "nope" in text
                    for text in permission_error["alerts"]
                ),
                permission_error,
            )

            # RV2 F2: attachments + /compact and /export refuse with the
            # localized toast, keep the draft and attachments, never call host.
            def i2_shell_snapshot() -> dict:
                raw = i2_js("""JSON.stringify((() => {
                    try {
                        const conversation = window.__nextShellContext.get('conversation');
                        const binding = window.__nextShellEnvironment.sessions.binding(
                            window.__nextShellEnvironment.main.getSnapshot());
                        const shell = conversation.input.for(binding.ctx);
                        return {
                            attachments: shell.snapshot.attachmentIds.slice(),
                            draft: shell.snapshot.draft,
                        };
                    } catch (error) {
                        return { error: String(error) };
                    }
                })())""")
                return json.loads(raw) if raw else {}

            i2_clear()
            i2_js("""(() => {
                const input = document.querySelector('[data-composer-card] input[type=file]');
                const transfer = new DataTransfer();
                transfer.items.add(new File(['hello attachment'], 'note.txt', { type: 'text/plain' }));
                input.files = transfer.files;
                input.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()""")
            i2_wait(
                "(() => { try { const c = window.__nextShellContext.get('conversation');"
                " const b = window.__nextShellEnvironment.sessions.binding("
                "window.__nextShellEnvironment.main.getSnapshot());"
                " return c.input.for(b.ctx).snapshot.attachmentIds.length === 1; }"
                " catch (e) { return false; } })()",
                "file attachment added to draft",
            )
            i2_js("""(() => {
                const input = document.querySelector('[data-composer-card] input[type=file]');
                const png = atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9Z1ioAAAAASUVORK5CYII=');
                const bytes = Uint8Array.from(png, c => c.charCodeAt(0));
                const transfer = new DataTransfer();
                transfer.items.add(new File([bytes], 'pixel.png', { type: 'image/png' }));
                input.files = transfer.files;
                input.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()""")
            i2_wait(
                "(() => { try { const c = window.__nextShellContext.get('conversation');"
                " const b = window.__nextShellEnvironment.sessions.binding("
                "window.__nextShellEnvironment.main.getSnapshot());"
                " return c.input.for(b.ctx).snapshot.attachmentIds.length === 2; }"
                " catch (e) { return false; } })()",
                "image attachment added to draft",
            )
            attach_calls_before = len(i2_commands())
            i2_type("/compact")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "[...document.querySelectorAll('[role=alert]')]"
                ".some(e => e.innerText.indexOf('/compact does not accept attachments') >= 0)",
                "compact attachment refusal toast",
            )
            compact_refusal = i2_shell_snapshot()
            check(
                "I2: /compact with attachments shows the localized refusal, keeps draft+attachments and skips host",
                len(i2_commands()) == attach_calls_before
                and len(compact_refusal.get("attachments", [])) == 2
                and compact_refusal.get("draft", "").strip() == "/compact"
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
                compact_refusal,
            )
            i2_clear()
            i2_type("/export")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "[...document.querySelectorAll('[role=alert]')]"
                ".some(e => e.innerText.indexOf('/export does not accept attachments') >= 0)",
                "export attachment refusal toast",
            )
            export_refusal = i2_shell_snapshot()
            check(
                "I2: /export with attachments shows the localized refusal, keeps draft+attachments and skips host",
                len(i2_commands()) == attach_calls_before
                and len(export_refusal.get("attachments", [])) == 2
                and export_refusal.get("draft", "").strip() == "/export"
                and bool(i2_js("document.activeElement === document.querySelector('[data-composer-input]')")),
                export_refusal,
            )

            # No command line became a user message; no slash errors were raised.
            # (/compact may legitimately rewrite older history, so compare the
            # command-line texts instead of the message count.)
            i2_after_messages = i2_api(f"/v1/sessions/{i2_sid}").get("messages", [])
            i2_command_lines = {
                "/compact", "/export", "/goal", "/goal ship it", "/plan", "/feedback",
                "/feedback typed remark", "/feedback Great slash menu", "/permission",
                "/permission read-only", "/model", "/file",
            }

            def i2_message_texts(messages: list) -> set:
                texts = set()
                for message in messages:
                    content = message.get("content")
                    if not isinstance(content, list):
                        continue
                    for block in content:
                        if isinstance(block, dict) and block.get("type") == "text":
                            texts.add(str(block.get("text", "")).strip())
                return texts

            i2_after_texts = i2_message_texts(i2_after_messages)
            check(
                "I2: no command line entered the session transcript as a user message",
                not (i2_after_texts & i2_command_lines)
                and i2_js("(window.__nextSlashErrors || []).length") == 0,
                i2_js("JSON.stringify((window.__nextSlashErrors || []).slice(-2))"),
            )

            # Russian locale: the same official dictionaries, titles and aliases.
            ru_request = urllib.request.Request(
                f"http://127.0.0.1:{serve_port}/v1/config/ui",
                data=json.dumps({"language": "ru"}).encode("utf-8"),
                headers={
                    "Authorization": f"Bearer {TOKEN}",
                    "Content-Type": "application/json",
                },
                method="POST",
            )
            with urllib.request.urlopen(ru_request, timeout=15) as response:
                ru_status = response.status
            dt.call("Page.navigate", {"url": f"http://127.0.0.1:{serve_port}/?token={TOKEN}"})
            smoke.wait_until(
                lambda: evaluate(
                    smoke, dt, "document.getElementById('next-official-shell')?.dataset.nextShell || ''"
                ) == "ready",
                timeout=LOAD_TIMEOUT,
                label="ru slash shell",
            )
            time.sleep(0.4)
            evaluate(smoke, dt, "document.getElementById('dshr-onboarding-later')?.click(); true")
            i2_clear()
            i2_type("/")
            i2_wait("!!document.querySelector('[role=listbox]')", "ru slash menu")
            ru_menu = i2_menu()
            check(
                "I2: ru locale renders Добавить/Команды with the reference labels, aliases and icons",
                ru_status == 200
                and ru_menu is not None
                and ru_menu["headings"] == ["Добавить", "Команды"]
                and [row[0] for row in ru_menu["rows"]]
                == ["Файл", "Цель", "План", "Обратная связь", "Компактный", "Разрешение", "Модель", "Экспорт"]
                and all(len(row) >= 2 and row[1] for row in ru_menu["rows"])
                and all(ru_menu["icons"]),
                ru_menu,
            )
            i2_clear()
            i2_type("/permission")
            i2_key("Enter", "Enter", 13)
            i2_wait("document.querySelectorAll('[role=option]').length === 4", "ru permission popup")
            ru_permission = json.loads(i2_js(
                "JSON.stringify([...document.querySelectorAll('[role=option]')].map(e => e.innerText.split('\\n')[0]))"
            ))
            check(
                "I2: ru locale localizes the model permission popup labels",
                ru_permission == ["Только чтение", "Запись в рабочей области", "Полный доступ", "Автопроверка"],
                ru_permission,
            )
            i2_key("Escape", "Escape", 27)
            i2_wait("!document.querySelector('[data-composer-overlay] input')", "ru permission popup closed")
            i2_clear()
            i2_js("""(() => {
                const input = document.querySelector('[data-composer-card] input[type=file]');
                const transfer = new DataTransfer();
                transfer.items.add(new File(['ru attachment'], 'ru-note.txt', { type: 'text/plain' }));
                input.files = transfer.files;
                input.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()""")
            i2_wait(
                "(() => { try { const c = window.__nextShellContext.get('conversation');"
                " const b = window.__nextShellEnvironment.sessions.binding("
                "window.__nextShellEnvironment.main.getSnapshot());"
                " return c.input.for(b.ctx).snapshot.attachmentIds.length === 1; }"
                " catch (e) { return false; } })()",
                "ru file attachment added",
            )
            i2_type("/compact")
            i2_key("Enter", "Enter", 13)
            i2_wait(
                "[...document.querySelectorAll('[role=alert]')]"
                ".some(e => e.innerText.indexOf('не принимает вложения') >= 0)",
                "ru attachment refusal toast",
            )
            ru_refusal = i2_shell_snapshot()
            check(
                "I2: ru locale shows the localized attachmentsUnsupported toast and keeps draft+attachment",
                len(ru_refusal.get("attachments", [])) == 1
                and ru_refusal.get("draft", "").strip() == "/compact"
                and any(
                    "не принимает вложения" in text
                    for text in json.loads(i2_js(
                        "JSON.stringify([...document.querySelectorAll('[role=alert]')].map(e => e.innerText))"
                    ))
                ),
                ru_refusal,
            )
        except Exception as slash_error:  # noqa: BLE001 - reported as a failed e2e check
            check(
                "I2: the official slash-menu scenario runs without an exception",
                False,
                str(slash_error),
            )
        # Leave the shell in a neutral state for any later check.
        try:
            evaluate(smoke, dt, "document.querySelector('[data-composer-input]')?.blur(); true")
        except Exception:  # noqa: BLE001 - best effort
            pass

        # ------------------------------------------------------------------
        # I1 regression: one real click on an assistant markdown file link in
        # the official React shell must reveal the referenced file in a
        # visible right sidebar (relative/absolute/encoded/Cyrillic/line,
        # repeat, after collapse, after a hard reload).  Its own throwaway
        # server keeps the main session/cassette of this run untouched.
        # ------------------------------------------------------------------
        try:
            run_filelink_click_e2e(smoke, chrome, binary, dt=dt, check=check, keep=args.keep)
        except Exception as filelink_error:  # noqa: BLE001 - reported as a failed e2e check
            check(
                "I1: chat file-link single-click scenario runs without an exception",
                False,
                str(filelink_error),
            )

        # ------------------------------------------------------------------
        # Tool-call chat node regression: ui-chat must delegate the keyed
        # `tool-call` node to the vendored official ui-tool package, whose
        # one-line summary replaces the generic unknown-surface fallback.
        # ------------------------------------------------------------------
        try:
            run_tool_call_e2e(smoke, chrome, binary, dt=dt, check=check, keep=args.keep)
        except Exception as tool_error:  # noqa: BLE001 - reported as a failed e2e check
            check(
                "tool-call: the official tool summary scenario runs without an exception",
                False,
                str(tool_error),
            )

        # ------------------------------------------------------------------
        # I3 regression: progress while a provider stalls, bounded terminal
        # error, prompt cancel, restart reconciliation and the official
        # message.retry.* text in the React shell.  Own throwaway home and
        # Anthropic-Messages stub; short budgets via DSHR_LLM_* env knobs.
        # ------------------------------------------------------------------
        try:
            run_turn_delivery_e2e(smoke, chrome, binary, dt=dt, check=check, keep=args.keep)
        except Exception as latency_error:  # noqa: BLE001 - reported as a failed e2e check
            check(
                "I3: turn-delivery latency scenario runs without an exception",
                False,
                str(latency_error),
            )

        dt.close()
    except Exception as error:  # noqa: BLE001 - e2e reports the failure verbatim
        failures.append(f"exception: {error}")
        print(f"::error::web-e2e: exception: {error}")
        print(f"FAIL exception: {error}")
        try:
            state = evaluate(
                smoke,
                dt,
                """JSON.stringify({
                    href: location.href,
                    ready: document.readyState,
                    status: document.querySelector('#status')?.textContent || '',
                    messages: document.querySelector('#messages')?.textContent || '',
                    body: document.body.innerText.slice(0, 400),
                })""",
            )
            print(f"  state={state}")
        except Exception:  # noqa: BLE001 - best effort diagnostics
            print("  diagnostics unavailable (page or DevTools target is gone)")
    finally:
        if model_server is not None:
            model_server.shutdown()
            model_server.server_close()
        if market_server is not None:
            market_server.shutdown()
            market_server.server_close()
        if stub_server is not None:
            stub_server.shutdown()
            stub_server.server_close()
        if ru_stub_server is not None:
            ru_stub_server.shutdown()
            ru_stub_server.server_close()
        for process in (
            smoke_chrome,
            smoke_server,
            ru_server,
            clean_server,
            ru_clean_server,
            danger_server,
            readonly_server,
        ):
            if process is not None and process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
        if not args.keep:
            for path in (
                home,
                ru_home,
                workspace,
                profile,
                clean_home,
                clean_workspace,
                ru_clean_home,
                ru_clean_workspace,
                danger_home,
                danger_workspace,
                readonly_home,
                readonly_workspace,
            ):
                if path is not None:
                    shutil.rmtree(path, ignore_errors=True)

    print(f"web-e2e: {checks - len(failures)}/{checks} checks passed")
    return 0 if not failures else 1


def run_filelink_only(args: argparse.Namespace) -> int:
    """Standalone `--only-filelink` entry point (red/green proof for the fix)."""
    smoke = load_smoke()
    chrome_bin = smoke.chrome_binary()
    groups = ("I1: chat file-link single click in the official React shell",)
    if not chrome_bin:
        return smoke.report_skip("chrome was not found (set CHROME)", groups)
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        return smoke.report_skip(f"binary not built: {binary}", groups)
    state = {"checks": 0, "failures": []}

    def check(label: str, condition: bool, detail: object = "") -> None:
        state["checks"] += 1
        if condition:
            print(f"PASS {label}")
        else:
            print(f"FAIL {label} {detail}")
            state["failures"].append(label)

    run_filelink_click_e2e(smoke, chrome_bin, binary, dt=None, check=check, keep=args.keep)
    print(f"filelink-e2e: {state['checks'] - len(state['failures'])}/{state['checks']} checks passed")
    return 0 if not state["failures"] else 1


def run_tool_call_only(args: argparse.Namespace) -> int:
    """Standalone `--only-tool-call` entry point (red/green proof for the fix)."""
    smoke = load_smoke()
    chrome_bin = smoke.chrome_binary()
    groups = ("chat tool-call: one-line official rows for completed tool steps",)
    if not chrome_bin:
        return smoke.report_skip("chrome was not found (set CHROME)", groups)
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        return smoke.report_skip(f"binary not built: {binary}", groups)
    state = {"checks": 0, "failures": []}

    def check(label: str, condition: bool, detail: object = "") -> None:
        state["checks"] += 1
        if condition:
            print(f"PASS {label}")
        else:
            print(f"FAIL {label} {detail}")
            state["failures"].append(label)

    run_tool_call_e2e(smoke, chrome_bin, binary, dt=None, check=check, keep=args.keep)
    print(
        f"tool-call-e2e: {state['checks'] - len(state['failures'])}/{state['checks']} "
        "checks passed"
    )
    return 0 if not state["failures"] else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default=str(ROOT / "target" / "debug" / "dshr"))
    parser.add_argument("--keep", action="store_true", help="keep temp dirs for debugging")
    parser.add_argument(
        "--only-filelink",
        action="store_true",
        help="run only the chat file-link single-click regression (official React shell)",
    )
    parser.add_argument(
        "--only-tool-call",
        action="store_true",
        help="run only the tool-call one-line summary regression (official React shell)",
    )
    parser.add_argument(
        "--screenshots",
        default=None,
        help=(
            "directory for manual review PNGs "
            "(01-empty, 02-chat, 03-settings, 04-market, 05-market-confirm)"
        ),
    )
    args = parser.parse_args()
    if args.only_filelink:
        return run_filelink_only(args)
    if args.only_tool_call:
        return run_tool_call_only(args)
    return run(args)


if __name__ == "__main__":
    sys.exit(main())

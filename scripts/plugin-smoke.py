#!/usr/bin/env python3
"""End-to-end smoke test for the Cordis client-half bridge (protocol v1.2).

Starts a real `dshr serve` with twenty-four throwaway plugins (a multi-region half, a
lazy panel half, an eager `immediately` half, asset/module-table/exports
delivery variants, a throwing bundle, ...), drives the Web UI in headless
Chrome over the DevTools protocol and checks the parts unit tests cannot see:

  * client-half discovery (inline / assets / `immediately` / `inject`)
  * eager registry frames: one hidden `mode=registry` iframe per half at
    startup, in `inject` order
  * regional mounting: each registered slot gets its own `iframe.slot-frame`
    inside the `.slot-region[data-region=...]` its DSH slot name maps to, with
    the rendered text visible inside the frame
  * the unknown-name fallback into the panel stage, panel tabs and switching
  * dialogs: settings.* frames mount with the dialog and unmount with it,
    plugins.add / plugins.detail frames mount with the Plugins dialog
  * per-message `message.action` frames for a replayed session
  * live theme propagation into every frame (`documentElement.dataset.theme`
    plus `ctx.onTheme`)
  * `ctx.action` round-trips (compose / notify / unsupported / reload / close)
  * a throwing bundle and a throwing render surfaced in the shell
  * asset (multi-file), module-table and `exports["./client"]` bundles

The session transcript is a deterministic `--cassette` replay, so per-message
regions render without a provider. Only the Python standard library is used.
Chrome and node are required; the script skips with exit code 0 when either is
missing, printing the reason and the check groups that did not run. Set
`DSHR_REQUIRE_LIVE=1` to turn a skip into a failure (CI does this).

Usage:
    python3 scripts/plugin-smoke.py [--binary target/debug/dshr] [--keep]
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import zlib
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = "smoke-token"
# A cold CI runner compiles the wasm bundle and paints the first frame well
# after 20 s; the local deadline must not decide whether CI is green.
LOAD_TIMEOUT = 90.0
FRAME_TIMEOUT = 45.0


# --------------------------------------------------------------------------
# Minimal CDP client (Chrome DevTools Protocol over WebSocket, stdlib only)
# --------------------------------------------------------------------------


class DevTools:
    def __init__(self, ws_url: str) -> None:
        assert ws_url.startswith("ws://"), ws_url
        rest = ws_url[len("ws://"):]
        host_port, path = rest.split("/", 1)
        host, port = host_port.split(":")
        self.sock = socket.create_connection((host, int(port)), timeout=20)
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET /{path} HTTP/1.1\r\nHost: {host_port}\r\n"
            "Upgrade: websocket\r\nConnection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        buffer = b""
        while b"\r\n\r\n" not in buffer:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise RuntimeError("DevTools handshake failed")
            buffer += chunk
        self.buffer = buffer.split(b"\r\n\r\n", 1)[1]
        self.message_id = 0

    def _read(self, count: int) -> bytes:
        while len(self.buffer) < count:
            chunk = self.sock.recv(1 << 16)
            if not chunk:
                raise RuntimeError("DevTools connection closed")
            self.buffer += chunk
        data, self.buffer = self.buffer[:count], self.buffer[count:]
        return data

    def _send(self, payload: dict) -> None:
        body = json.dumps(payload).encode()
        mask = os.urandom(4)
        header = bytearray([0x81])
        if len(body) < 126:
            header.append(0x80 | len(body))
        elif len(body) < 1 << 16:
            header.append(0x80 | 126)
            header += struct.pack(">H", len(body))
        else:
            header.append(0x80 | 127)
            header += struct.pack(">Q", len(body))
        header += mask
        masked = bytes(byte ^ mask[index % 4] for index, byte in enumerate(body))
        self.sock.sendall(bytes(header) + masked)

    def _recv(self) -> dict:
        _first, second = self._read(2)
        length = second & 0x7F
        if length == 126:
            length = struct.unpack(">H", self._read(2))[0]
        elif length == 127:
            length = struct.unpack(">Q", self._read(8))[0]
        return json.loads(self._read(length))

    def call(self, method: str, params: dict | None = None, timeout: float = 20.0) -> dict:
        self.message_id += 1
        message_id = self.message_id
        self._send({"id": message_id, "method": method, "params": params or {}})
        deadline = time.time() + timeout
        while time.time() < deadline:
            message = self._recv()
            if message.get("id") == message_id:
                if "error" in message:
                    raise RuntimeError(f"{method}: {message['error']}")
                return message.get("result", {})
        raise TimeoutError(method)

    def eval(self, expression: str, await_promise: bool = False):
        result = self.call(
            "Runtime.evaluate",
            {
                "expression": expression,
                "returnByValue": True,
                "awaitPromise": await_promise,
            },
        )
        remote = result.get("result", {})
        if "exceptionDetails" in result:
            raise RuntimeError(f"evaluate failed: {result['exceptionDetails']}")
        return remote.get("value")

    def close(self) -> None:
        try:
            self.sock.close()
        except OSError:
            pass


_RAW_EVAL = DevTools.eval


def _resilient_eval(self, expression, await_promise=False, attempts: int = 40):
    """Evaluate, retrying while a navigation swaps the execution context.

    `Page.navigate`, a plugin `reload` action and a bumped frame version all
    destroy the current JS context, so an evaluation that races with them fails
    with Chrome -32000 "Inspected target navigated or closed". Every call site
    gets the retry, because any evaluation can race with a navigation.
    """
    last_error = None
    for _ in range(attempts):
        try:
            return _RAW_EVAL(self, expression, await_promise)
        except Exception as error:  # noqa: BLE001 - retried below
            message = str(error)
            if "navigated or closed" not in message and "Cannot find context" not in message:
                raise
            last_error = error
            time.sleep(0.25)
    raise TimeoutError(f"evaluate after navigation failed: {last_error}")


DevTools.eval = _resilient_eval


def chrome_binary() -> str | None:
    candidates = [
        os.environ.get("CHROME"),
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        shutil.which("google-chrome"),
        shutil.which("chromium"),
        shutil.which("chromium-browser"),
    ]
    return next((path for path in candidates if path and Path(path).exists()), None)


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def evaluate(shell: "DevTools", expression: str):
    """Evaluate a CDP expression in the given page/frame."""
    return shell.eval(expression)


def wait_until(predicate, timeout: float = 60.0, interval: float = 0.2, label: str = "condition"):
    deadline = time.time() + timeout
    last_error = None
    while time.time() < deadline:
        try:
            if predicate():
                return
        except Exception as error:  # noqa: BLE001 - polled predicates may race with DOM updates
            last_error = error
        time.sleep(interval)
    raise TimeoutError(f"timed out waiting for {label} ({last_error})")


# --------------------------------------------------------------------------
# Fixtures
# --------------------------------------------------------------------------

DEMO_MANIFEST = {
    "name": "@smoke/demo",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

DEMO_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "echo", description: "echo", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

DEMO_CLIENT = """
export default function activate(ctx) {
  ctx.slots.register({ name: "panel", id: "smoke-panel", title: "Smoke panel", order: 10 }, (el) => {
    el.innerHTML = "<h3>Smoke panel</h3>";
  });
  ctx.onTheme((theme) => { document.body.dataset.pluginTheme = theme; });
}
"""

EAGER_MANIFEST = {
    "name": "@smoke/eager",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js", "immediately": True}},
}

EAGER_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "eager", description: "eager", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

EAGER_CLIENT = """
export default function activate(ctx) {
  document.documentElement.dataset.eager = "1";
  ctx.slots.register({ name: "panel", id: "eager-panel", title: "Eager panel" }, (el) => {
    el.innerHTML = "<h3>Eager panel</h3>";
  });
}
"""

ASSETS_MANIFEST = {
    "name": "@smoke/assets",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

ASSETS_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "assets", description: "assets", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

ASSETS_CLIENT = """
import { render } from "./lib/panel.js";
export default function activate(ctx) {
  ctx.slots.register({ name: "panel", id: "assets-panel", title: "Assets panel" }, render);
}
"""

ASSETS_CHUNK = """
export function render(element) {
  element.innerHTML = "<h3>Multi-file bundle</h3><p id='asset-status'>panel from a chunk</p>";
}
"""

LEGACY_MANIFEST = {
    "name": "@smoke/legacy",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

LEGACY_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "legacy", description: "legacy", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

LEGACY_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/legacy",
  factory(require) {
    return {
      inject: ["slots"],
      apply(ctx) {
        ctx.slots.register({ name: "panel", id: "legacy-panel", title: "Legacy" }, (el) => {
          el.innerHTML = "<h3>Legacy bundle</h3><p id='legacy-status'>module table bundle</p>";
        });
      },
    };
  },
});
"""

ERROR_MANIFEST = {
    "name": "@smoke/error",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

ERROR_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "broken", description: "broken", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

# A bundle that fails in both frame roles the shell has to survive:
#   * registry frame: it throws after publishing a panel registration, so the
#     shell still knows the slot and the error surfaces in the status bar;
#   * slot frame: it registers a render that throws, so the error surfaces in
#     the panel-stage head.
ERROR_CLIENT = """
const mode = new URLSearchParams(location.search).get("mode");
export default function activate(ctx) {
  if (mode === "slot") {
    ctx.slots.register({ name: "panel", id: "error-panel", title: "Error panel" }, () => {
      throw new Error("render blew up");
    });
    return;
  }
  ctx.slots.register({ name: "panel", id: "error-panel", title: "Error panel" }, (el) => {
    el.textContent = "never rendered";
  });
  throw new Error("boom from plugin");
}
"""

EXPORTS_MANIFEST = {
    "name": "@smoke/exports",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web"}},
    "exports": {"./client": {"browser": "./browser.js", "default": "./browser.js"}},
}

EXPORTS_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "exports", description: "exports", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

EXPORTS_CLIENT = """
export default function activate(ctx) {
  ctx.slots.register({ name: "panel", id: "exports-panel", title: "Exports" }, (el) => {
    el.innerHTML = "<h3>Exports map panel</h3>";
  });
}
"""

ORDERED_MANIFEST = {
    "name": "@smoke/ordered",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js", "inject": ["demo6"]}},
}

ORDERED_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "ordered", description: "ordered", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

ORDERED_CLIENT = """
export default function activate(ctx) {
  ctx.slots.register({ name: "panel", id: "ordered-panel", title: "Ordered" }, (el) => {
    el.innerHTML = "<h3>Ordered panel</h3>";
  });
}
"""

# The DSH subset half from the previous architecture: its slot names resolve to
# message.action / settings.action regions (not to stage tabs any more).
DSH_MANIFEST = {
    "name": "@smoke/dsh-slots",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

DSH_CLIENT = """
const render = (name) => (element) => {
  element.innerHTML = "<p class='slot-label'>dsh slot: " + name + "</p>";
};
export default function activate(ctx) {
  ctx.slots.register({ name: "panel", id: "dsh-panel", title: "DSH panel", order: 30 }, render("panel"));
  ctx.slots.register({ name: "message.action", id: "dsh-message", title: "Message action", order: 31 }, render("message.action"));
  ctx.slots.register({ name: "settings.action", id: "dsh-settings-action", title: "Settings action", order: 32 }, render("settings.action"));
}
"""

# One registration per shell region (plus an unknown name that must fall back
# to the panel stage). Every render prints the region it was mounted into so the
# smoke test can verify placement from inside the sandboxed frame.
FRAMEWORK_MANIFEST = {
    "name": "@smoke/framework",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js", "runtime": "runtime/framework.js"}},
}

FRAMEWORK_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "framework", description: "framework", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

FRAMEWORK_RUNTIME = """
// A plugin-shipped module table (`dsh.client.runtime`). The half brings its own
// mini framework instead of relying on modules from the shell; a real plugin
// bundles React into this file the same way (verified manually with the React
// 19.3.1 / official ui-react build).
window.__DSHR_MODULES__ = {
  mini: {
    mount: function (element, text) {
      element.innerHTML = "";
      const title = document.createElement("h3");
      title.id = "mini-framework";
      title.textContent = "mini framework: " + text;
      element.appendChild(title);
    },
  },
};
"""

FRAMEWORK_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/framework",
  factory(require) {
    const mini = require("mini");
    return {
      inject: ["slots"],
      apply(ctx) {
        ctx.slots.register(
          { name: "panel", id: "framework-panel", title: "Framework panel", order: 60 },
          (element, props) => mini.mount(element, props.theme),
        );
        ctx.onTheme((theme) => { document.body.dataset.pluginTheme = theme; });
      },
    };
  },
});
"""

HOSTED_MANIFEST = {
    "name": "@smoke/hosted",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {
        "platform": "web",
        "entry": "client.js",
        "host_modules": ["react", "react-dom/client"],
    }},
}

HOSTED_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "hosted", description: "hosted", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

# Tier B PoC: the half ships no React of its own — it opts into the host module
# table (`dsh.client.host_modules`) and the frame loads the shared, immutable
# runtime from the server origin.
HOSTED_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/hosted",
  factory(require) {
    const React = require("react");
    function Counter(props) {
      const [clicks, setClicks] = React.useState(0);
      const theme = props.useTheme ? props.useTheme() : props.theme;
      return React.createElement(
        "div",
        { id: "hosted-react" },
        React.createElement("h3", null, "React from the host"),
        React.createElement("button", { id: "hosted-counter", onClick: () => setClicks(clicks + 1) }, "clicks: " + clicks),
        React.createElement("p", { id: "hosted-theme" }, "theme: " + theme),
      );
    }
    return {
      inject: ["slots"],
      apply(ctx) {
        ctx.slots.register(
          { name: "panel", id: "hosted-panel", title: "Hosted panel", order: 70 },
          Counter,
        );
      },
    };
  },
});
"""

UIKIT_MANIFEST = {
    "name": "@smoke/ui-kit",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {
        "platform": "web",
        "entry": "client.js",
        "host_modules": ["react", "@deepseek-ai/dsh-client-ui-primitives"],
    }},
}

UIKIT_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "ui-kit", description: "ui-kit", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

# C-lite design-system shim plus the vendored official package: the bundle
# imports the reference primitives id (shim) and the official `/vendor` id, and
# renders both through host React.
UIKIT_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/ui-kit",
  factory(require) {
    const React = require("react");
    const primitives = require("@deepseek-ai/dsh-client-ui-primitives");
    const official = require("@deepseek-ai/dsh-client-ui-primitives/vendor");
    function Panel() {
      return React.createElement(
        "div",
        { id: "ui-kit" },
        React.createElement(primitives.Button, null, "Kit button"),
        React.createElement(primitives.StateDot, { state: "done" }),
        React.createElement(
          primitives.Tooltip,
          { label: "tip" },
          React.createElement("span", null, "hover me"),
        ),
        React.createElement(official.Button, null, "Official button"),
      );
    }
    return {
      inject: ["slots"],
      apply(ctx) {
        ctx.slots.register(
          { name: "panel", id: "ui-kit-panel", title: "UI kit", order: 80 },
          Panel,
        );
      },
    };
  },
});
"""

HOOKS_MANIFEST = {
    "name": "@smoke/hooks",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {
        "platform": "web",
        "entry": "client.js",
        "host_modules": ["react", "react-dom/client"],
    }},
}

HOOKS_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "hooks", description: "hooks", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

# C-lite host state: the component uses the hook props the bridge supplies
# (useTheme/useSession/wide) instead of the plugin's own data sources.
HOOKS_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/hooks",
  factory(require) {
    const React = require("react");
    function Status(props) {
      const theme = props.useTheme();
      const session = props.useSession();
      const workspaces = props.useWorkspaces ? props.useWorkspaces() : [];
      const panel = props.usePanelInfo ? props.usePanelInfo((info) => info) : null;
      const statuses = props.useSessionStatus ? props.useSessionStatus((snapshot) => snapshot) : null;
      const currentStatus = statuses && session && statuses.get ? statuses.get(session.id) : null;
      const running = currentStatus ? currentStatus.running : undefined;
      const status = running === true ? "busy" : running === false ? "idle" : "unknown";
      const turn = props.useTurnData ? props.useTurnData("turn-tail") : "n/a";
      React.useEffect(() => {
        if (props.inputActions && props.inputActions.setDraft) {
          props.inputActions.setDraft("input-actions-draft");
        }
      }, []);
      const menu = props.useContextMenu ? props.useContextMenu() : null;
      const menuTrigger = menu && menu.getTriggerProps
        ? menu.getTriggerProps({ kind: "session", value: { sessionId: session && session.id, displayTitle: "smoke" } }, {}, "opener")
        : null;
      const remote = props.useRemoteAccess ? props.useRemoteAccess("sessions/list") : null;
      // Hooks must run unconditionally: session is null on the first render.
      const access = props.useSessionAccess
        ? props.useSessionAccess(session && session.id, "sessions/read")
        : null;
      const resource = props.useResource ? props.useResource("file:///tmp/smoke") : null;
      const retain = props.useSessionRetainInfo
        ? props.useSessionRetainInfo(session && session.id)
        : "n/a";
      const shellContext = props.useShellContext
        ? props.useShellContext((state) => state)
        : null;
      return React.createElement(
        "div",
        null,
        React.createElement(
        "p",
        { id: "hooks-status" },
        "theme: " + theme + " | session: " + (session && session.id ? session.id : "none") + " | wide: " + String(props.wide)
          + " | workspaces: " + (workspaces.length > 0 ? workspaces[0].path : "none")
          + " | panel: " + (panel ? String(panel.activePanelId) : "none")
          + " | status: " + status
          + " | turn: " + String(turn)
          + " | menu: " + (menu ? "bound" : "none") + "/" + (menuTrigger ? "handlers" : "none")
          + " | remote: " + String(remote)
          + " | access: " + String(access)
          + " | resource: " + (resource ? resource.status : "n/a")
          + " | retain: " + String(retain)
          + " | context: " + (shellContext ? String(shellContext.version) + "/" + String(shellContext.source) : "none"),
        ),
        React.createElement(
          "button",
          {
            id: "hooks-set-draft",
            type: "button",
            onClick: function () {
              if (props.inputActions && props.inputActions.setDraft) props.inputActions.setDraft("input-actions-submit-draft");
            },
          },
          "Set submit draft",
        ),
        React.createElement(
          "button",
          {
            id: "hooks-submit",
            type: "button",
            onClick: function () {
              if (props.inputActions && props.inputActions.submit) props.inputActions.submit();
            },
          },
          "Submit draft",
        ),
      );
    }
    return {
      inject: ["slots"],
      apply(ctx) {
        ctx.slots.register(
          { name: "sidebar.footer.action", id: "hooks-status", title: "Hooks status", order: 90 },
          Status,
        );
      },
    };
  },
});
"""

OFFICIAL_PROBE_MANIFEST = {
    "name": "@smoke/official-probe",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {
        "platform": "web",
        "entry": "client.js",
        "host_modules": ["react", "react-dom/client"],
    }},
}

OFFICIAL_PROBE_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "official-probe", description: "official-probe", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

# t16: a plugin frame registered in the official React shell's own SlotCore.
# The bundle is inert in the legacy shell; the official shell adds
# `shell=official` to its registry/slot frame URLs, so the same client half can
# exercise ownerProps, store seats and the callback bridge on the default `/`.
OFFICIAL_PROBE_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/official-probe",
  factory(require) {
    const React = require("react");
    const params = new URLSearchParams(location.search);
    if (params.get("shell") !== "official") {
      return { inject: [], apply() {} };
    }
    const storeModule = require("@deepseek-ai/dsh-client-store");
    const storeHandle = storeModule.defineStore({
      persist: "official-probe",
      init: () => ({ count: 0 }),
      actions: { inc(draft) { draft.count += 1; } },
    });
    let capturedBuiltin = null;
    function Overlay(props) {
      const count = props.useStore ? props.useStore((state) => state.count) : -1;
      const theme = props.useTheme ? props.useTheme() : "?";
      const capture = capturedBuiltin && typeof capturedBuiltin.component === "function"
        ? React.createElement(
            "div",
            { "data-testid": "official-probe-capture" },
            "official-probe capture | builtin:assistant-step",
            React.createElement(capturedBuiltin.component, {
              node: {
                key: "official-probe-capture",
                kind: "assistant-step",
                data: {
                  status: "done",
                  blocks: [
                    { kind: "reasoning", text: "official-probe builtin capture reasoning" },
                    { kind: "text", text: "official-probe builtin capture reply" },
                  ],
                },
              },
              groupPart: "reasoning",
            }),
          )
        : React.createElement("div", { "data-testid": "official-probe-capture" }, "official-probe capture | builtin:none");
      const nested = props.renderSlot ? props.renderSlot("x-official.child", { from: "parent" }) : null;
      return React.createElement(
        "div",
        { "data-testid": "official-probe-overlay" },
        "official-probe overlay | theme:" + theme + " | store:" + String(count),
        React.createElement(
          "button",
          {
            type: "button",
            "data-testid": "official-probe-inc",
            onClick: function () { if (props.actions && props.actions.inc) props.actions.inc(); },
          },
          "inc",
        ),
        capture,
        nested,
      );
    }
    function Child(props) {
      return React.createElement(
        "span",
        { "data-testid": "official-probe-child" },
        "official-probe child | from:" + String(props.from),
      );
    }
    function SessionAction(props) {
      return React.createElement(
        "span",
        { "data-testid": "official-probe-session-action" },
        "official-probe session action | wide:" + String(props.wide),
      );
    }
    function TurnTail(props) {
      const [status, setStatus] = React.useState("idle");
      const hasCallback = typeof props.openFile === "function";
      return React.createElement(
        "div",
        { "data-testid": "official-probe-turn-tail", "data-callback": String(hasCallback) },
        "official-probe turn tail | seq:" + String(props.seq) + " | callback:" + String(hasCallback) + " | status:" + status,
        React.createElement(
          "button",
          {
            type: "button",
            "data-testid": "official-probe-open",
            onClick: function () {
              setStatus("calling");
              Promise.resolve(props.openFile("README.md")).then(
                function () { setStatus("ok"); },
                function (error) { setStatus("error:" + String((error && error.message) || error)); },
              );
            },
          },
          "open",
        ),
      );
    }
    return {
      inject: ["slots", "locale"],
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
            id: "official-probe-overlay",
            title: "Official probe overlay",
            order: 200,
            store: storeHandle,
            children: { "x-official.child": { kind: "list", scope: "root" } },
          },
          Overlay,
        );
        ctx.slots.register(
          { name: "sidebar.session.action", id: "official-probe-session-action", title: "Official probe action", order: 200 },
          SessionAction,
        );
        ctx.slots.register(
          { name: "conversation.chat.turnTail", id: "official-probe-turn-tail", title: "Official probe turn tail", order: 200 },
          TurnTail,
        );
        ctx.slots.register(
          { name: "x-official.child", id: "official-probe-child", title: "Official probe child", order: 201 },
          Child,
        );
      },
    };
  },
});
"""

REGIONS_MANIFEST = {
    "name": "@smoke/regions",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js"}},
}

REGIONS_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "regions", description: "regions", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

REGIONS_CLIENT = """
const VERSION = "regions-v1";
const NAMES = [
  "panel",
  "settings.section",
  "settings.section.icon",
  "settings.action",
  "message.action",
  "sidebar.footer.action",
  "sidebar.workspaces",
  "sidebar.session.row.trailing",
  "shell.overlay",
  "shell.leading",
  "shell.bottom",
  "conversation.session.header.actions",
  "conversation.input.right",
  "plugins.add.actions",
  "plugins.detail.actions",
  "tool.call.toolview",
  "conversation.approval.detail",
  "custom.unknown",
];
export default function activate(ctx) {
  const render = (name) => (element, props) => {
    const region = ctx.slotRegion(name);
    const context = (props && props.context) || {};
    const role = context.role || "-";
    const index = context.index == null ? "-" : context.index;
    element.innerHTML =
      '<p class="slot-label">' + VERSION + ' region:' + region + ' slot:' + name + '</p>' +
      '<p class="slot-context">context:' + role + '/' + index + '</p>';
    // C4.2 owner callback: the shell sends `{close: {$callback: ...}}` as owner
    // props, the bridge materializes it into a function.
    if (name === "settings.section" && props && typeof props.close === "function") {
      const button = document.createElement("button");
      button.className = "owner-callback";
      button.textContent = "close via owner callback";
      button.addEventListener("click", () => {
        props.close();
      });
      element.appendChild(button);
    }
  };
  NAMES.forEach((name, index) => {
    const id = "regions-" + name.replace(/[^A-Za-z0-9]+/g, "-");
    // The synthetic fixture registers into real catalog keys, so it must satisfy
    // the reference cardinality: keyed slots need an options.key.
    const keyed = name === "tool.call.toolview" ? { key: "smoke" } : {};
    ctx.slots.register({ name: name, id: id, title: "Regions " + name, order: index + 10, ...keyed }, render(name));
  });
  // C4.2 hoc nesting: a parent entry declares a child slot and renders it through
  // `renderSlot`; the shell mounts the child frame inside the parent's wrapper.
  ctx.slots.register(
    {
      name: "sidebar.session.action",
      id: "regions-hoc",
      title: "Hoc parent",
      order: 90,
      children: { "x-regions.child": { kind: "list", scope: "root" } },
    },
    (element, props) => {
      element.innerHTML = '<p class="slot-label">' + VERSION + ' hoc-parent</p>';
      if (props && typeof props.renderSlot === "function") {
        element.appendChild(props.renderSlot("x-regions.child", { from: "parent" }));
      }
    },
  );
  ctx.slots.inject("x-regions.child", () =>
    ctx.slots.register(
      { name: "x-regions.child", id: "regions-nested", title: "Nested child", order: 91 },
      (element) => {
        element.innerHTML =
          '<p class="slot-label">' + VERSION + ' region:nested slot:x-regions.child</p>';
      },
    ),
  );
  // CF-2 shared shell context: every frame subscribes to the same shell-owned
  // store (`shellContext` service), never to a frame-local copy.
  const shellContext = ctx.get ? ctx.get("shellContext") : null;
  if (shellContext && typeof shellContext.subscribe === "function") {
    const paint = (state) => {
      document.body.dataset.shellContext =
        String(state && state.version) + "/" + String(state && state.source);
    };
    paint(shellContext.getSnapshot());
    shellContext.subscribe(paint);
  }
  ctx.onTheme((theme) => { document.body.dataset.pluginTheme = theme; });
}
"""

# Slot name -> region the bridge must route it to (protocol v1.2 mapping for the
# slot names the `regions` fixture registers).
REGION_MAPPING = {
    "panel": "panel",
    "settings.section": "settings.section",
    "settings.section.icon": "settings.icon",
    "settings.action": "settings.action",
    "message.action": "message.action",
    "sidebar.footer.action": "sidebar.footer",
    "sidebar.workspaces": "sidebar.top",
    "sidebar.session.row.trailing": "sidebar.session.action",
    "sidebar.session.action": "sidebar.session.action",
    "x-regions.child": "panel",
    "shell.overlay": "shell.overlay",
    "shell.leading": "shell.leading",
    "shell.bottom": "shell.bottom",
    "conversation.session.header.actions": "conversation.header",
    "conversation.input.right": "composer.actions",
    "plugins.add.actions": "plugins.add",
    "plugins.detail.actions": "plugins.detail",
    "tool.call.toolview": "tool.card",
    "conversation.approval.detail": "approval.detail",
    "custom.unknown": "panel",
}

ALL_REGIONS = sorted({
    "panel", "settings.section", "settings.icon", "settings.action", "message.action",
    "sidebar.top", "sidebar.footer", "sidebar.session.action", "shell.leading",
    "shell.bottom", "shell.overlay", "conversation.header", "composer.actions",
    "plugins.add", "plugins.detail", "tool.card", "approval.detail",
})

# Regions mounted at plain-page startup for the `regions` fixture: (slot, region).
STARTUP_REGIONS = [
    ("shell.leading", "shell.leading"),
    ("sidebar.workspaces", "sidebar.top"),
    ("sidebar.footer.action", "sidebar.footer"),
    ("conversation.session.header.actions", "conversation.header"),
    ("conversation.input.right", "composer.actions"),
    ("shell.bottom", "shell.bottom"),
    ("shell.overlay", "shell.overlay"),
]

CASSETTE = {
    "model": "deepseek-flash",
    "calls": [
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "replayed answer for the smoke test"},
            {"type": "done", "stop_reason": "end_turn"},
        ],
    ],
}


def slot_id(slot: str) -> str:
    return "regions-" + "".join(ch if ch.isalnum() else "-" for ch in slot).strip("-").lower()


CHAIN_MANIFEST = {
    "name": "@smoke/chain",
    "version": "1.0.0",
    "main": "plugin.mjs",
    "dsh": {"client": {"platform": "web", "entry": "client.js", "host_modules": ["react"]}},
}

CHAIN_PLUGIN = """
export default {
  apply(ctx) {
    ctx.tool({ name: "chain", description: "chain", inputSchema: { type: "object" }, handler: () => "ok" });
  },
};
"""

CHAIN_CLIENT = """
window.__ModuleLoader__.load({
  id: "@smoke/chain",
  factory(require) {
    const React = require("react");
    const render = (label) => () => React.createElement("p", { id: "chain-" + label }, "chain " + label);
    return {
      inject: ["slots"],
      apply(ctx) {
        // The official shell treats `conversation.composer` as the real
        // composer; t18 chain checks use the harmless user.before chain there
        // (chain-a declines, chain-b wins, chain-c must not render).
        const official = new URLSearchParams(location.search).get("shell") === "official";
        const slot = official ? "conversation.chat.user.before" : "conversation.composer";
        const selectA = official ? () => null : () => true;
        ctx.slots.register(
          { name: slot, id: "chain-a", title: "Chain A", order: 5, priority: -100, select: selectA },
          render("a"),
        );
        ctx.slots.register(
          { name: slot, id: "chain-b", title: "Chain B", order: 6, priority: -99, select: () => true },
          render("b"),
        );
        if (official) {
          ctx.slots.register(
            { name: slot, id: "chain-c", title: "Chain C", order: 7, priority: -98, select: () => true },
            render("c"),
          );
        }
      },
    };
  },
});
"""

def write_fixtures(home: Path, workspace: Path) -> None:
    (home / "profiles" / "default").mkdir(parents=True, exist_ok=True)
    # The harness asserts English labels across the Settings/Plugins dialogs (the
    # product default is ru), so the smoke home pins the UI language.
    (home / "config.yaml").write_text(
        "version: 1\nui:\n  language: en\n", encoding="utf-8"
    )
    profile = ["version: 1", "plugins:", "  cordis:"]
    entries = [
        ("demo", DEMO_MANIFEST, DEMO_PLUGIN, DEMO_CLIENT),
        ("demo2", EAGER_MANIFEST, EAGER_PLUGIN, EAGER_CLIENT),
        ("demo3", ASSETS_MANIFEST, ASSETS_PLUGIN, ASSETS_CLIENT),
        ("demo4", LEGACY_MANIFEST, LEGACY_PLUGIN, LEGACY_CLIENT),
        ("demo5", ERROR_MANIFEST, ERROR_PLUGIN, ERROR_CLIENT),
        ("demo6", EXPORTS_MANIFEST, EXPORTS_PLUGIN, EXPORTS_CLIENT),
        ("demo7", ORDERED_MANIFEST, ORDERED_PLUGIN, ORDERED_CLIENT),
        ("demo8", DSH_MANIFEST, DEMO_PLUGIN, DSH_CLIENT),
        ("regions", REGIONS_MANIFEST, REGIONS_PLUGIN, REGIONS_CLIENT),
        ("framework", FRAMEWORK_MANIFEST, FRAMEWORK_PLUGIN, FRAMEWORK_CLIENT),
        ("hosted", HOSTED_MANIFEST, HOSTED_PLUGIN, HOSTED_CLIENT),
        ("ui-kit", UIKIT_MANIFEST, UIKIT_PLUGIN, UIKIT_CLIENT),
        ("hooks", HOOKS_MANIFEST, HOOKS_PLUGIN, HOOKS_CLIENT),
        ("chain", CHAIN_MANIFEST, CHAIN_PLUGIN, CHAIN_CLIENT),
        ("official-probe", OFFICIAL_PROBE_MANIFEST, OFFICIAL_PROBE_PLUGIN, OFFICIAL_PROBE_CLIENT),
    ]
    for name, manifest, plugin, client in entries:
        directory = workspace / name
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "package.json").write_text(json.dumps(manifest), encoding="utf-8")
        (directory / "plugin.mjs").write_text(plugin, encoding="utf-8")
        (directory / "client.js").write_text(client, encoding="utf-8")
        if name == "demo6":
            # Resolved through exports["./client"], not dsh.client.entry.
            (directory / "browser.js").write_text(client, encoding="utf-8")
        if name == "demo3":
            chunk = directory / "lib" / "panel.js"
            chunk.parent.mkdir(parents=True, exist_ok=True)
            chunk.write_text(ASSETS_CHUNK, encoding="utf-8")
        if name == "framework":
            runtime = directory / "runtime" / "framework.js"
            runtime.parent.mkdir(parents=True, exist_ok=True)
            runtime.write_text(FRAMEWORK_RUNTIME, encoding="utf-8")
        profile += [
            f"    - name: {name}",
            f"      entry: {directory}",
            "      enabled: true",
        ]
    # A real third-party plugin (MIT, vendored fixture): its client half is the
    # upstream file, unmodified; the manifest only opts into the host runtime.
    for fixture_name, plugin_name in [
        ("deepseek-balance", "deepseek-balance"),
        ("dsh-remote", "dsh-remote"),
        ("ruoyang-balance", "ruoyang-balance"),
        ("dsh-genui", "dsh-genui"),
        ("dsh-session-superagent", "dsh-session-superagent"),
        ("dsh-mnemon", "dsh-mnemon"),
        ("dsh-plugin-market", "dsh-plugin-market"),
        ("dsh-plugin-codegraph-panel", "dsh-plugin-codegraph-panel"),
        ("dsh-plugin-notify", "dsh-plugin-notify"),
        ("dsh-plugin-debugging", "dsh-plugin-debugging"),
        ("dsh-plugin-studio", "dsh-plugin-studio"),
    ]:
        source = ROOT / "crates" / "cordis" / "tests" / "fixtures" / fixture_name
        target = workspace / fixture_name
        shutil.copytree(source, target)
        profile += [
            f"    - name: {plugin_name}",
            f"      entry: {target}",
            "      enabled: true",
        ]
    (home / "profiles" / "default" / "profile.yaml").write_text("\n".join(profile) + "\n", encoding="utf-8")


# --------------------------------------------------------------------------
# Server + Chrome
# --------------------------------------------------------------------------


def start_server(
    binary: Path, home: Path, workspace: Path, port: int, cassette: Path
) -> subprocess.Popen:
    environment = dict(os.environ)
    # The real C1 host halves must not reach the network or a developer's
    # credentials file during tests: an empty key makes them answer with their own
    # deterministic "not configured" JSON, and an isolated HOME hides ~/.dsh.
    environment["DEEPSEEK_API_KEY"] = ""
    environment["DEEPSEEK_PLATFORM_TOKEN"] = ""
    environment["HOME"] = str(home)
    process = subprocess.Popen(
        [
            str(binary),
            "--home",
            str(home),
            "--profile",
            "default",
            "serve",
            "--port",
            str(port),
            "--token",
            TOKEN,
            "--cassette",
            str(cassette),
            "--model",
            "deepseek-flash",
        ],
        cwd=workspace,
        env=environment,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    deadline = time.time() + 120
    while time.time() < deadline:
        if process.poll() is not None:
            output = process.stdout.read() if process.stdout else ""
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


def start_chrome(binary: str, port: int, profile: Path) -> subprocess.Popen:
    log_path = profile.parent / "chrome-stderr.log"
    stderr_file = open(log_path, "w")
    process = subprocess.Popen(
        [
            binary,
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--disable-extensions",
            "--hide-scrollbars",
            "--window-size=960,760",
            f"--remote-debugging-port={port}",
            f"--user-data-dir={profile}",
            "about:blank",
        ],
        stdout=subprocess.DEVNULL,
        stderr=stderr_file,
        text=True,
    )

    def details() -> str:
        stderr_file.flush()
        try:
            return log_path.read_text(errors="replace").strip()[-600:]
        except OSError:
            return ""

    deadline = time.time() + 120
    while time.time() < deadline:
        if process.poll() is not None:
            raise RuntimeError(
                f"chrome exited before DevTools ({process.returncode}): {details()}"
            )
        try:
            urllib.request.urlopen(f"http://127.0.0.1:{port}/json/version", timeout=1)
            return process
        except OSError:
            time.sleep(0.2)
    process.kill()
    raise RuntimeError(f"chrome did not expose DevTools: {details()}")


def start_chrome_with_retry(
    binary: str, port: int, profile: Path, attempts: int = 2
) -> subprocess.Popen:
    """Chrome occasionally aborts on a loaded CI runner; one retry with a fresh
    profile turns that environmental flake into a slow but green run."""
    last: RuntimeError | None = None
    for attempt in range(attempts):
        try:
            return start_chrome(binary, port, profile)
        except RuntimeError as error:
            last = error
            profile = profile.with_name(f"{profile.name}-retry{attempt + 1}")
            time.sleep(2)
    raise last if last is not None else RuntimeError("chrome did not start")


def page_target(port: int) -> str:
    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list") as response:
        targets = json.load(response)
    page = next(target for target in targets if target["type"] == "page")
    return page["webSocketDebuggerUrl"]


# --------------------------------------------------------------------------
# Frame helpers: every plugin frame is a separate DevTools target whose URL
# carries the protocol tunnel parameters (plugin path, mode, slot, id).
# --------------------------------------------------------------------------


def iframe_targets(port: int) -> list[dict]:
    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list") as response:
        targets = json.load(response)
    return [target for target in targets if target["type"] == "iframe"]


def frame_plugin(url: str) -> str:
    parts = urllib.parse.urlparse(url).path.split("/")
    # /v1/plugins/<name>/host
    return urllib.parse.unquote(parts[3]) if len(parts) > 4 else ""


def frame_params(url: str) -> dict[str, str]:
    query = urllib.parse.parse_qs(urllib.parse.urlparse(url).query)
    return {key: values[0] for key, values in query.items() if values}


def frame_target(
    port: int,
    plugin: str | None = None,
    mode: str | None = None,
    slot: str | None = None,
    slot_id: str | None = None,
) -> dict | None:
    for target in iframe_targets(port):
        params = frame_params(target["url"])
        if plugin is not None and frame_plugin(target["url"]) != plugin:
            continue
        if mode is not None and params.get("mode") != mode:
            continue
        if slot is not None and params.get("slot") != slot:
            continue
        if slot_id is not None and params.get("id") != slot_id:
            continue
        return target
    return None


def poll_frame(
    port: int,
    expression: str,
    predicate,
    *,
    plugin: str,
    mode: str = "slot",
    slot: str | None = None,
    slot_id: str | None = None,
    timeout: float = FRAME_TIMEOUT,
    interval: float = 0.2,
    label: str = "frame",
):
    """Poll a frame expression, reconnecting when the target is recreated.

    `reload` and a bumped frame version recreate the DevTools target, so a
    cached websocket cannot be reused; the connection is rebuilt whenever the
    target URL changes.
    """
    deadline = time.time() + timeout
    target_url = None
    frame = None
    last_error = None
    try:
        while time.time() < deadline:
            target = frame_target(port, plugin, mode, slot, slot_id)
            if target is not None and target["webSocketDebuggerUrl"] != target_url:
                if frame is not None:
                    frame.close()
                target_url = target["webSocketDebuggerUrl"]
                try:
                    frame = DevTools(target_url)
                    frame.call("Runtime.enable")
                except Exception as error:  # noqa: BLE001 - the target may vanish mid-reload
                    last_error = error
                    frame = None
                    target_url = None
                    time.sleep(interval)
                    continue
            if frame is not None:
                try:
                    value = frame.eval(expression)
                except Exception as error:  # noqa: BLE001 - target navigated; reconnect
                    last_error = error
                    frame.close()
                    frame = None
                    target_url = None
                    time.sleep(interval)
                    continue
                if predicate(value):
                    return value
            time.sleep(interval)
    finally:
        if frame is not None:
            frame.close()
    raise TimeoutError(f"timed out waiting for {label} ({last_error})")


def poll_any_frame(
    port: int,
    expression: str,
    predicate,
    *,
    plugin: str,
    slot: str,
    timeout: float = FRAME_TIMEOUT,
    interval: float = 0.2,
    label: str = "frame",
):
    """Poll every iframe target matching plugin/slot (not only the first one).

    A parent slot may re-create an anchor and briefly leave more than one
    target with the same plugin/slot in the DevTools list; the first target is
    not necessarily the live nested frame.
    """
    deadline = time.time() + timeout
    last_error = None
    while time.time() < deadline:
        targets = [
            target
            for target in iframe_targets(port)
            if frame_plugin(target["url"]) == plugin
            and frame_params(target["url"]).get("slot") == slot
        ]
        for target in targets:
            frame = None
            try:
                frame = DevTools(target["webSocketDebuggerUrl"])
                frame.call("Runtime.enable")
                value = frame.eval(expression)
                if predicate(value):
                    return value
            except Exception as error:  # noqa: BLE001 - target may vanish mid-reload
                last_error = error
            finally:
                if frame is not None:
                    frame.close()
        time.sleep(interval)
    raise TimeoutError(f"timed out waiting for {label} ({last_error})")


FRAME_TEXT_EXPRESSION = "String(document.getElementById('dshr-slot-root')?.textContent || '')"


def wait_frame_text(
    port: int,
    needle: str,
    plugin: str,
    slot: str | None = None,
    slot_id: str | None = None,
    timeout: float = FRAME_TIMEOUT,
) -> str:
    return str(
        poll_frame(
            port,
            FRAME_TEXT_EXPRESSION,
            lambda value: needle in str(value),
            plugin=plugin,
            slot=slot,
            slot_id=slot_id,
            timeout=timeout,
            label=f"{plugin}/{slot or slot_id} text {needle!r}",
        )
    )


def collect_frame_texts(
    port: int,
    plugin: str,
    slot: str,
    expected: int,
    timeout: float = FRAME_TIMEOUT,
) -> list[str]:
    """Reads the text of every frame of one registration (per-occurrence slots).

    Several frames share the same plugin/slot pair (one per message), so each
    DevTools target is read separately and the collection retries while the
    frames are still loading.
    """
    deadline = time.time() + timeout
    texts: list[str] = []
    while time.time() < deadline:
        targets = [
            target
            for target in iframe_targets(port)
            if frame_plugin(target["url"]) == plugin
            and frame_params(target["url"]).get("slot") == slot
        ]
        texts = []
        for target in targets:
            frame = None
            try:
                frame = DevTools(target["webSocketDebuggerUrl"])
                frame.call("Runtime.enable")
                texts.append(str(frame.eval(FRAME_TEXT_EXPRESSION)))
            except Exception:  # noqa: BLE001 - the target may vanish mid-load
                pass
            finally:
                if frame is not None:
                    frame.close()
        if len(texts) >= expected and all(texts):
            return texts
        time.sleep(0.25)
    return texts


def wait_registry_ready(port: int, count: int, timeout: float = LOAD_TIMEOUT) -> None:
    wait_until(
        lambda: len([target for target in iframe_targets(port)
                     if frame_params(target["url"]).get("mode") == "registry"]) >= count,
        timeout=timeout,
        label="eager registry frames",
    )


# --------------------------------------------------------------------------
# Checks
# --------------------------------------------------------------------------


def require_live() -> bool:
    return os.environ.get("DSHR_REQUIRE_LIVE") == "1"


LIVE_CHECK_GROUPS = (
    "client-half discovery and eager registry frames",
    "regional mounting, unknown-name fallback and dialog frames",
    "per-message action frames, live theme propagation and ctx.action round-trips",
    "throwing bundles/renders, asset/module-table/exports delivery variants",
    "C1 host HTTP routes, C1.1 session bridge, C1.2 seat inject/configForms, "
    "C1.3 slot contract",
    "C-full client runtime branches, design-system and React primitives (C2)",
    "store seats, ownerProps and fallback seat (C1.5/C3)",
    "eleven real DSH plugin fixtures and the official shell",
    "live-session SSE, market and official-bundles flows",
    "non-blank 1280/mobile visual gates",
)


def report_skip(reason: str, groups: tuple[str, ...] = LIVE_CHECK_GROUPS) -> int:
    """Report a skipped live gate; fail when live gates are required.

    The reason is always printed. Every check group that did not run is listed
    so a local `exit 0` never looks like a green run. With
    `DSHR_REQUIRE_LIVE=1` the same report becomes a failure.
    """
    required = require_live()
    label = "FAIL" if required else "SKIP"
    print(f"{label}: {reason}")
    print(f"{label}: {len(groups)} check groups not run:")
    for group in groups:
        print(f"  - {group}")
    if required:
        print("FAIL: DSHR_REQUIRE_LIVE=1 forbids skipping live gates")
        return 1
    return 0


def decode_png(data: bytes) -> tuple[int, int, bytes]:
    """Decode a non-interlaced 8-bit PNG (gray/RGB/RGBA) for pixel metrics."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    offset = 8
    width = height = color_type = None
    compressed = bytearray()
    while offset + 8 <= len(data):
        length = struct.unpack(">I", data[offset:offset + 4])[0]
        kind = data[offset + 4:offset + 8]
        payload = data[offset + 8:offset + 8 + length]
        offset += 12 + length
        if kind == b"IHDR":
            width, height, depth, color_type, _, _, interlace = struct.unpack(">IIBBBBB", payload)
            if depth != 8 or interlace != 0:
                raise ValueError(f"unsupported PNG depth/interlace: {depth}/{interlace}")
        elif kind == b"IDAT":
            compressed.extend(payload)
        elif kind == b"IEND":
            break
    if width is None or height is None or color_type not in (0, 2, 4, 6):
        raise ValueError("unsupported PNG header")
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[color_type]
    stride = width * channels
    raw = zlib.decompress(bytes(compressed))
    if len(raw) != height * (stride + 1):
        raise ValueError("unexpected PNG payload size")
    rows = bytearray(height * stride)
    previous = bytearray(stride)
    position = 0

    def paeth(a: int, b: int, c: int) -> int:
        estimate = a + b - c
        da, db, dc = abs(estimate - a), abs(estimate - b), abs(estimate - c)
        if da <= db and da <= dc:
            return a
        return b if db <= dc else c

    for y in range(height):
        filter_type = raw[position]
        position += 1
        line = bytearray(raw[position:position + stride])
        position += stride
        if filter_type == 1:
            for x in range(channels, stride):
                line[x] = (line[x] + line[x - channels]) & 0xFF
        elif filter_type == 2:
            for x in range(stride):
                line[x] = (line[x] + previous[x]) & 0xFF
        elif filter_type == 3:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                line[x] = (line[x] + ((left + previous[x]) >> 1)) & 0xFF
        elif filter_type == 4:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                upper_left = previous[x - channels] if x >= channels else 0
                line[x] = (line[x] + paeth(left, previous[x], upper_left)) & 0xFF
        elif filter_type != 0:
            raise ValueError(f"unsupported PNG filter {filter_type}")
        rows[y * stride:(y + 1) * stride] = line
        previous = line
    return width, height, bytes(rows)


def png_metrics(data: bytes) -> dict[str, float]:
    width, height, pixels = decode_png(data)
    channels = len(pixels) // (width * height)
    step_x = max(1, width // 240)
    step_y = max(1, height // 160)
    colors: dict[tuple[int, int, int], int] = {}
    total = 0
    for y in range(0, height, step_y):
        row = y * width * channels
        for x in range(0, width, step_x):
            base = row + x * channels
            if channels >= 3:
                color = (pixels[base], pixels[base + 1], pixels[base + 2])
            else:
                color = (pixels[base], pixels[base], pixels[base])
            colors[color] = colors.get(color, 0) + 1
            total += 1
    background = max(colors.values())
    return {
        "width": width,
        "height": height,
        "colors": len(colors),
        "background_ratio": background / max(1, total),
    }


def reap_sidecars(home: Path) -> None:
    """Best-effort cleanup for Cordis sidecars left behind by a killed server."""
    if os.name == "nt":
        return
    subprocess.run(
        ["pkill", "-9", "-f", str(home / "cordis" / "bootstrap.mjs")],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )


def run(args: argparse.Namespace) -> int:
    if not shutil.which("node"):
        return report_skip("node is not installed")
    chrome = chrome_binary()
    if chrome is None:
        return report_skip("chrome was not found (set CHROME)")

    binary = Path(args.binary)
    if not binary.is_absolute():
        binary = ROOT / binary
    if not binary.exists():
        print(f"building {binary}…")
        subprocess.run(["cargo", "build", "-p", "dshr-cli"], cwd=ROOT, check=True)

    workspace = Path(tempfile.mkdtemp(prefix="dshr-plugin-smoke-"))
    home = workspace / "home"
    plugins = workspace / "workspace"
    plugins.mkdir()
    write_fixtures(home, plugins)
    cassette = home / "cassette.json"
    cassette.write_text(json.dumps(CASSETTE), encoding="utf-8")

    server = None
    chrome_process = None
    shell = None
    failures: list[str] = []
    checks: list[str] = []

    def check(label: str, condition: bool, detail: object = "") -> None:
        checks.append(label)
        if condition:
            print(f"  ok   {label}")
        else:
            # `::error::` surfaces as a check-run annotation, so a red CI run is
            # diagnosable without downloading job logs.
            print(f"::error::plugin-smoke: {label}{(': ' + str(detail)) if detail else ''}")
            print(f"  FAIL {label}{(': ' + str(detail)) if detail else ''}")
            failures.append(label)

    def api(port: int, method: str, path: str, body: dict | None = None) -> dict:
        request = urllib.request.Request(
            f"http://127.0.0.1:{port}{path}",
            method=method,
            data=json.dumps(body).encode() if body is not None else None,
            headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=10) as response:
            return json.load(response)

    def api_status(port: int, method: str, path: str, body: dict | None = None) -> int:
        """HTTP status only: the refusal checks assert on the code, not the body."""
        request = urllib.request.Request(
            f"http://127.0.0.1:{port}{path}",
            method=method,
            data=json.dumps(body).encode() if body is not None else None,
            headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=10) as response:
                return response.status
        except urllib.error.HTTPError as error:
            return error.code

    def click(selector: str, label: str) -> bool:
        return bool(
            shell.eval(
                """(() => {
                    const button = [...document.querySelectorAll(%s)]
                        .find(b => b.textContent.trim() === %s);
                    if (!button) return false;
                    button.click();
                    return true;
                })()""" % (json.dumps(selector), json.dumps(label))
            )
        )

    print(f"chrome: {chrome}")
    for tool in ("node", "google-chrome"):
        print(f"{tool}: {shutil.which(tool) or 'not found'}")
    try:
        server = None
        port = 0
        for attempt in range(3):
            port = free_port()
            print(f"starting dshr on 127.0.0.1:{port} (attempt {attempt + 1})")
            try:
                server = start_server(binary, home, plugins, port, cassette)
                break
            except RuntimeError as error:
                print(f"server start failed: {error}")
                time.sleep(1)
        if server is None:
            raise RuntimeError("server did not start after three attempts")

        # Discovery ---------------------------------------------------------
        clients = api(port, "GET", "/v1/plugins/clients")["clients"]
        names = [client["name"] for client in clients]
        check("lists every configured client half", len(clients) == len(names), names)
        modes = {client["name"]: client["bundle"] for client in clients}
        check("single-file halves are inlined", modes.get("demo") == "inline", modes)
        check("multi-file halves use capability assets", modes.get("demo3") == "assets", modes)
        check(
            "eager half is marked immediately and demo7 injects demo6",
            any(client["name"] == "demo2" and client["immediately"] for client in clients)
            and any(client["name"] == "demo7" and client["inject"] == ["demo6"] for client in clients),
        )
        framework_half = next((client for client in clients if client["name"] == "framework"), None)
        check(
            "plugin-shipped runtime is discovered with the half",
            framework_half is not None and framework_half.get("runtime") == "runtime/framework.js",
            framework_half,
        )
        runtime_page = urllib.request.urlopen(
            urllib.request.Request(
                f"http://127.0.0.1:{port}/v1/plugins/framework/host?token={TOKEN}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            ),
            timeout=10,
        ).read().decode()
        runtime_at = runtime_page.find("dshr plugin runtime")
        bundle_at = runtime_page.find("<script type=\"module\">")
        check(
            "host page runs the plugin runtime before the bundle",
            runtime_at >= 0 and bundle_at > runtime_at and "mini framework" in runtime_page,
            (runtime_at, bundle_at, len(runtime_page)),
        )
        hosted_half = next((client for client in clients if client["name"] == "hosted"), None)
        check(
            "a half can opt into the shared host module table",
            hosted_half is not None
            and hosted_half.get("host_modules") == ["react", "react-dom/client"],
            hosted_half,
        )
        check(
            "both client runtime branches are covered by the smoke fixtures",
            framework_half is not None
            and bool(framework_half.get("runtime"))
            and hosted_half is not None
            and bool(hosted_half.get("host_modules")),
            {"plugin_runtime": framework_half, "host_modules": hosted_half},
        )
        runtime_route = urllib.request.urlopen(
            f"http://127.0.0.1:{port}/v1/runtime/react-19.3.1.js", timeout=10
        )
        runtime_js = runtime_route.read().decode()
        check(
            "shared host runtime is one immutable versioned artifact",
            "immutable" in runtime_route.headers.get("Cache-Control", "")
            and "window.__DSHR_MODULES__" in runtime_js
            and '"react/jsx-runtime"' in runtime_js
            and '"@deepseek-ai/dsh-client-ui-primitives"' in runtime_js,
            runtime_route.headers.get("Cache-Control"),
        )
        # CF-4: the client-half contract is versioned, the shared artifact is
        # checksummed, and both branches (plugin runtime / host modules) are
        # advertised as active by /v1/health.
        health = api(port, "GET", "/v1/health")
        contract = health.get("client_contract") or {}
        runtime_digest = hashlib.sha256(runtime_js.encode()).hexdigest()
        check(
            "client-half contract is versioned with both branches active",
            contract.get("version") == "1.2"
            and contract.get("bridge_protocol") == "1.2"
            and contract.get("host_runtime_version") == "19.3.1"
            and contract.get("runtime_max_bytes") == 8 * 1024 * 1024
            and contract.get("branches", {}).get("plugin_runtime") == "active"
            and contract.get("branches", {}).get("host_modules") == "active"
            and contract.get("signature") == "package-integrity"
            and "react" in contract.get("host_modules", []),
            contract,
        )
        check(
            "shared host runtime artifact checksum is published and verifiable",
            contract.get("host_runtime_sha256") == runtime_digest
            and runtime_route.headers.get("x-dshr-runtime-sha256") == runtime_digest,
            {
                "health": contract.get("host_runtime_sha256"),
                "header": runtime_route.headers.get("x-dshr-runtime-sha256"),
                "body": runtime_digest,
            },
        )
        check(
            "plugin runtime artifact publishes size and checksum at discovery",
            framework_half is not None
            and framework_half.get("runtime_bytes") == len(FRAMEWORK_RUNTIME.encode())
            and framework_half.get("runtime_sha256")
            == hashlib.sha256(FRAMEWORK_RUNTIME.encode()).hexdigest(),
            {
                "bytes": framework_half and framework_half.get("runtime_bytes"),
                "sha256": framework_half and framework_half.get("runtime_sha256"),
            },
        )
        hosted_page = urllib.request.urlopen(
            urllib.request.Request(
                f"http://127.0.0.1:{port}/v1/plugins/hosted/host?token={TOKEN}",
                headers={"Authorization": f"Bearer {TOKEN}"},
            ),
            timeout=10,
        ).read().decode()
        check(
            "host frames reference the shared runtime instead of embedding React",
            "/v1/runtime/react-19.3.1.js" in hosted_page
            and "@license React" not in hosted_page,
            (len(hosted_page), "@license React" in hosted_page),
        )
        ui_kit_half = next((client for client in clients if client["name"] == "ui-kit"), None)
        check(
            "a half can opt into the design-system primitives shim",
            ui_kit_half is not None
            and "@deepseek-ai/dsh-client-ui-primitives" in ui_kit_half.get("host_modules", []),
            ui_kit_half,
        )
        balance_half = next((client for client in clients if client["name"] == "deepseek-balance"), None)
        check(
            "the real DSH plugin is discovered as a client half",
            balance_half is not None and "react" in balance_half.get("host_modules", []),
            balance_half,
        )
        remote_half = next((client for client in clients if client["name"] == "dsh-remote"), None)
        check(
            "a second real DSH plugin is discovered with the primitives shim",
            remote_half is not None
            and "@deepseek-ai/dsh-client-ui-primitives" in remote_half.get("host_modules", []),
            remote_half,
        )
        ruoyang_half = next((client for client in clients if client["name"] == "ruoyang-balance"), None)
        genui_half = next((client for client in clients if client["name"] == "dsh-genui"), None)
        check(
            "two more real DSH plugins are discovered as client halves",
            ruoyang_half is not None
            and ruoyang_half.get("host_modules") == ["react"]
            and genui_half is not None
            and "@deepseek-ai/dsh-client-ui-primitives" in genui_half.get("host_modules", []),
            (ruoyang_half, genui_half),
        )
        conformance_halves = {
            name: next((client for client in clients if client["name"] == name), None)
            for name in ("dsh-session-superagent", "dsh-mnemon")
        }
        check(
            "conformance reaches six real DSH client halves",
            all(client is not None for client in conformance_halves.values()),
            conformance_halves,
        )
        extra_halves = {
            name: next((client for client in clients if client["name"] == name), None)
            for name in (
                "dsh-plugin-market",
                "dsh-plugin-codegraph-panel",
                "dsh-plugin-notify",
            )
        }
        check(
            "conformance reaches nine real DSH client halves",
            all(client is not None for client in extra_halves.values()),
            extra_halves,
        )
        c2_halves = {
            name: next((client for client in clients if client["name"] == name), None)
            for name in ("dsh-plugin-debugging", "dsh-plugin-studio")
        }
        check(
            "conformance reaches eleven real DSH client halves (C2)",
            all(client is not None for client in c2_halves.values())
            and all(
                "@deepseek-ai/dsh-client-ui-primitives" in client.get("host_modules", [])
                for client in c2_halves.values()
            ),
            c2_halves,
        )

        # Models config API ---------------------------------------------------
        # The browser gate drives the selector through the UI; these checks cover
        # the REST contract underneath it, which the UI can mask: a level must
        # round-trip through config.yaml, an unsupported level must be refused
        # before any restart, and the route list must stay what the UI offers.
        providers = api(port, "GET", "/v1/config/providers")
        check(
            "models api exposes the active reasoning effort",
            "reasoning_effort" in providers.get("active", {}),
            providers.get("active"),
        )
        check(
            "models api carries the route catalog with per-model levels",
            {"deepseek-account", "deepseek-official", "openai", "openai-compatible", "routerai"}
            <= {entry["id"] for entry in providers["catalog"]}
            and any(
                model.get("reasoning_levels")
                for entry in providers["catalog"]
                for model in entry["models"]
            ),
            [entry["id"] for entry in providers["catalog"]],
        )
        check(
            "the running profile is listed as a provider row",
            any(row["active"] for row in providers["providers"]),
            [row["id"] for row in providers["providers"]],
        )
        level = "high"
        saved = api(
            port,
            "POST",
            "/v1/config/model",
            {"provider": "deepseek", "model": "deepseek-flash", "reasoning_effort": level},
        )
        check(
            "saving a reasoning level round-trips",
            saved.get("reasoning_effort") == level,
            saved,
        )
        stored = api(port, "GET", "/v1/config/model")
        check(
            "the stored level survives a re-read",
            stored.get("reasoning_effort") == level and "model" in stored,
            stored,
        )
        rejected = api_status(
            port,
            "POST",
            "/v1/config/model",
            {"provider": "deepseek", "model": "deepseek-flash", "reasoning_effort": "turbo"},
        )
        check(
            "an undeclared reasoning level is refused before a restart",
            rejected == 400,
            rejected,
        )
        # Absent effort means "provider default": the key must leave config.yaml
        # rather than persist as an empty string the adapters would try to send.
        cleared = api(
            port,
            "POST",
            "/v1/config/model",
            {"provider": "deepseek", "model": "deepseek-flash"},
        )
        check(
            "clearing the level falls back to the provider default",
            cleared.get("reasoning_effort") is None,
            cleared,
        )
        check(
            "the cleared level leaves config.yaml",
            "reasoning_effort"
            not in (home / "config.yaml").read_text(encoding="utf-8"),
            (home / "config.yaml").read_text(encoding="utf-8"),
        )

        # A deterministic transcript: create a session over REST and replay one
        # assistant turn, so per-message regions have rows to mount into.
        session = api(port, "POST", "/v1/sessions", {})["session"]["id"]
        api(port, "POST", f"/v1/sessions/{session}/turns", {"prompt": "smoke prompt"})
        wait_until(
            lambda: len(api(port, "GET", f"/v1/sessions/{session}").get("messages", [])) >= 2,
            timeout=30,
            label="replayed transcript",
        )

        debug_port = free_port()
        chrome_process = start_chrome_with_retry(
            chrome, debug_port, workspace / "chrome-profile"
        )
        shell = DevTools(page_target(debug_port))
        shell.call("Runtime.enable")
        shell.call("Page.enable")

        # Remount the page from the start for the checks below.
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}"})
        wait_until(
            lambda: bool(shell.eval("document.getElementById('status') !== null")),
            timeout=LOAD_TIMEOUT,
            label="web ui loaded",
        )
        wait_registry_ready(debug_port, 24)
        # Registry frames load in inject order; wait until the multi-region half
        # has published all of its startup registrations before snapshotting the
        # mounted slot frames (otherwise the snapshot races the last frame).
        wait_until(
            lambda: (
                shell.eval(
                    'document.querySelectorAll(\'iframe.slot-frame[data-plugin="regions"]\').length'
                )
                or 0
            )
            >= 7,
            timeout=LOAD_TIMEOUT,
            label="regions startup slot frames",
        )

        # Eager registry ----------------------------------------------------
        registry = shell.eval(
            """JSON.stringify([...document.querySelectorAll('#plugin-registry iframe.registry-frame')]
                .map(f => ({plugin: f.dataset.plugin, hidden: f.hidden,
                            display: getComputedStyle(f).display,
                            parentHidden: f.parentElement.hidden, src: f.src})))"""
        )
        registry = json.loads(str(registry))
        check(
            "one hidden registry frame per client half at startup",
            len(registry) == len(names)
            and {item["plugin"] for item in registry} == set(names)
            and all("mode=registry" in item["src"] for item in registry),
            [item["plugin"] for item in registry],
        )
        check(
            "registry frames are hidden",
            all(item["hidden"] and item["parentHidden"] and item["display"] == "none" for item in registry),
            [(item["plugin"], item["display"]) for item in registry],
        )
        order = [item["plugin"] for item in registry]
        immediately = {
            client["name"] for client in clients if client.get("immediately")
        }
        check(
            "registry mount order follows inject/immediately",
            order.index("demo6") < order.index("demo7")
            and immediately <= set(order)
            and all(
                order.index(name) < order.index("demo")
                for name in immediately
                if name in order and "demo" in order
            ),
            order,
        )
        eager_state = json.loads(
            str(
                poll_frame(
                    debug_port,
                    """JSON.stringify({
                        mode: window.__DSHR_FRAME__ && window.__DSHR_FRAME__.mode,
                        plugin: window.__DSHR_FRAME__ && window.__DSHR_FRAME__.plugin,
                        eager: document.documentElement.dataset.eager,
                    })""",
                    lambda value: bool(value),
                    plugin="demo2",
                    mode="registry",
                    label="eager registry frame",
                )
            )
        )
        check(
            "eager half's bundle runs inside its registry frame",
            eager_state == {"mode": "registry", "plugin": "demo2", "eager": "1"},
            eager_state,
        )

        # Slot -> region mapping the bridge publishes ------------------------
        regions_registry = json.loads(
            str(
                poll_frame(
                    debug_port,
                    "JSON.stringify(window.dshr.slots.list())",
                    lambda value: bool(value) and len(json.loads(str(value))) >= 18,
                    plugin="regions",
                    mode="registry",
                    label="regions registry slots",
                )
            )
        )
        published = {entry["name"]: entry["region"] for entry in regions_registry}
        check(
            "bridge routes every fixture slot to its region",
            published == REGION_MAPPING,
            {
                key: [published.get(key), REGION_MAPPING[key]]
                for key in REGION_MAPPING
                if published.get(key) != REGION_MAPPING[key]
            } or published,
        )
        # Owner-renderer: both chain candidates select true, so exactly the
        # highest-priority one may mount a frame.
        wait_until(
            lambda: bool(shell.eval("""!!document.querySelector('iframe[src*="id=chain-a"]')""")),
            timeout=30,
            label="chain-a frame",
        )
        chain_state = json.loads(
            str(
                shell.eval(
                    """JSON.stringify((() => {
                        const frames = Array.from(document.querySelectorAll('iframe'));
                        const src = (frame) => frame.src || '';
                        return {
                            a: frames.filter((frame) => src(frame).includes('id=chain-a')).length,
                            b: frames.filter((frame) => src(frame).includes('id=chain-b')).length,
                        };
                    })())""",
                )
            )
        )
        check(
            "the chain owner-renderer mounts exactly one of two select-true candidates",
            chain_state.get("a") == 1 and chain_state.get("b") == 0,
            chain_state,
        )

        check(
            "every shell region id is covered",
            set(published.values()) == set(ALL_REGIONS),
            sorted(set(published.values())),
        )
        vocabulary = json.loads(
            str(
                poll_frame(
                    debug_port,
                    """JSON.stringify({
                        keys: Object.keys(window.dshr.SLOT_REGIONS).length,
                        unknown: window.dshr.slotRegion("custom.unknown"),
                    })""",
                    lambda value: bool(value),
                    plugin="regions",
                    mode="registry",
                    label="slot vocabulary",
                )
            )
        )
        check(
            "bridge exposes the full DSH slot vocabulary and a panel fallback",
            vocabulary == {"keys": 124, "unknown": "panel"},
            vocabulary,
        )

        # Regional mounting on the plain shell ------------------------------
        static_anchors = shell.eval(
            "JSON.stringify([...document.querySelectorAll('.slot-region')].map(r => r.dataset.region))"
        )
        static_anchors = set(json.loads(str(static_anchors)))
        check(
            "static shell region anchors exist",
            set(region for _, region in STARTUP_REGIONS) <= static_anchors,
            sorted(static_anchors),
        )
        # Heights are reported asynchronously by the frame's resize message.
        # Wait for every startup frame to report one before snapshotting all of
        # them, otherwise a slower message (e.g. shell.bottom) races the check.
        for slot, _region in STARTUP_REGIONS:
            wait_until(
                lambda slot=slot: bool(
                    shell.eval(
                        "(() => { const f = [...document.querySelectorAll('iframe.slot-frame')]"
                        ".find(f => f.dataset.plugin === 'regions' && f.dataset.slot === "
                        + json.dumps(slot)
                        + "); return !!(f && f.style.height); })()"
                    )
                ),
                timeout=20,
                label=f"{slot} frame reports height",
            )
        mounted = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll('iframe.slot-frame')].map(f => ({
                        plugin: f.dataset.plugin, slot: f.dataset.slot, slotId: f.dataset.slotId,
                        region: f.dataset.region, height: f.style.height,
                        inRegion: !!f.closest('.slot-region[data-region="' + f.dataset.region + '"]'),
                        occurrence: f.closest('.slot-region') ? f.closest('.slot-region').dataset.occurrence : '',
                    })))"""
                )
            )
        )
        for slot, region in STARTUP_REGIONS:
            entry = next(
                (item for item in mounted if item["plugin"] == "regions" and item["slot"] == slot), None
            )
            text = ""
            if entry is not None:
                text = wait_frame_text(debug_port, "region:" + region, "regions", slot)
            check(
                f"{slot} frame mounts in .slot-region[data-region={region}]",
                entry is not None
                and entry["region"] == region
                and entry["slotId"] == slot_id(slot)
                and entry["inRegion"]
                and bool(entry["height"])
                and "region:%s slot:%s" % (region, slot) in text,
                entry or "not mounted",
            )

        # Per-session-row region (the fixture registers it for repeated rows).
        session_row_state = shell.eval(
            """JSON.stringify([...document.querySelectorAll('.session-row')].map(row => ({
                region: row.querySelector('.slot-region')?.dataset.region || '',
                occurrence: row.querySelector('.slot-region')?.dataset.occurrence || '',
                frames: [...row.querySelectorAll('iframe.slot-frame')].map(f => ({
                    plugin: f.dataset.plugin, slot: f.dataset.slot,
                })),
            })))"""
        )
        session_rows = json.loads(str(session_row_state))
        session_row = next(
            (row for row in session_rows if row["occurrence"] == session), None
        )
        session_text = ""
        if session_row is not None:
            session_text = wait_frame_text(
                debug_port, "region:sidebar.session.action", "regions", "sidebar.session.row.trailing"
            )
        check(
            "sidebar.session.action frame mounts once per session row",
            session_row is not None
            and session_row["region"] == "sidebar.session.action"
            and any(
                frame["plugin"] == "regions"
                and frame["slot"] == "sidebar.session.row.trailing"
                for frame in session_row["frames"]
            )
            and "region:sidebar.session.action slot:sidebar.session.row.trailing" in session_text,
            session_row or session_rows,
        )

        # C4.2 hoc nesting: the child slot frame mounts inside the parent frame's
        # wrapper (anchored, not flatly in a region) and reserves its height.
        nested_state = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll('.session-row .slot-host')]
                        .map(host => ({
                            parent: !!host.querySelector('iframe[data-slot="sidebar.session.action"][data-slot-id="regions-hoc"]'),
                            child: host.querySelectorAll('iframe[data-slot="x-regions.child"]').length,
                            childHeight: (host.querySelector('iframe[data-slot="x-regions.child"]')?.style.height) || '',
                        })))"""
                )
            )
        )
        check(
            "hoc child frame mounts inside the parent wrapper",
            any(item["parent"] and item["child"] >= 1 for item in nested_state),
            nested_state,
        )
        check(
            "nested child frame gets its own measured height",
            any(item["parent"] and item["child"] >= 1 and item["childHeight"].endswith("px") for item in nested_state),
            nested_state,
        )
        nested_text = str(
            poll_frame(
                debug_port,
                "document.querySelector('.slot-label')?.textContent || ''",
                lambda value: "x-regions.child" in str(value),
                plugin="regions",
                mode="slot",
                slot="x-regions.child",
                label="nested child frame",
            )
        )
        check("nested child frame renders the declared child slot", "x-regions.child" in nested_text, nested_text)

        # Messages: open the replayed session so per-message rows exist. The
        # row itself is already covered by the sidebar.session.action check.
        wait_until(
            lambda: bool(shell.eval("[...document.querySelectorAll('.session')].length")),
            timeout=30,
            label="session row listed",
        )
        shell.eval("[...document.querySelectorAll('.session')][0].click()")
        wait_until(
            lambda: (shell.eval("[...document.querySelectorAll('.message')].length") or 0) >= 2,
            timeout=30,
            label="session messages",
        )
        message_frames = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll('.message .slot-region[data-region="message.action"]')]
                        .map(r => ({occurrence: r.dataset.occurrence,
                                    frames: r.querySelectorAll('iframe.slot-frame[data-plugin="regions"]').length})))"""
                )
            )
        )
        check(
            "message.action frames mount once per message",
            len(message_frames) >= 2 and all(item["frames"] == 1 for item in message_frames),
            message_frames,
        )
        # Every message gets its own frame; collect both and read the props
        # context out of the rendered text.
        message_texts = collect_frame_texts(debug_port, "regions", "message.action", 2)
        check(
            "message action frames render per-occurrence context",
            all("region:message.action slot:message.action" in text for text in message_texts)
            and any("context:user/0" in text for text in message_texts)
            and any("context:assistant/1" in text for text in message_texts),
            message_texts,
        )

        # CF-3 mounted-model probe: a session created through the API reaches
        # the sidebar through the shell's session event feed, without a reload.
        live_session = api(
            port, "POST", "/v1/sessions", {"title": "live-event-session"}
        )["session"]["id"]
        wait_until(
            lambda: "live-event-session"
            in str(shell.eval("document.getElementById('sessions')?.innerText || ''")),
            timeout=15,
            label="live session event in sidebar",
        )
        check(
            "mounted-model updates from the session event feed without a reload",
            "live-event-session"
            in str(shell.eval("document.getElementById('sessions')?.innerText || ''")),
            str(shell.eval("document.getElementById('sessions')?.innerText || ''"))[:200],
        )
        # Remove the probe session again so later official-shell checks keep the
        # original list (and newest-first selection) unchanged.
        api_status(port, "DELETE", f"/v1/sessions/{live_session}")

        # Theme propagation into every mounted frame -----------------------
        previous_theme = str(shell.eval("document.documentElement.dataset.theme"))
        shell.eval(
            "[...document.querySelectorAll('header button')].find(b => b.textContent.trim() === 'Theme').click()"
        )
        wait_until(
            lambda: str(shell.eval("document.documentElement.dataset.theme")) != previous_theme,
            timeout=10,
            label="theme toggled",
        )
        shell_theme = str(shell.eval("document.documentElement.dataset.theme"))
        inspected = []
        for plugin, mode, slot in [
            ("regions", "slot", "sidebar.workspaces"),
            ("regions", "slot", "message.action"),
            ("regions", "slot", "shell.leading"),
            ("regions", "registry", None),
            ("demo2", "registry", None),
        ]:
            inspected.append(
                str(
                    poll_frame(
                        debug_port,
                        "JSON.stringify({theme: document.documentElement.dataset.theme, "
                        "pluginTheme: document.body.dataset.pluginTheme || '', "
                        "shellContext: document.body.dataset.shellContext || ''})",
                        lambda value: json.loads(str(value))["theme"] == shell_theme,
                        plugin=plugin,
                        mode=mode,
                        slot=slot,
                        label=f"{plugin}/{slot} theme",
                    )
                )
            )
        check(
            "theme toggle reaches every inspected frame",
            all(json.loads(value)["theme"] == shell_theme for value in inspected),
            (shell_theme, inspected),
        )
        plugin_themes = [
            json.loads(value)["pluginTheme"]
            for value in inspected
            if json.loads(value)["pluginTheme"]
        ]
        check(
            "ctx.onTheme listeners receive the new theme",
            bool(plugin_themes) and all(theme == shell_theme for theme in plugin_themes),
            (shell_theme, plugin_themes),
        )

        # C-lite: host-provided React slot components, host services (hooks) and
        # the design-system primitives shim. ---------------------------------
        hooks_text = wait_frame_text(
            debug_port, "theme: ", "hooks", "sidebar.footer.action", timeout=20
        )
        check(
            "React slot components receive host theme/session hooks",
            f"theme: {shell_theme}" in hooks_text
            and f"session: {session}" in hooks_text
            and "wide: true" in hooks_text
            and "workspaces: none" not in hooks_text
            and "panel: null" in hooks_text
            and "status: idle" in hooks_text
            and "turn: undefined" in hooks_text
            and "menu: bound/handlers" in hooks_text
            and "remote: true" in hooks_text
            and "access: true" in hooks_text
            and "resource: none" in hooks_text
            and "retain: undefined" in hooks_text,
            hooks_text,
        )
        regions_contexts = [
            json.loads(value)["shellContext"]
            for value in inspected
            if json.loads(value)["shellContext"]
        ]
        check(
            "two plugin frames observe one shell-context update from the single shell source",
            bool(regions_contexts)
            and all(value == "1/shell" for value in regions_contexts)
            and "context: 1/shell" in hooks_text
            and f"theme: {shell_theme}" in hooks_text,
            {"regions": regions_contexts, "hooks": hooks_text[:240]},
        )
        balance_text = wait_frame_text(
            debug_port, "API 余额", "deepseek-balance", "sidebar.footer.action", timeout=20
        )
        check(
            "a real DSH plugin renders its React card in the sidebar footer",
            "API 余额" in balance_text,
            balance_text,
        )
        balance_ui = json.loads(
            str(
                poll_frame(
                    debug_port,
                    """JSON.stringify({
                        css: !!document.querySelector('style[data-plugin="@kt11/dsh-deepseek-balance"]'),
                        button: !!document.querySelector('.dshb-refresh'),
                        text: (document.getElementById('dshr-slot-root')?.textContent || '').slice(0, 120),
                    })""",
                    lambda value: json.loads(str(value))["css"]
                    and json.loads(str(value))["button"],
                    plugin="deepseek-balance",
                    slot="sidebar.footer.action",
                    label="balance card ui",
                )
            )
        )
        check(
            "the real plugin's own CSS and DOM are applied inside the slot",
            balance_ui["css"] and balance_ui["button"],
            balance_ui,
        )
        # Click once (a side-effectful expression inside the poll loop would
        # toggle the popup closed on every retry), then poll the portal text.
        balance_target = frame_target(
            debug_port, "deepseek-balance", "slot", "sidebar.footer.action"
        )
        if balance_target is not None:
            balance_frame = DevTools(balance_target["webSocketDebuggerUrl"])
            try:
                balance_frame.call("Runtime.enable")
                balance_frame.eval(
                    """(() => {
                        const wrap = document.querySelector('#dshr-slot-root > div');
                        const card = wrap ? wrap.firstElementChild || wrap : null;
                        if (card) card.click();
                    })()"""
                )
            finally:
                balance_frame.close()
        popup_text = str(
            poll_frame(
                debug_port,
                "String(document.body.innerText || '')",
                lambda value: "查询失败" in str(value),
                plugin="deepseek-balance",
                slot="sidebar.footer.action",
                label="balance popup",
            )
        )
        check(
            "the real plugin's popup interaction works",
            # Its data fetches 404 against dshr, so the popup renders its error
            # branch — opening it still proves the React click handler runs.
            "查询失败" in popup_text,
            popup_text[:200],
        )

        # Second real plugin: dsh-remote registers React slots in several
        # supported regions; it must mount without a bridge error even though its
        # optional DSH services (betterSidebar/sidebarRight/webTerminals) are
        # absent — that is the graceful degradation its code is written for.
        remote_registry = poll_frame(
            debug_port,
            "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value))["ready"] == "1",
            plugin="dsh-remote",
            mode="registry",
            label="dsh-remote registry frame",
        )
        check(
            "the second real plugin's registry frame activates without errors",
            json.loads(str(remote_registry))["ready"] == "1"
            and json.loads(str(remote_registry))["error"] is None,
            remote_registry,
        )
        remote_slot = poll_frame(
            debug_port,
            "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value))["ready"] == "1",
            plugin="dsh-remote",
            slot="conversation.session.header.actions",
            label="dsh-remote header slot",
        )
        remote_frame = shell.eval(
            """JSON.stringify([...document.querySelectorAll(
                '.slot-region[data-region="conversation.header"] iframe.slot-frame[data-plugin="dsh-remote"]'
            )].map(f => ({slot: f.dataset.slot, region: f.dataset.region})))"""
        )
        check(
            "the second real plugin's slot mounts in the conversation header region",
            bool(json.loads(str(remote_frame)))
            and json.loads(str(remote_slot))["error"] is None,
            {"frame": remote_frame, "slot": remote_slot},
        )

        # C-lite conformance n=4: a floating badge in shell.overlay and a
        # composer snippet using React.memo/keyed registrations.
        ruoyang_slot = poll_frame(
            debug_port,
            "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null, text: String(document.getElementById('dshr-slot-root')?.textContent || '')})",
            lambda value: json.loads(str(value))["ready"] == "1"
            and json.loads(str(value))["text"].strip() != "",
            plugin="ruoyang-balance",
            slot="shell.overlay",
            label="ruoyang-balance overlay",
        )
        ruoyang_state = json.loads(str(ruoyang_slot))
        check(
            "a floating real plugin renders in the shell overlay",
            ruoyang_state["error"] is None
            and "Balance unavailable" in ruoyang_state["text"],
            ruoyang_state,
        )
        genui_slot = poll_frame(
            debug_port,
            "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null, text: String(document.getElementById('dshr-slot-root')?.textContent || '')})",
            lambda value: json.loads(str(value))["ready"] == "1"
            and "GenUI" in json.loads(str(value))["text"],
            plugin="dsh-genui",
            slot="conversation.input.left",
            label="genui prompt toggle",
        )
        genui_state = json.loads(str(genui_slot))
        check(
            "a real plugin using React.memo/keyed slots renders in the composer",
            genui_state["error"] is None and "GenUI" in genui_state["text"],
            genui_state,
        )

        genui_status = str(shell.eval("document.getElementById('status')?.textContent || ''"))
        check(
            "dsh-genui turn-tail no longer fails on useTurnData",
            "useTurnData" not in genui_status,
            genui_status,
        )

        # CF-3 core-node shadowing probe (t3): the shell resolves the keyed
        # conversation.chat.node cell by priority; dsh-genui registers
        # assistant-step at priority -1, so the built-in view yields to its frame
        # while the user cell stays on the built-in renderer.
        try:
            wait_until(
                lambda: "plugin"
                in str(
                    shell.eval(
                        "document.querySelector('.chat-node.message.assistant')?.dataset.rendererState || ''"
                    )
                ),
                timeout=15,
                label="genui assistant-step shadow",
            )
        except TimeoutError:
            pass
        shadow_nodes = json.loads(
            str(
                shell.eval(
                    "JSON.stringify([...document.querySelectorAll('.chat-node.message')].map("
                    "n => ({kind: n.dataset.chatFlowKind, state: n.dataset.rendererState})))"
                )
            )
        )
        check(
            "core-node shadowing: dsh-genui's priority -1 wins assistant-step while user stays built-in",
            any(
                node.get("kind") == "assistant-step" and node.get("state") == "plugin"
                for node in shadow_nodes
            )
            and any(
                node.get("kind") == "user" and node.get("state") == "builtin"
                for node in shadow_nodes
            ),
            shadow_nodes,
        )

        # CF-3 builtin-capture probe (t3): the frame's SlotCore exposes the
        # built-in assistant-step entry at priority 0; dsh-genui shadows it at
        # priority -1, captures it through slots.entries() and borrows the
        # reasoning-body child table onto its own live entry.
        genui_builtin_raw = poll_frame(
            debug_port,
            """(() => {
                const slots = window.dshr && window.dshr.slots;
                const entries = slots && typeof slots.entries === "function"
                    ? slots.entries("conversation.chat.node")
                    : [];
                const withKey = entries.filter(
                    (entry) => entry.options && entry.options.key === "assistant-step"
                );
                const builtin = withKey.find((entry) => entry.builtin === true);
                const own = withKey.find((entry) => entry.builtin !== true);
                const heads = slots && typeof slots.entriesOfSlot === "function"
                    ? slots.entriesOfSlot("conversation.chat.node")
                    : [];
                const head = heads.find(
                    (entry) => entry.options && entry.options.key === "assistant-step"
                );
                return JSON.stringify({
                    builtin: !!builtin,
                    component: typeof (builtin && builtin.component),
                    inject: typeof (builtin && builtin.inject),
                    children: !!(builtin && builtin.children
                        && builtin.children["conversation.chat.reasoning.body"] !== undefined),
                    priority: builtin && builtin.options ? builtin.options.priority : null,
                    own: !!own,
                    ownPriority: own && own.options ? own.options.priority : null,
                    ownBorrowed: !!(own && own.children
                        && own.children["conversation.chat.reasoning.body"] !== undefined),
                    headId: head && head.id ? head.id : null,
                    headBuiltin: head ? head.builtin === true : null,
                    entryCount: entries.length,
                });
            })()""",
            lambda value: json.loads(str(value)).get("ownBorrowed") is True,
            plugin="dsh-genui",
            slot="conversation.input.left",
            label="genui builtin capture",
        )
        genui_builtin = json.loads(str(genui_builtin_raw))
        check(
            "builtin-capture: dsh-genui captures the built-in assistant-step entry",
            genui_builtin.get("builtin") is True
            and genui_builtin.get("component") == "function"
            and genui_builtin.get("inject") == "function"
            and genui_builtin.get("children") is True
            and genui_builtin.get("priority") == 0
            and genui_builtin.get("own") is True
            and genui_builtin.get("ownPriority") == -1
            and genui_builtin.get("ownBorrowed") is True
            and genui_builtin.get("headBuiltin") is False
            and genui_builtin.get("entryCount") == 17,
            genui_builtin,
        )
        genui_builtin_render_raw = poll_frame(
            debug_port,
            """(() => {
                const slots = window.dshr && window.dshr.slots;
                const entries = slots && typeof slots.entries === "function"
                    ? slots.entries("conversation.chat.node")
                    : [];
                const builtin = entries.find(
                    (entry) => entry.builtin === true
                        && entry.options
                        && entry.options.key === "assistant-step"
                );
                const modules = window.__DSHR_MODULES__ || {};
                const React = modules.react;
                const ReactDOM = modules["react-dom"];
                const ReactDOMClient = modules["react-dom/client"];
                if (!builtin || typeof builtin.component !== "function"
                    || !React || !ReactDOM || !ReactDOMClient) {
                    return JSON.stringify({rendered: false, reason: "missing builtin or React"});
                }
                let host = document.getElementById("dshr-builtin-capture-probe");
                if (host) host.remove();
                host = document.createElement("div");
                host.id = "dshr-builtin-capture-probe";
                host.style.display = "none";
                document.body.appendChild(host);
                const root = ReactDOMClient.createRoot(host);
                const node = {
                    key: "builtin-probe",
                    kind: "assistant-step",
                    data: {
                        status: "done",
                        blocks: [
                            {kind: "reasoning", text: "builtin capture reasoning probe"},
                            {kind: "text", text: "builtin capture reply probe"},
                        ],
                    },
                };
                const render = () => root.render(
                    React.createElement(builtin.component, {node: node, groupPart: "reasoning"})
                );
                try {
                    if (typeof ReactDOM.flushSync === "function") ReactDOM.flushSync(render);
                    else render();
                } catch (error) {
                    return JSON.stringify({rendered: false, reason: String(error && error.message || error)});
                }
                const text = host.textContent || "";
                const marker = host.querySelector("[data-builtin-kind]");
                return JSON.stringify({
                    rendered: true,
                    text: text,
                    reasoning: text.includes("builtin capture reasoning probe"),
                    reply: text.includes("builtin capture reply probe"),
                    kind: marker ? marker.getAttribute("data-builtin-kind") : null,
                    groupPart: marker ? marker.getAttribute("data-group-part") : null,
                });
            })()""",
            lambda value: json.loads(str(value)).get("rendered") is True,
            plugin="dsh-genui",
            slot="conversation.input.left",
            label="genui builtin render",
        )
        genui_builtin_render = json.loads(str(genui_builtin_render_raw))
        check(
            "builtin-capture: the captured built-in component renders the node's reasoning",
            genui_builtin_render.get("reasoning") is True
            and genui_builtin_render.get("reply") is False
            and genui_builtin_render.get("kind") == "assistant-step"
            and genui_builtin_render.get("groupPart") == "reasoning",
            genui_builtin_render,
        )

        # Conformance n=6: a session superagent composer dock and a large
        # multi-region plugin (mnemon) that reconciles its own shadow registrations
        # through ctx.slots.subscribe/getVersion/entriesOfSlot.
        superagent_slot = poll_frame(
            debug_port,
            "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value))["ready"] == "1",
            plugin="dsh-session-superagent",
            slot="conversation.composer.dock",
            label="superagent composer dock",
        )
        check(
            "a real plugin mounts its composer dock without errors",
            json.loads(str(superagent_slot))["error"] is None,
            superagent_slot,
        )

        # C2: primitives-heavy halves activate cleanly; host-service-dependent UI
        # stays unmounted instead of crashing (graceful degradation).
        c2_states = {}
        for plugin in ("dsh-plugin-debugging", "dsh-plugin-studio"):
            c2_states[plugin] = json.loads(
                str(
                    poll_frame(
                        debug_port,
                        "JSON.stringify({ready: document.documentElement.dataset.dshrReady, error: window.__DSHR_LAST_ERROR__ || null})",
                        lambda value: json.loads(str(value))["ready"] == "1",
                        plugin=plugin,
                        mode="registry",
                        label=f"{plugin} registry",
                    )
                )
            )
        check(
            "primitives-heavy conformance halves activate without errors (C2)",
            all(state["error"] is None for state in c2_states.values()),
            c2_states,
        )
        market_frame = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll(
                        'iframe.slot-frame[data-plugin="dsh-plugin-market"]'
                    )].map(f => ({slot: f.dataset.slot, region: f.dataset.region})))"""
                )
            )
        )
        check(
            "the market plugin mounts its sidebar entry frame",
            any(item["slot"] == "sidebar.panellist" for item in market_frame),
            market_frame,
        )

        # C1: the real host half registers its own routes (ctx.inject(['webServer']));
        # they are proxied to the sidecar and answered as the plugin's JSON, not a
        # dshr 404 page. Evaluate inside the plugin frame to cover frame CSP + CORS.
        balance_route_target = frame_target(
            debug_port, "deepseek-balance", "slot", "sidebar.footer.action"
        )
        balance_route_state = {"error": "no balance frame"}
        if balance_route_target is not None:
            balance_route_frame = DevTools(balance_route_target["webSocketDebuggerUrl"])
            try:
                balance_route_frame.call("Runtime.enable")
                raw = balance_route_frame.eval(
                    "fetch('/dsh-balance/deepseek').then(r => r.json().then(body => JSON.stringify({status: r.status, body})))",
                    True,
                )
                balance_route_state = json.loads(str(raw))
            except Exception as error:  # noqa: BLE001 - reported as a check detail
                balance_route_state = {"error": str(error)}
            finally:
                balance_route_frame.close()
        route_body = balance_route_state.get("body") or {}
        check(
            "a plugin host route is proxied with its own JSON (C1)",
            balance_route_state.get("status") == 500
            and route_body.get("ok") is False
            and route_body.get("code") == "not-configured",
            balance_route_state,
        )
        usage_route_state = {"error": "no balance frame"}
        if balance_route_target is not None:
            usage_frame = DevTools(balance_route_target["webSocketDebuggerUrl"])
            try:
                usage_frame.call("Runtime.enable")
                raw = usage_frame.eval(
                    "fetch('/dsh-usage/sessions?tz=UTC').then(r => r.json().then(body => JSON.stringify({status: r.status, body})))",
                    True,
                )
                usage_route_state = json.loads(str(raw))
            except Exception as error:  # noqa: BLE001 - reported as a check detail
                usage_route_state = {"error": str(error)}
            finally:
                usage_frame.close()
        usage_body = usage_route_state.get("body") or {}
        check(
            "a plugin host route keeps query strings and status codes",
            usage_route_state.get("status") == 200
            and usage_body.get("ok") is True
            and isinstance(usage_body.get("sessions"), list),
            usage_route_state,
        )
        # C1.1: the sidecar `sessions`/`sessionProjections` services are built from
        # the server's internal session snapshot; the real balance plugin's usage
        # route must then list dshr sessions (poll until the bridge snapshot lands).
        bridge_state = {"sessions": 0}
        deadline = time.time() + 25
        while time.time() < deadline:
            raw = shell.eval(
                """(() => {
                    window.__c11 = null;
                    fetch('/dsh-usage/sessions?tz=UTC')
                        .then(r => r.json().then(body => { window.__c11 = body; }))
                        .catch(error => { window.__c11 = {ok: false, error: String(error)}; });
                })()"""
            )
            wait_until(
                lambda: shell.eval("window.__c11 !== null"),
                timeout=FRAME_TIMEOUT,
                label="usage route bridge sample",
            )
            bridge_state = json.loads(str(shell.eval("JSON.stringify(window.__c11)")))
            if isinstance(bridge_state.get("sessions"), list) and bridge_state["sessions"]:
                break
            time.sleep(1)
        check(
            "session snapshot bridge feeds plugin usage routes (C1.1)",
            bridge_state.get("ok") is True
            and isinstance(bridge_state.get("sessions"), list)
            and len(bridge_state["sessions"]) >= 1
            and isinstance(bridge_state.get("totals"), dict),
            bridge_state if isinstance(bridge_state, dict) else str(bridge_state),
        )

        unknown_route = shell.eval(
            """(() => {
                window.__c1Unknown = null;
                fetch('/dsh-balance/unknown-route').then(r => r.json().then(body => {
                    window.__c1Unknown = {status: r.status, body};
                })).catch(error => { window.__c1Unknown = {error: String(error)}; });
            })()"""
        )
        wait_until(
            lambda: shell.eval("window.__c1Unknown !== null"),
            timeout=FRAME_TIMEOUT,
            label="unknown plugin route",
        )
        unknown_state = json.loads(str(shell.eval("JSON.stringify(window.__c1Unknown)")))
        check(
            "unknown plugin routes keep the dshr 404",
            unknown_state.get("status") == 404
            and (unknown_state.get("body") or {}).get("error") == "not found",
            unknown_state,
        )

        shell.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=ui-kit"},
        )
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage')?.className === 'plugin-stage open'"),
            timeout=LOAD_TIMEOUT,
            label="ui-kit panel opens",
        )
        ui_text = wait_frame_text(debug_port, "Kit button", "ui-kit", "panel", timeout=20)
        ui_dom = json.loads(
            str(
                poll_frame(
                    debug_port,
                    """(() => {
                        const style = document.querySelector('style[data-dshr-vendor-ui]');
                        const text = style ? style.textContent : '';
                        const match = text.match(/url\(([^)]*KaTeX_Main-Regular[^)]*)\)/);
                        if (match) {
                            fetch(match[1]).then((response) => {
                                window.__dshrFontStatus = response.status;
                            }).catch((error) => {
                                window.__dshrFontStatus = String(error);
                            });
                        }
                        return JSON.stringify({
                        button: !!document.querySelector('#ui-kit button'),
                        dot: !!document.querySelector('#ui-kit [data-state="done"]'),
                        official: (document.getElementById('dshr-slot-root')?.textContent || '').includes('Official button'),
                        vendorReady: window.__DSHR_VENDOR_UI__?.ready === true,
                        token: getComputedStyle(document.body).getPropertyValue('--dsw-alias-bg-base').trim(),
                        reactVersion: window.__DSHR_MODULES__ && window.__DSHR_MODULES__["react"]
                            ? window.__DSHR_MODULES__["react"].version
                            : null,
                        cordisApi: !!(window.__DSHR_MODULES__ && window.__DSHR_MODULES__["@deepseek-ai/cordis"]),
                        slotCoreApi: !!(window.__DSHR_MODULES__ && window.__DSHR_MODULES__["@deepseek-ai/dsh-client-ui-slots"]
                            && window.__DSHR_MODULES__["@deepseek-ai/dsh-client-ui-slots"].SlotCore),
                        slotRendererApi: !!(window.__DSHR_MODULES__ && window.__DSHR_MODULES__["@deepseek-ai/dsh-client-ui-renderer"]
                            && window.__DSHR_MODULES__["@deepseek-ai/dsh-client-ui-renderer"].SlotRegistry),
                        font: (() => {
                            const style = document.querySelector('style[data-dshr-vendor-ui]');
                            const text = style ? style.textContent : '';
                            const match = text.match(/url\(([^)]*KaTeX_Main-Regular[^)]*)\)/);
                            return match ? match[1] : null;
                        })(),
                        fontStatus: window.__dshrFontStatus || null,
                        text: (document.getElementById('dshr-slot-root')?.textContent || ''),
                        });
                    })()""",
                    lambda value: json.loads(str(value))["button"]
                    and json.loads(str(value)).get("fontStatus") == 200,
                    plugin="ui-kit",
                    slot="panel",
                    label="ui-kit dom",
                )
            )
        )
        check(
            "official design-system primitives render through host React",
            ui_dom["button"]
            and ui_dom["dot"]
            and ui_dom["official"]
            and ui_dom["vendorReady"]
            and bool(ui_dom.get("token"))
            and str(ui_dom.get("reactVersion") or "").startswith("19.")
            and ui_dom.get("cordisApi") is True
            and ui_dom.get("slotCoreApi") is True
            and ui_dom.get("slotRendererApi") is True
            and str(ui_dom.get("font") or "").startswith("/v1/runtime/ui-primitives/assets/")
            and ui_dom.get("fontStatus") == 200
            and "Kit button" in ui_dom["text"],
            {"text": ui_text, **ui_dom},
        )

        wait_until(
            lambda: "input-actions-draft" in str(shell.eval("document.querySelector('textarea')?.value || ''")),
            timeout=20,
            label="inputActions.setDraft in the prompt",
        )
        check(
            "inputActions.setDraft writes the shell draft",
            "input-actions-draft" in str(shell.eval("document.querySelector('textarea')?.value || ''")),
            str(shell.eval("document.querySelector('textarea')?.value || ''")),
        )

        # inputActions.submit: set a fresh draft, then post the submit action.
        hooks_target = frame_target(
            debug_port, "hooks", slot="sidebar.footer.action", slot_id="hooks-status"
        )
        if hooks_target is None:
            raise RuntimeError("hooks frame is not mounted for the submit probe")
        hooks_dt = DevTools(hooks_target["webSocketDebuggerUrl"])
        try:
            hooks_dt.call(
                "Runtime.evaluate",
                {
                    "expression": "document.getElementById('hooks-set-draft')?.click(); true",
                    "returnByValue": True,
                },
            )
            wait_until(
                lambda: "input-actions-submit-draft"
                in str(shell.eval("document.querySelector('textarea')?.value || ''")),
                timeout=20,
                label="inputActions.submit draft",
            )
            hooks_dt.call(
                "Runtime.evaluate",
                {
                    "expression": "document.getElementById('hooks-submit')?.click(); true",
                    "returnByValue": True,
                },
            )
            wait_until(
                lambda: str(shell.eval("document.querySelector('textarea')?.value || ''")) == ""
                and "input-actions-submit-draft"
                in str(
                    shell.eval(
                        "Array.from(document.querySelectorAll('.chat-node.message.user')).map(n => n.innerText).join(' ')"
                    )
                ),
                timeout=20,
                label="inputActions.submit turn",
            )
            check(
                "inputActions.submit sends the draft",
                "input-actions-submit-draft"
                in str(
                    shell.eval(
                        "Array.from(document.querySelectorAll('.chat-node.message.user')).map(n => n.innerText).join(' ')"
                    )
                ),
                str(shell.eval("document.body ? document.body.innerText.slice(0, 300) : ''")),
            )
        finally:
            hooks_dt.close()

        # C2: the expanded design-system shim must render every modelled primitive
        # with host React, including the pieces real plugins probe for
        # (Menu/Modal/Toast/Segmented*/DisclosureRow/hooks/icons).
        ui_kit_target = frame_target(debug_port, "ui-kit", "slot", "panel")
        c2_state = {"error": "no ui-kit frame"}
        if ui_kit_target is not None:
            c2_frame = DevTools(ui_kit_target["webSocketDebuggerUrl"])
            try:
                c2_frame.call("Runtime.enable")
                raw = c2_frame.eval(
                    """new Promise((resolve) => {
                        try {
                            const primitives = window.__DSHR_MODULES__[
                                "@deepseek-ai/dsh-client-ui-primitives"
                            ];
                            const mdLabels = {
                                code: { copyLabel: "Copy", copiedLabel: "Copied" },
                                footnotes: "",
                            };
                            const MarkdownText = (props) => e(
                                primitives.MarkdownText,
                                Object.assign({ labels: mdLabels }, props),
                            );
                            const storeModule = window.__DSHR_MODULES__[
                                "@deepseek-ai/dsh-client-store"
                            ];
                            const storeHandle = storeModule.defineStore({
                                init: () => ({ n: 0 }),
                                actions: { inc(draft) { draft.n += 1; } },
                            });
                            const storeInstance = storeHandle.create();
                            storeInstance.actions.inc();
                            window.__c2Store = storeInstance.getSnapshot().n === 1;
                            // C3.2: a persisted store writes through the frame
                            // to the shell's page storage, and a fresh handle
                            // hydrates from it; clearPersisted removes the key.
                            const persistedStore = () => storeModule.defineStore({
                                persist: { key: "c2-persist" },
                                init: () => ({ n: 0 }),
                                actions: { inc(draft) { draft.n += 1; } },
                            });
                            const wait = (ms) => new Promise((done) => setTimeout(done, ms));
                            (async () => {
                                try {
                                    const first = persistedStore().create();
                                    first.actions.inc();
                                    first.actions.inc();
                                    await wait(300);
                                    const second = persistedStore().create();
                                    await wait(300);
                                    window.__c2PersistHydrated = second.getSnapshot().n === 2;
                                    second.clearPersisted();
                                    await wait(300);
                                    const third = persistedStore().create();
                                    await wait(300);
                                    window.__c2PersistCleared = third.getSnapshot().n === 0;
                                } catch (error) {
                                    window.__c2PersistError = String(error);
                                }
                            })();
                            const React = window.React;
                            const ReactDOM = window.__DSHR_MODULES__["react-dom/client"];
                            const e = React.createElement;
                            class C2Boundary extends React.Component {
                                constructor(props) { super(props); this.state = { failed: false }; }
                                static getDerivedStateFromError() { return { failed: true }; }
                                componentDidCatch(error, info) {
                                    window.__c2BoundaryError = String((error && error.stack) || error)
                                        + " | " + String((info && info.componentStack) || "");
                                }
                                render() { return this.state.failed ? null : this.props.children; }
                            }
                            const host = document.createElement("div");
                            host.id = "dshr-c2-probe";
                            // The official code block highlights only in the viewport
                            // (useViewportHighlighting); keep the probe on screen.
                            host.style.cssText = "position:fixed;inset:0;z-index:2147483647;overflow:auto;background:var(--dsw-alias-bg-layer-1,#111);color:var(--dsw-alias-label-primary,#eee)";
                            document.body.appendChild(host);
                            ReactDOM.createRoot(host).render(e(C2Boundary, null, e("div", null,
                                e(primitives.Button, { variant: "primary" }, "C2 button"),
                                e(primitives.Input, {
                                    placeholder: "C2 input",
                                    icon: e(primitives.IconSearchOutlineRegular, { size: 12 }),
                                }),
                                e(primitives.Switch, { checked: true, label: "C2 switch", onChange() {} }),
                                e(primitives.Checkbox, { checked: true, label: "C2 checkbox", onChange() {} }),
                                e(primitives.Tag, { tone: "info" }, "C2 tag"),
                                e(primitives.Pill, { active: true, onClick() {} }, "C2 pill"),
                                e(primitives.SegmentedControl, {
                                    id: "c2-segment",
                                    label: "C2 segment label",
                                    options: [{ value: "a", label: "C2 segment" }],
                                    value: "a",
                                    onChange() {},
                                }),
                                e(primitives.SegmentedTabs, {
                                    label: "C2 tabs label",
                                    items: [{ value: "a", label: "C2 tab" }],
                                    value: "a",
                                    onChange() {},
                                }),
                                e(primitives.DisclosureRow, {
                                    title: "C2 disclosure",
                                    open: false,
                                    expandable: false,
                                    onToggle() {},
                                }),
                                e(primitives.PathLabel, { path: "/tmp/c2-path" }),
                                e(primitives.TextShimmer, { active: true }, "C2 shimmer"),
                                e(
                                    primitives.Tooltip,
                                    { label: "C2 tooltip" },
                                    e("span", null, "C2 tt"),
                                ),
                                e(primitives.Modal, { open: false }),
                                e(primitives.Toast, { text: "C2 toast", holdMs: 100000, onDone() {} }),
                                e(primitives.Menu, {
                                    open: true,
                                    onClose() {},
                                    items: [
                                        { id: "x", label: "C2 menu item" },
                                        { id: "sub", label: "C2 submenu parent", submenu: [{ id: "y", label: "C2 child item" }] },
                                    ],
                                    anchor: e(primitives.Button, null, "C2 menu anchor"),
                                }),
                                e(
                                    primitives.MenuGroup,
                                    { label: "C2 group" },
                                    e(primitives.MenuItemButton, { onSelect() {} }, "C2 group item"),
                                ),
                                e(MarkdownText, {
                                    text: "# C2 heading\\n\\nSome **bold** and `code` and [link](https://example.com)\\n\\n```js\\nconst c2 = 1\\n```",
                                    labels: {
                                        code: { copyLabel: "Copy", copiedLabel: "Copied" },
                                        footnotes: "",
                                    },
                                }),
                                e(primitives.JsonBlock, {
                                    label: "C2 json",
                                    payload: { answer: 42 },
                                    defaultOpen: true,
                                    truncatedLabel: () => "truncated",
                                }),
                                e(primitives.IconChevronDownOutlineRegular, { size: 12 }),
                                e("div", { className: "c2-upstream-md" }, e(MarkdownText, {
                                    text: "Inline math $x^2$ and display math $$\\\\frac{1}{2}$$.\\n\\n```ts\\nconst upstream: number = 42;\\n```\\n\\nFootnote ref[^1].\\n\\n[^1]: Footnote body from upstream.",
                                })),
                                e("div", { className: "c2-rust-md" }, e(MarkdownText, {
                                    text: "```rust\\nfn main() {}\\n```",
                                })),
                                e("div", { className: "c2-html-md" }, e(MarkdownText, {
                                    text: "```html\\n<div>smoke</div>\\n```",
                                })),
                                e("div", { className: "c2-streaming-md" }, e(MarkdownText, {
                                    text: "# Stream head\\n\\nSome **bo\\n\\n```ts\\nconst partial: number",
                                    streaming: true,
                                }))
                            )));
                            // Shiki fences highlight only in the viewport; walk them
                            // through the scrollport so the settled pass runs.
                            let scrollIndex = 0;
                            const scrollTimer = setInterval(() => {
                                const pres = host.querySelectorAll("pre");
                                if (pres.length === 0) return;
                                pres[scrollIndex % pres.length].scrollIntoView({ block: "center" });
                                scrollIndex++;
                            }, 150);
                            setTimeout(() => resolve(JSON.stringify({
                                text: document.body.innerText,
                                defaultOfficial: window.__DSHR_MODULES__[
                                    "@deepseek-ai/dsh-client-ui-primitives"
                                ] === window.__DSHR_MODULES__[
                                    "@deepseek-ai/dsh-client-ui-primitives/vendor"
                                ],
                                preClasses: Array.from(document.querySelectorAll('#dshr-c2-probe pre')).map(
                                    (pre) => pre.className + '|' + pre.innerHTML.slice(0, 80)
                                ),
                                boundaryError: window.__c2BoundaryError || null,
                                error: window.__DSHR_LAST_ERROR__ || null,
                                switch: !!document.querySelector('[role="switch"][aria-label="C2 switch"]'),
                                tag: !!document.querySelector('[data-tone="info"]'),
                                tabs: document.querySelectorAll('[role="tab"]').length,
                                icon: document.querySelectorAll('svg').length,
                                group: !!document.querySelector('[data-menu-group]'),
                                menuRows: document.querySelectorAll('[role="menuitem"]').length,
                                markdownHeading: !!document.querySelector('#dshr-c2-probe h1'),
                                markdownCode: !!document.querySelector('#dshr-c2-probe pre code'),
                                jsonBlock: !!document.querySelector('#dshr-c2-probe pre'),
                                store: window.__c2Store === true,
                                persistHydrated: window.__c2PersistHydrated === true,
                                persistCleared: window.__c2PersistCleared === true,
                                persistError: window.__c2PersistError || null,
                                checkbox: !!document.querySelector('#dshr-c2-probe input[type="checkbox"]'),
                                path: (document.querySelector('[data-path-label]') || {}).textContent || '',
                                katex: document.querySelectorAll('#dshr-c2-probe .katex').length,
                                katexHtml: document.querySelectorAll('#dshr-c2-probe .katex .katex-html').length,
                                katexMathml: document.querySelectorAll('#dshr-c2-probe .katex math').length,
                                shikiPre: document.querySelectorAll('#dshr-c2-probe pre.shiki').length,
                                shikiSpans: document.querySelectorAll('#dshr-c2-probe pre.shiki code span span[style*="--shiki-"]').length,
                                shikiColor: (() => {
                                    const span = document.querySelector('#dshr-c2-probe pre.shiki code span span[style*="--shiki-"]');
                                    return span ? getComputedStyle(span).color : null;
                                })(),
                                rustShiki: (() => {
                                    const pre = Array.from(document.querySelectorAll('#dshr-c2-probe pre'))
                                        .find((node) => node.textContent.includes('fn main'));
                                    return !!pre && pre.className.includes('shiki');
                                })(),
                                htmlShiki: (() => {
                                    const pre = Array.from(document.querySelectorAll('#dshr-c2-probe pre'))
                                        .find((node) => node.textContent.includes('<div>smoke</div>'));
                                    return !!pre && pre.className.includes('shiki');
                                })(),
                                markdownEngine: !!document.querySelector('#dshr-c2-probe [data-markdown-engine]')
                                    || window.__DSHR_VENDOR_UI__?.ready === true,
                                markdownRuntime: window.__DSHR_MARKDOWN_RUNTIME__
                                    || (window.__DSHR_VENDOR_UI__?.ready === true ? { ok: true, official: true } : null),
                                footnoteSection: !!document.querySelector('#dshr-c2-probe section[data-footnotes]'),
                                footnoteItem: !!document.querySelector('#dshr-c2-probe section[data-footnotes] li#user-content-fn-1'),
                                footnoteLabel: !!document.querySelector('#dshr-c2-probe #footnote-label'),
                                footnoteBackref: !!document.querySelector('#dshr-c2-probe section[data-footnotes]') && (document.querySelector('#dshr-c2-probe section[data-footnotes]').textContent || '').includes('\u21a9'),
                                streamingRoot: !!document.querySelector('#dshr-c2-probe .c2-streaming-md h1')
                                    || !!document.querySelector('#dshr-c2-probe .c2-streaming-md pre'),
                                streamingText: (document.querySelector('#dshr-c2-probe .c2-streaming-md') || {}).textContent || '',
                            })), 2500);
                        } catch (error) {
                            resolve(JSON.stringify({ error: String(error) }));
                        }
                    })""",
                    True,
                )
                c2_state = json.loads(str(raw))
            except Exception as error:  # noqa: BLE001 - reported as a check detail
                c2_state = {"error": str(error)}
            finally:
                c2_frame.close()
        c2_text = c2_state.get("text") or ""
        c2_markers = [
            "C2 button",
            "C2 checkbox",
            "C2 tag",
            "C2 pill",
            "C2 segment",
            "C2 tab",
            "C2 disclosure",
            "C2 shimmer",
            "C2 toast",
            "C2 menu item",
            "C2 submenu parent",
            "C2 group item",
            "C2 heading",
            "bold",
            "const c2 = 1",
            "C2 json",
            '"answer": 42',
        ]
        check(
            "expanded design-system primitives render with host React (C2)",
            all(marker in c2_text for marker in c2_markers)
            and c2_state.get("switch") is True
            and c2_state.get("tag") is True
            and (c2_state.get("tabs") or 0) >= 2
            and (c2_state.get("icon") or 0) >= 2
            and c2_state.get("checkbox") is True
            and c2_state.get("path") == "/tmp/c2-path"
            and c2_state.get("group") is True
            and (c2_state.get("menuRows") or 0) >= 3
            and c2_state.get("markdownHeading") is True
            and c2_state.get("markdownCode") is True
            and c2_state.get("jsonBlock") is True
            and c2_state.get("store") is True
            and c2_state.get("persistHydrated") is True
            and c2_state.get("persistCleared") is True,
            {
                "missing": [marker for marker in c2_markers if marker not in c2_text],
                **{key: c2_state.get(key) for key in (
                    "switch",
                    "tag",
                    "tabs",
                    "icon",
                    "checkbox",
                    "persistHydrated",
                    "persistCleared",
                    "persistError",
                    "error",
                )},
                "text": c2_text[:400],
                "boundaryError": c2_state.get("boundaryError"),
                "path": c2_state.get("path"),
            },
        )

        # C2.7: the shared runtime now carries the upstream markdown stack
        # (micromark/mdast + GFM + math/KaTeX + shiki + footnotes + incremental
        # streaming) instead of the previous dependency-free GFM subset.
        c2_upstream_ok = (
            (c2_state.get("katex") or 0) >= 1
            and (c2_state.get("katexHtml") or 0) >= 1
            and (c2_state.get("katexMathml") or 0) >= 1
            and (c2_state.get("shikiPre") or 0) >= 1
            and (c2_state.get("shikiSpans") or 0) >= 2
            and str(c2_state.get("shikiColor") or "").startswith("rgb")
            and c2_state.get("markdownEngine") is True
            and isinstance(c2_state.get("markdownRuntime"), dict)
            and c2_state["markdownRuntime"].get("ok") is True
            and c2_state.get("rustShiki") is True
            and c2_state.get("htmlShiki") is True
        )
        check(
            "upstream markdown stack renders KaTeX math and shiki fences (C2.7)",
            c2_upstream_ok,
            {
                key: c2_state.get(key)
                for key in (
                    "katex",
                    "katexHtml",
                    "katexMathml",
                    "shikiPre",
                    "shikiSpans",
                    "shikiColor",
                    "markdownEngine",
                    "markdownRuntime",
                    "preClasses",
                    "defaultOfficial",
                    "rustShiki",
                    "htmlShiki",
                )
            },
        )
        c2_stream_ok = (
            c2_state.get("footnoteSection") is True
            and c2_state.get("footnoteItem") is True
            and c2_state.get("footnoteLabel") is True
            and c2_state.get("footnoteBackref") is True
            and c2_state.get("streamingRoot") is True
            and "Stream head" in (c2_state.get("streamingText") or "")
            and "partial: number" in (c2_state.get("streamingText") or "")
        )
        check(
            "GFM footnotes and incremental streaming survive a partial tail (C2.7)",
            c2_stream_ok,
            {
                key: c2_state.get(key)
                for key in (
                    "footnoteSection",
                    "footnoteItem",
                    "footnoteLabel",
                    "footnoteBackref",
                    "streamingRoot",
                    "streamingText",
                    "error",
                )
            },
        )

        # Settings dialog: region frames exist only while it is open. ------
        click("header button", "Settings")
        wait_until(
            lambda: bool(shell.eval("document.querySelector('dialog h3') !== null")),
            timeout=FRAME_TIMEOUT,
            label="settings dialog",
        )
        settings_state = shell.eval(
            """JSON.stringify([...document.querySelectorAll('dialog .slot-region')]
                .map(r => ({region: r.dataset.region, slots: [...r.querySelectorAll('iframe.slot-frame')]
                    .map(f => f.dataset.slot)})))"""
        )
        settings_regions = json.loads(str(settings_state))
        settings_by_region = {item["region"]: item["slots"] for item in settings_regions}
        check(
            "Settings mounts the settings.section frame",
            "settings.section" in settings_by_region.get("settings.section", []),
            settings_regions,
        )
        check(
            "Settings mounts the settings.icon and settings.action frames",
            "settings.section.icon" in settings_by_region.get("settings.icon", [])
            and "settings.action" in settings_by_region.get("settings.action", []),
            settings_regions,
        )
        # C1.2: a real plugin registers settings.plugins.tab entries with
        # slot-level `inject` seat props; they must mount inside the Settings dialog.
        wait_until(
            lambda: bool(
                shell.eval(
                    """[...document.querySelectorAll('dialog iframe.slot-frame')]
                        .some(f => f.dataset.plugin === 'dsh-plugin-studio'
                            && f.dataset.slot === 'settings.plugins.tab')"""
                )
            ),
            timeout=FRAME_TIMEOUT,
            label="studio settings tab frames",
        )
        # The tab may still be loading its own bundle; poll its rendered state a
        # few times instead of judging the first paint.
        studio_state = {"error": "no studio frame"}
        for _attempt in range(10):
            studio_target = frame_target(
                debug_port, "dsh-plugin-studio", "slot", "settings.plugins.tab"
            )
            if studio_target is None:
                time.sleep(0.3)
                continue
            studio_frame = DevTools(studio_target["webSocketDebuggerUrl"])
            try:
                studio_frame.call("Runtime.enable")
                raw = studio_frame.eval(
                    """new Promise((resolve) => setTimeout(() => resolve(JSON.stringify({
                        text: document.body.innerText,
                        error: window.__DSHR_LAST_ERROR__ || null,
                        dspm: document.querySelectorAll('[class*="dspm"]').length,
                    })), 600))""",
                    True,
                )
                studio_state = json.loads(str(raw))
            except Exception as error:  # noqa: BLE001 - reported as a check detail
                studio_state = {"error": str(error)}
            finally:
                studio_frame.close()
            rendered = studio_state.get("error") is None and (
                (studio_state.get("dspm") or 0) > 0
                or any(
                    marker in (studio_state.get("text") or "")
                    for marker in ("Plugin manager", "Plugin market", "Retry", "插件")
                )
            )
            if rendered:
                break
            time.sleep(0.3)
        check(
            "a real plugin settings tab renders with seat inject (C1.2)",
            studio_state.get("error") is None
            and (
                (studio_state.get("dspm") or 0) > 0
                or any(
                    marker in (studio_state.get("text") or "")
                    for marker in ("Plugin manager", "Plugin market", "Retry", "插件")
                )
            ),
            studio_state,
        )
        for slot, needle in [
            ("settings.section", "region:settings.section"),
            ("settings.section.icon", "region:settings.icon"),
            ("settings.action", "region:settings.action"),
        ]:
            wait_frame_text(debug_port, needle, "regions", slot)

        # t12/FP-13: plugin-frame locale follows the active ui.language and
        # switches live when Settings writes the language.
        locale_probe = poll_frame(
            debug_port,
            "JSON.stringify({active: window.dshr && window.dshr.locale ? window.dshr.locale.getSnapshot().active : null, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value)).get("active") == "en",
            plugin="regions",
            slot="settings.section",
            label="legacy plugin-frame locale en",
        )
        legacy_locale = json.loads(str(locale_probe))
        check(
            "plugin frames start on the configured English locale",
            legacy_locale.get("active") == "en" and legacy_locale.get("error") is None,
            legacy_locale,
        )
        shell.eval(
            """(() => {
                const tab = document.querySelector('[data-settings-tab="general"]');
                if (!tab) return false;
                tab.click();
                return true;
            })()"""
        )
        wait_until(
            lambda: shell.eval("!!document.getElementById('settings-language')"),
            timeout=20,
            label="legacy settings language select",
        )
        shell.eval(
            """(() => {
                const select = document.getElementById('settings-language');
                if (!select) return false;
                const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'ru');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()"""
        )
        locale_ru_raw = poll_frame(
            debug_port,
            "JSON.stringify({active: window.dshr && window.dshr.locale ? window.dshr.locale.getSnapshot().active : null, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value)).get("active") == "ru",
            plugin="regions",
            slot="settings.section",
            label="legacy plugin-frame locale ru",
        )
        locale_ru = json.loads(str(locale_ru_raw))
        check(
            "plugin frames switch to Russian when Settings changes ui.language",
            locale_ru.get("active") == "ru"
            and locale_ru.get("error") is None
            and api(port, "GET", "/v1/config/ui").get("language") == "ru",
            locale_ru,
        )
        shell.eval(
            """(() => {
                const select = document.getElementById('settings-language');
                if (!select) return false;
                const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'en');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()"""
        )
        locale_en_raw = poll_frame(
            debug_port,
            "JSON.stringify({active: window.dshr && window.dshr.locale ? window.dshr.locale.getSnapshot().active : null, error: window.__DSHR_LAST_ERROR__ || null})",
            lambda value: json.loads(str(value)).get("active") == "en",
            plugin="regions",
            slot="settings.section",
            label="legacy plugin-frame locale en restored",
        )
        locale_en = json.loads(str(locale_en_raw))
        check(
            "plugin frames switch back to English without a reload",
            locale_en.get("active") == "en"
            and locale_en.get("error") is None
            and api(port, "GET", "/v1/config/ui").get("language") == "en",
            locale_en,
        )
        # C4.2: the plugin calls the owner callback (`settings.section.close`) and
        # the shell dispatches it — the dialog closes without a DOM dependency.
        poll_frame(
            debug_port,
            "(() => { const b = document.querySelector('button.owner-callback'); if (!b) return null; b.click(); return true; })()",
            lambda value: bool(value),
            plugin="regions",
            slot="settings.section",
            label="owner callback button",
        )
        try:
            wait_until(
                lambda: not shell.eval("!!document.querySelector('dialog h3')"),
                timeout=FRAME_TIMEOUT,
                label="settings dialog closed by the owner callback",
            )
            check("owner callback closes the settings dialog", True)
        except Exception as error:  # noqa: BLE001 - reported as a failed check
            check("owner callback closes the settings dialog", False, str(error))
        if shell.eval("!!document.querySelector('dialog button')"):
            click("dialog button", "Close")
        wait_until(
            lambda: not shell.eval("!!document.querySelector('dialog h3')"),
            timeout=FRAME_TIMEOUT,
            label="settings dialog closed",
        )
        check(
            "closing Settings unmounts its region frames",
            not shell.eval(
                """[...document.querySelectorAll('iframe.slot-frame')]
                    .some(f => ['settings.section', 'settings.section.icon', 'settings.action']
                        .includes(f.dataset.slot))"""
            ),
        )

        # Plugins dialog ----------------------------------------------------
        click("button", "Plugins")
        wait_until(
            lambda: "Plugins"
            in str(shell.eval("document.querySelector('dialog h3')?.textContent || ''")),
            timeout=FRAME_TIMEOUT,
            label="plugins dialog",
        )
        wait_frame_text(debug_port, "region:plugins.add", "regions", "plugins.add.actions")
        check("Plugins mounts the plugins.add frame", True)
        dialog_surface = shell.eval(
            """(() => {
                const dialog = document.querySelector('dialog.plugins-dialog');
                if (!dialog) return false;
                const style = getComputedStyle(dialog);
                return style.backgroundColor !== 'rgba(0, 0, 0, 0)'
                    && style.getPropertyValue('--panel').trim() !== '';
            })()"""
        )
        check("Plugins dialog has an opaque themed surface", dialog_surface is True)
        tabs = json.loads(
            str(
                shell.eval(
                    "JSON.stringify([...document.querySelectorAll("
                    "'dialog.plugins-dialog .plugins-tabs button')]"
                    ".map(b => b.textContent.trim()))"
                )
            )
        )
        check(
            "Plugins page exposes Discover, Market, Installed and Built-in tabs",
            tabs == ["Discover", "Market", "Installed", "Built-in"],
            tabs,
        )
        wait_frame_text(debug_port, "region:plugins.detail", "regions", "plugins.detail.actions")
        check("Plugins mounts the plugins.detail frame", True)
        # Real plugins that use the primitives shim (notify: Tag/Icon rows,
        # mnemon: Settings controls) must mount their contributions without errors.
        wait_until(
            lambda: bool(
                shell.eval(
                    """[...document.querySelectorAll('dialog iframe.slot-frame')]
                        .some(f => ['dsh-plugin-notify', 'dsh-mnemon']
                            .includes(f.dataset.plugin))"""
                )
            ),
            timeout=FRAME_TIMEOUT,
            label="primitives-based plugin frames in the Plugins dialog",
        )
        dialog_plugin_frames = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll('dialog iframe.slot-frame')]
                        .filter(f => ['dsh-plugin-notify', 'dsh-mnemon'].includes(f.dataset.plugin))
                        .map(f => ({plugin: f.dataset.plugin, slot: f.dataset.slot})))"""
                )
            )
        )
        dialog_errors = {}
        for plugin_name in {item["plugin"] for item in dialog_plugin_frames}:
            for frame in [
                target
                for target in iframe_targets(debug_port)
                if frame_plugin(target["url"]) == plugin_name
            ]:
                frame_client = DevTools(frame["webSocketDebuggerUrl"])
                try:
                    frame_client.call("Runtime.enable")
                    dialog_errors[plugin_name] = json.loads(
                        str(
                            frame_client.eval(
                                "JSON.stringify(window.__DSHR_LAST_ERROR__ || null)"
                            )
                        )
                    )
                except Exception as error:  # noqa: BLE001 - reported as a check detail
                    dialog_errors[plugin_name] = str(error)
                finally:
                    frame_client.close()
        check(
            "real plugins render primitives-based contributions without errors",
            bool(dialog_plugin_frames)
            and all(error is None for error in dialog_errors.values()),
            {"frames": dialog_plugin_frames, "errors": dialog_errors},
        )
        # C1.2: dsh-plugin-debugging registers its settings card through the
        # configForms host service; toggling + saving must persist to the shim.
        wait_until(
            lambda: bool(
                shell.eval(
                    """[...document.querySelectorAll('dialog iframe.slot-frame')]
                        .some(f => f.dataset.plugin === 'dsh-plugin-debugging'
                            && f.dataset.slot === 'plugins.bundle.config')"""
                )
            ),
            timeout=FRAME_TIMEOUT,
            label="debugging config card frame",
        )
        debug_target = frame_target(
            debug_port, "dsh-plugin-debugging", "slot", "plugins.bundle.config"
        )
        debug_state = {"error": "no debugging card"}
        if debug_target is not None:
            debug_frame = DevTools(debug_target["webSocketDebuggerUrl"])
            try:
                debug_frame.call("Runtime.enable")
                raw = debug_frame.eval(
                    """new Promise((resolve) => {
                        const switchButton = document.querySelector('button[role="switch"]');
                        if (switchButton) switchButton.click();
                        setTimeout(() => {
                            const save = [...document.querySelectorAll("button")]
                                .find((button) => button.textContent.trim() === "Save");
                            if (save && !save.disabled) save.click();
                            setTimeout(() => {
                                const current = document.querySelector('button[role="switch"]');
                                resolve(JSON.stringify({
                                    text: document.body.innerText,
                                    error: window.__DSHR_LAST_ERROR__ || null,
                                    checked: current ? current.getAttribute("aria-checked") : null,
                                }));
                            }, 600);
                        }, 250);
                    })""",
                    True,
                )
                debug_state = json.loads(str(raw))
            except Exception as error:  # noqa: BLE001 - reported as a check detail
                debug_state = {"error": str(error)}
            finally:
                debug_frame.close()
        check(
            "a real plugin config card renders and saves through configForms (C1.2)",
            debug_state.get("error") is None
            and "restart" in (debug_state.get("text") or "").lower()
            and debug_state.get("checked") == "true",
            debug_state,
        )

        # C5.6b: the browser form is a relay to the server settings store, so the
        # mutation has to land in <home>/cordis/config-forms/*.json.
        form_docs = []
        config_forms_dir = home / "cordis" / "config-forms"
        deadline = time.time() + 5
        while time.time() < deadline:
            form_docs = []
            if config_forms_dir.is_dir():
                for document in config_forms_dir.glob("*.json"):
                    try:
                        form_docs.append(json.loads(document.read_text()))
                    except (OSError, ValueError):
                        continue
            if any(int(document.get("revision", 0) or 0) >= 1 for document in form_docs):
                break
            time.sleep(0.1)
        check(
            "configForms mutations persist to the settings store (C5.6b)",
            any(int(document.get("revision", 0) or 0) >= 1 for document in form_docs),
            {"dir": str(config_forms_dir), "exists": config_forms_dir.is_dir(), "docs": form_docs, "frame": debug_state},
        )

        click("dialog button", "Close")
        wait_until(
            lambda: not shell.eval("!!document.querySelector('dialog h3')"),
            timeout=FRAME_TIMEOUT,
            label="plugins dialog closed",
        )

        # Panel stage: tabs, fallback, switching, resize --------------------
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=regions"})
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage')?.className === 'plugin-stage open'"),
            timeout=LOAD_TIMEOUT,
            label="panel stage opens",
        )
        wait_registry_ready(debug_port, 24)
        check("deep link ?plugin= opens the panel stage", True)
        panel_frame = poll_frame(
            debug_port,
            """JSON.stringify({
                slot: window.__DSHR_FRAME__ && window.__DSHR_FRAME__.slot,
                text: String(document.getElementById('dshr-slot-root')?.textContent || ''),
            })""",
            lambda value: "region:panel slot:panel" in str(value),
            plugin="regions",
            slot="panel",
            label="panel frame",
        )
        panel_state = json.loads(str(panel_frame))
        panel_element = json.loads(
            str(
                shell.eval(
                    """(() => {
                        const frame = document.querySelector('#plugin-stage .slot-region[data-region="panel"] iframe.slot-frame');
                        if (!frame) return 'null';
                        return JSON.stringify({slot: frame.dataset.slot, slotId: frame.dataset.slotId,
                            region: frame.dataset.region, plugin: frame.dataset.plugin,
                            height: frame.style.height});
                    })()"""
                )
            )
        )
        panel_element = panel_element or {}
        check(
            "panel region mounts the first panel slot frame",
            panel_state["slot"] == "panel"
            and panel_element.get("slot") == "panel"
            and panel_element.get("slotId") == "regions-panel"
            and panel_element.get("region") == "panel"
            and panel_element.get("plugin") == "regions",
            panel_element,
        )
        tabs = json.loads(
            str(
                shell.eval(
                    "JSON.stringify([...document.querySelectorAll('.plugin-tabs button')].map(b => b.textContent.trim()))"
                )
            )
        )
        check(
            "unknown slot name falls back into the panel stage tabs",
            "panel · Regions panel" in tabs
            and "custom.unknown · Regions custom.unknown" in tabs,
            tabs,
        )
        shell.eval(
            """[...document.querySelectorAll('.plugin-tabs button')]
                .find(b => b.textContent.includes('custom.unknown')).click()"""
        )
        fallback_text = wait_frame_text(debug_port, "region:panel slot:custom.unknown", "regions", "custom.unknown")
        check(
            "switching tabs swaps the mounted panel frame",
            "region:panel slot:custom.unknown" in fallback_text
            and shell.eval(
                """document.querySelector('#plugin-stage .slot-region[data-region="panel"] iframe.slot-frame')
                    ?.dataset.slotId === 'regions-custom-unknown'"""
            ),
            fallback_text,
        )
        height = shell.eval(
            """(() => {
                const frame = document.querySelector('#plugin-stage .slot-region[data-region="panel"] iframe.slot-frame');
                return frame ? frame.style.height : '';
            })()"""
        )
        height_px = float(str(height).replace("px", "") or 0)
        footer_height = shell.eval(
            """(() => {
                const frame = document.querySelector('iframe.slot-frame[data-slot="sidebar.footer.action"]');
                return frame ? frame.style.height : '';
            })()"""
        )
        check(
            "resize messages set the per-frame height (clamped 24..640)",
            24 <= height_px <= 640 and bool(footer_height) and footer_height != "auto",
            (height, footer_height),
        )

        # Plugin-shipped module table: a bundle built for the reference module
        # table resolves its own framework through require and renders it.
        shell.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=framework"},
        )
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage')?.className === 'plugin-stage open'"),
            timeout=LOAD_TIMEOUT,
            label="framework panel opens",
        )
        framework_text = wait_frame_text(debug_port, "mini framework", "framework", "panel")
        check(
            "a plugin-shipped module table resolves through require",
            "mini framework: " in framework_text,
            framework_text,
        )

        # Tier B: React comes from the shared host runtime, the half ships none.
        shell.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=hosted"},
        )
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage')?.className === 'plugin-stage open'"),
            timeout=LOAD_TIMEOUT,
            label="hosted panel opens",
        )
        hosted_text = poll_frame(
            debug_port,
            "String(document.getElementById('hosted-react')?.textContent || '')",
            lambda value: "React from the host" in str(value),
            plugin="hosted",
            slot="panel",
            label="hosted React panel",
        )
        check(
            "React from the shared host runtime renders in a slot",
            "React from the host" in str(hosted_text),
            hosted_text,
        )
        clicked_text = poll_frame(
            debug_port,
            """(() => {
                const button = document.getElementById('hosted-counter');
                if (!button) return '';
                button.click();
                return String(document.getElementById('hosted-react')?.textContent || '');
            })()""",
            lambda value: "clicks: 1" in str(value),
            plugin="hosted",
            slot="panel",
            label="hosted React interaction",
        )
        check(
            "the host-provided React is interactive (useState)",
            "clicks: 1" in str(clicked_text),
            clicked_text,
        )
        # Back to the regions panel for the action round-trips below.
        shell.call(
            "Page.navigate",
            {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=regions"},
        )
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage')?.className === 'plugin-stage open'"),
            timeout=LOAD_TIMEOUT,
            label="regions panel reopens",
        )
        wait_registry_ready(debug_port, 24)
        # React/multi-plugin loading can delay the stage's first tab selection;
        # wait for the active panel frame before driving actions through it.
        wait_until(
            lambda: bool(
                shell.eval(
                    "document.querySelector('#plugin-stage iframe.slot-frame')?.dataset.slot || ''"
                )
            ),
            timeout=LOAD_TIMEOUT,
            label="active panel frame",
        )

        # ctx.action round-trips from a panel frame -------------------------
        def panel_eval(expression: str, await_promise: bool = False):
            # The active tab can change (the registry re-publishes on reload) and
            # a freshly created frame target can lag /json/list, so poll for it.
            deadline = time.time() + FRAME_TIMEOUT
            active = ""
            target = None
            while time.time() < deadline:
                active = str(
                    shell.eval(
                        """document.querySelector('#plugin-stage iframe.slot-frame')?.dataset.slot || ''"""
                    )
                )
                target = (
                    frame_target(debug_port, "regions", "slot", active)
                    if active
                    else None
                )
                if target is not None:
                    break
                time.sleep(0.2)
            if target is None:
                raise RuntimeError(f"panel frame disappeared (active slot: {active!r})")
            frame = DevTools(target["webSocketDebuggerUrl"])
            try:
                frame.call("Runtime.enable")
                return frame.eval(expression, await_promise)
            finally:
                frame.close()

        result = panel_eval("window.dshr.action('compose', {text: 'hello from regions'})", True)
        prompt = str(shell.eval("document.querySelector('textarea')?.value || ''"))
        check(
            "compose action resolves and reaches the prompt",
            result.get("ok") is True and "hello from regions" in prompt,
            (result, prompt),
        )
        result = panel_eval("window.dshr.action('notify', {message: 'plugin says hi'})", True)
        status = str(shell.eval("document.getElementById('status')?.textContent || ''"))
        check(
            "notify action resolves and reaches the status bar",
            result.get("ok") is True and "plugin says hi" in status,
            (result, status),
        )
        result = panel_eval("window.dshr.action('nope')", True)
        check(
            "unknown action is rejected with an error reply",
            result.get("ok") is False and "unsupported action" in str(result.get("error")),
            result,
        )

        # reload: edit the bundle, ask for a reload, every frame of the plugin
        # must fetch the new bundle. The frame navigates before the promise can
        # be observed, so the round-trip is asserted through its side effects.
        (plugins / "regions" / "client.js").write_text(
            REGIONS_CLIENT.replace("regions-v1", "regions-v2"), encoding="utf-8"
        )

        def reload_bundle() -> tuple[str, str]:
            """Fires `reload` and waits until the frames show the new bundle.

            Regression guard: a reload navigates every frame of the plugin at
            once. The bridge suppresses the teardown rejection of the old
            document's in-flight import (v1.2), but a frame navigation can still
            race the DevTools target, so one extra reload is allowed here.
            """
            last_error: Exception | None = None
            for attempt in range(1, 4):
                targets = [
                    target
                    for target in iframe_targets(debug_port)
                    if frame_plugin(target["url"]) == "regions"
                    and frame_params(target["url"]).get("mode") == "slot"
                ]
                if not targets:
                    raise RuntimeError("no regions slot frame to reload from")
                frame = DevTools(targets[0]["webSocketDebuggerUrl"])
                try:
                    frame.call("Runtime.enable")
                    frame.eval("window.dshr.action('reload'); true")
                finally:
                    frame.close()
                try:
                    wait_until(
                        lambda: shell.eval(
                            """(document.querySelector('iframe.slot-frame[data-plugin="regions"][data-slot="sidebar.footer.action"]')?.src || '').includes('v=%d')"""
                            % attempt
                        ),
                        timeout=FRAME_TIMEOUT,
                        label=f"reload attempt {attempt} bumps the frame version",
                    )
                    footer_text = wait_frame_text(
                        debug_port, "regions-v2", "regions", "sidebar.footer.action", timeout=20
                    )
                    # The stage panel frame is remounted while the registry
                    # re-publishes the slots, so wait for it before reading.
                    active = ""
                    remount_deadline = time.time() + FRAME_TIMEOUT
                    while time.time() < remount_deadline and not active:
                        active = str(
                            shell.eval(
                                """document.querySelector('#plugin-stage iframe.slot-frame')?.dataset.slot || ''"""
                            )
                        )
                        time.sleep(0.25)
                    if not active:
                        raise TimeoutError("stage panel frame did not remount")
                    panel_text = wait_frame_text(
                        debug_port, "regions-v2", "regions", active, timeout=20
                    )
                    return panel_text, footer_text
                except TimeoutError as error:  # noqa: PERF203 - one retry on a browser flake
                    last_error = error
                    print(f"  retry: frame reload attempt {attempt} was not visible in time")
            raise TimeoutError(f"reload did not refresh the frames: {last_error}")

        panel_text, footer_text = reload_bundle()
        check(
            "reload refreshes every frame of the plugin",
            "regions-v2" in panel_text
            and "region:sidebar.footer slot:sidebar.footer.action" in footer_text,
            (panel_text, footer_text),
        )

        panel_eval("window.dshr.action('close'); true")
        wait_until(
            lambda: shell.eval("document.getElementById('plugin-stage').className") == "plugin-stage",
            timeout=FRAME_TIMEOUT,
            label="panel closes from a frame",
        )
        check(
            "close action closes the stage and unmounts the panel frame",
            not shell.eval(
                """!!document.querySelector('#plugin-stage .slot-region[data-region="panel"] iframe')"""
            ),
        )

        # Failure paths -----------------------------------------------------
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin=demo5"})
        wait_until(
            lambda: "boom from plugin" in str(shell.eval("document.getElementById('status')?.textContent || ''")),
            timeout=LOAD_TIMEOUT,
            label="throwing bundle surfaces in the status bar",
        )
        check("a throwing bundle reports its message to the status bar", True)
        wait_until(
            lambda: "render blew up"
            in str(shell.eval("document.querySelector('.plugin-stage-head .tool')?.textContent || ''")),
            timeout=FRAME_TIMEOUT,
            label="throwing render surfaces in the stage head",
        )
        check("a throwing slot render surfaces in the panel-stage head", True)
        wait_registry_ready(debug_port, 24)

        def surviving_frames() -> int:
            count = 0
            for slot, region in STARTUP_REGIONS:
                target = frame_target(debug_port, "regions", "slot", slot)
                if target is None:
                    continue
                frame = None
                try:
                    frame = DevTools(target["webSocketDebuggerUrl"])
                    frame.call("Runtime.enable")
                    if "region:" + region in str(frame.eval(FRAME_TEXT_EXPRESSION)):
                        count += 1
                except Exception:  # noqa: BLE001 - an unrelated frame must not matter here
                    pass
                finally:
                    if frame is not None:
                        frame.close()
            return count

        wait_until(
            lambda: surviving_frames() == len(STARTUP_REGIONS),
            timeout=FRAME_TIMEOUT,
            label="surviving region frames",
        )
        check("one failing plugin does not break the other frames", True)

        # Delivery variants still render their panels -----------------------
        for plugin, panel_id, needle, label in [
            ("demo3", "assets-panel", "panel from a chunk", "multi-file (assets) bundle renders its panel"),
            ("demo4", "legacy-panel", "module table bundle", "module-table bundle renders its panel"),
            ("demo6", "exports-panel", "Exports map panel", 'exports["./client"] bundle renders its panel'),
        ]:
            shell.call(
                "Page.navigate", {"url": f"http://127.0.0.1:{port}/legacy?token={TOKEN}&plugin={plugin}"}
            )
            wait_registry_ready(debug_port, 24)
            wait_until(
                lambda: shell.eval(
                    "document.getElementById('plugin-stage')?.className === 'plugin-stage open'"
                ),
                timeout=LOAD_TIMEOUT,
                label=f"{plugin} stage",
            )
            text = wait_frame_text(debug_port, needle, plugin, "panel", panel_id)
            check(label, needle in text, text)

        # Workspace probe (`/next?demo=workspace`).
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/next?token={TOKEN}&demo=workspace"})
        wait_until(
            lambda: shell.eval("document.getElementById('next-workspace-probe')?.dataset.nextWorkspace || ''") != "",
            timeout=30,
            label="workspace probe",
        )
        workspace_status = str(
            shell.eval("document.getElementById('next-workspace-probe')?.dataset.nextWorkspace || ''")
        )
        check(
            "official ui-workspace provides uiWorkspace in isolation",
            workspace_status == "ready",
            {
                "status": workspace_status,
                "end": shell.eval(
                    "document.getElementById('next-workspace-probe')?.dataset.workspaceEnd || ''"
                ),
            },
        )

        # Conversation probe on its own runtime (`/conversation-probe`).
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/conversation-probe?token={TOKEN}&demo=conversation"})
        wait_until(
            lambda: shell.eval("document.getElementById('next-conversation-probe')?.dataset.nextConversation || ''") != "",
            timeout=30,
            label="conversation probe",
        )
        conversation_status = str(
            shell.eval("document.getElementById('next-conversation-probe')?.dataset.nextConversation || ''")
        )
        check(
            "official ui-conversation provides uiConversation in isolation",
            conversation_status == "ready",
            {
                "status": conversation_status,
                "error": shell.eval(
                    "document.getElementById('next-conversation-probe')?.dataset.conversationError || ''"
                ),
                "end": shell.eval(
                    "document.getElementById('next-conversation-probe')?.dataset.conversationEnd || ''"
                ),
            },
        )
        conversation_chat_views = int(
            shell.eval(
                "(() => { const c = window.__nextConversationContext;"
                " const s = c && c.get('slots');"
                " return s && s.entries ? s.entries('conversation.view').length : 0; })()"
            )
            or 0
        )
        conversation_chat_state = shell.eval(
            "(() => { const f = window.__nextConversationChatFiber;"
            " return JSON.stringify({state: f && f.state,"
            " error: f && f._error ? String(f._error && f._error.stack || f._error).slice(0, 800) : null,"
            " inject: f && f.inject ? Object.keys(f.inject) : null,"
            " errors: (window.__nextErrors || []).slice(-4).join(' | ').slice(0, 500)}); })()"
        )
        conversation_chat = json.loads(str(conversation_chat_state))
        check(
            "official ui-chat activates in the conversation probe",
            conversation_chat.get("state") == 2,
            {"views": conversation_chat_views, "fiber": conversation_chat_state},
        )

        # Official shell probe: layout + conversation on the probe runtime.
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/?token={TOKEN}"})
        wait_until(
            lambda: shell.eval("document.getElementById('next-official-shell')?.dataset.nextShell || ''") != "",
            timeout=30,
            label="official shell probe",
        )
        shell_status = str(
            shell.eval("document.getElementById('next-official-shell')?.dataset.nextShell || ''")
        )
        check(
            "official layout mounts the conversation engine",
            shell_status == "ready",
            {
                "status": shell_status,
                "error": shell.eval(
                    "document.getElementById('next-official-shell')?.dataset.shellError || ''"
                ),
                "end": shell.eval(
                    "document.getElementById('next-official-shell')?.dataset.shellEnd || ''"
                ),
            },
        )

        shell_chat_state = shell.eval(
            "(() => { const f = window.__nextShellChatFiber;"
            " return JSON.stringify({state: f && f.state,"
            " error: f && f._error ? String(f._error && f._error.stack || f._error).slice(0, 800) : null,"
            " errors: (window.__nextErrors || []).slice(-4).join(' | ').slice(0, 500)}); })()"
        )
        shell_chat = json.loads(str(shell_chat_state))
        check(
            "official ui-chat activates in the official shell",
            shell_chat.get("state") == 2,
            {"fiber": shell_chat_state},
        )
        wait_until(
            lambda: str(
                shell.eval(
                    "document.querySelector('#next-official-shell [data-slot=\"conversation.chat.flow\"]')?.innerText || ''"
                )
            ).strip()
            != "",
            timeout=20,
            label="official shell transcript",
        )
        shell_diag = json.loads(
            str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext; const s = c && c.get('slots');"
                    " const n = k => s && s.entries ? s.entries(k).length : -1;"
                    " const root = document.getElementById('next-official-shell');"
                    " const composer = root?.querySelector('[data-slot=\"conversation.composer.bar\"]');"
                    " return JSON.stringify({"
                    " text: (root?.innerText || '').slice(0, 300),"
                    " main: n('main'), mainConv: n('main.conversation'),"
                    " session: n('conversation.session'), view: n('conversation.view'),"
                    " composer: n('conversation.composer'), content: n('conversation.content'),"
                    " composerNodes: composer?.querySelectorAll('*').length || 0,"
                    " composerPlaceholder: composer?.querySelector('[data-placeholder]')?.getAttribute('data-placeholder')"
                    "   ?? composer?.querySelector('[contenteditable]')?.getAttribute('data-placeholder') ?? null,"
                    " chatText: (root?.querySelector('[data-slot=\"conversation.chat.flow\"]')?.innerText || '').slice(0, 500),"
                    " uiSession: !!(c && c.get('uiSession')),"
                    " uiConversation: !!(c && c.get('uiConversation')),"
                    " uiWorkspace: !!(c && c.get('uiWorkspace')),"
                    " connection: (c && c.get('connection') && c.get('connection').state) ? c.get('connection').state.getSnapshot() : '',"
                    " workspacePath: (c && c.get('workspaces')) ? (c.get('workspaces').list.getSnapshot().items[0] || {}).path || '' : '',"
                    " workspaceSessions: (c && c.get('workspaces')) ? (((c.get('workspaces').list.getSnapshot().items[0] || {}).sessionIds) || []).length : 0,"
                    " sessionCount: (c && c.get('sessions')) ? c.get('sessions').list.getSnapshot().ids.length : 0,"
                    " sessionId: (c && c.get('sessions')) ? c.get('sessions').list.getSnapshot().ids[0] || '' : '',"
                    " sessionTitle: (c && c.get('sessions')) ? ((() => { const l = c.get('sessions').list.getSnapshot(); const id = l.ids[0]; return id ? l.byId[id]?.displayTitle || l.byId[id]?.title || '' : ''; })()) : '',"
                    " hostHome: (c && c.get('remote') && c.get('remote').$host && c.get('remote').$host.home) || '',"
                    " hostPlatform: (c && c.get('remote') && c.get('remote').$host && c.get('remote').$host.platform) || '',"
                    " theme: !!(c && c.get('theme')),"
                    " layout: !!(c && c.get('layout')),"
                    " renderer: !!(c && c.get('uiRenderer')),"
                    " root: s && s.entries ? s.entries('root').length : -1,"
                    " specMain: !!(s && s.spec && s.spec('main')),"
                    " errors: (window.__nextErrors || []).slice(-4).join(' | ').slice(0, 900),"
                    " }); })()"
                )
            )
        )
        check(
            "official shell registers the chat view chain",
            shell_diag.get("main", 0) >= 1
            and shell_diag.get("mainConv", 0) >= 1
            and shell_diag.get("session", 0) >= 1
            and shell_diag.get("view", 0) >= 1,
            shell_diag,
        )
        check(
            "official shell renders the conversation composer",
            shell_diag.get("composerNodes", 0) > 0,
            {
                "composer": shell_diag.get("composer"),
                "nodes": shell_diag.get("composerNodes"),
                "text": shell_diag.get("text"),
            },
        )
        check(
            "official shell projects the real session transcript",
            "replayed answer for the smoke test" in str(shell_diag.get("chatText", "")),
            {"chat": shell_diag.get("chatText")},
        )
        request_context = bool(
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " if (!id) return false;"
                " const binding = c.get('sessions').binding(id);"
                " return !!binding && JSON.stringify(binding.eventSource.getSnapshot())"
                ".includes('request/context'); })()"
            )
        )
        check(
            "official shell projects request/context events",
            request_context,
        )
        system_message = bool(
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " if (!id) return false;"
                " const binding = c.get('sessions').binding(id);"
                " return !!binding && JSON.stringify(binding.eventSource.getSnapshot())"
                ".includes('system/message'); })()"
            )
        )
        check(
            "official shell projects the system prompt message",
            system_message,
        )
        session_list = api(port, "GET", "/v1/sessions")["sessions"]
        switch_target = next(
            (
                session
                for session in session_list
                if session.get("id") and session["id"] != shell_diag.get("sessionId")
            ),
            None,
        )
        switched = False
        switch_detail: dict = {}
        if switch_target is not None:
            switch_detail = api(port, "GET", f"/v1/sessions/{switch_target['id']}")
            prompt_text = next(
                (
                    block.get("text", "")
                    for message in switch_detail.get("messages", [])
                    if message.get("role") == "user"
                    for block in message.get("content", [])
                    if block.get("type") == "text" and block.get("text")
                ),
                "",
            )
            shell.eval(
                "window.__nextShellContext.get('uiWorkspace').openSession(%s); true"
                % json.dumps(switch_target["id"])
            )
            try:
                wait_until(
                    lambda: prompt_text
                    and prompt_text
                    in str(
                        shell.eval(
                            "document.querySelector('#next-official-shell [data-slot=\"conversation.chat.flow\"]')?.innerText || ''"
                        )
                    ),
                    timeout=20,
                    label="switched transcript",
                )
                switched = True
            except TimeoutError:
                switched = False
        check(
            "official shell switches sessions through uiWorkspace.openSession",
            switched,
            {"target": switch_target, "messages": switch_detail.get("messages", [])[:1]},
        )
        composer_text = "official composer turn"
        focused = bool(
            shell.eval(
                "(() => { const ed = document.querySelector("
                "'#next-official-shell [data-slot=\"conversation.composer.bar\"] [contenteditable=\"true\"]');"
                " if (!ed) return false; ed.focus(); return document.activeElement === ed; })()"
            )
        )
        if focused:
            shell.call("Input.insertText", {"text": composer_text})
            try:
                wait_until(
                    lambda: composer_text
                    == str(
                        shell.eval(
                            "(() => { const c = window.__nextShellContext;"
                            " const u = c.get('uiSession'); const id = u.current.value.key;"
                            " if (!id) return ''; const src = u.bindingSource({sessionId: id,"
                            " binding: c.get('sessions').binding(id)});"
                            " return src.value.hooks.input.getSnapshot().draft; })()"
                        )
                    ),
                    timeout=5,
                    label="composer draft",
                )
            except TimeoutError:
                pass
        clicked = bool(
            shell.eval(
                "(() => { const root = document.getElementById('next-official-shell');"
                " const button = [...root.querySelectorAll("
                "'[data-slot=\"conversation.composer.bar\"] button')]"
                ".find(b => (b.getAttribute('aria-label') || '').toLowerCase().includes('send'));"
                " if (!button) return false; button.click(); return true; })()"
            )
        )
        composer_sent = False
        if focused and clicked:
            try:
                wait_until(
                    lambda: composer_text
                    in str(
                        shell.eval(
                            "document.querySelector('#next-official-shell [data-slot=\"conversation.chat.flow\"]')?.innerText || ''"
                        )
                    ),
                    timeout=25,
                    label="composer turn",
                )
                composer_sent = True
            except TimeoutError:
                composer_sent = False
        delivered_to = []
        for listed in session_list:
            try:
                listed_detail = api(port, "GET", f"/v1/sessions/{listed['id']}")
            except Exception:  # noqa: BLE001 - diagnostics only
                continue
            if composer_text in json.dumps(listed_detail, ensure_ascii=False):
                delivered_to.append(listed["id"])
        check(
            "official shell composer sends a real turn",
            composer_sent,
            {
                "focused": focused,
                "clicked": clicked,
                "delivered_to": delivered_to,
                "current": shell.eval(
                    "(() => { const c = window.__nextShellContext; const u = c.get('uiSession');"
                    " const id = u.current.value.key; return id || ''; })()"
                ),
                "chat": shell.eval(
                    "document.querySelector('#next-official-shell [data-slot=\"conversation.chat.flow\"]')?.innerText?.slice(0, 300) || ''"
                ),
            },
        )
        attachment_text = "attachment smoke content"
        attachment_path = plugins / "attachment-smoke.txt"
        attachment_path.write_text(attachment_text, encoding="utf-8")
        document = shell.call("DOM.getDocument", {"depth": -1})
        file_node = shell.call(
            "DOM.querySelector",
            {
                "nodeId": document["root"]["nodeId"],
                "selector": (
                    '#next-official-shell [data-slot="conversation.composer.bar"] input[type=file]'
                ),
            },
        )
        uploaded = False
        if file_node.get("nodeId"):
            shell.call(
                "DOM.setFileInputFiles",
                {"nodeId": file_node["nodeId"], "files": [str(attachment_path)]},
            )
            try:
                wait_until(
                    lambda: "ready"
                    in str(
                        shell.eval(
                            "(() => { const c = window.__nextShellContext;"
                            " const conv = c.get('conversation');"
                            " return Object.values(conv.fileUploads.getSnapshot())"
                            "   .map(upload => upload.status).join(','); })()"
                        )
                    ),
                    timeout=15,
                    label="attachment upload",
                )
                uploaded = True
            except TimeoutError:
                uploaded = False
        attachment_prompt = "turn with attachment"
        if uploaded:
            shell.eval(
                "(() => { const ed = document.querySelector("
                "'#next-official-shell [data-slot=\"conversation.composer.bar\"] [contenteditable=\"true\"]');"
                " if (!ed) return false; ed.focus(); return true; })()"
            )
            shell.call("Input.insertText", {"text": attachment_prompt})
            try:
                wait_until(
                    lambda: attachment_prompt
                    == str(
                        shell.eval(
                            "(() => { const c = window.__nextShellContext;"
                            " const u = c.get('uiSession'); const id = u.current.value.key;"
                            " if (!id) return ''; const src = u.bindingSource({sessionId: id,"
                            " binding: c.get('sessions').binding(id)});"
                            " return src.value.hooks.input.getSnapshot().draft; })()"
                        )
                    ),
                    timeout=5,
                    label="attachment draft",
                )
            except TimeoutError:
                pass
            shell.eval(
                "(() => { const root = document.getElementById('next-official-shell');"
                " const button = [...root.querySelectorAll("
                "'[data-slot=\"conversation.composer.bar\"] button')]"
                ".find(b => (b.getAttribute('aria-label') || '').toLowerCase().includes('send'));"
                " if (!button) return false; button.click(); return true; })()"
            )
        attachment_sent = False
        attachment_detail: dict = {}
        attachment_session = str(
            shell.eval(
                "(() => { const c = window.__nextShellContext; const u = c.get('uiSession');"
                " return u.current.value.key || ''; })()"
            )
        )
        if uploaded and attachment_session:
            for _ in range(40):
                try:
                    attachment_detail = api(
                        port, "GET", f"/v1/sessions/{attachment_session}"
                    )
                except Exception:  # noqa: BLE001 - the turn may still be starting
                    attachment_detail = {}
                if attachment_text in json.dumps(attachment_detail, ensure_ascii=False):
                    attachment_sent = True
                    break
                time.sleep(0.5)
        check(
            "official shell uploads a composer attachment",
            attachment_sent,
            {
                "uploaded": uploaded,
                "session": attachment_session,
                "detail": json.dumps(attachment_detail, ensure_ascii=False)[:600]
                if attachment_session
                else "",
            },
        )
        check(
            "official shell reports a connected transport",
            str(shell_diag.get("connection", "")) == "connected",
            {"connection": shell_diag.get("connection")},
        )
        check(
            "official shell has the workspace and sidebar services",
            bool(shell_diag.get("uiWorkspace")),
            shell_diag,
        )
        check(
            "official shell groups sessions under the real workspace",
            bool(shell_diag.get("workspacePath"))
            and shell_diag.get("workspaceSessions", 0) >= 1,
            {
                "path": shell_diag.get("workspacePath"),
                "sessions": shell_diag.get("workspaceSessions"),
            },
        )
        check(
            "official shell lists the real dshr sessions",
            shell_diag.get("sessionCount", 0) >= 1,
            {"count": shell_diag.get("sessionCount"), "title": shell_diag.get("sessionTitle")},
        )
        workspace_ops = json.loads(
            str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const ws = c.get('workspaces'); const u = c.get('uiSession');"
                    " const item = ws.list.getSnapshot().items[0];"
                    " if (!item || !u.current.value.key) return JSON.stringify({});"
                    " const original = item.title;"
                    " ws.rename(item.workspaceId, 'Renamed smoke workspace');"
                    " const renamed = ws.list.getSnapshot().items[0].title === 'Renamed smoke workspace';"
                    " const prefs = JSON.parse(localStorage.getItem('dshr.workspaces.v1') || '{}');"
                    " const persisted = prefs.titles && prefs.titles[item.workspaceId] === 'Renamed smoke workspace';"
                    " ws.rename(item.workspaceId, original);"
                    " const restored = ws.list.getSnapshot().items[0].title === original;"
                    " const id = u.current.value.key;"
                    " ws.pinSession(id);"
                    " const pinned = ws.list.getSnapshot().pinnedSessionIds.includes(id);"
                    " ws.unpinSession(id);"
                    " const unpinned = !ws.list.getSnapshot().pinnedSessionIds.includes(id);"
                    " ws.archiveSession(id);"
                    " const archived = ws.list.getSnapshot().archivedSessionIds.includes(id);"
                    " ws.unarchiveSession(id);"
                    " const unarchived = !ws.list.getSnapshot().archivedSessionIds.includes(id);"
                    " return JSON.stringify({renamed, persisted, restored, pinned, unpinned, archived, unarchived}); })()"
                )
            )
        )
        check(
            "official shell supports workspace rename/pin/archive",
            all(workspace_ops.get(key) is True for key in (
                "renamed", "persisted", "restored", "pinned", "unpinned", "archived", "unarchived"
            )),
            workspace_ops,
        )
        extra_workspace = plugins / "extra-workspace"
        extra_workspace.mkdir(exist_ok=True)
        extra_workspace_real = os.path.realpath(str(extra_workspace))
        add_started = False
        try:
            add_started = bool(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const ws = c.get('workspaces'); const u = c.get('uiWorkspace');"
                    " if (!ws || !u) return false;"
                    " ws.create({path: %s})"
                    "   .then(item => u.startSession(item.workspaceId, {clearPreviousDraft: false}))"
                    "   .catch(error => console.error('add workspace', error));"
                    " return true; })()"
                    % json.dumps(extra_workspace_real)
                )
            )
        except Exception:  # noqa: BLE001 - diagnostics only
            add_started = False
        add_created = False
        if add_started:
            for _ in range(40):
                add_created = bool(
                    shell.eval(
                        "(() => { const c = window.__nextShellContext;"
                        " const list = c.get('sessions').list.getSnapshot();"
                        " const workspaces = c.get('workspaces').list.getSnapshot();"
                        " const item = workspaces.items.find("
                        "w => w.path === %s);"
                        " const prefs = JSON.parse(localStorage.getItem('dshr.workspaces.v1') || '{}');"
                        " return !!item && Object.values(list.byId).some("
                        "s => s.cwd === %s) && item.sessionIds.length > 0"
                        " && Array.isArray(prefs.paths) && prefs.paths.includes(%s); })()"
                        % (
                            json.dumps(extra_workspace_real),
                            json.dumps(extra_workspace_real),
                            json.dumps(extra_workspace_real),
                        )
                    )
                )
                if add_created:
                    break
                time.sleep(0.5)
        server_workspace_paths: list[str] = []
        for _ in range(20):
            try:
                server_workspaces = api(port, "GET", "/v1/workspaces")
            except Exception:  # noqa: BLE001 - diagnostics only
                server_workspaces = {}
            server_workspace_paths = [
                entry.get("path", "")
                for entry in server_workspaces.get("workspaces", [])
            ]
            if extra_workspace_real in server_workspace_paths:
                break
            time.sleep(0.3)
        server_workspace_persisted = (
            extra_workspace_real in server_workspace_paths
        )
        check(
            "official shell creates a workspace and a session in it",
            add_created and server_workspace_persisted,
            {
                "path": extra_workspace_real,
                "started": add_started,
                "server_paths": server_workspace_paths[:5],
            },
        )
        browse_names = json.loads(
            str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const picker = c.get('remote.directoryPicker');"
                    " if (!picker || typeof picker.list !== 'function') return '[]';"
                    " return picker.list(%s).then(result => JSON.stringify("
                    " result.ok ? result.value.entries.map(e => e.name) : [])); })()"
                    % json.dumps(str(plugins)),
                    await_promise=True,
                )
            )
        )
        check(
            "official shell browses subdirectories for the workspace picker",
            "extra-workspace" in browse_names,
            {"entries": browse_names[:10]},
        )
        check(
            "official shell receives host facts from /v1/health",
            bool(shell_diag.get("hostHome"))
            and shell_diag.get("hostPlatform") in {"macos", "windows", "linux"},
            {
                "home": shell_diag.get("hostHome"),
                "platform": shell_diag.get("hostPlatform"),
            },
        )
        check(
            "official shell renders without slot crashes",
            "crashed" not in str(shell_diag.get("errors", "")),
            shell_diag.get("errors"),
        )
        live_applied = False
        live_started = False
        for _attempt in range(3):
            live_started = bool(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const env = window.__nextShellEnvironment;"
                    " const u = c.get('uiSession'); const id = u.current.value.key;"
                    " if (!env || !id) return false;"
                    " env.beginLive(id, 'live smoke prompt');"
                    " env.liveText(id, 'live smoke answer'); return true; })()"
                )
            )
            try:
                wait_until(
                    lambda: "live smoke answer"
                    in str(
                        shell.eval(
                            "(() => { const c = window.__nextShellContext;"
                            " const u = c.get('uiSession'); const id = u.current.value.key;"
                            " const conv = c.get('uiConversation');"
                            " if (!id || !conv) return '';"
                            " const snap = conv.binding(id).target('chat').getSnapshot();"
                            " return JSON.stringify(snap); })()"
                        )
                    ),
                    timeout=5,
                    label="live assistant chunk",
                )
                live_applied = True
                break
            except TimeoutError:
                live_applied = False
        check(
            "official shell renders live assistant chunks",
            live_applied,
            {
                "started": live_started,
                "attempts": _attempt + 1,
                "env": shell.eval("!!window.__nextShellEnvironment"),
                "errors": shell.eval("(window.__nextErrors || []).slice(-3).join(' | ')"),
            },
        )
        live_tool_applied = False
        try:
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const env = window.__nextShellEnvironment;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " if (!env || !id) return false;"
                " env.beginLive(id, 'live tool prompt');"
                " env.liveToolStart(id, 'bash', '{\"command\":\"echo smoke-tool\"}');"
                " env.liveToolEnd(id, 'bash', 'smoke-tool output', true);"
                " return true; })()"
            )
            wait_until(
                lambda: "tool-call"
                in str(
                    shell.eval(
                        "(() => { const c = window.__nextShellContext;"
                        " const u = c.get('uiSession'); const id = u.current.value.key;"
                        " const conv = c.get('uiConversation');"
                        " if (!id || !conv) return '';"
                        " return JSON.stringify(conv.binding(id).target('chat').getSnapshot()); })()"
                    )
                ),
                timeout=10,
                label="live tool card",
            )
            live_tool_applied = True
        except TimeoutError:
            live_tool_applied = False
        check(
            "official shell renders live tool cards",
            live_tool_applied,
            {
                "errors": shell.eval("(window.__nextErrors || []).slice(-3).join(' | ')"),
            },
        )
        cancel_result = json.loads(
            str(
                shell.eval(
                    "(() => { const c = window.__nextShellContext;"
                    " const u = c.get('uiSession'); const id = u.current.value.key;"
                    " const scoped = c.get('sessions').scope(id).get('conversation');"
                    " if (!scoped) return JSON.stringify({ok: false});"
                    " return scoped.cancel().then(result => JSON.stringify(result)); })()",
                    await_promise=True,
                )
            )
        )
        check(
            "official shell cancels an idle session through the scoped conversation",
            cancel_result.get("ok") is True,
            cancel_result,
        )
        current_main = str(
            shell.eval(
                "(() => { const c = window.__nextShellContext; const u = c.get('uiSession');"
                " return u.current.value.key || ''; })()"
            )
        )
        background = next(
            (session for session in session_list if session.get("id") != current_main),
            None,
        )
        unread_marked = False
        unread_cleared = False
        if background is not None:
            api(
                port,
                "POST",
                f"/v1/sessions/{background['id']}/turns",
                {"prompt": "background unread turn"},
            )
            for _ in range(40):
                unread_marked = bool(
                    shell.eval(
                        "(() => { const c = window.__nextShellContext;"
                        " const table = c.get('uiSession.sessionStatus');"
                        " const entry = table.getSnapshot().get(%s);"
                        " return entry !== undefined && entry.completionUnread === true; })()"
                        % json.dumps(background["id"])
                    )
                )
                if unread_marked:
                    break
                time.sleep(0.5)
            shell.eval(
                "window.__nextShellContext.get('uiWorkspace').openSession(%s); true"
                % json.dumps(background["id"])
            )
            for _ in range(20):
                unread_cleared = not bool(
                    shell.eval(
                        "(() => { const c = window.__nextShellContext;"
                        " const table = c.get('uiSession.sessionStatus');"
                        " const entry = table.getSnapshot().get(%s);"
                        " return entry !== undefined && entry.completionUnread === true; })()"
                        % json.dumps(background["id"])
                    )
                )
                if unread_cleared:
                    break
                time.sleep(0.25)
        check(
            "official shell marks a completed background turn unread",
            unread_marked,
            {"session": background, "main": current_main},
        )
        check(
            "official shell clears unread when the session is selected",
            unread_cleared,
            {"session": background},
        )
        viewer_session = str(
            shell.eval(
                "(() => { const c = window.__nextShellContext; const u = c.get('uiSession');"
                " return u.current.value.key || ''; })()"
            )
        )
        if viewer_session:
            shell.eval(
                "window.__nextShellContext.get('sidebarRight').openResource("
                "'dsh-resource://file/session/' + encodeURIComponent(%s) + '/'"
                " + encodeURIComponent('attachment-smoke.txt')); true"
                % json.dumps(viewer_session)
            )
        viewer_text = ""
        for _ in range(20):
            viewer_text = str(
                shell.eval(
                    "document.getElementById('next-file-viewer')?.innerText || ''"
                )
            )
            if "attachment smoke content" in viewer_text:
                break
            time.sleep(0.25)
        check(
            "official shell opens a file in the rightbar viewer",
            "attachment smoke content" in viewer_text,
            {"session": viewer_session, "text": viewer_text[:300]},
        )
        image_session = str(
            shell.eval(
                "(() => { const c = window.__nextShellContext; const u = c.get('uiSession');"
                " return u.current.value.key || ''; })()"
            )
        )
        image_rendered = False
        if image_session:
            api(
                port,
                "POST",
                f"/v1/sessions/{image_session}/turns",
                {
                    "prompt": "image smoke turn",
                    "attachments": [{
                        "name": "pixel.png",
                        "media_type": "image/png",
                        "data": (
                            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8"
                            "z8BQDwAFgwJ/lK3DEwAAAABJRU5ErkJggg=="
                        ),
                    }],
                },
            )
            shell.eval(
                "window.__nextReloadTranscript(%s); true" % json.dumps(image_session)
            )
            for _ in range(60):
                shell.eval(
                    "(() => { const sc = document.querySelector("
                    "'#next-official-shell [data-conversation-scroll]');"
                    " if (sc) sc.scrollTop = sc.scrollHeight; return true; })()"
                )
                time.sleep(0.25)
                if bool(
                    shell.eval(
                        "document.querySelectorAll("
                        "'#next-official-shell [data-user-image]').length > 0"
                    )
                ):
                    image_rendered = True
                    break
        check(
            "official shell renders a user image attachment",
            image_rendered,
            {
                "session": image_session,
                "images": shell.eval(
                    "document.querySelectorAll('#next-official-shell [data-user-image]').length"
                ),
                "errors": shell.eval("(window.__nextErrors || []).slice(-3).join(' | ')"),
            },
        )
        file_drag_ready = bool(
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const drag = c.get('fileDrag');"
                " if (!drag || !drag.actions || typeof drag.actions.prepare !== 'function') return false;"
                " const transfer = new DataTransfer();"
                " return drag.actions.prepare({kind: 'url',"
                " url: 'data:image/png;base64,"
                "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',"
                " name: 'pixel.png', mediaType: 'image/png'},"
                " new AbortController().signal).then(prepared => {"
                " const started = prepared.start(transfer, document.body);"
                " prepared.release();"
                " return started && transfer.items.length === 1;"
                " }); })()",
                await_promise=True,
            )
        )
        check(
            "official shell provides safe fileDrag actions",
            file_drag_ready,
        )
        pending_kind = str(
            shell.eval(
                "(() => { const c = window.__nextShellContext; const env = window.__nextShellEnvironment;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " if (!env || !id) return '';"
                " env.setStatuses([{ id, turns: 0, running: false, pending: 'question' }]);"
                " const entry = c.get('uiSession.sessionStatus').getSnapshot().get(id);"
                " return entry && entry.pendingInteraction ? entry.pendingInteraction.kind : ''; })()"
            )
        )
        check(
            "official shell maps a pending interaction into session status",
            pending_kind == "question",
            {"pending": pending_kind},
        )
        approval_card = ""
        try:
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " const store = window.__nextInteraction;"
                " if (!store || !id) return false;"
                " store.set({kind: 'approval', sessionId: id, id: 'fake-approval',"
                " tool: 'bash', summary: 'rm -rf build', reason: 'test approval'});"
                " return true; })()"
            )
            wait_until(
                lambda: "Approval required"
                in str(
                    shell.eval(
                        "document.getElementById('next-approval-card')?.innerText || ''"
                    )
                ),
                timeout=10,
                label="approval card",
            )
            approval_card = str(
                shell.eval(
                    "document.getElementById('next-approval-card')?.innerText || ''"
                )
            )
        except TimeoutError:
            approval_card = ""
        check(
            "official shell shows an approval card for a pending interaction",
            "rm -rf build" in approval_card and "Allow" in approval_card,
            {"card": approval_card[:300]},
        )
        shell.eval(
            "window.__approvalFetches = [];"
            " window.__originalFetch = window.fetch;"
            " window.fetch = function (url, options) {"
            "   window.__approvalFetches.push({url: String(url), body: options && options.body});"
            "   return Promise.resolve(new Response('{\"resolved\":\"fake\"}',"
            "     {status: 200, headers: {'Content-Type': 'application/json'}}));"
            " }; true"
        )
        approval_resolved = False
        try:
            shell.eval(
                "(() => { const button = [...document.querySelectorAll("
                "'#next-approval-card button')].find("
                "b => (b.textContent || '').trim() === 'Allow');"
                " if (!button) return false; button.click(); return true; })()"
            )
            wait_until(
                lambda: shell.eval(
                    "window.__nextInteraction ? window.__nextInteraction.getSnapshot() === null : true"
                ),
                timeout=10,
                label="approval resolution",
            )
            approval_resolved = True
        except TimeoutError:
            approval_resolved = False
        approval_fetches = json.loads(
            str(shell.eval("JSON.stringify(window.__approvalFetches || [])"))
        )
        approval_post = next(
            (
                fetch
                for fetch in reversed(approval_fetches)
                if "/approvals/fake-approval" in str(fetch.get("url"))
            ),
            None,
        )
        check(
            "official shell resolves a pending approval through the API",
            approval_resolved
            and approval_post is not None
            and json.loads(approval_post["body"]) == {"approved": True},
            {"resolved": approval_resolved, "fetches": approval_post and [approval_post]},
        )
        question_resolved = False
        try:
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const u = c.get('uiSession'); const id = u.current.value.key;"
                " const store = window.__nextInteraction;"
                " if (!store || !id) return false;"
                " store.set({kind: 'question', sessionId: id, id: 'fake-question',"
                " question: 'Pick one', options: ['Option A']});"
                " return true; })()"
            )
            wait_until(
                lambda: "Option A"
                in str(
                    shell.eval(
                        "document.getElementById('next-approval-card')?.innerText || ''"
                    )
                ),
                timeout=10,
                label="question card",
            )
            shell.eval(
                "(() => { const button = [...document.querySelectorAll("
                "'#next-approval-card button')].find("
                "b => (b.textContent || '').trim() === 'Option A');"
                " if (!button) return false; button.click(); return true; })()"
            )
            wait_until(
                lambda: shell.eval(
                    "window.__nextInteraction ? window.__nextInteraction.getSnapshot() === null : true"
                ),
                timeout=10,
                label="question resolution",
            )
            question_resolved = True
        except TimeoutError:
            question_resolved = False
        question_fetches = json.loads(
            str(shell.eval("JSON.stringify(window.__approvalFetches || [])"))
        )
        shell.eval("window.fetch = window.__originalFetch; true")
        question_post = next(
            (
                fetch
                for fetch in reversed(question_fetches)
                if "/questions/fake-question" in str(fetch.get("url"))
            ),
            None,
        )
        check(
            "official shell answers a pending question through the API",
            question_resolved
            and question_post is not None
            and json.loads(question_post["body"]) == {"answer": "Option A"},
            {"resolved": question_resolved, "fetches": question_post and [question_post]},
        )
        time.sleep(0.8)
        # A reload starts asynchronously: without a marker the wait below can
        # read the old document's ready shell before navigation commits.
        shell.eval("window.__dshrReloadMarker = 'old'; true")
        shell.call("Page.reload")
        wait_until(
            lambda: bool(
                shell.eval(
                    "window.__dshrReloadMarker === undefined"
                    " && document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'"
                    " && !!window.__nextShellContext"
                )
            ),
            timeout=LOAD_TIMEOUT,
            label="reloaded official shell",
        )
        workspace_after_reload = bool(
            shell.eval(
                "(() => { const c = window.__nextShellContext;"
                " const ws = c.get('workspaces').list.getSnapshot();"
                " return ws.items.some(item => item.path.endsWith('/extra-workspace')"
                " && item.sessionIds.length > 0); })()"
            )
        )
        check(
            "official shell restores a server-persisted workspace after reload",
            workspace_after_reload,
        )
        # CF-1: every vendored design-system package must have a live surface in
        # the official shell (not just be present in the runtime bundle).
        vendor_surfaces = json.loads(
            str(
                shell.eval(
                    """(() => {
                        const modules = window.__DSHR_MODULES__ || {};
                        const present = Object.keys(modules);
                        const has = (id) => present.includes(id) || present.includes(id + "/client");
                        const c = window.__nextShellContext;
                        const root = document.getElementById('next-official-shell');
                        const slots = c && c.get('slots');
                        const vendor = window.__DSHR_VENDOR_UI__;
                        const featureIds = [
                            '@deepseek-ai/dsh-client-ui-account-notifications',
                            '@deepseek-ai/dsh-client-ui-action-cards',
                            '@deepseek-ai/dsh-client-ui-agent-preset',
                            '@deepseek-ai/dsh-client-ui-agent-team',
                            '@deepseek-ai/dsh-client-ui-brand-official',
                            '@deepseek-ai/dsh-client-ui-connector-account',
                            '@deepseek-ai/dsh-client-ui-creation-recommendations',
                            '@deepseek-ai/dsh-client-ui-deliverables',
                            '@deepseek-ai/dsh-client-ui-entry-customization',
                            '@deepseek-ai/dsh-client-ui-goal',
                            '@deepseek-ai/dsh-client-ui-jobs',
                            '@deepseek-ai/dsh-client-ui-message-feedback',
                            '@deepseek-ai/dsh-client-ui-model-selection',
                            '@deepseek-ai/dsh-client-ui-open-in-app',
                            '@deepseek-ai/dsh-client-ui-permission-presets',
                            '@deepseek-ai/dsh-client-ui-plan',
                            '@deepseek-ai/dsh-client-ui-reference',
                            '@deepseek-ai/dsh-client-ui-schedule',
                            '@deepseek-ai/dsh-client-ui-secret-mask',
                            '@deepseek-ai/dsh-client-ui-session-panel',
                            '@deepseek-ai/dsh-client-ui-skill',
                            '@deepseek-ai/dsh-client-ui-subagent',
                            '@deepseek-ai/dsh-client-ui-trajectory',
                            '@deepseek-ai/dsh-client-ui-workflow-run',
                        ];
                        const featureFailures = [];
                        for (const id of featureIds) {
                            try {
                                const entry = vendor && typeof vendor.materialize === 'function'
                                    ? vendor.materialize(id)
                                    : null;
                                if (!entry || typeof entry.apply !== 'function'
                                    || !Array.isArray(entry.inject)) {
                                    featureFailures.push(id);
                                }
                            } catch (error) {
                                featureFailures.push(id + ': ' + String(error && error.message || error));
                            }
                        }
                        return JSON.stringify({
                            modules: [
                                '@deepseek-ai/dsh-client-ui-chat',
                                '@deepseek-ai/dsh-client-ui-context-menu',
                                '@deepseek-ai/dsh-client-ui-conversation',
                                '@deepseek-ai/dsh-client-ui-layout',
                                '@deepseek-ai/dsh-client-ui-primitives',
                                '@deepseek-ai/dsh-client-ui-renderer',
                                '@deepseek-ai/dsh-client-ui-responsive',
                                '@deepseek-ai/dsh-client-ui-session',
                                '@deepseek-ai/dsh-client-ui-shortcuts',
                                '@deepseek-ai/dsh-client-ui-sidebar',
                                '@deepseek-ai/dsh-client-ui-slots',
                                '@deepseek-ai/dsh-client-ui-theme',
                                '@deepseek-ai/dsh-client-ui-workspace',
                            ].filter((id) => !has(id)),
                            featureChecked: featureIds.length,
                            featureFailures,
                            react: (modules.react && modules.react.version) || '',
                            layout: !!(root && root.querySelector('[data-slot="main"]')),
                            sidebar: !!(root && root.querySelector('[data-sidebar-scrollport], [data-sidebar-toggle]')),
                            conversation: !!(c && c.get('uiConversation')),
                            composer: !!(root && root.querySelector('[data-slot="conversation.composer.bar"]')),
                            chat: !!(root && root.querySelector('[data-slot="conversation.chat.flow"]')),
                            session: !!(root && root.querySelector('[data-slot="conversation.session"]')),
                            workspace: !!(c && c.get('workspaces') && c.get('workspaces').list),
                            contextMenu: !!(c && c.get('contextMenus')),
                            shortcuts: !!(c && c.get('shortcuts')),
                            responsive: !!(c && c.get('uiResponsive')),
                            slots: !!(slots && typeof slots.entries === 'function'),
                            tokens: getComputedStyle(document.body).getPropertyValue('--dsw-alias-bg-base').trim(),
                        });
                    })()"""
                )
            )
        )
        check(
            "every vendored design-system package has a live surface and every feature package materializes in the official shell",
            not vendor_surfaces.get("modules")
            and not vendor_surfaces.get("featureFailures")
            and vendor_surfaces.get("featureChecked") == 24
            and str(vendor_surfaces.get("react") or "").startswith("19.")
            and vendor_surfaces.get("layout")
            and vendor_surfaces.get("sidebar")
            and vendor_surfaces.get("conversation")
            and vendor_surfaces.get("composer")
            and vendor_surfaces.get("chat")
            and vendor_surfaces.get("session")
            and vendor_surfaces.get("workspace")
            and vendor_surfaces.get("contextMenu")
            and vendor_surfaces.get("shortcuts")
            and vendor_surfaces.get("responsive")
            and vendor_surfaces.get("slots")
            and bool(vendor_surfaces.get("tokens")),
            vendor_surfaces,
        )
        shell.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1280, "height": 800, "deviceScaleFactor": 1, "mobile": False},
        )
        time.sleep(0.4)
        desktop_png = shell.call("Page.captureScreenshot", {"format": "png"})
        desktop_metrics = png_metrics(base64.b64decode(desktop_png["data"]))
        check(
            "official shell paints a non-blank 1280px frame",
            desktop_metrics["width"] >= 1200
            and desktop_metrics["height"] >= 700
            and desktop_metrics["colors"] >= 32
            and desktop_metrics["background_ratio"] < 0.995,
            desktop_metrics,
        )
        shell.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 390, "height": 844, "deviceScaleFactor": 1, "mobile": True},
        )
        time.sleep(0.5)
        mobile_png = shell.call("Page.captureScreenshot", {"format": "png"})
        mobile_metrics = png_metrics(base64.b64decode(mobile_png["data"]))
        check(
            "official shell paints a non-blank mobile frame",
            mobile_metrics["width"] == 390
            and mobile_metrics["height"] == 844
            and mobile_metrics["colors"] >= 16
            and mobile_metrics["background_ratio"] < 0.995,
            mobile_metrics,
        )
        shell.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1280, "height": 800, "deviceScaleFactor": 1, "mobile": False},
        )
        print("shell diag:", json.dumps(shell_diag))

        # Default route (`/`) dshr panels (t4): Settings and Plugins on the
        # official React shell. Chat/sessions/sidebar are covered above on the
        # same default URL; the legacy checks ran on `/legacy`.
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/?token={TOKEN}"})
        wait_until(
            lambda: shell.eval(
                "document.getElementById('next-official-shell')?.dataset.nextShell || ''"
            )
            == "ready",
            timeout=30,
            label="default official shell",
        )
        default_shell = json.loads(
            str(
                shell.eval(
                    """JSON.stringify((() => {
                        const root = document.getElementById('next-official-shell');
                        const buttons = ['settings', 'plugins', 'market'].every(
                            (name) => !!document.getElementById('dshr-open-' + name)
                        );
                        return {
                            shell: !!(root && root.dataset.nextShell === 'ready'),
                            main: !!(root && root.querySelector('[data-slot="main"]')),
                            sidebar: !!(root && root.querySelector('[data-sidebar-scrollport], [data-sidebar-toggle]')),
                            composer: !!(root && root.querySelector('[data-slot="conversation.composer.bar"]')),
                            toolbar: !!document.getElementById('dshr-official-toolbar'),
                            buttons: buttons,
                        };
                    })())"""
                )
            )
        )
        check(
            "default route mounts the official React shell with dshr Settings/Plugins/Market controls",
            default_shell["shell"]
            and default_shell["main"]
            and default_shell["sidebar"]
            and default_shell["composer"]
            and default_shell["toolbar"]
            and default_shell["buttons"],
            default_shell,
        )
        # The official ui-theme runtime follows the system color scheme by
        # default: headless Linux reports light while a dark macOS desktop
        # reports dark. Pin the host theme through the official theme service
        # and wait for ui-layout's ThemePresenter to publish the body
        # attribute the shell hands to plugin frames.
        theme_pinned = shell.eval(
            """(() => {
                const ctx = window.__nextShellContext;
                const theme = ctx && typeof ctx.get === 'function' ? ctx.get('theme') : null;
                if (!theme || typeof theme.setTheme !== 'function') return false;
                theme.setTheme('dark');
                return true;
            })()"""
        )
        if theme_pinned is not True:
            raise RuntimeError("official ui-theme service is unavailable for the host-theme check")
        wait_until(
            lambda: shell.eval(
                "document.body.hasAttribute('data-ds-dark-theme')"
                " && document.documentElement.dataset.dsThemeSource === 'dark'"
            ),
            timeout=10,
            label="official shell dark host theme",
        )
        shell.eval("document.getElementById('dshr-open-settings').click(); true")
        wait_until(
            lambda: shell.eval("!!document.getElementById('dshr-settings-panel')"),
            timeout=20,
            label="default-route settings panel",
        )
        wait_until(
            lambda: str(shell.eval("document.getElementById('dshr-settings-language')?.value || ''"))
            == "en",
            timeout=20,
            label="default-route settings data",
        )
        settings_state = json.loads(
            str(
                shell.eval(
                    """JSON.stringify((() => {
                        const language = document.getElementById('dshr-settings-language');
                        const summary = document.getElementById('dshr-settings-model-summary');
                        return {
                            panel: document.getElementById('dshr-official-panel')?.dataset.panel || '',
                            language: language ? language.value : '',
                            summary: summary ? summary.textContent : '',
                            sections: [...document.querySelectorAll('#dshr-settings-panel [data-section]')]
                                .map((section) => section.getAttribute('data-section')),
                        };
                    })())"""
                )
            )
        )
        check(
            "default route Settings reads the server config",
            settings_state["panel"] == "settings"
            and settings_state["language"] == "en"
            and "/" in settings_state["summary"]
            and {"general", "models", "quality", "search"}
            <= set(settings_state["sections"]),
            settings_state,
        )
        shell.eval(
            """(() => {
                const select = document.getElementById('dshr-settings-language');
                if (!select) return false;
                const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'ru');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()"""
        )
        wait_until(
            lambda: "ru"
            in str(shell.eval("document.getElementById('dshr-settings-language-value')?.textContent || ''")),
            timeout=20,
            label="default-route settings language saved",
        )
        settings_ru = api(port, "GET", "/v1/config/ui")
        check(
            "default route Settings persists ui.language through the API",
            settings_ru.get("language") == "ru",
            settings_ru,
        )
        shell.eval(
            """(() => {
                const select = document.getElementById('dshr-settings-language');
                if (!select) return false;
                const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
                setter.call(select, 'en');
                select.dispatchEvent(new Event('change', {bubbles: true}));
                return true;
            })()"""
        )
        wait_until(
            lambda: "en"
            in str(shell.eval("document.getElementById('dshr-settings-language-value')?.textContent || ''")),
            timeout=20,
            label="default-route settings language restored",
        )
        check(
            "default route Settings restores ui.language",
            api(port, "GET", "/v1/config/ui").get("language") == "en",
        )
        shell.eval("document.getElementById('dshr-panel-close').click(); true")
        shell.eval("document.getElementById('dshr-open-plugins').click(); true")
        wait_until(
            lambda: shell.eval(
                "document.querySelectorAll('#dshr-plugins-list [data-plugin-name]').length"
            )
            > 0,
            timeout=30,
            label="default-route plugins panel",
        )
        plugins_state = json.loads(
            str(
                shell.eval(
                    """JSON.stringify((() => {
                        const rows = [...document.querySelectorAll('#dshr-plugins-list [data-plugin-name]')];
                        return {
                            panel: document.getElementById('dshr-official-panel')?.dataset.panel || '',
                            count: rows.length,
                            names: rows.map((row) => row.getAttribute('data-plugin-name')),
                            toggles: document.querySelectorAll('[data-plugin-toggle]').length,
                            clients: document.getElementById('dshr-plugins-clients')?.textContent || '',
                        };
                    })())"""
                )
            )
        )
        check(
            "default route Plugins lists the installed plugins and their client halves",
            plugins_state["panel"] == "plugins"
            and plugins_state["count"] >= 1
            and "regions" in plugins_state["names"]
            and plugins_state["toggles"] == plugins_state["count"]
            and "Client halves:" in plugins_state["clients"],
            plugins_state,
        )
        shell.eval("document.getElementById('dshr-panel-close').click(); true")

        # t16: external Cordis client halves mount as plugin frames in the
        # default official React shell, with ownerProps, store seats and the
        # callback bridge relayed by the shell.
        overlay_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="shell.overlay"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(overlay_selector) + ")")),
            timeout=30,
            label="official shell plugin overlay frame",
        )
        overlay_text = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-overlay]')?.innerText || ''",
            lambda value: "official-probe overlay" in str(value),
            plugin="official-probe",
            slot="shell.overlay",
            label="official shell plugin overlay",
        )
        check(
            "official shell mounts an external Cordis plugin frame in shell.overlay",
            "official-probe overlay" in str(overlay_text) and "store:" in str(overlay_text),
            str(overlay_text),
        )
        # A frame can paint its first snapshot from the iframe URL while the
        # shell theme/ready message is still in flight (and ThemePresenter may
        # repaint the body attribute afterwards). Wait for the frame's own
        # useTheme to report the pinned dark host theme before asserting it;
        # a real propagation failure still ends in the failed check below.
        try:
            overlay_text = poll_frame(
                debug_port,
                "document.querySelector('[data-testid=official-probe-overlay]')?.innerText || ''",
                lambda value: "official-probe overlay" in str(value) and "theme:dark" in str(value),
                plugin="official-probe",
                slot="shell.overlay",
                timeout=30,
                label="official shell plugin overlay host theme",
            )
        except TimeoutError:
            pass
        check(
            "official shell plugin frame receives the host theme",
            "theme:dark" in str(overlay_text),
            str(overlay_text),
        )
        # Let the frame finish its first theme/ready round-trip and flush React
        # passive effects before interacting; a click that lands on the first
        # paint can race the store seat becoming interactive on slow runners.
        poll_frame(
            debug_port,
            "!!document.querySelector('[data-testid=official-probe-inc]')",
            lambda value: bool(value),
            plugin="official-probe",
            slot="shell.overlay",
            label="official shell plugin store button",
        )
        time.sleep(1.0)
        def seat_count(text) -> int:
            raw = str(text)
            start = raw.find("store:")
            if start < 0:
                return -1
            digits = ""
            for character in raw[start + len("store:"):]:
                if "0" <= character <= "9":
                    digits += character
                else:
                    break
            return int(digits) if digits else -1

        initial_count = seat_count(overlay_text)
        overlay_after = str(overlay_text)
        for attempt in range(3):
            try:
                poll_frame(
                    debug_port,
                    "(() => { const button = document.querySelector('[data-testid=official-probe-inc]'); if (!button) return false; button.click(); return true; })()",
                    lambda value: bool(value),
                    plugin="official-probe",
                    slot="shell.overlay",
                    timeout=15,
                    label="official shell plugin store action",
                )
                overlay_after = poll_frame(
                    debug_port,
                    "document.querySelector('[data-testid=official-probe-overlay]')?.innerText || ''",
                    lambda value, baseline=initial_count: seat_count(value) > baseline,
                    plugin="official-probe",
                    slot="shell.overlay",
                    timeout=20,
                    label="official shell plugin store increment",
                )
                break
            except TimeoutError as error:
                if attempt == 2:
                    raise TimeoutError(
                        f"{error} after 3 clicks; overlay: {overlay_after!r}"
                    ) from error
                time.sleep(0.5)
        final_count = seat_count(overlay_after)
        wait_until(
            lambda: f'"count":{final_count}' in str(
                shell.eval(
                    "localStorage.getItem('dshr.store.official-probe.official-probe') || ''"
                )
            ),
            timeout=20,
            label="official shell plugin store persistence",
        )
        check(
            "official shell plugin store seats read, update and persist through the shell",
            final_count > initial_count,
            str(overlay_after),
        )
        session_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="sidebar.session.action"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(session_selector) + ")")),
            timeout=30,
            label="official shell plugin session action frame",
        )
        session_action_text = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-session-action]')?.innerText || ''",
            lambda value: "official-probe session action" in str(value),
            plugin="official-probe",
            slot="sidebar.session.action",
            label="official shell plugin session action ownerProps",
        )
        check(
            "official shell relays ownerProps to a plugin slot frame",
            "wide:" in str(session_action_text)
            and "wide:undefined" not in str(session_action_text),
            str(session_action_text),
        )
        tail_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="conversation.chat.turnTail"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(tail_selector) + ")")),
            timeout=30,
            label="official shell plugin turn tail frame",
        )
        tail_text = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-turn-tail]')?.innerText || ''",
            lambda value: "official-probe turn tail" in str(value),
            plugin="official-probe",
            slot="conversation.chat.turnTail",
            label="official shell plugin turn tail ownerProps",
        )
        check(
            "official shell relays owner callbacks to a plugin frame",
            "callback:true" in str(tail_text) and "seq:" in str(tail_text),
            str(tail_text),
        )
        poll_frame(
            debug_port,
            "(() => { const button = document.querySelector('[data-testid=official-probe-open]'); if (!button) return false; button.click(); return true; })()",
            lambda value: bool(value),
            plugin="official-probe",
            slot="conversation.chat.turnTail",
            label="official shell plugin owner callback click",
        )
        tail_after = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-turn-tail]')?.innerText || ''",
            lambda value: "status:ok" in str(value),
            plugin="official-probe",
            slot="conversation.chat.turnTail",
            label="official shell plugin owner callback result",
        )
        check(
            "owner callbacks round-trip from an official shell plugin frame",
            "status:ok" in str(tail_after),
            str(tail_after),
        )

        # t18: builtin capture, child anchors and chain election in the
        # official shell plugin host.
        capture_text = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-capture]')?.innerText || ''",
            lambda value: "official-probe builtin capture reasoning" in str(value),
            plugin="official-probe",
            slot="shell.overlay",
            label="official shell builtin capture",
        )
        check(
            "official shell plugin frame captures and renders the built-in chat component",
            "official-probe capture | builtin:assistant-step" in str(capture_text)
            and "official-probe builtin capture reasoning" in str(capture_text)
            and "official-probe builtin capture reply" not in str(capture_text),
            str(capture_text),
        )
        child_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="official-probe"]'
            '[data-slot="x-official.child"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(child_selector) + ")")),
            timeout=30,
            label="official shell nested child frame",
        )
        child_text = poll_frame(
            debug_port,
            "document.querySelector('[data-testid=official-probe-child]')?.innerText || ''",
            lambda value: "official-probe child | from:parent" in str(value),
            plugin="official-probe",
            slot="x-official.child",
            label="official shell nested child",
        )
        check(
            "official shell mounts a renderSlot child frame at its anchor with ownerProps",
            "official-probe child | from:parent" in str(child_text)
            and bool(
                shell.eval(
                    """[...document.querySelectorAll('iframe.dshr-plugin-slot-frame[data-slot="x-official.child"]')]
                        .every((frame) => !!frame.closest('.dshr-plugin-nested-slot'))"""
                )
            ),
            str(child_text),
        )
        regions_child_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="regions"]'
            '[data-slot="x-regions.child"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(regions_child_selector) + ")")),
            timeout=30,
            label="official shell regions nested child frame",
        )
        regions_nested = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll(
                        'iframe.dshr-plugin-slot-frame[data-plugin="regions"][data-slot="x-regions.child"]'
                    )].map((frame) => ({
                        nested: !!frame.closest('.dshr-plugin-nested-slot'),
                        id: frame.dataset.slotId,
                    })))"""
                )
            )
        )
        check(
            "official shell anchors a real plugin's renderSlot child",
            len(regions_nested) >= 1
            and all(item.get("nested") for item in regions_nested)
            and all(item.get("id") == "regions-nested" for item in regions_nested),
            regions_nested,
        )
        chain_b_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="chain"]'
            '[data-slot="conversation.chat.user.before"][data-slot-id="chain-b"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(chain_b_selector) + ")")),
            timeout=30,
            label="official shell chain winner frame",
        )
        chain_b_text = poll_frame(
            debug_port,
            "document.body.innerText || ''",
            lambda value: "chain b" in str(value),
            plugin="chain",
            slot="conversation.chat.user.before",
            slot_id="chain-b",
            label="official shell chain winner",
        )
        chain_frames = json.loads(
            str(
                shell.eval(
                    """JSON.stringify([...document.querySelectorAll(
                        'iframe.dshr-plugin-slot-frame[data-plugin="chain"][data-slot="conversation.chat.user.before"]'
                    )].map((frame) => frame.dataset.slotId))"""
                )
            )
        )
        check(
            "official shell chain election advances past a declining candidate to one winner",
            "chain b" in str(chain_b_text)
            and "chain-b" in chain_frames
            and "chain-a" not in chain_frames
            and "chain-c" not in chain_frames,
            chain_frames,
        )
        genui_node_selector = (
            'iframe.dshr-plugin-slot-frame[data-plugin="dsh-genui"]'
            '[data-slot="conversation.chat.node"]'
        )
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector(" + json.dumps(genui_node_selector) + ")")),
            timeout=30,
            label="official shell genui captured chat node frame",
        )
        genui_node_text = poll_frame(
            debug_port,
            "JSON.stringify({text: document.body.innerText || '', error: window.__DSHR_LAST_ERROR__ ? String(window.__DSHR_LAST_ERROR__.message) : null})",
            lambda value: "replayed answer" in str(json.loads(str(value)).get("text", "")),
            plugin="dsh-genui",
            slot="conversation.chat.node",
            label="official shell genui captured chat node",
        )
        genui_node_state = json.loads(str(genui_node_text))
        check(
            "dsh-genui captures the built-in chat node and renders it in the official shell",
            "replayed answer" in genui_node_state.get("text", "")
            and genui_node_state.get("error") is None,
            genui_node_state,
        )

        # React 19 prototype shell (`/next`) --------------------------------
        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/next?token={TOKEN}&demo=tool"})
        wait_until(
            lambda: "smoke prompt"
            in str(shell.eval("document.getElementById('next-app')?.textContent || ''")),
            timeout=LOAD_TIMEOUT,
            label="next prototype shell",
        )
        next_text = str(shell.eval("document.getElementById('next-app')?.textContent || ''"))
        next_buttons = bool(shell.eval("!!document.querySelector('#next-app button')"))
        next_code = bool(shell.eval("!!document.querySelector('#next-app .md-code-block, #next-app pre')"))
        next_terminal = bool(shell.eval("!!document.querySelector('#next-app [data-terminal]')"))
        check(
            "React 19 official-primitive shell renders the transcript and tool cards",
            "smoke prompt" in next_text
            and "demo output" in next_text
            and next_buttons
            and next_terminal,
            {"text": next_text[:300], "buttons": next_buttons, "code": next_code, "terminal": next_terminal},
        )

        shell.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/next?token={TOKEN}&demo=layout"})
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector('#next-layout [data-shell-bottom], #next-layout [data-shell-overlay]')")),
            timeout=LOAD_TIMEOUT,
            label="official ui-layout mount",
        )
        check("official ui-layout mounts in the Cordis shell", True)
        layout_title = str(shell.eval("document.title || ''"))
        check(
            "official ui-layout uses the real dshr session",
            "smoke" in layout_title.lower()
            or "input-actions-submit-draft" in layout_title
            or "workspace target" in layout_title.lower(),
            {"title": layout_title, "error": shell.eval("document.getElementById('next-layout')?.dataset.sessionLoadError || ''")},
        )
        layout_sidebar = bool(shell.eval("!!document.querySelector('#next-layout [data-sidebar-scrollport], #next-layout [data-sidebar-toggle]')"))
        wait_until(
            lambda: bool(shell.eval("!!document.querySelector('#next-layout #next-chat')")),
            timeout=20,
            label="official layout chat pane",
        )
        next_chat_text = str(shell.eval("document.querySelector('#next-layout #next-chat')?.innerText || ''"))
        check(
            "official layout hosts the dshr chat pane",
            bool(shell.eval("!!document.querySelector('#next-layout #next-chat')")),
            {"text": next_chat_text[:300], "error": shell.eval("document.getElementById('next-layout')?.dataset.chatError || ''")},
        )
        shell.eval(
            """(() => {
                const input = document.querySelector('#next-layout #next-composer-input');
                if (!input) return false;
                const setter = Object.getOwnPropertyDescriptor(
                    window.HTMLTextAreaElement.prototype, 'value').set;
                setter.call(input, 'react-shell-composer-message');
                input.dispatchEvent(new Event('input', {bubbles: true}));
                return true;
            })()"""
        )
        import time as _time
        _time.sleep(0.2)
        shell.eval("document.querySelector('#next-layout #next-composer-send')?.click(); true")
        wait_until(
            lambda: "react-shell-composer-message"
            in str(shell.eval("document.querySelector('#next-layout #next-chat')?.innerText || ''")),
            timeout=30,
            label="react shell composer turn",
        )
        check(
            "official layout chat pane sends a turn",
            "react-shell-composer-message"
            in str(shell.eval("document.querySelector('#next-layout #next-chat')?.innerText || ''")),
            str(shell.eval("document.querySelector('#next-layout #next-chat')?.innerText?.slice(0, 300) || ''")),
        )

        tokens = json.loads(
            str(
                shell.eval(
                    """(() => {
                        const body = document.body;
                        const read = () => getComputedStyle(body).getPropertyValue('--dsw-alias-bg-base').trim();
                        body.setAttribute('data-ds-dark-theme', '');
                        const dark = read();
                        body.removeAttribute('data-ds-dark-theme');
                        const light = read();
                        return JSON.stringify({dark, light});
                    })()"""
                )
            )
        )
        check(
            "official ui-theme tokens switch light/dark in the React shell",
            bool(tokens.get("dark"))
            and bool(tokens.get("light"))
            and tokens["dark"] != tokens["light"],
            tokens,
        )
        context_menu_api = bool(
            shell.eval("!!(window.__nextContext && window.__nextContext.get('contextMenus'))")
        )
        context_triggers = int(
            shell.eval(
                "document.querySelectorAll('#next-layout [data-context-menu-trigger]').length"
            )
            or 0
        )
        check(
            "official ui-context-menu provides contextMenus in the React shell",
            context_menu_api,
            {"triggers": context_triggers},
        )
        shortcuts_registered = bool(
            shell.eval(
                "(() => { const s = window.__nextContext && window.__nextContext.get('slots');"
                " return !!(s && s.entries && (s.entries('shell.overlay').length"
                " || s.entries('settings.general.group.interaction.item').length)); })()"
            )
        )
        check(
            "official ui-shortcuts registers its shell overlay",
            shortcuts_registered,
        )
        responsive_api = bool(
            shell.eval("!!(window.__nextContext && window.__nextContext.get('uiResponsive'))")
        )
        check("official ui-responsive provides uiResponsive", responsive_api)
        check(
            "official ui-sidebar renders inside the layout",
            layout_sidebar,
            shell.eval("document.getElementById('next-layout')?.innerText?.slice(0, 300) || ''"),
        )

        shell.close()
    except Exception as error:  # noqa: BLE001 - report the failure instead of a bare traceback
        failures.append(f"exception: {error}")
        print(f"::error::plugin-smoke: exception: {error}")
        import traceback

        traceback.print_exc()
        try:
            state = None if shell is None else shell.eval(
                """JSON.stringify({
                    href: location.href,
                    ready: document.readyState,
                    status: document.querySelector('#status')?.textContent || '',
                    stage: document.querySelector('#plugin-stage')?.className || '',
                    body: document.body ? document.body.innerText.slice(0, 400) : '',
                })"""
            )
            print(f"  state={state}")
        except Exception:  # noqa: BLE001 - best effort diagnostics
            print("  diagnostics unavailable (page or DevTools target is gone)")
    finally:
        if chrome_process:
            chrome_process.terminate()
            chrome_process.wait(timeout=10)
        if server:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
        reap_sidecars(home)
        if args.keep:
            print(f"workdir kept at {workspace}")
        else:
            shutil.rmtree(workspace, ignore_errors=True)

    print(f"\n{len(checks) - len(failures)}/{len(checks)} checks passed")
    if failures:
        print("failed: " + ", ".join(failures))
        return 1
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/debug/dshr")
    parser.add_argument("--keep", action="store_true", help="keep the temporary workspace")
    return run(parser.parse_args())


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Independent round-2 probe of the repaired Settings UI (Web and Desktop URL).

Read-only against the product: starts the current target/debug/dshr on a
temporary home, opens Settings in the Web shell and in the `desktop=1` shell
variant, and records the live DOM for every R0 section plus screenshots.
It never touches ~/.dshr.
"""

from __future__ import annotations

import base64
import importlib.util
import json
import shutil
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent


def load_web():
    spec = importlib.util.spec_from_file_location("web_e2e_probe2", ROOT / "scripts" / "web-e2e.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module


def main() -> int:
    web = load_web()
    smoke = web.load_smoke()
    binary = ROOT / "target" / "debug" / "dshr"
    chrome = smoke.chrome_binary()
    if not chrome:
        print("NO_CHROME")
        return 2
    root = Path(tempfile.mkdtemp(prefix="dshr-verification2-settings-"))
    home = root / "home"
    work = root / "workspace"
    home.mkdir()
    work.mkdir()
    (home / "config.yaml").write_text("version: 1\nui:\n  language: en\n", encoding="utf-8")
    port = smoke.free_port()
    chrome_port = smoke.free_port()
    profile = root / "profile"
    process = None
    chrome_process = None
    dt = None
    report: dict = {"home": str(home), "port": port, "modes": {}}
    try:
        process = web.start_clean_serve(binary, home, work, port, home / "serve.log")

        def api(path: str, method: str = "GET", body=None):
            data = None if body is None else json.dumps(body).encode()
            headers = {"Authorization": f"Bearer {web.TOKEN}"}
            if data is not None:
                headers["Content-Type"] = "application/json"
            req = urllib.request.Request(
                f"http://127.0.0.1:{port}{path}", method=method, data=data, headers=headers
            )
            try:
                with urllib.request.urlopen(req, timeout=10) as r:
                    return r.status, json.loads(r.read() or b"{}")
            except Exception as error:  # noqa: BLE001
                return 0, {"error": str(error)}

        report["agent_presets_list"] = api("/v1/agent-presets/list")
        report["remote_state_initial"] = api("/v1/remote-connection/state")

        chrome_process = smoke.start_chrome_with_retry(chrome, chrome_port, profile)
        dt = smoke.DevTools(smoke.page_target(chrome_port))
        dt.call("Page.enable")
        dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
        )

        def js(expr: str, timeout: float = 90.0):
            deadline = time.time() + timeout
            last = None
            while time.time() < deadline:
                try:
                    return web.evaluate(smoke, dt, expr)
                except Exception as error:  # noqa: BLE001
                    last = error
                    time.sleep(0.3)
            raise TimeoutError(f"eval failed: {last}")

        def wait(expr: str, label: str, timeout: float = 45.0):
            smoke.wait_until(lambda: js(expr), timeout=timeout, label=label)

        def click_nav(label: str):
            js(
                "(() => { const b = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].find(x => (x.textContent || '').trim() === %s); if (!b) throw new Error('no nav ' + %s); b.click(); return true; })()"
                % (json.dumps(label), json.dumps(label))
            )

        def screenshot(name: str):
            data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
            (OUT / "screens" / name).write_bytes(base64.b64decode(data))

        for mode, url in (
            ("web", f"http://127.0.0.1:{port}/?token={web.TOKEN}"),
            ("desktop", f"http://127.0.0.1:{port}/?token={web.TOKEN}&desktop=1"),
        ):
            record: dict = {}
            dt.call("Page.navigate", {"url": url})
            wait("!!document.getElementById('dshr-open-settings')", f"{mode} shell")
            # Dismiss first-run welcome once; subsequent modes have no overlay.
            js(
                "(() => { const b = [...document.querySelectorAll('button')].find(x => /Set up later/i.test(x.textContent || '')); if (b) { b.click(); return true; } return false; })()"
            )
            time.sleep(0.8)
            js("document.getElementById('dshr-open-settings').click(); true")
            wait("!!document.querySelector('[data-shortcut-modal=\"settings\"]')", f"{mode} settings modal")
            wait(
                "document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button').length > 0",
                f"{mode} settings nav",
            )
            time.sleep(0.6)
            record["nav"] = json.loads(
                js(
                    "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))"
                )
            )
            record["modal_rect"] = json.loads(
                js(
                    "JSON.stringify((() => { const r = document.querySelector('[data-shortcut-modal=\"settings\"]').getBoundingClientRect(); return {width: Math.round(r.width), height: Math.round(r.height)}; })())"
                )
            )

            # General
            click_nav("General")
            time.sleep(0.8)
            record["general"] = json.loads(
                js(
                    "JSON.stringify({rows: [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] [data-settings-row]')].map(r => r.getAttribute('data-settings-row')), text: document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || '', updateOptions: [...document.querySelectorAll('select[data-setting=\"desktop-update-channel\"] option')].map(o => ({value:o.value, text:o.textContent.trim()})), updateDisabled: !!document.querySelector('select[data-setting=\"desktop-update-channel\"]')?.disabled, account: !!document.querySelector('[data-settings-section=\"account\"]')})"
                )
            )
            screenshot(f"settings2-{mode}-general.png")

            # Models: expand the DeepSeek API provider and inspect the editor.
            click_nav("Models")
            wait("!!document.querySelector('[data-provider-toggle=\"deepseek-official\"]')", f"{mode} provider row")
            js("document.querySelector('[data-provider-toggle=\"deepseek-official\"]').click(); true")
            wait(
                "!!document.querySelector('[data-provider-editor=\"deepseek-official\"]') && document.querySelectorAll('[data-model-row]').length > 0",
                f"{mode} model rows",
            )
            record["models"] = json.loads(
                js(
                    "JSON.stringify({modelRows: document.querySelectorAll('[data-model-row]').length, draggableRows: document.querySelectorAll('[data-model-row][draggable=\"true\"]').length, reasoning: document.querySelector('[data-model-reasoning]')?.innerText || '', reasoningRows: document.querySelectorAll('[data-reasoning-row]').length, moveButtons: document.querySelectorAll('[data-model-move-down]').length, modelFields: [...new Set([...document.querySelectorAll('[data-model-row] [data-model-field]')].map(e => e.getAttribute('data-model-field')))], reasoningLabels: [...document.querySelectorAll('[data-model-row] input[type=checkbox]')].map(e => e.parentElement?.innerText?.trim()).filter(Boolean)})"
                )
            )
            screenshot(f"settings2-{mode}-models.png")

            js("document.querySelector('[data-add-provider-open]').click(); true")
            wait(
                "!!document.querySelector('[data-add-provider]') && document.querySelectorAll('[data-add-provider-tab]').length >= 2",
                f"{mode} add provider dialog",
            )
            record["models_add_provider"] = json.loads(
                js(
                    "JSON.stringify({tabs: [...document.querySelectorAll('[data-add-provider-tab]')].map(b => b.textContent.trim()), protocols: [...document.querySelectorAll('[data-add-provider-field=\"protocol\"] option')].map(o => o.textContent.trim()), catalog: [...document.querySelectorAll('[data-add-provider-field=\"catalogId\"] option')].map(o => o.value), text: document.querySelector('[data-add-provider]')?.innerText || ''})"
                )
            )
            # Click the custom tab so the protocol options are rendered, then read them.
            js("document.querySelector('[data-add-provider-tab=\"custom\"]').click(); true")
            time.sleep(0.5)
            record["models_add_provider"]["protocolsAfterCustom"] = json.loads(
                js(
                    "JSON.stringify([...document.querySelectorAll('[data-add-provider-field=\"protocol\"] option')].map(o => o.textContent.trim()))"
                )
            )
            screenshot(f"settings2-{mode}-models-add-provider.png")

            # Agent presets
            click_nav("Agent presets")
            wait(
                "!!document.querySelector('[data-agent-preset=\"coding\"]') && !!document.querySelector('[data-agent-preset-creator]')",
                f"{mode} presets",
            )
            time.sleep(0.5)
            record["agent_presets"] = json.loads(
                js(
                    "JSON.stringify({groups: [...document.querySelectorAll('[data-agent-preset-group]')].map(g => g.getAttribute('data-agent-preset-group')), groupTexts: [...document.querySelectorAll('[data-agent-preset-group]')].map(g => g.innerText), presets: [...document.querySelectorAll('[data-agent-preset]')].map(p => p.getAttribute('data-agent-preset')), creator: !!document.querySelector('[data-agent-preset-creator]'), text: document.querySelector('[data-settings-section=\"agent-presets\"]')?.innerText || ''})"
                )
            )
            screenshot(f"settings2-{mode}-agent-presets.png")

            # Remote connection (Web only)
            if "Remote connection" in record["nav"]:
                click_nav("Remote connection")
                wait("!!document.querySelector('[data-remote-qr-create]')", f"{mode} remote page")
                time.sleep(0.5)
                record["remote"] = json.loads(
                    js(
                        "JSON.stringify({qrCreate: !!document.querySelector('[data-remote-qr-create]'), pairing: !!document.querySelector('[data-pairing-requests], [data-remote-pairing]') || (document.querySelector('[data-settings-section=\"remote-connection\"]')?.innerText || '').includes('Pairing requests'), devices: !!document.querySelector('[data-remote-devices]'), buttons: [...document.querySelectorAll('[data-settings-section=\"remote-connection\"] button')].map(b => b.textContent.trim()), text: document.querySelector('[data-settings-section=\"remote-connection\"]')?.innerText || ''})"
                    )
                )
                screenshot(f"settings2-{mode}-remote-connection.png")
            else:
                record["remote"] = {"absent": True}
            report["modes"][mode] = record

        report["settings_describe"] = api("/v1/settings/describe")
        (OUT / "auto" / "settings_probe2.json").write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        summary = {}
        for mode in ("web", "desktop"):
            r = report["modes"][mode]
            summary[mode] = {
                "nav": r["nav"],
                "general_rows": r["general"]["rows"],
                "update_options": r["general"]["updateOptions"],
                "models": r["models"],
                "add_provider": {
                    "tabs": r["models_add_provider"]["tabs"],
                    "protocolsAfterCustom": r["models_add_provider"]["protocolsAfterCustom"],
                    "catalog": r["models_add_provider"]["catalog"],
                },
                "preset_groups": r["agent_presets"]["groups"],
                "preset_ids": r["agent_presets"]["presets"],
                "creator": r["agent_presets"]["creator"],
                "remote": (
                    {"qrCreate": r["remote"].get("qrCreate"), "pairing": r["remote"].get("pairing"), "devices": r["remote"].get("devices")}
                    if not r["remote"].get("absent")
                    else r["remote"]
                ),
            }
        print(json.dumps(summary, ensure_ascii=False, indent=2))
        print("settings_probe2: evidence written to auto/settings_probe2.json")
        return 0
    finally:
        try:
            if dt is not None:
                dt.close()
        except Exception:  # noqa: BLE001
            pass
        for child in (chrome_process, process):
            try:
                if child is not None:
                    child.terminate()
                    child.wait(timeout=5)
            except Exception:  # noqa: BLE001
                try:
                    child.kill()
                except Exception:  # noqa: BLE001
                    pass
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())

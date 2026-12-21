#!/usr/bin/env python3
"""Independent read-only probe of the Settings UI on a clean temporary home.

Starts the *current* target/debug/dshr, opens the official Settings shell and
records which R0-required controls/text are actually present.  It does not
modify product code or the user's ~/.dshr.

Usage: python3 docs/reports/2026-12-22-verification/settings_probe.py
"""

from __future__ import annotations

import base64
import importlib.util
import json
import os
import shutil
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent


def load_web():
    spec = importlib.util.spec_from_file_location("web_e2e_probe", ROOT / "scripts" / "web-e2e.py")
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
    root = Path(tempfile.mkdtemp(prefix="dshr-verification-settings-"))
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
    report: dict = {"home": str(home), "port": port, "sections": {}}
    try:
        process = web.start_clean_serve(binary, home, work, port, home / "serve.log")

        def api(path: str):
            req = urllib.request.Request(
                f"http://127.0.0.1:{port}{path}",
                headers={"Authorization": f"Bearer {web.TOKEN}"},
            )
            try:
                with urllib.request.urlopen(req, timeout=10) as r:
                    return r.status, json.loads(r.read() or b"{}")
            except Exception as error:  # noqa: BLE001
                return 0, {"error": str(error)}

        report["credentials_describe"] = api("/v1/credentials/describe")
        report["settings_describe"] = api("/v1/settings/describe")

        chrome_process = smoke.start_chrome_with_retry(chrome, chrome_port, profile)
        dt = smoke.DevTools(smoke.page_target(chrome_port))
        dt.call("Page.enable")
        dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
        )
        dt.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/?token={web.TOKEN}"})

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

        smoke.wait_until(
            lambda: js("!!document.getElementById('dshr-open-settings')"),
            timeout=90,
            label="web shell loaded",
        )
        # Dismiss the first-run welcome overlay so Settings is unobscured; this
        # is the same "Set up later" escape a user has on a clean home.
        smoke.wait_until(
            lambda: js(
                "[...document.querySelectorAll('button')].some(x => /Set up later/i.test(x.textContent || ''))"
            ),
            timeout=30,
            label="first-run welcome overlay",
        )
        js(
            "(() => { const b = [...document.querySelectorAll('button')].find(x => /Set up later/i.test(x.textContent || '')); if (b) { b.click(); return true; } return false; })()"
        )
        try:
            smoke.wait_until(
                lambda: js(
                    "![...document.querySelectorAll('button')].some(x => /Set up later/i.test(x.textContent || ''))"
                ),
                timeout=10,
                label="welcome overlay dismissed",
            )
        except Exception:  # noqa: BLE001 - keep the screenshot evidence of the obstruction
            report["onboarding_did_not_dismiss"] = True
        time.sleep(0.8)
        js("document.getElementById('dshr-open-settings').click(); true")
        smoke.wait_until(
            lambda: js("!!document.querySelector('[data-shortcut-modal=\"settings\"]')"),
            timeout=60,
            label="settings modal",
        )
        report["nav"] = json.loads(
            js(
                "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))"
            )
        )
        report["modal_rect"] = json.loads(
            js(
                "JSON.stringify((() => { const r = document.querySelector('[data-shortcut-modal=\"settings\"]').getBoundingClientRect(); return {width: Math.round(r.width), height: Math.round(r.height)}; })())"
            )
        )

        def screenshot(name: str) -> None:
            data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
            (OUT / "screens" / name).write_bytes(base64.b64decode(data))

        def read_section(index: int, name: str, wait_expr: str | None = None) -> None:
            js(
                "(() => { const cells = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')]; cells[%d].click(); return true; })()"
                % index
            )
            if wait_expr:
                smoke.wait_until(lambda: js(wait_expr), timeout=30, label=f"{name} data")
            time.sleep(0.5)
            text = str(
                js("document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || ''")
            )
            buttons = json.loads(
                js(
                    "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] button')].map(b => (b.textContent || '').trim()).filter(Boolean))"
                )
            )
            inputs = json.loads(
                js(
                    "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] input, [data-shortcut-modal=\"settings\"] select, [data-shortcut-modal=\"settings\"] textarea')].map(e => ({tag: e.tagName, type: e.getAttribute('type') || '', name: e.getAttribute('name') || '', aria: e.getAttribute('aria-label') || '', placeholder: e.getAttribute('placeholder') || '', value: e.type === 'password' ? '<masked>' : (e.value || '').slice(0, 80)})))"
                )
            )
            report["sections"][name] = {
                "text": text,
                "buttons": buttons,
                "inputs": inputs,
                "draggable": js("document.querySelectorAll('[data-shortcut-modal=\"settings\"] [draggable=\"true\"]').length"),
            }
            screenshot(f"settings-{name}.png")

        js(
            "(() => { const cells = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')]; cells[1].click(); return true; })()"
        )
        smoke.wait_until(
            lambda: js("!!document.querySelector('[data-settings-row=\"language\"]')"),
            timeout=30,
            label="general rows",
        )
        read_section(1, "general", "!!document.querySelector('[data-settings-row=\"language\"]')")
        read_section(2, "models", "document.querySelectorAll('[data-provider-row]').length > 0")
        # Open the Add provider dialog to see which protocol choices exist.
        clicked = js(
            "(() => { const b = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] button')].find(x => (x.textContent || '').includes('Add model provider')); if (!b) return false; b.click(); return true; })()"
        )
        if clicked:
            time.sleep(1.0)
            report["sections"]["models_add_provider_dialog"] = {
                "text": str(js("document.querySelector('[data-shortcut-modal=\"settings\"]')?.innerText || ''")),
                "options": json.loads(
                    js(
                        "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] select option, [data-shortcut-modal=\"settings\"] [role=option]')].map(e => (e.textContent || '').trim()).filter(Boolean))"
                    )
                ),
            }
            screenshot("settings-models-add-provider.png")
            js(
                "(() => { const b = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] button')].find(x => (x.textContent || '').trim() === 'Cancel'); if (b) b.click(); return true; })()"
            )
            time.sleep(0.4)
        read_section(3, "agent-presets", "!!document.querySelector('[data-agent-preset]')")
        read_section(0, "account")
        time.sleep(1.0)
        read_section(4, "remote-connection")
        time.sleep(1.0)

        # Summary of R0-required strings that are absent from the live DOM.
        probes = {
            "models": ["Reasoning levels", "Drag", "third-party", "Third-party", "OpenAI Responses", "Gemini API", "Restore defaults", "Use"],
            "general": ["Open chat links in", "Import DeepSeek chats", "Update channel", "When to Collapse Work Details", "Replies After Collapse"],
            "agent-presets": ["Custom", "Creator", "PTC", "Minimal"],
            "account": ["Usage", "Top up", "More account information", "Recharge", "balance"],
            "remote-connection": ["Create QR code", "Pairing requests", "Device management", "Sign out", "Reload"],
        }
        report["missing_text"] = {
            name: [needle for needle in needles if needle not in report["sections"][name]["text"]]
            for name, needles in probes.items()
        }
        # All eight language values on the live official shell: each must change
        # <html lang> and the localized section title without a reload.
        js(
            "(() => { const cells = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')]; cells[1].click(); return true; })()"
        )
        time.sleep(0.8)
        languages = json.loads(
            js(
                "JSON.stringify([...document.querySelectorAll('#dshr-settings-language option')].map(o => o.value))"
            )
        )
        language_switches = []
        for code in languages:
            js(
                "(() => { const s = document.getElementById('dshr-settings-language'); s.value = %s; s.dispatchEvent(new Event('change', {bubbles:true})); return true; })()"
                % json.dumps(code)
            )
            ok = False
            for _ in range(80):
                try:
                    if js("document.documentElement.lang.startsWith(%s)" % json.dumps(code)):
                        ok = True
                        break
                except Exception:  # noqa: BLE001
                    pass
                time.sleep(0.15)
            time.sleep(0.3)
            language_switches.append(
                {
                    "code": code,
                    "html_lang": str(js("document.documentElement.lang")),
                    "settings_title": str(
                        js("document.querySelector('[data-shortcut-modal=\"settings\"] h2')?.textContent || ''")
                    ),
                    "changed": ok,
                }
            )
        report["language_switches"] = language_switches
        js(
            "(() => { const s = document.getElementById('dshr-settings-language'); s.value = 'en'; s.dispatchEvent(new Event('change', {bubbles:true})); return true; })()"
        )
        time.sleep(0.8)

        (OUT / "auto" / "settings_probe.json").write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        print(
            json.dumps(
                {k: report[k] for k in ("nav", "missing_text", "language_switches")},
                ensure_ascii=False,
                indent=2,
            )
        )
        print("settings_probe: evidence written to auto/settings_probe.json")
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

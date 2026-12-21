#!/usr/bin/env python3
"""Independent round-3 probe: Nightly unlock/confirm flow and visible Custom group.

Starts the current target/debug/dshr on a temporary home, opens the official
Settings modal in the `desktop=1` shell, drives the title 5-click unlock and
channel confirmation through the real DOM, and records the visible preset
groups.  Read-only for the product; never touches ~/.dshr.
"""

from __future__ import annotations

import base64
import importlib.util
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent


def load_web():
    spec = importlib.util.spec_from_file_location("web_e2e_probe3", ROOT / "scripts" / "web-e2e.py")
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
    root = Path(tempfile.mkdtemp(prefix="dshr-verification3-settings-"))
    home = root / "home"
    work = root / "workspace"
    home.mkdir()
    work.mkdir()
    (home / "config.yaml").write_text("version: 1\nui:\n  language: en\n", encoding="utf-8")
    port = smoke.free_port()
    chrome_port = smoke.free_port()
    process = None
    chrome_process = None
    dt = None
    report: dict = {"home": str(home), "port": port}
    try:
        process = web.start_clean_serve(binary, home, work, port, home / "serve.log")
        chrome_process = smoke.start_chrome_with_retry(chrome, chrome_port, root / "profile")
        dt = smoke.DevTools(smoke.page_target(chrome_port))
        dt.call("Page.enable")
        dt.call("Runtime.enable")
        dt.call(
            "Emulation.setDeviceMetricsOverride",
            {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False},
        )

        def js(expr: str, timeout: float = 60.0):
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
                "(() => { const b = [...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].find(x => (x.textContent || '').trim() === %s); if (!b) throw new Error('no nav'); b.click(); return true; })()"
                % json.dumps(label)
            )

        def screenshot(name: str):
            data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
            (OUT / "screens").mkdir(exist_ok=True)
            (OUT / "screens" / name).write_bytes(base64.b64decode(data))

        dt.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/?token={web.TOKEN}&desktop=1"})
        wait("!!document.getElementById('dshr-open-settings')", "desktop shell")
        js(
            "(() => { const b = [...document.querySelectorAll('button')].find(x => /Set up later/i.test(x.textContent || '')); if (b) { b.click(); return true; } return false; })()"
        )
        time.sleep(0.8)
        js("document.getElementById('dshr-open-settings').click(); true")
        wait("!!document.querySelector('[data-shortcut-modal=\"settings\"]')", "settings modal")
        click_nav("General")
        wait("!!document.querySelector('[data-settings-row=\"desktop-update-channel\"]')", "update row")
        time.sleep(0.5)
        report["nav_desktop"] = json.loads(
            js(
                "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))"
            )
        )

        def channel_state() -> dict:
            return json.loads(
                js(
                    "JSON.stringify({value: document.querySelector('select[data-setting=\"desktop-update-channel\"]')?.value || '', options: [...document.querySelectorAll('select[data-setting=\"desktop-update-channel\"] option')].map(o => o.value), title: document.querySelector('[data-desktop-channel-title]')?.textContent || '', toast: document.querySelector('[data-desktop-channel-toast]')?.textContent || '', spinner: !!document.querySelector('[data-desktop-channel-spinner]')})"
                )
            )

        def click_title_five():
            js(
                "(() => { const t = document.querySelector('[data-desktop-channel-title]'); for (let i = 0; i < 5; i += 1) t.click(); return true; })()"
            )

        report["initial"] = channel_state()
        screenshot("settings3-desktop-update-channel-locked.png")

        # First unlock attempt: cancel must keep it locked.
        click_title_five()
        wait("!!document.querySelector('[data-dshr-dialog=\"desktop-unlock-nightly\"]')", "unlock dialog 1")
        report["unlock_dialog_text"] = str(
            js("document.querySelector('[data-dshr-dialog=\"desktop-unlock-nightly\"]')?.innerText || ''")
        )
        js("document.querySelector('[data-desktop-channel-cancel]').click(); true")
        wait("!document.querySelector('[data-dshr-dialog=\"desktop-unlock-nightly\"]')", "unlock dialog 1 closed")
        report["after_unlock_cancel"] = channel_state()
        report["unlock_file_after_cancel"] = (home / "desktop-update-nightly-unlocked").exists()

        # Second unlock attempt: confirm the warning.
        click_title_five()
        wait("!!document.querySelector('[data-dshr-dialog=\"desktop-unlock-nightly\"]')", "unlock dialog 2")
        js("document.querySelector('[data-desktop-channel-unlock-confirm]').click(); true")
        wait(
            "document.querySelector('select[data-setting=\"desktop-update-channel\"]')?.value === 'nightly' && document.querySelectorAll('select[data-setting=\"desktop-update-channel\"] option').length === 3",
            "nightly unlocked",
        )
        time.sleep(0.3)
        report["after_unlock_confirm"] = channel_state()
        report["unlock_file_after_confirm"] = (
            (home / "desktop-update-nightly-unlocked").read_text(encoding="utf-8").strip()
            if (home / "desktop-update-nightly-unlocked").exists()
            else None
        )
        report["channel_file_after_confirm"] = (
            (home / "desktop-update-channel").read_text(encoding="utf-8").strip()
            if (home / "desktop-update-channel").exists()
            else None
        )
        screenshot("settings3-desktop-update-channel-nightly.png")

        # Confirmation dialog for an ordinary channel change (Stable): cancel = no write.
        js(
            "(() => { const s = document.querySelector('select[data-setting=\"desktop-update-channel\"]'); s.value = 'stable'; s.dispatchEvent(new Event('change', {bubbles:true})); return true; })()"
        )
        wait("!!document.querySelector('[data-dshr-dialog=\"desktop-update-channel-confirm\"]')", "channel confirm dialog")
        report["channel_confirm_text"] = str(
            js("document.querySelector('[data-dshr-dialog=\"desktop-update-channel-confirm\"]')?.innerText || ''")
        )
        report["channel_file_before_confirm"] = (
            (home / "desktop-update-channel").read_text(encoding="utf-8").strip()
            if (home / "desktop-update-channel").exists()
            else None
        )
        js("document.querySelector('[data-desktop-channel-cancel]').click(); true")
        wait("!document.querySelector('[data-dshr-dialog=\"desktop-update-channel-confirm\"]')", "channel dialog closed")
        report["after_channel_cancel"] = channel_state()

        # Custom preset group + Creator placement.
        click_nav("Agent presets")
        wait("!!document.querySelector('[data-agent-preset=\"coding\"]')", "preset roster")
        time.sleep(0.5)
        report["presets"] = json.loads(
            js(
                "JSON.stringify({groups: [...document.querySelectorAll('[data-agent-preset-group]')].map(g => g.getAttribute('data-agent-preset-group')), customVisible: !!document.querySelector('[data-agent-preset-group=\"custom\"]'), customEmpty: !!document.querySelector('[data-agent-preset-group=\"custom\"] [data-agent-preset-group-empty=\"custom\"]'), creatorInsideCustom: !!document.querySelector('[data-agent-preset-group=\"custom\"] [data-agent-preset-creator]'), creatorOutside: [...document.querySelectorAll('[data-agent-preset-creator]')].some(el => !el.closest('[data-agent-preset-group]')), customText: document.querySelector('[data-agent-preset-group=\"custom\"]')?.innerText || '', presetIds: [...document.querySelectorAll('[data-agent-preset]')].map(p => p.getAttribute('data-agent-preset'))})"
            )
        )
        screenshot("settings3-desktop-agent-presets-custom.png")

        # Web shell: no Update channel, Remote present, same custom group visible.
        dt.call("Page.navigate", {"url": f"http://127.0.0.1:{port}/?token={web.TOKEN}"})
        wait("!!document.getElementById('dshr-open-settings')", "web shell")
        js("document.getElementById('dshr-open-settings').click(); true")
        wait("!!document.querySelector('[data-shortcut-modal=\"settings\"]')", "web settings modal")
        time.sleep(0.5)
        report["nav_web"] = json.loads(
            js(
                "JSON.stringify([...document.querySelectorAll('[data-shortcut-modal=\"settings\"] nav button')].map(b => b.textContent.trim()))"
            )
        )
        click_nav("Agent presets")
        wait("!!document.querySelector('[data-agent-preset=\"coding\"]')", "web preset roster")
        time.sleep(0.5)
        report["presets_web_groups"] = json.loads(
            js("JSON.stringify([...document.querySelectorAll('[data-agent-preset-group]')].map(g => g.getAttribute('data-agent-preset-group')))")
        )
        screenshot("settings3-web-agent-presets-custom.png")

        (OUT / "auto" / "settings_probe3.json").write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        print(json.dumps(report, ensure_ascii=False, indent=2))
        print("settings_probe3: evidence written to auto/settings_probe3.json")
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

Русский | [English](2026-12-22-settings-implementation.en.md)

# I1 — Реализация Settings parity с DSH 0.3.0-rc.4

Дата: 2026-12-22. Контракт: t2 (I1), repair round 2 (t12). Подробный отчёт:
[2026-12-22-settings-parity.md](2026-12-22-settings-parity.md) /
[English](2026-12-22-settings-parity.en.md).

## Что сделано

1. **Официальная оболочка Settings.** Вендорен без изменений
   `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4` (MIT, tarball sha256
   `a680533f…dc21d`) в `crates/server/assets/vendor/ui-settings-general/`
   (LICENSE, README.dshr.md с repo/tag/commit/path, checksums.txt, provenance в
   `decisions.json` и строка в `THIRD_PARTY_NOTICES.md`/`.en.md`). Он даёт
   модалку 824×800, nav 212 px, мобильную полосу, Escape/фокус, портал,
   section factory, connection chrome и General-группы. Строки Appearance,
   Font size, Work details, Show coding view, Performance & usage, Send
   behavior, Keyboard shortcuts приходят из официальных vendored-пакетов
   `ui-theme`, `ui-chat`, `ui-conversation`, `ui-shortcuts`.
2. **Страницы Dark Harness** (`crates/server/assets/next/settings-panels.js`)
   зарегистрированы через официальные слоты `settings.section` и
   `settings.general*.item`: Models (10), Agent presets (20), Remote connection
   (25, только Web); Language, Default session permission, Personalized
   recommendations, Enable new file preview, Upload session log. Старый
   самодельный General/Models/Quality/Search JSON-код удалён.
3. **Условный Account удалён:** настоящего account credential/service у Host
   нет, поэтому `settings.section account` не регистрируется (как в
   официальной условной регистрации; секция скрыта при загрузке и после
   sign-out). Локальная credential-страница удалена, а не замаскирована.
4. **Remote connection (Web only):** новый Host-сервис
   `crates/server/src/remote_connection.rs` с `GET /v1/remote-connection/state`,
   `POST /v1/remote-connection/qr` (одноразовый ticket + secret в fragment,
   TTL 120 s), `POST /v1/remote-connection/qr/cancel`,
   `POST /v1/remote-connection/request` (публичная capability-заявка),
   `POST /v1/remote-connection/pairing/decide` (Approve/Deny) и
   `DELETE /v1/remote-connection/devices/{id}` (Sign out). Устройства
   сохраняются в `<home>/remote-connection.json`; список устройств, заявки,
   countdown/expiry QR, Copy, Reload — в UI. На Desktop секция не
   регистрируется.
5. **Desktop Settings…/tray → официальная модалка:** `show_settings` и команда
   `open_app_settings` навигируют основной official-shell webview на
   `…?token=…&desktop=1#settings`; tray-пункт «Settings…» вызывает
   `open_app_settings`. Рукописный `crates/desktop/ui/settings.html` удалён,
   legacy-шаблон и его тесты убраны; при отсутствии сервера показывается
   recovery-окно. Desktop-only строка **Update channel** (`update_state`,
   `save_update_channel_form`) и `desktop=1`-режим проверены e2e; Web-only
   Remote connection на Desktop не регистрируется.
6. **Agent presets:** новый Host API `GET /v1/agent-presets/list|read|composed`,
   `POST /v1/agent-presets/select`, `POST /v1/agent-presets/creator`
   (`crates/server/src/agent_presets.rs`). Ростер — реальный
   `dshr-agent::TurnPreset` (Coding, Plan, Question, Orchestration) плюс
   PTC/Minimal, гейтированные `ui-settings.enabled` («Show coding view» OFF
   скрывает их и сбрасывает PTC/Minimal default на Coding). UI показывает
   built-in/custom группы, default, Creator (создаёт реальную новую сессию
   Host с оркестрационным пресетом), а `View configuration` рендерит
   настоящую read-only YAML-конфигурацию (role, systemPrompt, allowedTools,
   turnPreset, default) из `/v1/agent-presets/read`.
7. **Models:** добавлен редактор **Reasoning levels** (switch + level/API
   value rows, add/remove; пишется `reasoning_efforts`), drag-order строк
   моделей (HTML5 drag + ↑/↓ кнопки, порядок сохраняется в `models.yaml`),
   вкладка **Third-party model provider** (установленный каталог Host:
   OpenAI, RouterAI, OpenAI-compatible; создаёт реальный профиль + ключ) и
   протоколы **OpenAI Responses** / **Gemini API** в Custom model API. Host
   сейчас маршрутизирует OpenAI Chat Completions и Anthropic Messages;
   выбор Responses/Gemini доходит до Host и показывает его типизированную
   ошибку неподдерживаемого протокола (не молчаливый no-op).
8. **Plugins page:** вкладки Installed/Discover; Built-in plugin settings в
   официальном порядке Subagent, Web search and fetch, Agent loop, Shell —
   реальные поля, Save/Reset/валидация/конфликт, скрытие без served namespace.
9. **Host settings API** (`crates/server/src/host_settings.rs`): один документ
   `<home>/settings.json`; `/v1/settings/describe|update|replace|mutate|open-document`;
   per-namespace revision fence, `409 settings/conflict`, `403 settings/read-only`
   при `writable=false`, SSE `settings/document-updated`. Реальный браузерный
   `configForms`, проекции `agent-loop → tools.max_parallel` и
   `agent-preset-registry.selectedDefault → ui.default_preset`.
10. **i18n:** `/v1/config/ui` принимает восемь локалей (`en,zh,ja,es,fr,de,ru,pt`,
    pt-PT → pt); живое переключение, `<html lang>`, официальные строки — все 8
    словарей; страницы Dark Harness — en/ru с откатом на en.
11. **Документация:** switcher'ы в строке 1 пар, EN-зеркала
    `2026-12-22-settings-implementation.en.md`, исправленные кириллица/fences в
    EN-файлах; `python3 scripts/check-doc-pairs.py` — 0 проблем.

## Проверка

- `cargo test -p dshr-server` — **passed**, 237 tests, 0 failed.
- `cargo check --manifest-path crates/desktop/Cargo.toml --locked` — passed.
- `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`
  — **passed**, 490/490 checks.
- `python3 scripts/check-doc-pairs.py` — 0 проблем.
- `python3 scripts/check-vendor-inventory.py` — clean: 41 vendored, 35 decisions,
  41 provenance.

## Границы

Реальные ограничения Host: Responses/Gemini адаптеры не реализованы (выбор
есть, ошибка Host показывается); custom preset группа пуста, т.к. Host не
хранит пользовательские пресеты; Account OAuth/баланс отсутствует (секция не
регистрируется); импорт чатов DeepSeek и Desktop update channel в Web не
показываются. Это отражено в UI и документации, без фейковых заглушек.

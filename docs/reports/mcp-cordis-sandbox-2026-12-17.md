Русский | [English](mcp-cordis-sandbox-2026-12-17.en.md)

# Отчёт t9: песочница MCP-серверов и Cordis-sidecar

Дата: 17.12.2026. Проверялось: stdio MCP-серверы, Cordis-sidecar и stdio
MCP-серверы ACP запускаются в платформенной песочнице по умолчанию; политика
`workspace-write`/`read-only`/`danger-full-access`, `network: allow|deny`;
недоступный backend и неподдерживаемая сеть отклоняются fail-closed; явный
opt-out печатает предупреждение. Код: `crates/sandbox`, `crates/mcp`,
`crates/cordis`, `crates/acp`, `crates/cli/src/sandbox_exec`,
`crates/cli/src/mcp_setup.rs`, `crates/cli/src/cordis_setup.rs`,
`crates/config`.

## Что добавлено

- `SandboxPolicy` получил `writable_roots` и `readable_roots`; Seatbelt, Landlock
  и AppContainer учитывают их. `readable_roots` важны только на Windows: Unix
  по-прежнему читает весь диск до t10.
- `McpServerSpec.sandbox` (`McpSandbox::Confined(policy)` / `Unconfined`);
  `McpClient::connect` вызывает backend, при ошибке не запускает процесс и
  печатает предупреждение. `danger-full-access`/`Unconfined` — явный opt-out с
  предупреждением; недоступный backend и `network: allow` на AppContainer —
  fail-closed.
- `McpServerConfig.sandbox` и `CordisPluginConfig.sandbox`
  (`ProcessSandboxConfig`: `mode`, `network`): по умолчанию
  `workspace-write`, `network: allow` на macOS/Linux и `deny` на Windows.
- Cordis-sidecar: запись в workspace, temp, `<home>/cordis` (bootstrap,
  `config-forms`, `settings.json`, `compat/`) и `grants.write`; на Windows
  read-only на `<home>/runtimes`, каталог `node` и пакет плагина; MCP на Windows
  читает каталог команды (или `PATH`) и `cwd`.
- ACP применяет ту же политику по умолчанию к stdio-серверам редактора;
  встраиваемый хост может явно передать `Unconfined`.
- `dshr plugin add` / `plugin npm add` печатают выбранную политику, а при
  недоступном backend или Windows AppContainer — явное предупреждение.
- Cordis bootstrap больше не падает, если loopback HTTP-сервер плагинов не может
  забиндиться при `network: deny` (ошибка логируется, инструменты остаются).

## macOS

- Хост: macOS 27.2.1, `/usr/bin/sandbox-exec` доступен (вложенный профиль
  применяется).
- `cargo test -p dshr-sandbox --lib`: 13 passed, включая
  `seatbelt_profile_includes_extra_writable_roots`,
  `seatbelt_workspace_write_allows_extra_writable_root` и прежние live-проверки
  записи/read-only/escape/symlink/temp/read-scope.
- `cargo test -p dshr-config -p dshr-mcp --lib`: 39 + 7 passed (дефолт
  `workspace-write`, парсинг `sandbox.mode`/`network`, fail-closed без backend,
  предупреждения opt-out и AppContainer).
- `cargo test -p dshr-cli --test cli`: 55 passed. Живые:
  `mcp_server_runs_in_the_platform_sandbox` (MCP-сервер `sh` записал маркер в
  workspace, запись в `$HOME` отклонена),
  `cordis_sidecar_runs_in_the_platform_sandbox` (плагин записал маркер
  `DENIED`, во внешний файл запись отклонена; sidecar стартовал под Seatbelt),
  `mcp_danger_full_access_prints_an_explicit_warning`,
  `plugin_manager_adds_lists_and_removes_mcp_servers`.
- `cargo test -p dshr-cordis -p dshr-acp -p dshr-mcp`: все зелёные (27 sidecar,
  12 manager, 17 client/lib, ACP protocol, MCP stdio/http/oauth).

## Linux (Lima VM)

- Гость: Ubuntu 24.04, `Linux 7.0.0-44-generic x86_64`, Landlock LSM включён;
  бинарь `dshr` собран из текущего дерева под `x86_64-unknown-linux-gnu`
  (`cargo zigbuild -p dshr-cli --bin dshr`), запущен из `/tmp/t9`.
- `dshr doctor --json`: `sandbox: landlock (network: allow|deny)`, `status: ok`.
- MCP: сервер `/bin/sh -c "echo ran > mcp-ran.txt; echo no > $HOME/t9-mcp-outside.txt; exit 1"`;
  маркер `ran` создан в workspace, `$HOME/t9-mcp-outside.txt` отсутствует.
  `MCP server unavailable: MCP protocol: server closed stdout` — сервер упал
  fail-closed, harness продолжил работу.
- Cordis: Node 24.21.0 установлен runtime-pack'ом (`dshr: installed node 24.21.0
  runtime pack at /tmp/t9/home/runtimes/node/24.21.0`); плагин попытался
  записать `/home/maksim.guest/t9-cordis-outside.txt` и маркер
  `cordis-marker.txt`; маркер содержит `DENIED`, внешний файл отсутствует,
  инструмент `cordis__probe__probe` зарегистрирован. Значит sidecar получил
  запись в workspace и `<home>/cordis`, но не вне них.

## Windows 11 (QEMU VM)

- Гость: Windows 11 Enterprise Evaluation 10.0.26100 x64, QEMU/TCG; бинарь
  `x86_64-pc-windows-gnu` release из текущего дерева, `--home C:\work\t9\home`.
- `dshr doctor --json`: `sandbox: appcontainer (network: deny-only; --network allow is rejected)`, `status: ok`.
- MCP: сервер `cmd /C "echo ran>mcp-ran.txt & echo no>\"C:\Users\dshr\t9-mcp-outside.txt\" & exit /b 1"`;
  маркер `ran` создан, `C:\Users\dshr\t9-mcp-outside.txt` отсутствует.
- `sandbox.network: allow` у MCP: сервер не запущен, маркер не создан; в stderr
  явные предупреждения `network access is not supported by the appcontainer
  backend` и `sandbox profile error: network access is not supported by the
  Windows AppContainer backend` (fail-closed).
- Cordis с политикой по умолчанию: sidecar не стартовал (предупреждение
  `cordis plugin skipped`, `MCP protocol: server closed stdout` / timeout),
  маркер не создан, внешний файл отсутствует — молчаливого запуска вне песочницы
  нет.
- Причина ограничения: в этой VM AppContainer запускал системные бинарники
  (`cmd /c ver`, `curl --version`, `hostname` — exit 0), но отказывал в
  исполнении пользовательских/скопированных `.exe`, включая `node.exe` (Node 22
  и 24) и копию `hostname.exe` в workspace: `Access is denied` или exit 66.
  Node runtime-pack в `<home>/runtimes` и `node` из PATH также не запускаются.
  Это остаточная граница Windows-бэкенда: Cordis-sidecar и MCP-серверы,
  требующие пользовательский исполняемый файл, не стартуют fail-closed с
  предупреждением; для них остаётся только явный
  `sandbox.mode: danger-full-access` (предупреждение печатается).

## t17 (18.12.2026): AppContainer и Node/Cordis

Причина отказа пользовательских `.exe` — не ACL на `node.exe`: AppContainer не
мог инициализировать USER32/GDI (`0xC0000142`), потому что процесс не имел
доступа к window station/desktop; кроме того, Node `realpathSync` делает lstat
каждого предка до `C:\`. Исправлено:

- `vendor/sandboxrs-windows`: на каждый запуск создаётся приватная пара
  window station + desktop (DACL: user, SYSTEM, Administrators и текущий
  AppContainer SID), передаётся через `STARTUPINFO.lpDesktop`, а хендлы
  держатся живыми на время жизни дочернего процесса (их закрытие до
  инициализации user32 возвращало `0xC0000142`).
- CLI helper: через `icacls` добавляет non-inheritable
  `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` на каталоги-предки granted roots
  (только metadata/traverse; фиксированный SID не накапливает ACE). Это
  исправляет `lstat 'C:\'`/`'C:\work\...'` в Node.
- Предупреждения MCP/plugin_cmd о «user-installed executables may be denied»
  удалены; `classify`/тесты MCP обновлены.

Проверено live на Windows 11 24H2 VM (GNU-сборка):

- до исправления: `user32test.exe` и `node.exe` под AppContainer завершались
  `-1073741502` (`0xC0000142`); после — `user32test.exe` OK, прямой запуск
  `node.exe --version` → `v24.21.0` (в т.ч. runtime-pack из
  `C:\work\t9\home\runtimes` с read-only grant); `cmd /c` для workspace
  Node также OK.
- реальный Cordis `plugin.mjs` с ручными эквивалентными ACE предков:
  `cordis-marker.txt` = `DENIED`, инструмент `cordis__probe__probe`
  зарегистрирован.
- helper с исправленным `icacls` добавляет `C:\` ACE `(S,RA)`
  (`icacls C:\ | findstr RESTRICTED`) — подтверждено на VM.
- **Незавершённая проверка:** полный интеграционный прогон Cordis с ACE,
  добавленными только helper (без ручных grant), не завершён из-за
  нестабильности SSH/VM (обрывы и таймауты); это остаётся проверить первым
  шагом после нормализации VM. Batch-шимы (`npx.cmd`, `cmd /c` вне workspace)
  отдельно не проверялись; при отказе — явный `danger-full-access`.

## Остаточные границы

- Чтение на macOS/Linux — весь диск (t10); на Windows AppContainer читает только
  выданные roots.
- `network: allow` на macOS/Linux не ограничивает сеть; на Windows AppContainer
  сеть deny-only.
- `workspace-write` разрешает запись в temp.
- MCP/Cordis — доверенный пользовательский код (OR-4); песочница ограничивает
  последствия, но не является границей для недоверенного кода.
- HTTP MCP — удалённый endpoint, локального процесса для изоляции нет.
- Windows: Node 24.21.0 и Cordis-sidecar работают в AppContainer после
  исправлений t17 (см. выше); полный интеграционный прогон Cordis с ACE от
  helper и batch-шимы (`npx.cmd`) требуют повторной проверки; граница —
  `danger-full-access` при отказе. Записано в `LIMITATIONS.md` §2.3,
  `SECURITY.md`, `MCP.md`, `PLUGINS.md`.

Русский | [English](read-scope-2026-12-17.en.md)

# Отчёт t10: read-scope для секретов

Дата: 17.12.2026. Пересматривает принятое 16.12.2026 «чтение всего диска»
(OR-5). Проверялось: `sandbox.read_scope: protected` (по умолчанию) закрывает
секретные пути/имена, сохраняя системные инструменты, кэши и workspace;
`unrestricted` — явный opt-out; политика применяется к bash/jobs, MCP, Cordis и
ACP MCP. Код: `crates/sandbox`, `crates/config`, `crates/cli/src/sandbox_exec`,
`crates/cli/src/{run,tui,serve,acp,schedule}_cmd.rs`, `crates/cli/src/mcp_setup.rs`,
`crates/cli/src/cordis_setup.rs`, `crates/cordis`, `crates/server`.

## Что добавлено

- `SandboxPolicy.read_scope` (`protected`/`unrestricted`),
  `denied_read_paths`, `denied_read_names`; `ReadPolicy` с встроенным набором
  секретов (`~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.azure`, `~/.kube`, `~/.docker`,
  `~/.config/gcloud`, `~/.config/gh`, `~/.netrc`, `~/.git-credentials`,
  `~/.npmrc`, `~/.pgpass`, `~/.local/share/keyrings`, `~/Library/Keychains`,
  `~/Library/Cookies`, `/etc/shadow`, `/etc/gshadow`, `/etc/sudoers`,
  `/etc/ssl/private`, ключи хоста `/etc/ssh/ssh_host_*_key`, имена `.env`,
  `.env.local`/`.env.production`/…, `credentials.json|yaml|yml|toml`,
  `secrets.*`, `id_rsa`/`id_dsa`/`id_ecdsa`/`id_ed25519`, `.ssh`, `.aws` и т.п.).
- Конфиг `sandbox.read_scope`, `sandbox.deny_read`, `sandbox.allow_read`,
  `sandbox.deny_names`; `SandboxConfig::build_policy`/`apply_to` используют его
  в CLI, MCP, Cordis, ACP и серверных per-session bash.
- macOS: Seatbelt сохраняет `(allow file-read*)` и добавляет явные
  `(deny file-read* (subpath …))` и `(deny file-read* (regex …))` по именам.
- Linux: Landlock allow-list системных корней, кэшей (`~/.cargo/registry`,
  `~/.rustup`, `~/.cache`, `~/.npm`, …), workspace/temp и выданных корней;
  каталоги с секретами разбиваются на `Whole`/`List`/`File` правила
  (`linux_read_rules`); права записи отделены от прав чтения.
- Windows: AppContainer allow-list + для секретов внутри выданных корней
  отключается наследование ACL и удаляются `Users`/`Authenticated Users`
  (владелец, Administrators, SYSTEM сохраняют доступ); после выхода процесса
  наследование возвращается. Причина: AppContainer-токен включает группы
  `Users`/`Authenticated Users`, поэтому deny-ACE для package SID сам по себе не
  закрывал `.env` в workspace (проверено live).
- Helper получил `--read-scope`, `--deny-read`, `--deny-name`; неизвестные
  значения fail-closed.

## macOS

- `cargo test -p dshr-sandbox --lib`: 19 passed, включая
  `protected_read_policy_denies_common_secret_names_and_home_secrets`,
  `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`,
  `seatbelt_protected_read_scope_denies_secrets` (`.env` в workspace закрыт,
  `main.rs` читается, `unrestricted` открывает `.env`) и
  `seatbelt_protected_read_scope_denies_extra_path_through_symlink` (deny
  сохраняется через symlink, `/etc/hosts` читается).
- `cargo test -p dshr-config --lib`: 40 passed; `cargo test -p dshr-cli`: 56
  passed, включая `config_read_scope_denies_and_allows_secrets` (конфиг
  `sandbox.read_scope` доходит до bash-tool: по умолчанию `DENIED`, с
  `unrestricted` — `READ`).

## Linux (Lima VM)

- Гость: Ubuntu 24.04, `Linux 7.0.0-44-generic x86_64`, Landlock LSM; бинарь из
  текущего дерева (`cargo zigbuild -p dshr-cli --bin dshr`), запуск из
  `/tmp/t10`.
- Helper `--read-scope protected` в `/tmp/t10/ws`: `.env`, `credentials.json`,
  `sub/.env` → `DENIED`; `ok.txt`, `sub/keep.txt`, `/etc/hosts` → прочитаны.
  `$HOME/.ssh/id_rsa` → `DENIED`; `$HOME/.cache/...` → `READ`.
- Helper `--read-scope unrestricted`: `.env` и `credentials.json` → `READ`.
- `cargo test -p dshr-cli --test cli landlock_protected_read_scope_denies_secrets_and_allows_workspace`
  (live на Linux-хосте) проверяет те же сценарии через `--readable outside` и
  `unrestricted`.

## Windows 11 (QEMU VM)

- Гость: Windows 11 Enterprise Evaluation 10.0.26100 x64; release-бинарь
  `x86_64-pc-windows-gnu` из текущего дерева, `C:\work\t10\ws`.
- `--read-scope protected`: `.env`, `credentials.json`, `sub\.env` → пустой
  вывод (`type` не прочитал), `ok.txt` → `ok`; `C:\Users\dshr\.ssh\id_rsa`
  остаётся недоступен (вне выданных корней).
- `--read-scope unrestricted` в том же workspace после protected: `.env` →
  прочитан (наследование ACL восстановлено после выхода helper).
- `cargo test -p dshr-cli --test windows_sandbox` содержит live-тест
  `appcontainer_protected_read_scope_denies_workspace_secrets` (ignored на
  не-Windows, запускается на Windows-хосте).
- Механика: `icacls <path> /inheritance:r` + `grant:r` для SID пользователя,
  `S-1-5-32-544` (Administrators), `S-1-5-18` (SYSTEM); после завершения
  процесса — `icacls <path> /inheritance:e`. Попутно подтверждено, что
  AppContainer-токен содержит `BUILTIN\Users`/`Authenticated Users` и поэтому
  одного deny-ACE для package SID недостаточно.

## Остаточные границы

- Linux: новые файлы, созданные после запуска в «разбитом» каталоге, не
  получают read-правило; тяжёлые каталоги `node_modules`/`target`/`.git`/`.venv`/
  `vendor` не сканируются и читаются целиком; кэши читаются целиком; `~/.config`
  не в allow-list (нужен `sandbox.allow_read`).
- Windows: `unrestricted` не открывает весь диск (AppContainer по-прежнему
  allow-list); секреты под другими именами не закрываются; при аварийном
  завершении helper ACL секрета может остаться без наследования (доступ у
  владельца/Administrators/SYSTEM сохраняется).
- Секреты с нестандартными именами, содержимое с недоверенным текстом и
  компрометация ключей остаются вне гарантий — для них VM/контейнер.

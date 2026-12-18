Русский | [English](official-bundles-2026-12-18.en.md)

# Официальные bundles DSH: переоценка совместимости (t13, 18.12.2026)

Источник каталога: `@deepseek-ai/dsh-official-bundles` **0.3.0-rc.1** (30 записей).
Проверка выполнена после закрытия t2 (UI-пакеты), t4/t16/t18 (официальный
shell, plugin-кадры/слоты), t5 (configEditor), t6 (projections/thread), t8
(pnpm-совместимый резолвер), t9 (песочница) и t12 (i18n).

## Итог

- **1 из 30 совместим и реально проверен**: `@deepseek-ai/dsh-experimental-badge-skill-bundle`
  → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`.
- **29 из 30 — `compatible: false`**, у каждой записи есть конкретная причина,
  список `missing` и владелец (`owner`): `dshr-host` (Cordis sidecar и
  host-сервисы), `dshr-runtime` (нативные/внешние runtime) или `dshr-desktop`
  (desktop-only frame-forwarding).
- **Ложных `compatible: true` нет**: тест каталога требует для совместимой записи
  непустую install-цель, а для несовместимой — `reason` + `missing` + `owner` и
  запрещает устаревшую причину «нужен client UI runtime (C-full)».
- Клиентский UI больше не является причиной несовместимости: официальный shell и
  plugin-кадры/слоты работают на `/` и в Desktop (t4/t16/t18). Причины
  переписаны на фактический остаток: host-сервисы/запись сессий/`connection`,
  bundle-patch-композиция, нативные рантаймы и desktop-only frame-forwarding.

## Живая проверка

1. `dshr --home <temp> plugin npm add @deepseek-ai/dsh-skill-badge@0.3.0-rc.1`
   установил 28 пакетов; `serve` поднял sidecar (`running: true`, без `error`).
2. MCP-вызов `__dshr_skills {action: "list"}` к sidecar вернул навык
   `dsh-badge` (провайдер `dsh-badge`, `modelInvocable: true`) — это smoke
   реального официального runtime-пакета, а не только API-ответ.
3. `@deepseek-ai/dsh-timeline@0.3.0-rc.1` устанавливается и с адаптерами
   хоста доходит до `apply`, но падает на `ctx.tools.guard`; даже после его
   добавления host half требует записи plugin-record/`sessions.flush` и
   `connection` RPC, которых у dshr нет (`sessionPersistence` read-only,
   `connection` явно не поддержан). Поэтому запись остаётся `compatible: false`.
4. Для остальных 28 записей проверены метаданные и entry-код пакетов
   закреплённой версии 0.3.0-rc.1 (npm tarballs): `dsh.bundle.patch`,
   `dsh.client.inject`, peer-зависимости и реальные `ctx.get`/`ctx.inject`.
   Блокеры сведены к host-сервисам, ниже.

Сетевой реестр иногда пропускает optional-зависимости (наблюдалось для
`@deepseek-ai/dsh-scope`); после установки полного набора пакетов smoke
повторён успешно. Это свойство нестабильной сети стенда, не совместимости.

## Адаптеры хоста, добавленные для честной переоценки

`crates/cordis/src/bootstrap.mjs`:

- при наличии установленного `@deepseek-ai/dsh-*` пакета предпочитается его
  настоящий экспорт, а компактные shim'ы остаются fallback для хостовых
  пакетов, которые sidecar не устанавливает;
- `dsh-brand` shim экспортирует `brandNumber` (нужен `dsh-session` 0.3.0-rc.1);
- `@deepseek-ai/cordis` `Service` сопоставлен с одиночным контекстом sidecar
  (`ctx.provide`/`ctx.reflect.provide`), чтобы реальные host-packages
  импортировались без полного Cordis-приложения;
- `loader.entries()` возвращает read-only список (конфликт-проверки плагинов).

Проверки адаптеров: `cargo test -p dshr-cordis` (31 passed),
`python3 scripts/conformance.py` (11/11), полный набор `dshr-server`/`dshr-cli`
и `plugin-smoke` (177/177) ниже. Эти адаптеры не делают несовместимые bundles
установимыми: они лишь позволяют точно дойти до настоящего блокера.

## Все 30 записей

| Package | Kind | Status | Owner | Missing |
|---|---|---|---|---|
| `@deepseek-ai/dsh-cua-bundle` | optional | incompatible | dshr-runtime | native-computer-use, app-cast, frame-forwarding |
| `@deepseek-ai/dsh-cua-mcp` | optional | incompatible | dshr-runtime | native-computer-use, app-boot-profile |
| `@deepseek-ai/dsh-timeline` | optional | incompatible | dshr-host | session-write, tools-guard, connection |
| `@deepseek-ai/dsh-office-frame-forwarding-bundle` | optional | incompatible | dshr-desktop | frame-forwarding, shared-texture, office-kit, desktop-only |
| `@deepseek-ai/dsh-experimental-session-search` | optional | incompatible | dshr-host | session-query-backend, session-write, bundle-patch |
| `@deepseek-ai/dsh-experimental-ralph-bundle` | optional | incompatible | dshr-host | bundle-patch, workflow-ptc, ptc-runtime |
| `@deepseek-ai/dsh-experimental-terminal-bundle` | optional | incompatible | dshr-host | bundle-patch, terminals, terminal-controller, subprocess |
| `@deepseek-ai/dsh-experimental-badge-skill-bundle` | optional | **compatible** | — | — |
| `@deepseek-ai/dsh-experimental-session-titles-bundle` | optional | incompatible | dshr-host | session-title, session-title-llm |
| `@deepseek-ai/dsh-experimental-voice-input-bundle` | optional | incompatible | dshr-host | speech-to-text, speech-providers, subprocess |
| `@deepseek-ai/dsh-read-aloud-bundle` | optional | incompatible | dshr-host | text-to-speech, speech-providers |
| `@deepseek-ai/dsh-experimental-cot-translation-bundle` | optional | incompatible | dshr-host | credentials, session-write, launch-environment, connection |
| `@deepseek-ai/dsh-experimental-auto-review` | optional | incompatible | dshr-host | permission-presets, approval-integration |
| `@deepseek-ai/dsh-experimental-inspector-profile` | optional | incompatible | dshr-host | bundle-patch, inspector, cmdline-args, connection |
| `@deepseek-ai/dsh-experimental-liveshare` | optional | incompatible | dshr-host | remote-access, remote-session, typert, client-modules |
| `@deepseek-ai/dsh-experimental-plugin-market-bundle` | optional | incompatible | dshr-host | bundle-patch, plugin-market-host-packages, subprocess, connection |
| `@deepseek-ai/dsh-experimental-tool-worktree` | optional | incompatible | dshr-host | worktrees, worktree-host-packages |
| `@deepseek-ai/dsh-experimental-forge-bundle` | optional | incompatible | dshr-host | bundle-patch, forge, worktrees, subprocess, remote-access |
| `@deepseek-ai/dsh-session-auto-resume` | optional | incompatible | dshr-host | remote-access, storage-domain, session-controller, bundle-patch |
| `@deepseek-ai/dsh-client-ui-connectors` | optional | incompatible | dshr-host | mcp-accounts, mcp-manager, credentials |
| `@deepseek-ai/dsh-client-ui-exec-host` | optional | incompatible | dshr-host | exec-host, subprocess, remote-access, bundle-patch |
| `@deepseek-ai/dsh-subagent-claude-code` | on-demand | incompatible | dshr-runtime | bundle-patch, subagent-runtime, claude-agent-sdk |
| `@deepseek-ai/dsh-subagent-codex` | on-demand | incompatible | dshr-runtime | bundle-patch, subagent-runtime, codex-app-server |
| `@deepseek-ai/dsh-feishu` | connector | incompatible | dshr-host | cli-accounts, subprocess, upstream-skills, feishu-cli |
| `@deepseek-ai/dsh-wecom` | connector | incompatible | dshr-host | cli-accounts, upstream-skills, wecom-cli |
| `@deepseek-ai/dsh-dingtalk` | connector | incompatible | dshr-host | cli-accounts, subprocess, upstream-skills, dingtalk-cli |
| `@deepseek-ai/dsh-tencent-meeting` | connector | incompatible | dshr-host | cli-accounts, upstream-skills, tencent-meeting-cli |
| `@deepseek-ai/dsh-notion` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |
| `@deepseek-ai/dsh-tencent-docs` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |
| `@deepseek-ai/dsh-linear` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |

Полные причины — в `crates/server/src/official_bundles.json`; API
`GET /v1/plugins/official` отдаёт `verified`, `verified_against`, `owner`,
`missing`, `reason` и `installable` только при непустой install-цели.

## Проверки

- `cargo test -p dshr-server --test official_bundles` (инварианты всех 30 записей,
  refused-install с причиной и владельцем).
- `cargo test -p dshr-server` (unit + integration).
- `cargo test -p dshr-cordis`; `python3 scripts/conformance.py`.
- `python3 scripts/plugin-smoke.py --binary target/debug/dshr`;
  `cargo test -p dshr-server --test plugins_live`.
- `cargo test -p dshr-i18n`; `cargo test --manifest-path crates/web/Cargo.toml`;
  `python3 scripts/check-doc-pairs.py`.

## Остаточный риск

Каталог статичен и привязан к 0.3.0-rc.1; новая версия официального набора
требует повторной переоценки. Единственная совместимая запись проверена
живьём; остальные не устанавливаются намеренно и отклоняются на всех трёх
путях (`official/install`, generic install, market). Владельцы в каталоге —
компоненты dshr, а не внешние аккаунты: для коннекторов дополнительно нужен
авторизованный внешний CLI/аккаунт, что также отражено в `missing`/`reason`.

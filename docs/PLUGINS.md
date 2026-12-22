Русский | [English](PLUGINS.en.md)

> **Актуализация 21.12.2026 (t10 INT):** вендор-инвентарь обновлён до 0.3.0-rc.4
> (74 reference-пакета; 38 вендоренных `ui-*` 0.3.0-rc.4; cordis 4.2.1; решения:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). Числовые сведения о 67 пакетах / 0.2.3-alpha.4 ниже
> относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`
> и [отчёт t10](plans/2026-12-20-parity-integration.md).

# Плагины: WASM и sidecar

## WASM

Поддерживаются два ABI: legacy core-модуль на wasmi (`dshr.wasm.v1`, JSON через
упакованный `ptr<<32|len`) и компонент на wasmtime (`dshr:plugin@1.0.0`, WIT,
строки через canonical ABI). Хост определяет тип по бинарю автоматически; подпись
и sha256 проверяются для обоих одинаково.

Плагин — `.wasm` + YAML-манифест в `~/.dshr/plugins` или `<cwd>/.dshr/plugins`.

```yaml
name: echo
description: Echo plugin
wasm: echo.wasm
# optional: sha256: <hex SHA-256>
# optional signature block, written by `dshr plugin sign`:
# signature: <hex Ed25519 signature>
# signer: <hex Ed25519 public key>
```

### Component model (WIT)

```wit
package dshr:plugin@1.0.0;
world plugin {
    export list-tools: func() -> string;
    export call-tool: func(name: string, arguments: string) -> string;
}
```

`list-tools` возвращает JSON `{"tools":[...]}`; `call-tool` получает имя инструмента и
JSON-аргументы, возвращает JSON `{"content":"...","isError":false}`. Компонент
запускается на wasmtime с пустым WASI-контекстом (без preopens, args, env и сети),
fuel 10M и лимитом памяти 64 MiB. Готовый пример — `crates/wasm/tests/guest`,
фикстура — `crates/wasm/tests/fixtures/wit_plugin.wasm`; сборка:
`cd crates/wasm/tests/guest && cargo component build --release`.

### Legacy core ABI

ABI `dshr.wasm.v1`:

| Экспорт | Сигнатура | Назначение |
|---|---|---|
| `memory` | — | память гостя |
| `list_tools` | `() -> i64` | JSON `{"tools":[{name,description,inputSchema}]}` |
| `call_tool` | `(i32, i32) -> i64` | JSON `{"content":"...","isError":false}` |
| `alloc` | `(i32) -> i32` | опционально; получить буфер под JSON-запрос |

Результат упакован как `ptr << 32 | len`; host читает UTF-8 из `memory`.

Свойства:
- нет host-импортов, WASI и сети — только вычисления;
- опциональная проверка `sha256` манифеста;
- опциональная Ed25519-подпись (`sha256` не заменяет авторизацию: подпись привязывает содержимое и имя плагина к доверенному ключу);
- fuel-лимит 10M инструкций, memory cap 64 MiB;
- инструменты получают имена `wasm__<plugin>__<tool>`;
- модуль инстанцируется на каждый вызов (изоляция, но без кэша состояния).

## Подпись WASM-плагинов

Подпись покрывает сообщение `dshr.wasm.v1\n<name>\n<sha256 wasm>`: переименование
плагина или подмена `.wasm` ломает проверку. Доверие задаётся только конфигом, не
манифестом:

```yaml
plugins:
  trusted_keys:
    - <hex Ed25519 public key>
```

```sh
dshr plugin keygen --out ~/.dshr/plugins.key   # печатает публичный ключ
dshr plugin sign ~/.dshr/plugins/echo.yaml --key ~/.dshr/plugins.key
dshr plugin verify ~/.dshr/plugins/echo.yaml   # берёт `signer` из манифеста
dshr plugin verify ~/.dshr/plugins/echo.yaml --key <hex public key>
```

Поведение загрузчика (fail-closed): непустой `trusted_keys` требует подпись у каждого
плагина; неподписанный плагин, подпись от недоверенного ключа или подпись при пустом
списке ключей отклоняются. Приватный ключ — 32-байтная hex-строка, `keygen` пишет
файл с правами `0600` на Unix.

**Модель угроз подписи (AB-5).** Подпись покрывает имя и sha256 wasm и
проверяется по `trusted_keys` из конфига, поэтому подмена `.wasm`, переименование
или подмена манифеста без приватного ключа отклоняются; тесты
`rejects_unsigned_plugin_when_signature_is_required`,
`rejects_signature_from_untrusted_key`,
`rejects_signature_without_trusted_keys` зелёные. Границы: отзыва ключей, срока
действия и прозрачного журнала (CT) нет — скомпрометированный ключ остаётся
доверенным, пока его не удалят из конфига; `sha256` без подписи не является
авторизацией. Критерий появления отзыва/журнала — отдельное решение владельца
(см. `docs/TECH-DEBT.md`).

## WASM hot reload

`WasmManager` следит за `<home>/plugins` и `.dshr/plugins` (fingerprint
манифестов/`.wasm`), перерегистрирует `wasm__*` инструменты при изменении;
`POST /v1/plugins/reload` синхронизирует WASM и Cordis, `wasm_tools` в ответе.

## Cordis grants

`plugins.cordis[].grants.read/write` расширяют доступ `ctx.fs` за пределы
workspace (пути относительно корня); `ctx.exec`/`ctx.net` остаются выключены.

## Cordis audit

Каждый вызов `cordis__<plugin>__<tool>` дописывает строку в
`<home>/cordis/audit.jsonl` (time, plugin, tool, ok, error).

## Cordis / npm (sidecar)

JS-плагины исполняются отдельным процессом `node` в платформенной песочнице
(Seatbelt/Landlock/AppContainer) по умолчанию: policy `workspace-write`,
`network: allow` на macOS/Linux и `deny` на Windows. В `ctx.tool(...)` bootstrap —
публикатор MCP-сервера, поэтому инструменты идут через существующий конвейер.
При наличии пакета `cordis` рядом с плагином создаётся настоящий `Context` и
вызывается `ctx.plugin(plugin)`, иначе вызывается `plugin.apply(ctx)` напрямую.

Политика sidecar задаётся в `plugins.cordis[].sandbox` (те же значения, что у
MCP, см. [MCP.md](MCP.md#песочница)):

```yaml
plugins:
  cordis:
    - name: demo
      entry: plugins/demo.mjs
      grants:
        read: [shared]
        write: [out]
      sandbox:
        mode: workspace-write   # read-only | workspace-write | danger-full-access
        network: allow          # по умолчанию allow на macOS/Linux, deny на Windows
```

Песочница sidecar по умолчанию делает записываемыми workspace, temp,
`<home>/cordis` (bootstrap, `config-forms`, `settings.json`, `compat/`) и
каталоги из `grants.write`; на Windows дополнительно выдаётся read-only доступ к
`<home>/runtimes`, каталогу `node` и каталогу пакета плагина. `grants.read`
расширяет чтение на Windows. `sandbox.mode: danger-full-access` — явный opt-out
с предупреждением; при недоступном backend sidecar не запускается fail-closed
(плагин пропускается с предупреждением). Native addons по-прежнему запрещены
отдельным флагом `--no-addons`.

На Windows AppContainer не умеет выдавать сеть, поэтому `network: allow`
отклоняется fail-closed, а default `deny` оставляет sidecar без loopback
host-bridge и HTTP-маршрутов плагинов (инструменты работают; плагинам, которым
нужны `sessions`/`webServer`), нужен явный opt-out. На macOS/Linux действует
read-scope t10 (`sandbox.read_scope`, `protected` по умолчанию: секреты
закрыты, система/кэши/workspace читаются; `unrestricted` — явный opt-out);
сеть при `allow` не ограничивается. Это остаточные
границы, а не отказ изоляции файлов записи. На проверенной Windows 11 24H2 VM
t17 исправил запуск пользовательского `node.exe` (Node 24.21.0, включая
runtime-pack): helper создаёт приватный window station/desktop для user32/GDI и
добавляет `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` на каталоги-предки.
Реальный Cordis `plugin.mjs` стартует с default-политикой при этих ACE
(проверено с эквивалентными ACE; полный интеграционный прогон с ACE от helper
не завершён из-за нестабильности VM). Batch-шимы (`npx.cmd`) отдельно не
проверены; при отказе — явный `sandbox.mode: danger-full-access`. Отчёт —
[reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.md).

```yaml
plugins:
  cordis:
    - name: demo
      entry: plugins/demo.mjs   # файл или каталог пакета, относительно workspace
      env: {}
```

```js
export default {
  apply(ctx) {
    ctx.tool({
      name: "echo",
      description: "Echo",
      inputSchema: { type: "object", properties: { text: { type: "string" } } },
      handler: (args) => `echo:${args.text}`,
    });
  },
};
```

Инструменты получают имена `cordis__<plugin>__<tool>`. Capability-шина:
`ctx.fs` ограничен workspace-корнем, `ctx.exec` и `ctx.net` бросают ошибку;
наследования env нет, переменные задаются явно. `DSHR_NODE` переопределяет бинарь
node, `DSHR_CORDIS_ROOT` — корень (ставится автоматически). Если `DSHR_NODE` не
задан, sidecar берёт `node` из установленного runtime pack (см. ниже), иначе из
PATH. Кэша грантов нет: каждый запуск sidecar получает гранты заново из конфига.

## npm-резолвер и content-addressed store

`dshr plugin npm add <spec>` устанавливает пакет собственным резолвером из крейта
`dshr-npm`, не вызывая `npm`: registry-пакеты, npm-алиасы, локальные
`file:`/`link:`/`portal:`/пути (каталог или `.tgz`) и git-спеки, включая
транзитивные git-зависимости. Legacy `npm` fallback остаётся только для спек,
которые резолвер не выражает: удалённый `http(s)://…tgz` и root `workspace:`.

- **Реестр**: packument-запросы к `DSHR_NPM_REGISTRY` (по умолчанию
  `https://registry.npmjs.org`) с `Accept: application/vnd.npm.install-v1+json`,
  кэш в `<home>/npm/registry`; при недоступной сети используется кэш.
- **Спеки**: `name`, `name@range`, `@scope/name@range`, dist-теги (`latest`,
  `beta`), npm-алиасы `alias@npm:target@range` (и `"alias": "npm:target@range"`
  в зависимостях: каталог остаётся `node_modules/alias`, packument и tarball
  берутся у `target`), `workspace:*`/`workspace:^`/`workspace:range`,
  `file:`/`link:`/`portal:` и локальный путь (каталог или `.tgz`) как на
  верхнем уровне, так и в зависимостях локального пакета (путь разрешается
  относительно него), git-спеки (`git+https://`, `git+ssh://`, `git+file://`,
  `git@host:path`, `github:`/`gitlab:`/`bitbucket:`, `https://…repo.git`) с
  `#<branch|tag|commit>`, `#semver:<range>` и подкаталогом `&path:/…` или
  `::path:…`; npm-формы диапазонов — пробелы (`>= 2.1.2 < 3.0.0`), дефисные
  диапазоны (`1.2.3 - 2.0.0`) и объединения (`^1 || ^3`).
- **Workspace**: внутри локального монорепозитория (`pnpm-workspace.yaml` или
  `package.json#workspaces`) `workspace:*`/`workspace:^`/`workspace:~` и
  `workspace:<range>` разрешаются в соседний workspace-пакет (версия
  проверяется по диапазону); без workspace (published registry-пакет)
  спецификация, как и раньше, переписывается в registry `latest`/диапазон с
  WARN.
- **Git**: для git-спеки нужен системный `git`; выполняется shallow fetch
  `--depth 1 --no-tags`, checkout по коммиту кладётся в
  `<home>/npm/git/<url-hash>/commits/<commit>/` без `.git`, ветка/тег
  фиксируется в `refs/`-записи кэша, `#semver:<range>` выбирает максимальный
  подходящий тег. Подмодули не подтягиваются. Окружение `GIT_*` очищается
  (кроме `GIT_SSH`/`GIT_SSH_COMMAND`), запросы паролей/askpass отключены,
  хуки/fsmonitor/submodule/gc отключены, протоколы ограничены `https:ssh`
  (`file` для `git+file`), редиректы HTTP запрещены; URL с credentials,
  `http://`/`git://` и ssh без пользователя отклоняются.
- **Граф**: транзитивные `dependencies`; совместимая версия переиспользуется
  (hoisting в `node_modules`), конфликтующая вкладывается в
  `node_modules/<dependent>/node_modules`; git- и локальные пакеты — обычные
  узлы графа, их зависимости резолвятся рекурсивно (транзитивная
  git-зависимость registry-пакета скачивается через git); `optionalDependencies`
  — best-effort при `include_optional`, `devDependencies` игнорируются.
- **Store**: тарболы проверяются по `dist.integrity` (SRI sha512, fallback
  sha1) и распаковываются один раз в `<home>/npm/cas/<digest>/`; tar-архив
  кэшируется в `<home>/npm/cache/tarballs`; локальный `.tgz` кладётся в CAS по
  sha512 своих байтов. Распаковка отклоняет абсолютные пути, `..`, ссылки за
  пределы пакета и спецфайлы, потолок — 512 МиБ.
- **Материализация**: пакеты не симлинкуются, а раскладываются жёсткими
  ссылками (fallback — копия). Node разрешает симлинк в реальный путь, поэтому
  симлинк в store ломал импорты зависимостей изнутри пакета — та же проблема,
  которую pnpm решает отдельными `node_modules` в store. У локальных и
  git-пакетов их собственные `node_modules`/`.git` не копируются, а ссылки
  внутри пакета проверяются на выход за его пределы.
- **Lock**: `<install dir>/dshr-npm-lock.json` (`lockfileVersion`, `roots`,
  точные версии, integrity, пути, зависимости, `optionalDependencies`,
  `peerDependencies` и `source` — registry/git/local). Повторная установка
  берёт совместимые с диапазоном версии из lock, git-коммит из lock; dist-тег
  online резолвится заново (lock для тега используется только в `--offline`).
  Lock + CAS + git-кэш позволяют повторить установку offline без кэша
  metadata. `package.json` обёртки хранит исходную спеку (например, ветку git),
  а разрешённый commit — в lock; `dshr plugin npm update` пере-резолвит
  зависимости из `package.json` (ветка git запрашивается заново) и переписывает
  lock.
- **Lifecycle/build policy**: все пути установки по умолчанию передают
  `npm_config_ignore_scripts=1`; собственный резолвер скрипты при установке не
  запускает. После установки dshr сканирует пакеты с `preinstall`/`install`/
  `postinstall`: нерешённые пакеты попадают в
  `<home>/cordis/build-policy.json` (`allowBuilds`: `true`/`false`/строка
  «set this to true or false»). Запускаются только явно одобренные:
  `dshr plugin npm add … --approved-build NAME` (повторяемый), заранее
  `dshr plugin npm approve-builds NAME` (после `pending-builds`), либо
  одноразовый глобальный `--allow-lifecycle-scripts`. Одобренные скрипты
  выполняются напрямую с npm-подобным окружением и `node_modules/.bin` в
  `PATH`; denied не выполняются никогда; `dshr plugin npm pending-builds
  [--json]` печатает ожидающие пакеты. `POST /v1/plugins/install` и
  market-install возвращают `pendingBuilds`/`approvedBuilds`, а
  `pluginManager.installBundle(spec, {approvedBuilds})` пробрасывает их (старый
  `allowBuilds`-массив принимается как алиас).
- **Нативные `.node`/N-API аддоны**: sidecar запускает Node с `--no-addons` по
  умолчанию (загрузка даёт `ERR_DLOPEN_DISABLED`). Явный opt-in:
  `dshr plugin npm add --allow-native-addons` (пишет
  `plugins.cordis[].allow_native_addons: true`), либо вручную поле конфига
  `allow_native_addons: true`, либо `DSHR_ALLOW_NATIVE_ADDONS=1` в env плагина/
  процессе. При установке `.node`-файлы обнаруживаются и печатается
  предупреждение о риске; включённый opt-in тоже логирует предупреждение.
- **Оффлайн и лимиты**: `dshr plugin npm add --offline` читает только
  закэшированные packument, store, git-кэш и локальные файлы; отсутствующий
  tarball или git-checkout даёт явную ошибку, сеть не используется
  (legacy-путь получает `npm_config_offline=true`); лимиты графа — 1500
  пакетов, глубина 64, tarball 512 МиБ; CAS/integrity/lock сохранены.
- **Fallback**: только `http(s)://…tgz` и root `workspace:` уходят в legacy
  `npm install` (`DSHR_NPM`, с `npm_config_ignore_scripts=1`); ошибка
  отсутствия инструмента понятная. Имя пакета для config/entry берётся из
  фактически установленного `package.json`; `--name` задаёт имя конфига, а для
  legacy-спек дополнительно нужно имя, которое не выводится из спеки.

Остаточные допустимые отличия: `peerDependencies` ставятся best-effort (как
optional, конфликт с уже hoisted копией пропускается); `workspace:`/`link:`/
`file:` в опубликованных registry-зависимостях переписываются в registry,
поэтому возможна версия не из монорепозитория; git-подмодули не скачиваются;
вместо `pnpm-lock.yaml` используется собственный `dshr-npm-lock.json`, а
`allowBuilds` хранится в JSON `<home>/cordis/build-policy.json`, а не в pnpm
YAML; `link:`/`portal:` и workspace-пакеты материализуются hard-link копией, а
не симлинком; `devDependencies` не устанавливаются.

### Host-пакеты `@deepseek-ai/dsh-*`

Sidecar ставит Node resolve hook: если host-пакет `@deepseek-ai/dsh-*`
установлен вместе с плагином, используется его настоящий экспорт; встроенные
шимы остаются fallback для хостовых пакетов, которые sidecar не устанавливает:

- `@deepseek-ai/dsh-tools` — `defineTool` (нормализует `parameters` в
  JSON Schema), `projectToolSchema`, `ToolArgsError`,
  `ToolContextUnavailableError`, `TOOL_ABORTED_BEFORE_DISPATCH`;
- `@deepseek-ai/dsh-llm` — `createUserMessage`, `createAssistantMessage`,
  `createSystemMessage`, `createDeveloperMessage`,
  `createToolResultMessage`, `createMessage`;
- `@deepseek-ai/dsh-error` — `HarnessError`;
- `@deepseek-ai/dsh-brand` — `brandString`, `brandNumber` (нужен `dsh-session` 0.3.0-rc.1);
- `@deepseek-ai/dsh-skill` — `BUNDLED_SKILL_RANK`, `isSkillName`, `isModelInvocable`, `isUserInvocable`, `escapeText`, `renderSkillContent` (используется официальным `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`).
- `@deepseek-ai/cordis` — `Service`/`Context`: `Service` регистрирует себя в
  одиночном контексте sidecar (`ctx.provide`/`ctx.reflect.provide`), чтобы
  реальные host-packages импортировались без полного Cordis-приложения;
  `loader.entries()` возвращает read-only список для конфликт-проверок.

Остальные `@deepseek-ai/dsh-*` не шимятся: если пакет не установлен как
peer/зависимость плагина, импорт даёт явную ошибку резолва (лучше честный отказ,
чем неверный экспорт), а официальные бандлы с заведомо неподдержанными host-
пакетами помечены `compatible: false` в каталоге официальных записей и не
устанавливаются. Инвентаризация reference 0.3.0-rc.1: шимятся перечисленные
выше пакеты; клиентские `@deepseek-ai/dsh-client-*` и `dsh-client-ui-*` относятся
к клиентскому рантайму и в host-half не подменяются; `dsh-mcp-*`/`dsh-host-*`/
`dsh-api-*`/`dsh-typert-*` требуют host-сервисов, которых в sidecar нет;
`dsh-plugin-manager`/`dsh-settings`/`dsh-config-editor`/`dsh-official-bundles`/
`dsh-app-boot` принадлежат композиции и управлению dshr, а не плагину. Спеки
Спеки `file:`/`git+` ставит собственный резолвер (git-спеки — через системный `git`).

## Runtime pack (Node для sidecar)

Чтобы sidecar не зависел от системного Node, dshr ставит «runtime pack» —
распакованный движок с закреплённым sha256:

```sh
dshr runtime install node@22.11.0 \
  --from https://nodejs.org/dist/v22.11.0/node-v22.11.0-darwin-arm64.tar.gz \
  --sha256 <hex из SHASUMS256.txt>
dshr runtime list [--json]
dshr runtime use node@22.11.0
dshr runtime remove node@22.11.0
```

Раскладка: `<home>/runtimes/<engine>/<version>/` плюс `receipt.json`; активная
версия — файл `<engine>/current`. Порядок выбора бинаря: `DSHR_NODE` → активный
pack `node` → `node` из PATH. Если не нашлось ничего, предупреждение sidecar
содержит подсказку про `dshr runtime install`.

Установка fail-closed: `--sha256` обязателен; опциональная Ed25519-подпись
(`--signature <hex> --public-key <hex>`) проверяется над байтами архива до
распаковки; распаковка отклоняет абсолютные пути, `..`, симлинки, выходящие за
пределы пака, и специальные файлы, ограничивает распакованный объём 2 ГиБ и
выполняется атомарно (staging-каталог + rename), поэтому упавшая установка не
оставляет половинчатый пак. `--from` принимает локальный `.tar.gz`/`.zip`
(офлайн; контейнер определяется по байтам архива) или `https://` (скачанное
кэшируется в `<home>/cache/runtime`). Первая установленная версия становится
активной; повторная установка той же версии требует `--force`.

Windows-дистрибутивы Node поставляются `.zip` (с раунда 221 пак поддерживает и
этот контейнер: пин `node@24.21.0` описан для `windows-x64`/`windows-arm64`, а
`node.exe` лежит в корне пака); симлинки внутри пака поддерживаются на Unix —
на Windows они отклоняются.

## Node-runtime pack

Cordis-sidecar больше не требует системного `node`: если `DSHR_NODE` не задан и
пак не установлен, `ensure_node` один раз скачивает запиненный Node **24.21.0**
(macOS/Linux/Windows, arm64/x64; для Windows — `.zip` с `node.exe` в корне) с
`nodejs.org` и проверяет sha256 из `runtime.rs` (`bed7eea…`, `1462cb3…`,
`724282c…`, `6e1db87…`, плюс `win-x64`/`win-arm64`), затем распаковывает его в
`<home>/runtimes/node/24.21.0` и делает активным. Признак в логе:
`dshr: installed node 24.21.0 runtime pack at …`. Отключить авто-скачивание:
`DSHR_RUNTIME_AUTO=0`; при отсутствии `curl`, сетевой ошибке или ошибке
скачивания sidecar предупреждает и откатывается на `node` из PATH. Без Node и
без сети sidecar не стартует и предлагает `dshr runtime install`.

## Совместимость с host-плагинами DSH

Реальные плагины DSH импортируют host-пакеты (`@deepseek-ai/dsh-tools`,
`@deepseek-ai/cordis`) и рассчитывают на референсную поверхность `ctx`. С раунда
119 sidecar это покрывает:

- **Пакеты**: `dshr plugin npm add` ставит и `peerDependencies` (host-пакеты),
  поэтому импорты вида `import { defineTool } from '@deepseek-ai/dsh-tools'`
  разрешаются из дерева плагина. Peer'ы — хостовые синглтоны: ставятся на
  верхнем уровне, конфликтующая копия пропускается с предупреждением, а
  недоступный peer не валит установку (сторонние плагины часто пинят peer к
  неопубликованной версии хоста). От циклов peer'ов защищают лимиты графа
  (1500 пакетов, глубина 64) с внятной ошибкой вместо зависания.
- **Поверхность `ctx`**: `effect` (диспозеры), `on`/`emit` (события плагина),
  `provide` + `get` (сервисы), `tools.register`/`tools.list`, `systemPrompt.section`,
  `sandbox.confine`, `config` и разрешение **именованного** `export const Config`
  (значения по умолчанию из схемы) — `apply(ctx, config)` получает конфиг, как в
  Cordis. С раунда 121 сервис `agents` — **мост к дереву агентов хоста**:
  сервер публикует `/v1/internal/agents` (`LiveAgent`: id, session, parent, root,
  depth, title, model, started_at, монотонная revision), sidecar опрашивает его
  раз в 2 с и отдаёт плагинам `list()`, `roots()`, `get(id)`,
  `isOwnedBy(id, owner)`, `rootOf()`, `resolveName()`, `getProvider()`, а также
  события `agent/created`/`agent/disposed` на дельте. Метаданные только: ни
  промптов, ни вывода модели через мост не идёт. Сервис `commands` (раунды
  121–123) — реестр плагинных слэш-команд (`register`/`list`/`get`/`run`);
  каждая команда публикуется агенту как инструмент `cmd__<plugin>__<name>`,
  доступна по HTTP (`GET /v1/commands`, `POST /v1/commands/{name}`) и в TUI как
  `/name args` (с `/help` по списку команд). Сервис
  `settings` (раунд 122) — реестр пространств имён с послойным разрешением
  (умолчания схемы → композиционный `base` → пользовательский слой), персистом
  в `<home>/cordis/settings.json` и API `register`/`describe`/`get`/`update`/
  `replace`/`mutate` плюс `watch` у scope; `configure({auto})` фиксирует политику авто-страницы (`autoGenerate` в
  `describe()`, раунд 224), а с раунда 239 дескриптор доезжает до Web Settings:
  control-tool `__dshr_settings` и `/v1/plugin-settings` рисуют сгенерированную
  страницу — поля по schema, secret-поля write-only, запись с revision-fence.
  С раунда 242 (C5.6d) legacy-документ `<home>/cordis/settings.yaml` импортируется
  один раз перед стартом sidecar: JSON всегда выигрывает, источник переименовывается
  в `settings.yaml.imported`, битый YAML логируется и не блокирует плагины. С раунда 120
  добавлен сервис `subagents`
  (`list`/`getProvider`/`registerProvider` + события `subagent/provider-*`):
  это реестр провайдеров, а не рантайм — дерево агентов живёт в хосте, поэтому
  `start`/`startActivation` намеренно отсутствуют, и плагины деградируют по
  своим duck-type проверкам. Config-формы создаются лениво (никогда не
  `undefined`), потому что плагины читают `.writable` без проверки на `null`.
- **Форма инструментов**: `addTool` принимает и dshr-форму
  (`inputSchema`/`handler`), и хостовую (`parameters`/`execute` от `defineTool`).

Матрица по всем 11 плагинам набора — [CONFORMANCE.md](CONFORMANCE.md) (снята `scripts/conformance.py`). Проверено на реальном плагине: `dsh-remote@1.2.0` (59 пакетов после peer'ов)
загружается и регистрирует 21 инструмент `rw_*`; вызов `rw_info` через MCP
возвращает его настоящий текст («No host + workspace configured — call
rw_connect…»). `dsh-mnemon@0.5.46` активируется, публикует собственные слоты и
сверяет shadow-регистрации через `ctx.slots.subscribe`/`getVersion` — сервис
`subagents` и `configForms` в шиме есть, такой деградации больше нет.

## Индексы плагин-маркета (формат DSH 1)

DSH не поставляет собственный индекс-источник: маркетплейс — это JSON-файл формата 1 по https/http URL или в git-репозитории, который пользователь добавляет сам. Dark Harness читает такие же индексы:

- в веб-UI/десктопе: **Plugins → Market** — добавить/удалить URL источника, искать по индексу (имя, автор, ключевые слова, title/description), фильтровать по объявленным категориям и меткам, сортировать (порядок индекса, релевантность, дата публикации, объявленные `sortKeys` и направление), листать страницы (`limit`/`offset`, 10/20/50/100), выбирать версию из списка (версия с несовпадающим `engines.dsh` помечена предупреждением и не блокируется; заблокирована может быть только версия с известными отсутствующими host-capabilities — для неё в подтверждении есть явная кнопка «Установить всё равно») и устанавливать её только после preview и явного подтверждения; загрузка и ошибки показываются в самом разделе, а http-источник выделяется предупреждением и не добавляется, пока `allow_insecure_market_indexes` выключен;
- в `config.yaml`: `plugins: { market_indexes: ["https://cdn.dsh.so/market/index.json"], allow_insecure_market_indexes: false }` (user-слой; поддерживаются `https://`, `git+https://`, `git+ssh://` и локальный `git+file://`); по умолчанию `dshr` подключает публичный DSH.SO-индекс `https://cdn.dsh.so/market/index.json` (сторонний install-verified/security-audited каталог; DSH сам индекс не поставляет); `market_indexes: []` убирает источник, можно заменить своим;
- API: `GET/PUT /v1/plugins/market/indexes`, `GET /v1/plugins/market/index?url=…&q=…&category=…&label=…&limit=…&offset=…&refresh=1` (также `text`, `labels`, `sort`, `direction`), `POST /v1/plugins/market/preview {url, name, version}`, `POST /v1/plugins/market/install {url, name, version, confirm: true, force?: true, allow_lifecycle_scripts?}`.

Скриншоты раздела: [dshr-market-1440-dark.png](screenshots/ui/dshr-market-1440-dark.png) и [dshr-market-confirm-1440-dark.png](screenshots/ui/dshr-market-confirm-1440-dark.png); полная матрица 1440×900/1280×800 dark/light — в [docs/screenshots/ui/README.md](screenshots/ui/README.md).

Валидация повторяет исполнитель правил DSH `@deepseek-ai/dsh-plugin-market-index`: `format: 1`, обязательный `title`, `plugins[].name` (npm-имя), `versions[].version` (точный SemVer), `publishTimestamp` (целые секунды Unix в `[0, 10^11)`), `source` (`npm` с необязательным registry; `git` с каноническим `https://` URL, 40-hex commit и необязательным `path`), локализованные `title`/`description` с `en` и языковыми id вида `en`/`pt-BR`, объявленные `metadata.categories/labels/sortKeys`, `engines.dsh` как SemVer-диапазон node-semver (без `workspace:`), иконки `data:` до 32 KiB или URL (на git-индексе — только абсолютный `https://` или `data:`), `publishTimestamp` и `homepage`/`repository` по правилам формата. Неизвестные поля игнорируются; `null` в `plugin.metadata` и его полях означает отсутствие значения, а в остальных полях отклоняется; ошибка указывает путь (`$.plugins[0].versions[1].version …`).

Git-индексы: адрес задаётся как `git+https://github.com/owner/repo?path=index.json&ref=main` или `git+ssh://git@host/owner/repo.git?path=…&ref=…` (локально/офлайн — `git+file:///abs/repo`). `path` по умолчанию `index.json`, `ref` — имя ветки или полный 40-hex commit (по умолчанию remote HEAD); допустимы только опции `path` и `ref`, credentials и `#fragment` запрещены, для SSH обязателен пользователь. Чтение идёт через системный `git` (нужен в PATH): `fetch --depth 1 --filter=blob:none --no-tags` в временный bare-репозиторий, затем `ls-tree`/`cat-file` только обычного файла (символические ссылки и подмодули отклоняются), с таймаутами команд/операции, лимитом 16 MiB и общим кэшем индексов 5 минут. Окружение `GIT_*` очищается (кроме `GIT_SSH`/`GIT_SSH_COMMAND`), запросы паролей/askpass отключены, хуки/fsmonitor/submodule/gc отключены, протоколы ограничены `https:ssh` (или `file` для `git+file`), редиректы HTTP запрещены; URL с credentials отклоняется до выполнения команд.

Безопасность установки: индексы по умолчанию принимаются только по `https://`; `http://` запрещён, пока в user-слое не задано `plugins.allow_insecure_market_indexes: true` (UI показывает предупреждение, а `GET /v1/plugins/market/indexes` помечает такой источник полем `insecure` и ошибкой). Перед установкой UI вызывает `POST /v1/plugins/market/preview {url, name, version}` и показывает `name`/`version`/`source`/`spec`/`registry`/`commit` и предупреждение о lifecycle-скриптах. `POST /v1/plugins/market/install` без `confirm: true` возвращает `400`; lifecycle-скрипты legacy npm-fallback (`http(s)://…tgz` и root `workspace:`) по умолчанию заблокированы (`npm_config_ignore_scripts=1`) и запускаются только при `confirm: true` + `allow_lifecycle_scripts: true`; собственный резолвер (npm-реестр, git- и file-спеки) скрипты при установке не выполняет и запускает только явно одобренные (`--allow-lifecycle-scripts`, `--approved-build` или `build-policy.json`). Установку блокирует `400` только capability-блок (`compatibility.blocking: true`, известные отсутствующие host-capabilities) без `force: true`; `force: true` — явный обход capability-блока (`forced: true` в успешном ответе), на advisory/unknown/declared он ничего не меняет; несовпадение `engines.dsh` установку не блокирует.

Поиск и сортировки: `GET /v1/plugins/market/index` принимает `text` (или `q`), `category`, `labels` (через запятую, все должны совпасть; `label` — алиас одного), `sort` (`index` по умолчанию, `relevance`, `published` по максимальному `publishTimestamp`, объявленный id из `sortKeys` или `key:<id>`) и `direction` (`asc`/`desc`; по умолчанию для `published` — `desc`, для ключа — его объявленный `order`). Неизвестный id категории/метки не даёт совпадений, записи без значения sortKey идут последними в обоих направлениях, связи разрешаются исходным порядком индекса. `limit` — 1..100 (иначе `400`), `offset` — сдвиг; ответ содержит `total`, `offset`, `limit`, `nextOffset`, `dshrVersion` (версия продукта dshr) и нормализованные `metadata.categories/labels/sortKeys` в форме записей `{id: {title, order?}}`. Каждая версия в ответе несёт `install: {spec, registry?}` и `compatibility` со статусом `declared-compatible | advisory-mismatch | unknown | capability-blocked` и полями `compatible` (`true` только для declared-compatible, `null` только для unknown), `blocking` (`true` только для capability-blocked — авторитетный признак запрета), `advisory` (`true` для advisory-mismatch и unknown), `runtimeVersion` (DSH API-профиль, не версия продукта — сейчас `0.3.0-rc.4`), `apiProfiles: ["0.3.0-rc.4"]`; у declared-compatible есть `matchedProfile`, у advisory-mismatch — `requirements: {"engines.dsh": range}` и `exempted: false`, у capability-blocked — `reason`, `missing`, `owner`. Проверка `engines.dsh` — пересечение диапазона с DSH API-профилями из `crates/server/assets/vendor/dsh-api-profiles.json` (профиль `0.3.0-rc.4` из vendor reference; prerelease-семантика как у DSH `includePrerelease: true`); версия продукта dshr в проверке не участвует и отдаётся отдельным top-level полем `dshrVersion` (в ответах index/preview/install). `defaultVersion` — старшая стабильная версия с `blocking != true` (advisory/unknown допустимы), иначе старшая не-заблокированная prerelease, иначе `null`. `preview` показывает `compatibility`/`engines` и возвращает `200` и для capability-blocked; `install` отказывает с `400` только при `blocking: true` без `force: true` (`{name}@{version} is not compatible with dshr: {reason}`); несовпадение `engines.dsh` — предупреждение и не блокирует установку. Установить можно любую указанную в индексе версию (`version` в теле запроса).

### Host capabilities v1

Совместимость плагина с хостом задаётся версионированными capability-контрактами,
отдельными от версии продукта dshr и от DSH API-профилей. Автор объявляет
требования в `package.json` → `dsh.capabilities`, например
`{"schema": 1, "requires": [{"id": "host.http-routes", "range": ">=1.0.0"}]}`;
публикатор индекса копирует тот же блок в `versions[].capabilities` (в v1 гейт
Market читает только копию из индекса, tarball/manifest не скачиваются). Валидация
format-1 индекса по-прежнему игнорирует неизвестные поля и не отвергает новый
блок; правила его разбора лояльны: `schema` обязателен и равен целому `1`,
`requires` — массив объектов с непустыми `id` (нижний регистр `a-z0-9`, затем
`a-z0-9._-`) и `range` (node-semver без `workspace:`), неизвестные ключи
игнорируются. Декларация с отсутствующим/будущим `schema`, не-массивным `requires`
или невалидным элементом не блокирует: валидные соседние элементы действуют,
повторы `id` требуют выполнения всех диапазонов. Отсутствие `capabilities` или
`null` — явных требований нет.

Хост рекламирует закрытый набор `provided` в handshake
`{schema: 1, host: "dshr", provided: [{id, version, owner}]}`: `host.http-routes`,
`host.config-forms`, `host.sessions-snapshot`, `host.session-projections`,
`host.plugin-manager` (все `1.0.0`, owner `dshr-host`). Top-level
`hostCapabilities` возвращается в `GET /v1/plugins/market/index` и
`POST /v1/plugins/market/preview`, а также в `GET /v1/internal/host-info`; форма
install не расширяется. Sidecar копирует поле из host-info (без моста или на
старом сервере — `{schema: 1, host: "dshr", provided: []}`) и публикует read-only
сервис `hostCapabilities`: `ctx.get('hostCapabilities').snapshot()` и
`ctx.inject(['hostCapabilities'], ...)`. Это только реклама возможностей; решение
о блокировке установки принимает сервер/Market, а не sidecar.

Вердикт `compatibility`: (1) курируемый official-блок (O) авторитетен в v1;
(2) явные требования D и legacy-overlay по имени пакета L объединяются; (3) каждое
требование сверяется с `provided` — неизвестный id или несовпадение диапазона с
точной версией capability даёт `capability-blocked` (`blocking: true`,
`compatible: false`, `advisory: false`, `reason`, `missing`, `owner`), причём
`missing` дедуплицирован в порядке D→L; (4) если все требования выполнены,
возвращается обычный вердикт `engines.dsh` (`declared-compatible`,
`advisory-mismatch` или `unknown`). Для L reason/owner берутся из записи overlay
дословно; для D reason генерируется (`requires host capability <id>; dshr does not
advertise it` или `requires host capability <id> <range>; dshr advertises
<version>`), owner — из реестра известных пробелов с fallback `dshr-host`.
«Неизвестно» (нет декларации, нет `engines.dsh`, битая/будущая декларация,
невалидный диапазон) никогда не блокирует; валидное требование к нерекламируемой
capability — это missing, а не unknown. `force: true` обходит только
capability-блок (и только тогда успешный install возвращает `forced: true`); на
advisory/unknown/declared он no-op. Версии capability (`1.0.0`) не сравниваются с
`dshrVersion` или `runtimeVersion`.

Обратная совместимость: плагины без деклараций (включая 11 conformance-фикстур)
получают прежний вердикт; legacy-список `host_service_incompatibility` заменён
таблицей overlay (`connection`, `subagents` → `>=1.0.0`), поэтому существующий
блок `@nanmicoder/dsh-agent-teams` сохраняет `missing/owner/reason`, но снимется
автоматически, когда хост начнёт рекламировать эти capability. Official-каталог
остаётся курируемым; его `reason/missing/owner` и ответы установки не изменились.
Leptos и React shell уже блокируют по `blocking===true`/`capability-blocked` и
показывают reason/missing/owner, поэтому новых i18n-строк и изменений UI для v1 не
требуется. Механика — `crates/server/src/host_capabilities.rs` и
`compatibility_for_plugin` в `crates/server/src/plugin_index.rs`.

Ограничения: индекс скачивается по https:// (http:// — только при `allow_insecure_market_indexes`) без редиректов, до 16 MiB, с кэшем 5 минут; поддерживаются npm-версии (`<name>@<version>`) и git-версии (`git+https://…git#<commit>[&path:/…]`): DSH-спецификация с `&path:/dir` переводится в синтаксис `git+…git#<commit>::path:dir` и ставится собственным резолвером (git-checkout по коммиту, кэш, lock); для git-установки в системе нужен `git` (без `npm`). Официального индекса DeepSeek не существует — DSH его не поставляет; по умолчанию используется публичный DSH.SO-индекс (сторонний каталог, можно удалить/заменить в `plugins.market_indexes`); добавляйте только доверенные format-1 индексы и проверяйте источник в подтверждении установки.

## Официальные bundles и рекомендации DSH

Список официальных записей эмулирует `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1: 21 optional bundle, 2 on-demand bundle и 7 официальных connectors с локализованными `title`/`description` (`en`/`ru`), флагами `experimental`/`hidden` и признаком `recommended` (для recommendations DSH — shipped optional bundles и connectors; on-demand в рекомендации не входит). Каждая запись имеет тип `kind` (`optional`/`on-demand`/`connector`) и проверку совместимости с dshr.

Совместимость честная и явная. Каталог перепроверен 18.12.2026 на
0.3.0-rc.1 (после t2/t4/t5/t6/t8/t9/t12/t16/t18): устанавливаемой остаётся
только `@deepseek-ai/dsh-experimental-badge-skill-bundle` →
`@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` (плагин использует сервис `skills`,
который sidecar предоставляет; живой smoke — sidecar `running: true`,
`__dshr_skills` возвращает `dsh-badge`). Остальные 29 записей помечены
`compatible: false` с конкретной `reason`, списком `missing` и владельцем
`owner`: клиентский UI теперь есть в официальном shell (t4/t16/t18), поэтому
причины — недостающие host-сервисы/запись сессий/`connection` (timeline,
terminal, cot-translation, session-auto-resume, connectors/exec-host UI),
host-пакеты и bundle-patch (`cordis.patch.yml`), нативные/внешние runtime
(computer-use, Claude Agent SDK, Codex), `mcpManager`/`worktrees`/
`sessionTitle`/`workflowEngine`/`terminals`/permission presets и
desktop-only frame-forwarding. Подробная матрица — в
`docs/reports/official-bundles-2026-12-18.md`. Несовместимые записи остаются
видимыми в каталоге и рекомендациях, но не имеют install-target, не показывают
кнопку Install и отклоняются API; «заведомо несовместимые» официальные имена
блокируются также в общем `POST /v1/plugins/install` и в установке из market:
в market `preview` возвращает `200` с `compatibility.status: "capability-blocked"`
(`blocking: true`, `reason`, `missing`, `owner`), `install` без `force: true` →
`400`, а с `confirm: true` + `force: true` доходит до установщика
(`forced: true`); `/v1/plugins/official/install` по-прежнему безусловно
отказывает для несовместимой записи. `verified_against` (`0.3.0-rc.1`) —
provenance каталога `@deepseek-ai/dsh-official-bundles 0.3.0-rc.1`, не DSH
API-профиль; профиль API — отдельный `dsh-api-profiles.json` (`0.3.0-rc.4`).

API: `GET /v1/plugins/official` возвращает `{source, runtime_version, verified, verified_against, entries:[{package, name, kind, title, description, experimental, hidden, compatible, installable, installed, recommended, reason, missing, owner, verified, install:{packages:[{spec, name}], specs}}], recommendations}` (здесь `runtime_version` — версия продукта dshr, не engines-вердикт); `GET /v1/plugins/recommendations` — `{source, runtime_version, verified, verified_against, recommendations}`; `POST /v1/plugins/official/install {name}` принимает имя официального bundle, для совместимой записи ставит её install-target(s) через `plugin npm add` (lifecycle-скрипты заблокированы), для несовместимой возвращает `400 {error, package, compatible:false, reason, missing, owner}`, для неизвестной — `404`. `installable` истинно только при `compatible: true` и непустой install-цели; `installed` учитывает как имя bundle, так и установленный runtime-пакет. Web UI показывает секцию **Official DSH bundles** на вкладке Discover: название, пакет, тип, метки `Compatible`/`Incompatible`/`Experimental`, причину несовместимости, ответственный компонент и кнопку Install только для совместимых и ещё не установленных записей.

## Федеративные отзывы плагинов

Центральной базы отзывов нет, но федерация работает peer-to-peer: каждый инстанс хранит локальные отзывы в `<home>/plugin-reviews.json`, отдаёт их read-only на `GET /v1/plugins/reviews/federation` (схема `dshr.plugin-reviews.v1`) и может агрегировать фиды других инстансов/статических HTTPS-хостов, перечисленные в `plugins.review_federation.sources` (`[{url, token_env?}]`). Токен закрытого фида берётся из переменной окружения, названной в `token_env`; в `config.yaml` он не хранится. По умолчанию принимаются только `https://`-фиды, лимит — 16 источников, 2 MiB на фид, таймаут `timeout_seconds`, кэш `cache_ttl_seconds`; невалидные записи отбрасываются, неизвестные пакеты игнорируются, дубликаты `rating/text/at` схлопываются, а ошибка одного фида не скрывает локальные отзывы и возвращается в поле `federation`. `GET /v1/plugins/reviews` включает локальные отзывы (`source: "local"`) и записи фидов с `source` = URL фида; `GET /v1/plugins/catalog/{name}` агрегирует те же отзывы. UI использует агрегированные average/count без отдельной настройки. Для публичной/статической ленты достаточно отдать JSON той же схемы; сам `dshr` может быть узлом федерации без отдельного сервиса.

## Границы plugin-маршрутов

Маршруты плагинов аутентифицируются как в reference WebServer ([ADR-052](adr/052-plugin-route-auth.md)):
`webServer.register`/`registerUpgrade`/`registerFallback` несут `auth`
(`required` по умолчанию, `anonymous`, `deny`; function-selector через границу
sidecar трактуется как `required`). Политика `required` принимает обычные
учётные данные оболочки (bearer/cookie) или per-frame capability, который мост
кадра добавляет к same-origin `fetch`/`XMLHttpRequest` заголовком
`x-dshr-frame-token`, а к `WebSocket`/`EventSource`/`sendBeacon` — параметром
`__dshr_frame_token` (прокси вырезает его до sidecar). Capability привязан к
одному плагину, живёт 30 дней и умирает при рестарте сервера; preflight
`OPTIONS` обрабатывается до проверки. `Origin: null` без capability получает
**401**, чужой origin — **403 `cross-origin plugin request`**. Fetch внутри
blob-Worker плагина не оборачивается; `anonymous`-маршруты доступны из
sandboxed iframe любой страницы — не кладите туда секреты. Loopback-only
политика сохраняется (`--allow-lan-plugin-routes` — opt-in).

## Матрица сервисов

Что sidecar отдаёт плагинам через `ctx.get('<name>')` / `ctx.<name>`. «Честная
заглушка» означает: сервис существует, возвращает пустой/отказной результат и не
притворяется, что данные есть.

| Сервис | Статус | Что отдаёт |
|---|---|---|
| `sessions`, `sessionProjections` | работает | снимок сессий сервера + живой фид; реестр произвольных projection units `register(definition)` (`key`/`stateSchema`/`stateVersion`/`init`/`apply`/`wire {viewSchema, view, summary}`) с handles `stateOf`/`readerFor`/`dispose`, общими регистрациями по ключу и версии; `snapshot`/`snapshotData`/`getProjections`/`cachedSnapshot`/`summaryKeys`/`checkpoint`/`restoreFloor`/`viewCheckpoint`/`restore`/`hydrate`/`onChanged`/`onEventChanged`; драйв синхронный в момент события/feed-кадра; persisted cache `<home>/cordis/projection-cache.json` и сервис `sessionProjectionCache`; `sessions` отдаёт `list`/`get`/`eventLog`/`events`/`readEvents`/`thread`; события — редактированный журнал (`seq`/`type`/`at`/`turn_id`/ordinal/preview), `side`/`rewind` origins, стабильные TurnId (C1.1/C5.3, t6) |
| `sessionProjectionCache` | работает | persisted projection cache: `cachedSnapshot(header, keys?)` читает клиентские views из checkpoint-строк без лога (проверяет lifecycle `createdAt`/`cwd`/`isSeeded` и `stateVersion`), `invalidate(id)` сбрасывает строки сессии; запись атомарная, файл `<home>/cordis/projection-cache.json` v1 |
| `configForms` | работает | ленивые формы, relay на серверный store (C1.2/C5.6) |
| `pluginManager` | работает (фасад с эквивалентом) | `list`/`listBundles({names})` возвращают массив BundleInfo-совместимых записей над `/v1/plugins/*` (фильтр `names`, поля `name/package/official/availability/version/enabled/installed/optional/removable/rows`), `status`, `setPluginEnabled`, `installBundle`/`removeBundle` сохраняют `error`/`body` ответа (C5.5); `installBundle(spec, {approvedBuilds})` пробрасывает одобренные build-пакеты в `/v1/plugins/install` (старый `allowBuilds`-массив — алиас), ответ несёт `pendingBuilds`/`approvedBuilds`; DSH pnpm-менеджер (bundle-патчи, registry-планы, version-exemptions, pnpm-lock) не портирован — установка/удаление идут через `dshr plugin npm` CLI, резолвер пакетов (t8) поддерживает registry/алиасы/workspace/file/git, lock и offline; конформанс `plugin-manager-probe` |
| `webServer` | работает | loopback-маршруты плагина, прокси сервера (C1) |
| `slots`, `locale` | работает | реестр слотов/локаль моста (C-lite) |
| `agents` | работает | мост к дереву агентов хоста (`/v1/internal/agents`) |
| `settings` | работает (эквивалент config-движка) | `register/describe/get/update/replace/mutate/watch` со scope и сервисом; слои schema defaults → base → profile (`configEditor`) → user, числовая revision, provenance `value/base/profile/user/revision/applies` в дескрипторе; запись валидируется полной schema до персиста, отклонённое значение не меняет документ/ревизию; клонирование слоёв изолирует обычные данные и сохраняет live-ссылки (`volatile()`/symbol-протокол), не превращая их в `{}`; персист `<home>/cordis/settings.json` (C5.6a, раунд 224): `Config` плагина — его namespace под именем пакета, значение уходит в `apply(ctx, config)`, `configure({auto})` задаёт `autoGenerate` в `describe()`; C5.6c (раунд 239): `__dshr_settings` + `GET/POST /v1/plugin-settings` + сгенерированная страница в Settings (поля по schema, secret-поля write-only, revision-fence); C5.6d (раунд 242): legacy `settings.yaml` импортируется до старта sidecar (`.imported`, JSON выигрывает); DSH profile-patch rows и миграции реализованы эквивалентом t5 (см. `configEditor`) |
| `commands` | работает | реестр + инструменты `cmd__*` + `/v1/commands` + TUI `/name` |
| `subagents` | работает (реестр) | провайдеры + события; `start`/`startActivation` нет по построению |
| `loader` | честная заглушка | `loaded: true`, `await()` — no-op |
| `profileContext` | честная заглушка | профиль, `cwd`, home |
| `workspaceRegistry` | работает | пути из `/v1/internal/host-info` + текущий root |
| `sessionPersistence` | read-only | `stat`/`list`/`open(read)` из host snapshot; `create`/`write`/`append` отклоняются, `flush`/`close` — no-op — журналом владеет host |
| `sessionQuery` | read-only | `list`/`search` по id/title из того же snapshot; обновление ≤ 5 с |
| `agentPresets` | работает | `key`/`label`/`role`/`description` из host-info |
| `pluginPackages` | работает | `name`/`enabled` Cordis-плагинов из host-конфига |
| `jobs` | работает | list/get/output/kill через `/v1/internal/jobs`; процессы принадлежат host-`JobManager` |
| `credentials` | честная заглушка | пусто: в sidecar нет keyring (секреты живут в хосте) |
| `approval` | честная заглушка | fail-closed `deny`: в sidecar некому спрашивать |
| `agentDefaultModel` | работает | `provider`/`model` активного маршрута из host-info |
| `llm` | работает | `stream(options)` идёт через `/v1/internal/llm/stream` (NDJSON), `registerAdapter` — локальный; вход — text/thinking/image/tool-call/tool-result, `tools` конвертируются в ToolDef |
| `conversation` | read-only | `list`/`get`/`messages` из host snapshot; `messages` — синтетический лог (usage/title/request-context), без текста сообщений |
| `fs` | работает (гранты) | чтение/запись/`readdir` в пределах workspace + grants |
| `exec`, `net` | отказ | capability-шина бросает ошибку |
| `skills` | работает (провайдеры) | `registerProvider(factory)` → контроль-объект `{signal, invalidate}`; `signal` — AbortSignal жизни sidecar, `invalidate()` сбрасывает кэшированный провайдер, следующий `__dshr_skills` пересоздаёт его; тела грузятся через `__dshr_skills` (ADR-050) |
| `sandboxPolicy` | работает (эквивалент) | `defaultMode`/`workspaceRoot`/`additionalWritableRoots` из `host-info.sandbox` (маппинг permission mode сервера), `resolve({session, mode})` (cwd сессии/workspace, session grants), `registerWritableRoot(session, absoluteDir)` возвращает disposer, `overrideOf(session)` читает проекцию, если она есть; реальное принуждение остаётся за Rust-хостом, регистрации sidecar носят рекомендательный характер |
| `spillStore` | работает | `saveText({owner:{sessionId}, source, suggestedName, content})` пишет приватный файл в `<workspace>/.dshr/spills/session-<sha256>/<random>-<safeName>` (или `host-info.spillRoot`/`DSHR_SPILL_ROOT`), возвращает `{locator, bytes, retrievalHint}`; имена сессии/файла санитизируются, каталог 0700, файл 0600; ошибки хранилища отклоняют promise |
| `configEditor` | работает (движок профиля) | Референсный контракт `entries()`, `configuration()`, `edit()`, `editRow()`, `insert()`, `remove()` плюс `watch()`/`revision`; документ профиля `<home>/cordis/profile.json` (version 2, patch items `insert`/override), `documentPath` указывает на него; слои schema defaults → base → profile → user (`settings.json`), `configuration()` отдаёт `inherited`/`override`/`inserted`; каждая мутация идёт под межпроцессным lock (`profile.json.lock`, `DSHR_CONFIG_EDITOR_LOCK_MS`) с атомарной заменой файла и revision-fence по снимку записи или `options.expectedRevision`; кандидат валидируется полной Config schema до персиста (fail-closed: отклонённое значение и структурно невалидная schema не меняют документ/ревизию); правка профиля, которую затеняет более высокий user-слой, отклоняется; `insert` добавляет строку только модуля этого sidecar (строка чужого модуля не стартует — отказ с откатом), `remove` удаляет только строку из `insert`; строка, добавленная из profile, принадлежит только своему sidecar (у одного sidecar один модуль); `disabled`-строка доступна `editRow` и хранит конфиг как дан; миграция v1/`entries`/`rows`/item-list → v2 на старте, более новые версии отклоняются без перезаписи; `supported: true` сохранён для старых проб |
| `attachments`, `inputTriggers`, `directoryPicker`, `connection` | явно не поддержаны (client/shell-only) | `ctx.get(name) === undefined`, `ctx.inject([name], …)` не вызывает callback, причина каждого — в `ctx.dshr.unsupportedServices` и `ctx.unsupportedServices`; конформанс-проба проверяет отсутствие TypeError |

`agentPresets`, `agentDefaultModel`, `workspaceRegistry` и `pluginPackages`
читают `GET /v1/internal/host-info` (internal token): пресеты, default
preset, активный provider/model, workspace’ы, список Cordis-пакетов, текущий
workspace (`workspace`), каталог spill-файлов (`spillRoot`) и sandbox-политику
(`sandbox: {defaultMode, workspaceRoot, additionalWritableRoots}`).
`sessionPersistence`/`sessionQuery` читают `/v1/internal/session-snapshot`,
`jobs` — `/v1/internal/jobs` (list/output/kill), `llm.stream` —
`/v1/internal/llm/stream` (NDJSON; text/thinking/image/tool input). Все
снимки обновляются в sidecar'е не реже раза в 5 секунд.

Провайдеры навыков (раунд 223, [ADR-050](adr/050-plugin-skill-providers.md)): `ctx.skills.registerProvider(factory)`
вызывается лениво, `factory(control)` возвращает `{name, list, get}`; хост забирает кандидатов control-инструментом
`__dshr_skills`, а тело — только когда модель реально грузит навык. `factory(control)` получает `signal`
(AbortSignal жизни sidecar) и `invalidate()`; invalidate сбрасывает кэшированный провайдер, поэтому следующий
lookup пересоздаёт его и видит изменённый каталог. Граница: провайдеры sidecar-scoped и не различаются по агенту
(per-agent провайдеры DSH не мостятся).

## Cordis hot reload

Набор плагинов — это живое множество, а не снимок на старте. `dshr serve`
поднимает `dshr_cordis::CordisManager`: он владеет sidecar-процессами и держит
serving-реестр инструментов (`ToolRegistry` — общий мутируемый handle) в
соответствии с конфигом. Перезагрузка = остановить sidecar (снять его инструменты
из реестра, процесс завершается после in-flight вызовов) и запустить новый
процесс с новой генерацией.

Триггеры:

- **Файловый watcher** (по умолчанию включён в `serve`, интервал 750 мс): обходит
  каталог пакета плагина (пропускает `node_modules`, `.git`, `target`) и сравнивает
  mtime/размер; правка кода плагина перезагружает только его. Так же следятся
  `profiles/<profile>/profile.yaml` и `<home>/config.yaml`.
- **Конфиг**: `plugin npm add/remove/enable/disable` (в том числе из Web UI) меняют
  конфиг, watcher делает reconcile — новые плагины стартуют, удалённые
  останавливаются, изменённые (entry/env/grants) перезапускаются, без рестарта
  harness.
- **HTTP/UI**: `POST /v1/plugins/reload` `{ "name": "demo" }` или `{}` для всех;
  кнопка Reload в панели Plugins.

Статус: `GET /v1/plugins/status` — `plugins` (`name`, `enabled`, `running`, `generation`,
`tools`, `routes` (живые host-маршруты C1), `started_at`, `error`) и `wasm`
(последние обнаруженные WASM-плагины: `name`, `tools`, `enabled`). Ошибка старта запоминается в статусе и
перепопытка происходит при следующем изменении или Reload. Отключить watcher:
`dshr serve --no-watch-plugins`.

Семантика, которую надо учитывать в плагине: перезагрузка — это новый процесс,
поэтому in-memory состояние плагина сбрасывается; инструменты, которые уже
исполняются, доигрывают на старом процессе. Инструменты сверх
`tools.allowed`/`tools.denied` не регистрируются (фильтр применяется и к
динамическим регистрациям).

## Клиентская половина (dsh.client)

Метаданные совместимы с DSH: `dsh.client` в `package.json` плюс `./client`-экспорт.

```json
{
  "name": "@acme/demo",
  "main": "index.mjs",
  "dsh": { "client": { "platform": "web", "entry": "client.js", "immediately": false, "inject": [] } },
  "exports": { "./client": "./client.js" }
}
```

`entry` (или `exports["./client"]`, ключи `browser`/`import`/`default`/`require`)
должен указывать на файл внутри пакета; `platform` поддерживается только `web`.
Клиентский бандл — ES-модуль, который при активации получает мост:

```js
export default function activate(ctx) {
  ctx.slots.register(
    { name: "sidebar.footer.action", id: "demo-footer", title: "Demo", order: 10 },
    (element, props) => { element.textContent = `theme: ${props.theme}`; },
  );
  ctx.effect(() => {
    const timer = setInterval(refresh, 5000);
    return () => clearInterval(timer);
  });
  ctx.onTheme((theme) => document.body.dataset.theme = theme);
  ctx.action("reload").then((result) => ctx.log("reload:", result.ok));
}
```

Форма регистрации повторяет референс: `{ name, id, title, order }` и
`ctx.slots.inject(ownerKey, () => ctx.slots.register(...))` — регистрации группы
снимаются вместе, а `ctx.effect(factory)` возвращает disposer и тоже принадлежит
фрейму. Устаревшая форма `{ slot, render }` тоже принимается.

### Слоты и регионы

Имя слота — ключ из словаря слотов DSH; шелл отображает его в **регион** своей
раскладки и монтирует туда **отдельный iframe на регистрацию**. React не нужен:
`render(element, props)` получает контейнер и строит DOM сам. Полный словарь DSH
(116 ключей каталога `@deepseek-ai/dsh-client-ui-*` версии 0.2.2-rc.2) разложен по
регионам; незнакомое имя монтируется в панель плагина (fallback, как раньше).

| Регион | Где в шелле | Примеры ключей DSH |
|---|---|---|
| `panel` | панель плагина (вкладки) | `panel`, `main`, `conversation.view`, `contextMenu.content`, `rightbar`, `deliverables.*` |
| `sidebar.top` | верх левой колонки | `sidebar.workspaces`, `sidebar.brand.mark`, `sidebar.brand.name`, `sidebar.toggle.badge` |
| `sidebar.footer` | низ левой колонки | `sidebar.footer.action`, `sidebar.settings`, `sidebar.panellist*`, `sidebar.workspaces.session.menu.item` |
| `sidebar.session.action` | строка сессии | `sidebar.session.action`, `sidebar.session.row.trailing/leading/hover`, `sidebar.workspaces.session.row.action` |
| `settings.section` | тело диалога Settings | `settings.section`, `settings.general.item`, `settings.header`, `settings.models.sign-in`, `settings.plugins.tab` |
| `settings.models.card` | карточка провайдера на вкладке Models (keyed по route) | `settings.models.provider-card` |
| `settings.models.footer` | низ вкладки Models, после списка и Add | `settings.models.footer` |
| `settings.icon` | навигация Settings | `settings.section.icon` |
| `settings.action` | футер Settings | `settings.action`, `settings.close` |
| `message.action` | под сообщением | `message.action`, `conversation.chat.assistant-actions`, `conversation.chat.turnTail`, `conversation.chat.user.before`, `conversation.user.text.node` |
| `tool.card` | под карточкой инструмента | `tool.call.toolview`, `tool.call.images`, `tool.view.cordis` |
| `conversation.header` | шапка чата | `conversation.header`, `conversation.session.header.actions`, `.lineage`, `.utilities`, `.corner`, `.views.actions` |
| `composer.actions` | строка ввода | `conversation.input.right/left/activity/model/...`, `conversation.composer*`, `conversation.plan-review.actions` |
| `shell.leading` | левый край шапки | `shell.leading`, `settings.launcher*`, `settings.trigger` |
| `shell.bottom` | нижняя полоса | `shell.bottom`, `shell.quota-notice`, `workspace.toast` |
| `shell.overlay` | фиксированный overlay над шеллом | `shell.overlay` |
| `plugins.add` | диалог Plugins (над списком) | `plugins.add.actions` |
| `plugins.detail` | диалог Plugins (низ) | `plugins.detail.*`, `plugins.tab`, `plugins.item`, `plugins.row.config`, `plugins.bundle.*` |
| `approval.detail` | диалог approval | `conversation.approval.detail` |

Повторяющиеся регионы (`message.action`, `tool.card`, `sidebar.session.action`)
монтируются на каждое вхождение и получают `props.context`:

```js
ctx.slots.register(
  { name: "conversation.chat.assistant-actions", id: "copy" },
  (element, props) => {
    element.textContent = `message #${props.context.index} (${props.context.role})`;
  },
);
```

- сообщение — `{index, role}`; карточка инструмента — `{index, role: "tool"}`;
- строка сессии — `{session}`; карточка панели — `{}`; регистрация без контекста — `null`.

### Как монтируются фреймы

- **Eager registry**: при старте шелл монтирует по одному **скрытому** iframe на
  каждую половину (в порядке `inject`; `immediately`-половины идут первыми среди
  корней). Эти фреймы публикуют регистрации и их регионы — поэтому панель, сайдбар
  и диалоги знают о слотах до открытия панели.
- **Slot frame**: на каждую регистрацию (и на каждое вхождение повторяющегося
  региона) шелл создаёт отдельный iframe `mode=slot` с `slot`/`id`/`context`;
  бандл в нём рендерит ровно эту регистрацию. Фреймы всегда-видимых регионов
  монтируются со стартом; фреймы панели — при открытии панели, диалогов — при
  открытии диалога, повторяющихся — вместе со строкой.
- `ctx.effect` и `inject`-группы живут вместе с фреймом: закрытие панели/диалога
  снимает его фреймы (регистрации в registry-фрейме при этом сохраняются).
- Тема: начальная приходит в URL, дальше шелл рассылает её всем фреймам
  (`onTheme`), перезагрузка не нужна.
- `resize`: после рендера (и на resize окна) мост шлёт высоту, шелл выставляет
  inline-height фрейма (24…640 px).
- `reload`: все фреймы плагина перезагружают бандл (в URL меняется `v`), панель
  остаётся открытой.

Мост (`window.dshr`) в изолированном iframe:

- `ctx.name`, `ctx.theme`, `ctx.protocol === 1`, `ctx.onTheme(listener)`;
- `ctx.slots.register(entry, render)`, `inject(ownerKey, factory)`, `remove(id)`,
  `list()`; `render(element, props)` получает контейнер слота (React не нужен);
- `ctx.effect(factory)` — ресурсы с cleanup'ом, снимаются на `dispose`/выгрузке;
- `ctx.action(action, payload) -> Promise<{ok, result?, error?}>`; шелл выполняет
  `close` (закрыть панель), `reload` (перезагрузить плагин и все его фреймы),
  `compose` (`payload.text` — вставка в поле ввода), `notify`
  (`payload.message` — статус-строка); неизвестное действие возвращает `ok: false`;
- `ctx.log(...)` — строка в консоль шелла.

Протокол `postMessage` v1.2: iframe → шелл `ready`, `slots`, `action`, `resize`,
`error`, `log`; шелл → iframe `theme`, `action-result`, а также `activate`/
`deactivate` для registry-фрейма (совместимость). Все сообщения помечены
`ns: "dshr-client"` / `ns: "dshr-shell"`, `v: 1`, именем плагина, токеном фрейма
(`frame`) и режимом (`mode: "registry"|"slot"`). В `slots` и `resize` приходит
`region`; в `ready` — готовность бандла.

Доставка бандла — два режима:

- **inline** (по умолчанию для одного файла): бандл встроен base64 и исполняется из
  blob-URL, CSP запрещает любые сетевые запросы, origin iframe непрозрачный;
- **assets** (автоматически, если в бандле есть относительные `import`/`require`,
  либо `dsh.client.bundle: "assets"`): host-страница получает одноразовый capability
  `/v1/plugins/{name}/asset/{capability}/…` (TTL 1 час), модульный граф грузится
  relative-импортами по этому пути, CSP разрешает только этот origin.

### Plugin-кадры в официальном shell (t16)

Официальный React-shell на `/` и в desktop запускает plugin host: registry-кадры
всех `/v1/plugins/clients` (URL с `shell=official`) сообщают регистрации через
bridge, и каждая запись встаёт в официальный SlotCore React-обёрткой с iframe
(`iframe.dshr-plugin-slot-frame`). Хост обрабатывает `ready`, `slots`,
`resize`, `error`, `action` (включая owner-callback), `store`
(read/write/remove в `dshr.store.<plugin>.<key>`), `config-form-read`/
`config-form-mutate`, `theme` и `shell-context` (сессии, тема, `language`);
`GET /slot-catalog.json` даёт каталог слотов, чтобы отделить стандартные props
от ownerProps. Малые ownerProps передаются в URL, большие — сообщением после
`ready`, причём мост перемонтирует boundary, чтобы поздний owner-share не
оставлял слот в ошибке. Остаток t16 закрыт t18 (17.12.2026): chain-элекция plugin-кандидатов,
вложенные `children`/anchor-слоты (с ownerProps и `anchor-size`) и
builtin-capture работают в официальном shell; Leptos `/legacy` остаётся
fallback. Остаточная граница: chain-слот с plugin-кандидатами при отказе всех
кандидатов не подставляет fallback stock-записи; `panel`/dshr-слоты без
official region не рендерятся.

### Свой UI-стек внутри слота (`dsh.client.runtime`)

React не вшивается в каждый бандл: внутри слота используйте один из способов ниже,
либо попросите общий рантайм хоста (`host_modules`, React 19.3.1, см. ниже); шелл — официальный React-shell, Leptos `/legacy` — fallback (ADR-003/ADR-013 §5).

- **ванильный DOM** — `render(element, props)` получает контейнер, дальше
  `innerHTML`/`createElement`/шаблоны;
- **свой UI-стек, собранный в бандл** — Preact, Lit, Solid, Vue, Svelte или
  **React**: iframe ничего не навязывает, если библиотека вшита в сам бандл.

Устаревшие бандлы, собранные под reference-таблицу модулей (`require("react")`,
`__ModuleLoader__.load({id, factory})`), могут принести свою модульную таблицу
одним classic-скриптом `dsh.client.runtime`:

```json
{
  "dsh": { "client": {
    "platform": "web",
    "entry": "client.js",
    "runtime": "runtime.js"
  } }
}
```

`runtime.js` выполняется **до** бандла в том же sandboxed-документе и может
опубликовать `window.__DSHR_MODULES__`; `require(specifier)` в бандле резолвит id
из этой таблицы, неизвестный id падает с явной ошибкой. Для React это выглядит так:

```js
// runtime.js: плагин несёт React 18 UMD + свой мини-шим jsx-runtime
window.__DSHR_MODULES__ = {
  react: window.React,
  "react-dom/client": window.ReactDOM,
  "react/jsx-runtime": { jsx: (type, props, key) => React.createElement(type, { ...props, key }) },
};
// client.js: module-table бандл
window.__ModuleLoader__.load({ id: "@acme/react", factory(require) {
  const React = require("react");
  const { createRoot } = require("react-dom/client");
  return { inject: ["slots"], apply(ctx) {
    ctx.slots.register({ name: "panel", id: "react" }, (el) => {
      createRoot(el).render(React.createElement("h1", null, "hello from React"));
    });
  } };
} });
```

Правила runtime: package-relative путь (конфайнмент как у бандла), classic-скрипт
(не ESM), ≤ 8 МиБ, содержимое с `</script>` отклоняется (400), CSP остаётся
network-free, отдельной подписи у runtime нет (часть пакета плагина). Каждый
фрейм грузит runtime заново — это цена изоляции. Пример использует React 18 UMD;
общий рантайм хоста — React 19.3.1: рендер, `useState`-интерактивность и `ctx.onTheme` проверены в smoke.

### Host HTTP-маршруты плагина (C1)

Host-половина может отдавать свои HTTP-маршруты — так реальные плагины получают
данные (например, карточка баланса ходит в свой `/dsh-balance/deepseek`):

```js
export function apply(ctx) {
  ctx.inject(["webServer"], (scope) => {
    scope.webServer.register({
      name: "my-route",
      kind: "exact",
      path: "/my-plugin/data",
      handler: async (req, res) => {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: true }));
      },
    });
  });
}
```

Как это устроено в dshr:

- sidecar поднимает **loopback-only** HTTP-сервер (`127.0.0.1`, случайный порт) с
  per-process токеном; bootstrap предоставляет `ctx.inject(['webServer'])`
  и `webServer.register({ name, kind, path, handler })` с обычными Node
  `(req, res)`; `credentials.resolve(name)` читает значение из окружения
  (ключи никогда не попадают в браузер);
- Rust-сервер проксирует **только пути из живого allowlist** (exact-match,
  `kind: "exact"`), не даёт зарегистрировать зарезервированные префиксы
  (`/v1`, `/dshr`, `/openapi`, UI-ассеты), ограничивает тело запроса 1 МиБ,
  ответ 8 МиБ и таймаут 15 с; неизвестный путь остаётся обычным 404 dshr;
- маршруты живые: reload/stop плагина убирает их из allowlist;
- для кадров с `host_modules` CSP открывает `connect-src` на origin сервера
  (внешняя сеть по-прежнему запрещена, `default-src 'none'`); кадры без
  `host_modules` остаются полностью network-free; CORS для opaque-origin кадров
  разрешён только на plugin-маршрутах (и preflight обрабатывается до прокси);
- `kind: "exact"` и `kind: "prefix"` (prefix матчит себя и детей, longest-prefix
  выигрывает; exact всегда важнее prefix); маршруты видны в
  `GET /v1/plugins/status` (`routes`), MCP-псевдо-инструменты
  (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) больше не
  попадают в реестр инструментов плагина;
- публичные plugin-маршруты по умолчанию **не** публикуются в LAN: если сервер
  слушает не loopback, прокси отвечает 403, пока явно не передан
  `--allow-lan-plugin-routes`.

**Сервисы `sessions`/`sessionProjections` (C1.1, живой поток с C5.3–C5.4b, t6: реестр проекций, persisted cache, event-log/thread RPC).**
Сервер публикует в `<home>/cordis/host.json` внутренний URL и per-run токен.
Sidecar гидратируется снимком (`GET /v1/internal/session-snapshot`, recent ≤50
сессий: id/title/cwd/model/turns/steps/usage-события/`llm_ms`/`turns_detail`,
`turn_outline`, `last_seq` и lineage-поля `parent_session`/`origin`/
`delegation_depth`/`root_session`, а также `events` — редактированный журнал:
каждое событие с `seq`/DSH-подобным `type`/`at`/стабильным `turn_id` и ordinal
хода; `user/message` и `assistant/message` несут только ограниченные preview
(≤50/120 символов), `tool/result` — `tool_call_id`/`name`/`is_error` без
содержимого, `compaction` — только `replaced_until_seq`), а дальше живёт на потоке
`GET /v1/internal/session-events` (`event: session` — та же запись, что в
снимке; `resync` при отставании → перегидратация, reconnect с backoff).
Пятисекундного опроса нет, снимок — только гидратация/восстановление.

`ctx.get('sessions')` отдаёт `list()`/`get(id)`; объект сессии содержит
`header.createdAt`, `header.cwd`, `header.parentSession`, `header.origin`,
`header.delegationDepth`, DSH-shaped `log`/`events` (`{type, seq, time, data}`;
`data.turnId` — стабильный TurnId журнала), `seq` (курсор `lastSeq + 1`),
`lastSeq`, `inheritedEventCount`, `eventAt(seq)`, `snapshotEvents(from, to)`,
`readEvents(from, to)` (Promise), и `thread {parentSession, rootSession, origin,
delegationDepth, children}`. `sessions.eventLog(id, {fromSeq?, toSeq?})`/
`sessions.readEvents(id, from, to)` отдают полный редактированный event-log,
`sessions.thread(id)` — lineage (root, ancestors, дети и `lineage` с событиями
каждой сессии дерева). Родитель/потомок строится по
`parent_session` из journal header: fork-сессии получают родителя, а
subagent-сессии (server и CLI) — `origin: "subagent"` и `delegationDepth` на
единицу больше родителя; fork/session RPC сохраняют `origin: "side"` и
`origin: "rewind"`; `rootSession` вычисляется обходом цепочки родителей.

`ctx.get('sessionProjections')` реализует reference-реестр и формы чтения:
`register(definition)` принимает `{key, stateSchema, stateVersion, init(header,
inheritedEventCount), apply(state, event), wire?: {viewSchema, view(state),
summary?}}`, проверяет неотрицательный `stateVersion` и схемы с `parse()`,
возвращает awaitable handle (`stateOf(session)`, `readerFor(session)`,
`dispose()`); регистрации с тем же `key`/`stateVersion`/`summary` делят unit и
счётчик ссылок, несовместимая версия или `summary` отклоняются; последний
`dispose` убирает ключ из live-драйва и снимков, сохранённые handles остаются
читаемыми. Драйв синхронный: при получении live-события (feed-кадр или
обновление снимка) `apply` выполняется до возврата обработчика, `onChanged`
вызывается для каждого изменённого `view` (сравнение по `Object.is`), затем
`onEventChanged` один раз на событие; `asOfSeq` — общий курсор чтения.
Встроенные units `sessionStats`/`tokenUsage`/`turnOutline` зарегистрированы
через тот же контракт (плагин с тем же ключом заменяет встроенный unit).
Формы чтения:
`getProjections(session, keys?)`/`snapshot(session, keys?)`/
`snapshotData(data, keys?)`/`getProjectionsFromCache(session, keys?)`/
`cachedSnapshot(session, keys?)` → `{asOfSeq, values, meta}`; `summaryKeys()` —
стабильный набор `sessionStats`/`tokenUsage` (без `turnOutline`);
`checkpoint(session)`/`restoreFloor(checkpoint)`/`viewCheckpoint(checkpoint,
keys?)`/`restore(checkpoint, events, baseSeq, header, inheritedEventCount)`/
`hydrate(session, checkpoint, events, baseSeq)` — checkpoint/восстановление;
`stateOf(session, key)` — устаревшее чтение. `meta[key]` содержит `{seq,
stateVersion, registered, error:false}`. `values.sessionStats.llmMs` — реальная
сумма латентностей шагов из журнала (C5.4b); `values.tokenUsage` — агрегат
lifetime-usage.

Persisted projection cache: checkpoint-строки `(key → {ver, seq, val})` пишутся
атомарно в `<home>/cordis/projection-cache.json` (version 1) с lifecycle
`createdAt`/`cwd`/`isSeeded`; при холодном чтении unit стартует из строки с
совпадающими `stateVersion`/lifecycle и докладывает только события после её
`seq`, а несовместимая/битая строка ведёт к полному пересчёту от `init`.
Сервис `sessionProjectionCache.cachedSnapshot(header, keys?)` отдаёт views без
чтения лога, `invalidate(id)` удаляет строки сессии.

`values.turnOutline` — reference-проекция `@deepseek-ai/dsh-session-turn-outline`:
массив `{turn, seq, prompt, response}` строго по возрастанию `turn` (`turn` —
порядковый номер `turn/start` 1..N, `seq` — seq этого события). `prompt` —
preview первого human-сообщения хода (пробелы схлопнуты, ≤50 символов с «…»),
`response` — preview последнего текстового assistant-сообщения, зафиксированный
только на `turn/end` (≤120 символов). Полные промпты, сообщения и tool-results
в снимок не попадают — только эти ограниченные preview; в открытом ходе
`response` остаётся пустым до `turn/end`.

Privacy: редактированный event-log и thread RPC содержат только ограниченные
preview и метаданные; полные промпты, сообщения и tool-results остаются на
сервере. `summaryKeys()` выводится из живых регистраций (встроенные
`sessionStats`/`tokenUsage` — summary, `turnOutline` — нет). `side`/`rewind`
origins создаются RPC (`session.fork {origin}`, `session.rewind`) и сохраняются
в lineage.

Состояние C1: SSE/chunked-ответы проксируются без 15-секундного таймаута (раунд 137),
WebSocket-upgrade туннелируется с C4.2, `registerFallback` поддержан с C1.5;
поддерживаются `kind: "exact"` и `kind: "prefix"` (longest-prefix), других kind
нет. Plugin-маршруты требуют auth по ADR-052; при bind вне loopback сервер
отвечает 403, пока явно не передан `--allow-lan-plugin-routes`.

### webServer и configForms по reference-контракту (C1.4)

Host-сервисы выровнены по исходникам `deepseek-ai/deepseek-harness`:

- **webServer** (`packages/host/webserver`): exact и prefix — независимые
  таблицы; дубликат `(kind, path)` бросает `webserver: duplicate ... route`;
  путь обязан быть абсолютным pathname без завершающего `/`, `?` и `#`;
  `webServer.getOrigin()`/`port`/`protocol` отдают origin dshr-сервера из
  host-bridge; `registerFallback` поддержан с C1.5, `registerUpgrade` (WebSocket) — с C4.2:
  sidecar держит exact-path таблицу upgrade-маршрутов (дубликат пути бросает,
  правила пути как у HTTP-маршрутов) и туннелирует upgraded-соединение в dshr;
  `upgrades` видны в `GET /v1/plugins/status`;
- **ctx.baseUrl**: как loader-context reference — `file://` URL корня
  пакета плагина (host-половины вроде `dsh-plugin-studio` читают его для
  резолва путей);
- **configForms** (`packages/client/ui-settings/src/client/config-form-types.ts`):
  snapshot ровно `{status, value, base, user, revision: number, writable}` со
  стабильной идентичностью между чтениями, `mutate(ops, expectedRevision?)` с
  атомарными `set`/`unset`, `set`/`unset` хелперы, числовой revision-fence.
  Browser-форма — view серверного store через relay шелла (`config-form-read`/
  `config-form-mutate`), правки переживают reload; host-половинам — файловая под
  `<home>/cordis/config-forms/`; общий `<file>.lock` и revision-fence (CE-2).

### Примитивы портированы из reference (C2.1)

`@deepseek-ai/dsh-client-ui-primitives` больше не «похожий шим»: компоненты
переписаны по исходникам `deepseek-ai/deepseek-harness @ 39163dd`
(`packages/client/ui-primitives/src`) — совпадают DOM-структура, props, ARIA и
поведение:

- `Button` (variant `primary`/`ghost`/`outline`/`toolbar`, size `md`/`sm`,
  leading `icon`, `forwardRef`), `Input` (wrapper + leading icon),
  `Switch` (role switch, `aria-label`, thumb без видимого текста),
  `Checkbox` (native input + label, `data-modal-autofocus`), `Tag`
  (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger),
  `Pill` (span/button по наличию `onClick`, `active`);
- `SegmentedControl` (tablist с indicator, roving tabindex, walk-клавиши,
  `<id>-<value>`/`-panel`) и `SegmentedTabs` (Pill-табы, grid, indicator,
  Left/Right/Home/End с переносом фокуса);
- `DisclosureRow` (полная структура: header/row, expand-on-row-click,
  previewChevron, `collapsedContent`, `headerAccessory`, `running`-shimmer),
  `TextShimmer` (nested-context, decoration/sweep), `StateDot`
  (done/warning/ongoing/error/idle, SVG-spinner, `appearance: "step"`),
  `PathLabel` (directory/name split, clipped-маска, `title`);
- `Toast` (portal, `role=alert`, success check-circle, `holdMs` + fade,
  actions, anchor-центрирование), `Modal` (portal, mask, Escape, focus,
  warning tone, headless, footer), `MenuSurface` (forwardRef,
  `data-menu-material`/`phase`), `Menu`/`MenuItemButton` — **порт ядра**: data-
  и компонентные ряды, separators/labels, reserve-icon, selection
  `check`/`fill`, `danger`/`current`, disabled-reason через Tooltip,
  ShortcutKeys, footer-группа, `children`-ряды, submenu side-card/single-page
  layout (menu-submenu-position: сбоку, если помещается, иначе back-row-страница;
  hover/ArrowRight), клавиатурный walk
  (Arrow/Home/End, Escape с возвратом фокуса, Tab-семантика), outside-
  dismissal + iframe-blur, autoFocus, `copyOnPointerLeave` grace 200 мс,
  portal-позиционирование с `minWidthFromAnchor`/`anchorPoint`, dense/compact;
  `submenuBackLabel`/back-row; reference-выбор layout'а
  `menu-submenu-position.ts` (side-карточка, если помещается сбоку, иначе
  single-page с non-selecting back-row); hover-grace 200 мс между родительской
  и дочерней карточками; `MenuGroup`+`observeStickyMenuGroups` (sticky
  заголовки групп через Intersection/ResizeObserver) — портированы;
  `Tooltip` — **полный порт**: label-резолвер,
  hover/focus-триггеры с независимыми задержками, `openOnClick`-pinning,
  Escape/Tab/outside-dismiss, `onlyWhenClipped`, `maxWidth`, portal,
  nested-suppression, `ShortcutKeys`, детерминированный placement-engine
  (reference `tooltip-placement.ts`: side → opposite → perpendicular, viewport
  clamp) и `pointerModality` (reference `input-modality.ts`);
- **иконки**: все **204** reference-экспорта `Icon*` сгенерированы из
  upstream `icons/artwork.ts` — те же SVG-пути/stroke (regular 1, medium 1.3),
  инлайн вместо document-спрайта; для неизвестных `Icon*` остаётся Proxy-global.

**Store-seats (C3.1).** Host-модуль `@deepseek-ai/dsh-client-store` публикуется
в module table (reference `packages/client/store`): `createSnapshotStore` и
`defineStore` (init + actions, baked callback'и, `shallowEqual`); `zod`/`immer`
семантика воспроизведена plain deep-copy draft'ом, `persist` с раунда 220 (C3.2) действительно пишется в page-storage через
шелл (ключ `dshr.store.<plugin>.<key>`; кадр с opaque origin своего storage
не имеет, гидрация асинхронная и локальная мутация её выигрывает). Регистрация слота может объявить `store: handle`
или фабрику; фрейм создаёт instance на scope-key (`session` → id сессии) и
передаёт компоненту `useStore(selector, eq)` + `actions`, а
`inject`-фабрика для session-scope получает `(sessionId, actions)`.

**Fallback-маршруты (C1.5).** `webServer.registerFallback(handler)` реализован
как в reference (одно fallback-место; второй владелец — ошибка); dshr
проксирует в fallback только не-зарезервированные пути; `registerUpgrade`
(WebSocket) поддержан с C4.2 (раунд 104): exact-path таблица upgrade-маршрутов
и туннель upgraded-соединения.

**ownerProps plumbing + chat/turn-модель (C4.1).** Shell передаёт render-site
owner props в кадр (`?ownerProps={...}` → `window.__DSHR_FRAME__.ownerProps`),
значения валидируются как JSON-объект и мержатся в props после store/seat
share, как в reference `PropsRuntime`. Реальные сайты:
`sidebar.session.action` → `{wide}`; `message.action` для user-сообщений →
`{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`);
`composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns},
pendingInteraction:null}`. Chat/turn-модель: user-сообщение открывает новый
turn, ordinal едет в `data-turn` и owner share. Chain-слоты электятся:
bridge вызывает `select(ownerProps)` регистрации, при `false` кадр ничего не
рендерит и репортит `chain-unselected`. Owner props с функциями доставляются callback-мостом C4.2
(`{"$callback":"<name>"}` → функция → `ctx.action("callback", ...)`):
`settings.section.close` закрывает настройки, `openFile` открывает инспектор
`/v1/workspace/file`, `inspectCall` — инспектор tool-call'а. Полный chat-view
(C4.2) монтирует `conversation.chat.node` и остальные conversation-слоты на
узел; два core-узла чата (`user`/`assistant-step`) рендерит сам шелл.

`JsonBlock` портирован из reference (collapsible, cap 20 000 символов,
`truncatedLabel`). `MarkdownText` — API-совместимый dependency-free рендерер:
принимает `text`/`labels`/`variant`/`omitHtml`/`textInteractionSource`/
`fileMentions`/`pathImages`, рендерит GFM-подмножество (заголовки, абзацы,
списки, fenced code, blockquotes, hr, inline bold/italic/strike/code/links/
images с sanitize URL; raw HTML не рендерится), но **не** upstream-стек
mdast/micromark/shiki/KaTeX/footnotes. Остаются расширения dshr (не из
reference): `Spinner`, `useAnchoredPosition`. `writeClipboard` и `useDismissOnOutsidePointer`
портированы по reference-алгоритмам.

### Слот-контракт по референсному каталогу (C1.3, SlotMap-semantics)

Регистрация слотов теперь проверяется по **реальному каталогу DSH**, а не по
рукописному списку: `crates/cordis/src/slot-catalog.json` сгенерирован из
`deepseek-ai/deepseek-harness` (`packages/extensions/cordis-client-runner/
src/client/slot-catalog.ts`, коммит `39163dd`) — 122 слота с `kind`
(`single`/`list`/`keyed`/`chain`/`hoc`), `scope`
(`root`/`session`/`session-maybe`), framework standard-kit и флагом
slot-`inject`. Host-страница публикует его как `window.__DSHR_SLOT_META__`.

Правила регистрации повторяют reference `SlotCore`:

- неизвестный слот → `slot "<name>" is not declared` (исключение — dshr
  extension-пространства `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*`);
- `keyed` требует `key`, `list`/`hoc` — `id`, `chain` — `select`;
- вторая регистрация в ту же ячейку (`single` — слот, `keyed` — key, иначе id)
  с **тем же `priority`** бросает ошибку; другой `priority` затеняет
  (рендерится меньший);
- регистрация может **объявлять дочерние слоты**:
  `children: { "my.slot": { kind, scope } }` — объявление живёт вместе с
  записью и каскадно снимается (вместе с регистрациями внутрь), это
  разблокировало собственные слоты `dsh-mnemon`;
- `ctx.slots.inject(key, factory)` ждёт **объявления** слота (reference
  semantics) и перезапускается при его появлении, а не просто «когда сервисы
  готовы»;
- shell получает только **победителей** ячеек: `single` — один, `keyed` —
  по одному на ключ, `list`/`chain`/`hoc` — все слои в порядке
  (priority → order → регистрация);
- props компонента собираются как в reference:
  `standard-kit` (hooks из каталога; нереализованные остаются вызываемыми и
  возвращают `undefined`, `sessionId` — из host-state) → seat
  `inject` → **ownerProps** (из `window.__DSHR_FRAME__.ownerProps`) → `t`.

`hoc` вкладывает `children` через якоря родительского кадра
(`renderSlot`/`anchor`/`anchor-size`); owner props с функциями доставляются
callback-мостом; chain обслуживает единый owner-renderer (`ChainHost`: один
кадр-кандидат, `select` → `matched`), поэтому несколько `select === true` не
рендерят несколько кадров; chat-view монтирует conversation-слоты на узел, а
два core-узла (`user`/`assistant-step`) рендерит сам шелл. Chain-элекция и
реальные owner shares (`wide`, `message.action`, `ComposerChainProps`) — C4.1;
store-seats — C3.1. Актуальные границы — [TECH-DEBT.md](TECH-DEBT.md).

### Settings store и `configForms` (C5.6)

`<home>/cordis/config-forms/<entry>.json` (`{value, revision}`) — общий
документ host-половин и сервера. С C5.6a сервер отдаёт его как источник
истины: `GET /v1/config-forms/{entry}` возвращает
`{status, value, base, user, revision, writable}`, `POST` принимает
`{ops:[{op:"set"|"unset", path, value}], expected_revision}` и пишет атомарно;
устаревшая ревизия — `409`. Доступ — bearer или `x-dshr-internal-token`.
Browser-половины живут на этом store через host-relay (C5.6b): кадр не имеет
ни токена, ни сети, поэтому `configForms` шлёт `config-form-read`/`-mutate`
шеллу, а шелл отвечает `config-form-snapshot` после запроса к
`/v1/config-forms/{entry}`. Имя файла — percent-encoding entry по правилу
`encodeURIComponent` (scoped id `@scope/name` → `%40scope%2Fname.json`), поэтому
сервер, sidecar и web-relay адресуют один документ; whitespace/control в entry
отклоняются (`404`). Правки переживают reload кадра, локальный snapshot
обновляется только из ответа, устаревшая ревизия отклоняется. Host-половина
пишет файл напрямую, но оба писателя берут один `<file>.lock` (`create_new`,
ожидание до 2 с; server — `503` по таймауту, sidecar — `false`), а sidecar
перед mutate перечитывает диск и сверяет fence с реальной ревизией; `revision`
пишется числом (старые строковые документы сервер тоже читает).

### Host-сервис `pluginManager` (C5.5)

Host-половина получает `ctx.get('pluginManager')`: `list()`/`listBundles()` и
`status()` читают реестр, `setPluginEnabled(name, enabled)`,
`installBundle(spec)` и `removeBundle(name)` меняют его. Вызовы идут на
серверные `/v1/plugins/*` с per-run `x-dshr-internal-token` из
`<home>/cordis/host.json`; пользовательский bearer-токен плагину не выдаётся.
Возвращается JSON сервера, ошибки — `{ok:false, error}`. Это **фасад** над
CLI-операциями dshr (`plugin npm add/remove/enable/disable`), а не порт
upstream `PluginManager`: bundle-патчи, registry-планы, `approvedBuilds`/`pendingBuilds`
(dshr-политика сборок — `build-policy.json`, не pnpm) и
version-exemptions pnpm-движка не воспроизведены. Резолвер пакетов при этом
pnpm-совместимый в объёме t8 (registry, алиасы, `workspace:`, `file:`/`git`
включая транзитивные, lock/offline, собственный формат lock вместо
`pnpm-lock.yaml`).

### Затенение встроенного рендера ядра (C5.1)

Встроенный рендер `conversation.chat.node` — такая же запись keyed-ячейки, как
регистрация плагина, с приоритетом `CORE_RENDERER_PRIORITY = 0`:

- плагин затеняет встроенный рендер **только `priority < 0`** (reference
  `dsh-genui` регистрирует `assistant-step` с `priority: -1`); регистрация с
  приоритетом по умолчанию оставляет встроенный вид и документирует намерение;
- затеняются только `keyed`-ячейки (`conversation.chat.node` по ключу узла);
  `single`-ячейки шелла остаются shell-owned;
- **builtin-capture (t3, 17.12.2026)**: встроенные виды чата — записи SlotMap
  кадра: 16 видов `conversation.chat.node` на `priority: 0` и
  `conversation.chat.reasoning.body` на `priority: 100`. `slots.entries()`
  отдаёт их reference-формой (`component`, `options`, `inject`, live
  `children`), `entriesOfSlot()` — shadowing-heads по ячейкам. Плагин затеняет
  ячейку с `priority < 0` и захватывает builtin-компонент (так делает
  `dsh-genui` для reasoning); регистрация на priority 0 в занятую builtin-ячейку
  — ошибка SlotCore. Builtin-записи не публикуются шеллу как плагинные слоты;
  шелл рендерит свой Leptos-builtin, пока ячейка не затенена, а захваченный
  builtin-компонент кадра рендерит node-данные из owner props ([ADR-042](adr/042-c-full-phase.md));
- при отсутствии плагина ячейка всегда рендерится шеллом (инвариант I1
  ADR-042); **упавший кадр-победитель** возвращает встроенный вид: шелл помнит
  `error` по токену кадра (`renderer_errors`) и резолвит ячейку в builtin, а
  строка получает `data-renderer-state="builtin|plugin"` и
  `data-renderer-token` для диагностики. Пустой рендер (null-компонент) — это
  решение плагина, а не отказ: reference его не подменяет встроенным видом.

### Slot-level `inject`, generators и `configForms` (C1.2)

Реальные settings-плагины используют контракты слотов, которых не было в
C-lite:

- **seat `inject`**: `ctx.slots.register({ name, inject: () => ({...}) }, Component)`
  — возвращённые props добавляются компоненту при монтировании; если фабрика
  бросила (зависит от отсутствующего host-сервиса), компонент рендерится
  деградированно, а плагин не помечается упавшим (событие пишется в лог кадра);
- **Cordis-генераторы**: фабрики `slots.inject`, `ctx.inject` и `ctx.effect`
  могут быть `function*`; тело выполняется, все `yield`-disposer'ы
  сохраняются, а при teardown вызываются в обратном порядке. Это разблокировало
  `dsh-plugin-studio`, который регистрирует вкладки генератором;
- **`configForms`**: `ctx.get('configForms')`/`ctx.configForms` отдаёт
  `get(entryId)` с формой (`getSnapshot`, `subscribe`, `mutate(ops, revision)`).
  В кадре это view серверного store через relay шелла (`config-form-read`/
  `config-form-mutate`), поэтому правки переживают reload; host-половинам
  bootstrap даёт файловый вариант (`<home>/cordis/config-forms/<entry>.json`),
  общий `<file>.lock` и revision-fence.

Эффект: `dsh-plugin-studio` рендерит реальные вкладки в Settings
(`settings.plugins.tab`, свой CSS, честные error-состояния при отсутствии
host-маршрутов), а `dsh-plugin-debugging` — карточку настроек в Plugins
(`plugins.bundle.config`) с рабочим переключателем и сохранением в форме.

### Общая модульная таблица хоста (`dsh.client.host_modules`)

Половина может попросить общий рантайм хоста (тир B, [ADR-040](adr/040-react-client-half.md)):

```json
{ "dsh": { "client": {
  "platform": "web",
  "entry": "client.js",
  "host_modules": ["react", "react-dom/client"]
} } }
```

Доступные id: `react`, `react/jsx-runtime`, `react/jsx-dev-runtime`, `react-dom`,
`react-dom/client` — официальный `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4`
(React 19.3.1, `dshr_cordis::client::HOST_RUNTIME_VERSION`) — и вендоренные
официальные `@deepseek-ai/dsh-client-ui-*` (14 пакетов ядра, см. ниже); неизвестный
id отклоняется при discovery. Контракт `dsh.client.runtime`/`host_modules` версии
`1.2` публикуется в `/v1/health.client_contract`; `/v1/plugins/clients` отдаёт
`runtime_bytes`/`runtime_sha256`.

Как это работает:

- host-страница кадра добавляет до бандла classic-скрипт
  `<script src="/v1/runtime/react-19.3.1.js" data-dshr-shared-runtime="1"></script>`;
  это единственный артефакт на страницу, браузер кэширует его
  (`Cache-Control: public, max-age=31536000, immutable`) и получает
  `X-DSHR-Runtime-Sha256`; лимит `dsh.client.runtime` — 8 МиБ, проверяется уже на
  discovery;
- рантайм публикует id в `window.__DSHR_MODULES__`, поэтому `require("react")` /
  `require("react-dom/client")` работают в module-table бандлах; plugin-shipped
  `dsh.client.runtime` (если объявлен) выполняется после и может переопределить
  записи;
- JS-реалм у каждого iframe свой, поэтому рантайм исполняется в каждом кадре;
  «одна версия на страницу» — это один версионированный артефакт и одна загрузка
  по сети, а не общий JS-контекст;
- CSP кадра остаётся жёстким: `default-src 'none'`, внешняя сеть запрещена; из
  сети разрешены только origin сервера — `script-src ... <origin>` и
  `connect-src <origin>`; кадры без `host_modules` полностью network-free
  (`connect-src 'none'`). Для eval-based бандлов есть opt-in
  `--allow-unsafe-eval` (default off): `'unsafe-eval'` только в `script-src`
  кадра плагина, shell не затрагивается, `/v1/health.unsafe_eval` отражает флаг.

Единый shell-контекст (`shell-context` v1): шелл — единственный владелец состояния
(тема, `wide`, текущая сессия, список сессий); мост публикует read-only
`ctx.get('shellContext')` (`getSnapshot`/`subscribe`) и хук `useShellContext`;
`host-state` принимается как алиас. Границы C-full (актуализировано t2/t3):
вендорены 38 официальных ui-пакетов (14 ядра + 24 feature), решения владельца по
29 оставшимся reference-пакетам лежат в
`crates/server/assets/vendor/decisions.json`; builtin-capture реализован (t3,
17.12.2026), автоматический golden-diff — принятая граница; официальный shell — штатный на `/` и в desktop (t4, 17.12.2026), Leptos —
fallback на `/legacy`; plugin-кадры и слоты монтируются и в официальном shell
через его SlotCore (t16, 17.12.2026); `/next` и
`/conversation-probe?demo=shell` — alias/probe.

### C-lite: React-компоненты слотов, host-hooks и design-system шим

Если у кадра есть host React (`host_modules` содержит `react`), мост переключается
на **референсный контракт рендера**: значение, переданное в
`ctx.slots.register(entry, Component)`, трактуется как React-компонент (функция
или класс), а не как imperative-колбэк `render(element, props)`. Компонент
получает props:

| Prop | Значение |
|---|---|
| `theme`, `wide` | текущая тема и признак широкого сайдбара (обновляются) |
| `slot`, `id`, `plugin`, `context` | как в imperative-режиме; `context` — из `mode=slot` |
| `useTheme()` | React-хук текущей темы |
| `useSession()` | React-хук текущей сессии (`{id, title}` или `null`) |
| `useSessions(selector?)` | React-хук списка сессий |
| `useHostState(selector?)` | React-хук всего host-state |

Host-state приходит от шелла сообщением `host-state` (`theme`, `wide`, `session`,
`sessions`) при `ready`, смене сессии/списка и темы; компонент перерисовывается
сам, без ремоунта кадра. Ошибка рендера ловится error boundary: в регионе
появляется `Plugin render error: …`, а шелл получает `error`.

Сервисы в мосте (C-lite; неизвестное имя — `undefined`):

- `ctx.get('sessions')` — `currentProvideInfo.getSnapshot()/subscribe`, `get(id)`,
  `list()` (подмножество референсного сервиса, без проекций);
- `ctx.get('slots')` / `ctx.slots` — реестр (`inject`/`register`/`remove`/`list`,
  `entries(key)`/`entriesOfSlot(region)`) плюс референсные
  `subscribe(region, listener)`/`getVersion(region)` для плагинов, которые
  сверяют собственные shadow-регистрации;
- `ctx.get('locale')` / `ctx.locale` — сервис с `getSnapshot()` →
  `{active, locale}`, `register(ns, dicts)`, `subscribe(listener)` и `bind(ns)`
  (возвращает `t(key, params)`). Активный язык следует `ui.language` шелла
  (ru/en, t12/FP-8) через `host-state.language`; смена языка в Settings меняет
  фреймы без перезагрузки. Отсутствующие ключи активного языка падают в
  английский, неизвестные ключи остаются ключом;
- `ctx.inject(deps, callback)` — референсный fiber-хелпер: `callback(inner)`
  вызывается только если **все** зависимости резолвятся, иначе не вызывается
  (опциональные интеграции `betterSidebar`/`sidebarRight`/`webTerminals` и т.п.
  просто не монтируются — именно на такую деградацию рассчитаны DSH-плагины).

Последняя ошибка кадра доступна изнутри как `window.__DSHR_LAST_ERROR__`
(`{message, stack}`) — это упрощает разбор несовместимости реального плагина.

**Дизайн-система:** кадры получают вендоренные официальные `@deepseek-ai/dsh-client-ui-*` (38 пакетов: 14 ядра (`ui-primitives`, `ui-theme`, `ui-slots`, `ui-renderer`, `ui-layout`, `ui-sidebar`, `ui-workspace`, `ui-conversation`, `ui-chat`, `ui-context-menu`, `ui-shortcuts`, `ui-responsive`, `ui-session`, `ui-react`) и все 24 feature-пакета; React 19.3.1) и design-токены `--dsw-*`; принятые границы и решения владельца по оставшимся 29 reference-пакетам — в `crates/server/assets/vendor/decisions.json` (`reference-ui-packages.txt` — 67 пакетов: 38 вендорено, 28 equivalent-in-shell, 1 external-boundary AB-2), неизвестные компоненты не обещаются. `React.memo`/`forwardRef` принимаются как тип слота; keyed-регистрации без `id` получают `<slot>:<key>`, `ctx.get('slots').entries(key)` отдаёт референсную форму; локаль — `ctx.locale.register`/`t()`, таймеры снимаются с фреймом.

**Conformance (n=11):** реальные MIT-плагины с upstream-клиентской половиной без
изменений (в манифесте только `host_modules`):

- `@kt11/dsh-deepseek-balance@0.2.1` — React-карточка в `sidebar.footer.action`,
  свой CSS, popup по клику; **host-половина настоящая** (не заглушка): её
  маршруты `/dsh-balance/deepseek` и `/dsh-usage/*` отдаются через C1-proxy.
  Без ключа карточка показывает собственную ветку `not-configured`, с ключом в
  окружении — реальный баланс; usage-маршруты, зависящие от сервисов сессий,
  пока отдают пустые данные (ограничение C1);
- `dsh-remote@1.1.2` — регистрирует React-слоты в `conversation.session.header.*`,
  `sidebar.workspaces.directoryFlow`; активируется без ошибок, опциональные
  сервисы (`betterSidebar`, `sidebarRight`, `webTerminals`) отсутствуют и
  интеграции не монтируются — штатная деградация;
- `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` — плавающий бейдж в
  `shell.overlay` с `ctx.effect`/`ctx.interval`/`ctx.locale`;
- `dsh-genui@0.3.3` — тумблер GenUI в `conversation.input.left`, регистрации
  через `React.memo` и keyed-слот `conversation.chat.node`;
- `dsh-session-superagent@0.10.12` — composer dock (`conversation.composer.dock`);
- `dsh-mnemon@0.5.46` — крупный multi-region плагин; активируется и публикует
  слоты, сверяет собственные shadow-регистрации через
  `ctx.slots.subscribe/getVersion/entriesOfSlot`;
- `@99galaxy/dsh-plugin-market@1.2.2` — запись в sidebar; использует только
  `react`; `dsh-plugin-codegraph-panel@0.6.5` — панель в `settings.section`;
  `@goodandready/dsh-plugin-notify@0.4.9` — строки в `plugins.item` /
  `plugins.row.config`.

Все одиннадцать fixture лежат в `crates/cordis/tests/fixtures/` (sha256 в
`package.json`). `@michengai/dsh-archive-manager` требует `unsafe-eval` в CSP
(opt-in `--allow-unsafe-eval`, по умолчанию выключен; в n=11 не входит);
`@michengai/dsh-skills-manager` не воспроизводит прежнего падения с раунда 222
(TECH-DEBT) и получает сервис `skills`.

C-full закрыт в объёме local owner-scope parity (t8, 16.12.2026): design-system и SlotMap-остаток больше не «ждут тира C» — вендорены официальные пакеты ядра и реализованы shell-context, owner-renderer, store-seats, `hoc`-якоря и полный chat view; принятые границы (`/` и desktop — официальный React-shell с t4, plugin-кадры/слоты в нём — t16 17.12.2026, Leptos — fallback `/legacy`; golden-diff — ручной; все 24 feature-пакета вендорены t2 17.12.2026; builtin-capture реализован t3 17.12.2026) зафиксированы в [C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.md) и [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md).

Маршруты:

- `GET /v1/plugins/clients` — список половин (`name`, `package`, `platform`,
  `entry`, `bundle`, `immediately`, `inject`, `runtime`) и ошибки разбора;
- `GET /v1/plugins/{name}/host?token=…&theme=light|dark[&frame=…&mode=registry|slot&slot=…&id=…&context=…]`
  — host-страница для `<iframe sandbox="allow-scripts">`; токен нужен только для
  её выдачи. `frame` — непрозрачный токен шелла (эхо в сообщениях), `mode=slot` +
  `slot`/`id`/`context` — рендер одной регистрации; невалидные значения → 400.
  Если у половины есть `dsh.client.runtime`, его исходник встраивается в страницу
  перед бандлом;
- `GET /v1/plugins/{name}/asset/{capability}/{path}` — файлы пакета по capability
  (без bearer-токена; путь канонизируется и не выходит за пакет; ≤ 8 МиБ);
- `GET /v1/runtime/react-19.3.1.js` — общий модульный рантайм (React 19.3.1 +
  `bootstrap.js`); публичный, `immutable`-кэш, `X-DSHR-Runtime-Sha256`; исходники и
  контрольные суммы — `crates/server/assets/runtime/` (`scripts/check-runtime-assets.sh`);
- `GET /v1/plugins/{name}/client.js?token=…` — бандл отдельным файлом для отладки;
- deep link `/?token=…&plugin=demo` открывает панель; страница подключается
  автоматически, когда токен есть в URL или localStorage.

Ограничения: `dsh.client.external` не подключается — бандл самодостаточен или берёт модули из `dsh.client.runtime`/`host_modules`; произвольная инъекция в DOM шелла недоступна (только регионы из таблицы); `ownerProps`/hooks/chain/hoc-семантика реализована в объёме C-full (t8), все 24 официальных feature-пакета вендорены (t2), но их монтирование в шелле по умолчанию — объём t4; контракт 1.2 и checksum описаны в `/v1/health.client_contract`.

### Установка npm-плагинов

```sh
dshr plugin npm add cordis --name cordis-core
dshr plugin npm add @scope/plugin@1.2.3
dshr plugin npm update [name]
dshr plugin npm remove name
dshr plugin npm list
dshr plugin list --all        # MCP + Cordis + WASM в одном списке (--json для машинного вывода)
```

Управление установленными Cordis-плагинами без удаления:

```sh
dshr plugin npm disable <name>
dshr plugin npm enable <name>
```

Поиск по реестру npm и метаданные:

```sh
dshr plugin npm search cordis
dshr plugin npm search cordis --limit 5 --json
dshr plugin npm info cordis
```

Пакет ставится в `<home>/cordis/packages/<profile>/<name>` (для `default` — без
подкаталога профиля); запись `plugins.cordis`
(entry — абсолютный путь к каталогу пакета, `enabled: true`) пишется в user config, а
при `--profile <name>` — в `<home>/profiles/<name>/profile.yaml`. Так же ведут себя
`plugin add/remove` для MCP.
Для `file:` и git-спеков имя берётся из `package.json` пакета; `--name` задаёт
имя конфига (для legacy URL-спек он нужен и тогда, когда имя не выводится из
спеки). После установки конфиг
подхватывает watcher (или `POST /v1/plugins/reload` / кнопка Reload).

## Sidecar

Sidecar-плагины используют MCP (stdio или Streamable HTTP) — отдельный протокол не нужен:

```sh
dshr plugin add fs --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
dshr plugin add remote --url https://mcp.example.com/mcp
```

Инструменты: `mcp__<server>__<tool>`, resources/prompts — как в [MCP](MCP.md).

## Ограничения

- Два ABI: legacy JSON core-модуль на wasmi и component model/WIT на wasmtime (оба — JSON через строку).
- WASM: нет hot reload (перезагрузка только рестартом), нет кэша грантов; memory cap, sha256 и Ed25519-подпись есть, но нет отзыва ключей и прозрачного журнала (CT-подобного) — принятая граница t9/AB-5.
- Cordis: hot reload есть (watcher + endpoint), capability-гранты есть; клиентская половина — 38 официальных вендоренных ui-пакетов (14 ядра + 24 feature; React 19.3.1), контракт 1.2, shell-context v1, SlotMap/owner-renderer/store-seats, conformance n=11; оставшиеся 29 reference-пакетов — решения владельца (28 equivalent-in-shell, 1 AB-2), `/` и desktop — официальный React-shell (t4), Leptos — fallback `/legacy`; golden-diff — принятая граница, builtin-capture реализован (t3); host-сервисы/config/thread — эквиваленты с границами (t5/t6), pnpm-менеджер (bundle-патчи/registry-планы/version-exemptions) не портирован, резолвер пакетов — pnpm-совместимый (t8).
- Установка: собственный резолвер с CAS/lock/npm-алиасами, `workspace:` (в локальном монорепозитории и rewrite для registry), `file:`/`link:`/`portal:` и git-спеками (включая транзитивные git-зависимости); legacy `npm` fallback — только для `http(s)://…tgz` и root `workspace:`; lifecycle — `build-policy.json` (только opt-in); native addons — opt-in.
- Market: format-1 индексы (http(s)+git), preview/confirm, официальные bundles (1 совместимый), DSH API-профиль `0.3.0-rc.4` из `dsh-api-profiles.json` (`engines.dsh` — advisory, блокируют только известные отсутствующие host-capabilities с явным `force: true`); отзывы — локальные + peer-to-peer фиды `plugins.review_federation` (центрального сервиса нет).
- Sidecar не имеет отдельного manifest-формата — конфиг MCP.
- Внешних блокеров нет: Windows Authenticode и Apple Developer ID не планируются (решения владельца, личное использование; B1/B2 сняты); полный реестр — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md).

## Клиентские контракты после t8 (16.12.2026)

- **Версия контракта.** Контракт `dsh.client.runtime` / `dsh.client.host_modules`
  версии `1.2` (bridge protocol `1.2`, major `1`) публикуется в
  `GET /v1/health` → `client_contract`: `version`, `major`, `bridge_protocol`,
  `host_runtime_version`, `host_modules`, `runtime_max_bytes`,
  `host_runtime_sha256`, `branches` (`plugin_runtime`/`host_modules` — обе
  `active`), `signature: "package-integrity"`. Кадр видит версию в
  `window.__DSHR_CLIENT_CONTRACT__` и `ctx.contract`.
- **Размер и checksum.** `dsh.client.runtime` ограничен 8 МиБ уже на discovery
  (и повторно при выдаче host-страницы); discovery публикует `runtime_bytes` и
  `runtime_sha256` в `GET /v1/plugins/clients`. Артефакт общего рантайма
  отдаёт `X-DSHR-Runtime-Sha256`, тот же digest есть в `/v1/health`.
  Отдельной подписи JS-runtime нет: целостность обеспечивается пакетом
  (npm/integrity) и checksum; это записанная граница.
- **План устаревания.** Обе ветки остаются активными; удаление ветки —
  только вместе с bump major-версии контракта и отдельным ADR. Legacy-имя
  сообщения `host-state` принимается мостом как алиас `shell-context`.
- **`dsh.client.external`.** Явно не поддерживается: discovery возвращает
  ошибку «dsh.client.external is not supported: the client half must be
  self-contained …» (AB-3). Бандл самодостаточен или использует
  `dsh.client.runtime`/`host_modules`.
- **Единый shell-контекст.** Шелл — единственный владелец состояния и шлёт
  кадрам `shell-context` (`version: 1`, `source: "shell"`: тема, `wide`,
  текущая сессия, список сессий). Мост публикует read-only сервис
  `ctx.get('shellContext')` (`getSnapshot`/`subscribe`, без `mutate`) и хук
  `useShellContext(selector)`; `ctx.get('sessions')` и остальные host-hooks
  читают тот же store. Локальной мутируемой копии в кадре нет.
- **Design-system vendor.** Вендорены 38 официальных ui-пакетов: 14 ядра
  (primitives/react/theme/slots/renderer/layout/session/sidebar/workspace/
  conversation/chat/context-menu/shortcuts/responsive) и все 24 feature-пакета
  (`ui-account-notifications` … `ui-workflow-run`) версии `0.2.3-alpha.4` c
  LICENSE, checksums, README.dshr.md и provenance в `decisions.json`. Пинованный
  список reference (`reference-ui-packages.txt`), решения владельца по оставшимся
  29 пакетам (`decisions.json`: 28 equivalent-in-shell, 1 external-boundary AB-2)
  и гейт `scripts/check-vendor-inventory.py` лежат в
  `crates/server/assets/vendor/`; `scripts/vendor-ui-smoke.mjs` материализует
  entry каждого вендоренного пакета. Отсутствующие feature-пакеты не обещаются.

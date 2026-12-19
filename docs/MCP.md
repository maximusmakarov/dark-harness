Русский | [English](MCP.en.md)

# MCP

Поддерживаются два транспорта: stdio и Streamable HTTP. Инструменты получают имена `mcp__<server>__<tool>`; для каждого сервера также регистрируются `mcp__<server>__list_resources` и `mcp__<server>__read_resource`.

## stdio

```yaml
mcp:
  servers:
    - name: filesystem
      command: npx
      args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
```

## HTTP

```yaml
mcp:
  servers:
    - name: remote
      url: "https://mcp.example.com/mcp"
      headers:
        Authorization: "Bearer ${TOKEN}"
      oauth:
        token_url: "https://auth.example.com/token"
        client_id: "dshr"
        client_secret: "${CLIENT_SECRET}"
        scope: "mcp"
```

`${TOKEN}` не раскрывается автоматически — подставьте значение через переменную окружения или конфиг-профиль. Клиент отправляет `Accept: application/json, text/event-stream`, поддерживает JSON и SSE-ответы, запоминает `Mcp-Session-Id`.

Для HTTPS-сервера с внутренним/самоподписанным CA задайте путь к PEM в поле `ca_bundle` у сервера: дополнительные корни добавляются к встроенным; остальные HTTPS-серверы не затронуты.

## CLI

```sh
dshr plugin add filesystem --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
dshr plugin add remote --url https://mcp.example.com/mcp
dshr plugin list
```

## Ресурсы и prompts

- `mcp__<server>__list_resources` — список `uri/name/description`.
- `mcp__<server>__read_resource` — чтение по `uri` (текстовые contents; binary помечается).
- `mcp__<server>__list_prompts` — список prompts и их аргументов.
- `mcp__<server>__get_prompt` — получить prompt по имени (`name`, `arguments`) и вернуть сообщения.

## Sampling

Сервер может запросить генерацию через `sampling/createMessage` по stdio или HTTP. Для HTTP клиент держит GET-SSE поток и отвечает POST-ом; capability объявляется только при наличии провайдера. Harness вызывает модель и возвращает:

```json
{"role":"assistant","content":{"type":"text","text":"..."},"model":"...","stopReason":"endTurn"}
```

HTTP sampling работает через GET-SSE вне клиентского вызова; stdio — во время ожидания ответа.

## Границы

- Elicitation: stdio-серверы могут вызвать `elicitation/create`; вопрос уходит в активный интерфейс (TUI-модалка / Web-диалог), ответ возвращается как `accept`, отмена — `decline`. Поддержаны строковые поля (в т.ч. `enum`); HTTP: elicitation обрабатывается и в POST-ответе (SSE), и в фоновом GET-SSE потоке, пока активен вызов инструмента; вне вызова запрос получает `decline`.
- OAuth: client-credentials при подключении, затем `refresh_token` по истечении `expires_in` (запас 30 с) и однократный retry после `401`. Если сервер вернул новый `refresh_token`, он сохраняется; `scope` передаётся в обоих grant-ах.
- GET-SSE используется для HTTP sampling; прочие server-notifications игнорируются.
- Prompts поддерживаются для stdio и HTTP.
- HTTP-сессия живёт в памяти клиента; реконнект — новый `initialize`.

## Песочница

stdio-серверы по умолчанию запускаются в платформенной песочнице
(Seatbelt/Landlock/AppContainer). Политика задаётся на сервер:

```yaml
mcp:
  servers:
    - name: filesystem
      command: npx
      args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
      sandbox:
        mode: workspace-write   # read-only | workspace-write | danger-full-access
        network: allow          # по умолчанию allow на macOS/Linux, deny на Windows
```

- `workspace-write` (по умолчанию) разрешает запись в workspace, temp и выданные
  roots; `read-only` запрещает запись; `danger-full-access` — явный opt-out:
  сервер запускается вне песочницы и печатает предупреждение.
- `network` по умолчанию `allow` на macOS/Linux и `deny` на Windows
  (AppContainer не выдаёт сеть). Явный `network: allow` на Windows отклоняется
  fail-closed с предупреждением; молчаливого ослабления политики нет.
- Если backend недоступен (старое ядро Linux без Landlock, нет `sandbox-exec`),
  сервер не запускается: печатается предупреждение, а MCP-сервер пропускается.
  `sandbox.mode: danger-full-access` — единственный способ явно отключить
  песочницу.
- HTTP-транспорт — удалённый endpoint; локального процесса для изоляции нет,
  `sandbox` для него игнорируется.
- На Windows AppContainer читает только выданные roots, поэтому dshr выдаёт
  read-only доступ к каталогу команды (или каталогам `PATH` для команды без
  пути), `cwd` и workspace. На macOS/Linux действует политика чтения t10:
  `sandbox.read_scope: protected` по умолчанию закрывает секретные пути/имена
  (`.env`, `credentials.json`, `~/.ssh`, …), оставляя системные каталоги,
  кэши и workspace; `sandbox.allow_read`/`deny_read`/`deny_names` настраивают
  набор, `unrestricted` — явный opt-out ([LIMITATIONS](LIMITATIONS.md) §2.3).
- На проверенной Windows 11 24H2 VM AppContainer запускал системные бинарники
  (`cmd`, `curl`), но отказывал в исполнении пользовательских/скопированных
  `.exe`, включая Node и `npx` (см. отчёт
  [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.md)).
  Такой сервер не стартует fail-closed с явным предупреждением; молчаливого
  запуска вне песочницы нет, `sandbox.mode: danger-full-access` остаётся
  единственным явным opt-out.
- MCP-серверы остаются доверенным пользовательским кодом (OR-4): песочница
  ограничивает последствия, но не делает недоверенный сервер безопасным.
  `dshr plugin add` печатает выбранную политику, а при opt-out или недоступном
  backend — явное предупреждение.
- ACP применяет ту же политику по умолчанию к stdio-серверам, которые передаёт
  редактор; встраиваемый хост может явно передать `Unconfined`, только если
  изоляцию обеспечивает сам.

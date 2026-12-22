Русский | [English](2026-12-21-market-install-stall.en.md)

# Маркет: зависание установки `@nanmicoder/dsh-agent-teams` (2026-12-21)

## Симптом

Нажатие «Установить» для `@nanmicoder/dsh-agent-teams@0.1.34` оставляет
надпись «Установка @nanmicoder/dsh-agent-teams…» без прогресса. В логе
`~/.dshr/desktop.log` (18:56–18:57Z) запущены два параллельных
`dshr plugin npm add … git+https://github.com/NanmiCoder/dsh-agent-teams.git#1a75…`.
Они застряли в `git … index-pack`; один запрос закончился HTTP 500 через
2.046 с с exit code 2, а процесс установки остался сиротой после закрытия
приложения.

Проверка сети: `git ls-remote` работает, но shallow git clone не завершился
за 120 с; codeload ZIP скачал 8.7 МБ за 120 с. Tarball npm 0.1.34 —
5.4 МБ за 0.6 с, `dshr plugin npm add '@nanmicoder/dsh-agent-teams@0.1.34'`
в временном home — exit 0 примерно за 3 с.

Отдельно: даже после успешной npm-установки этот плагин не загружается в
Cordis: сначала нужны host-модули `@deepseek-ai/dsh-session`,
`dsh-subagent`, `dsh-agent`; с минимальными шимами он падает на
`guardSubagentDelivery`: «unsupported Harness subagent contract (cannot
install complete retired-member guard)». Это соответствует
`docs/COMPATIBILITY.md` §C-full boundary.

## Исправления

1. `plugin_index::install_from_index`: для git-источника, если точный
   `name@version` есть в npm registry, используется он (fast path), иначе
   прежняя git-спецификация.
2. UI: `market.installing`; кнопка «Установить» становится disabled /
   «Установка…» / `aria-busy`; отмена заблокирована на время запроса;
   `installing` сбрасывается в success/error.
3. Сервер: single-flight per `<home> + name + version` — повторный клик
   получает 409 вместо второго `npm add`.
4. `compatibility_for_plugin`: для `@nanmicoder/dsh-agent-teams` preview
   отдаёт `compatible:false` + причину; install по умолчанию отвечает 400 с
   этой причиной. Кнопка «Установить всё равно» отправляет `confirm:true` +
   `force:true` и разрешает установку вопреки предупреждению (host-сервисы
   это не добавляет); текст показан в `dshr-market-incompatible`.
5. Из `~/.dshr/config.yaml` убрана запись `@nanmicoder/dsh-agent-teams`,
   частичный `~/.dshr/cordis/packages/@nanmicoder/dsh-agent-teams` перенесён
   в `/tmp/dsh-agent-teams-partial-20261221-2217`; бэкап конфига —
   `~/.dshr/config.yaml.before-remove-broken-agent-teams.bak`.

## Проверка

- `cargo test -p dshr-server` — 239 passed, 0 failed.
- `web-e2e` на `target/debug/dshr` — 490/490, exit 0.
- `check-doc-pairs.py` — 161 pairs.

Граница: `dsh-agent-teams` не поддерживается (C-full), пока в dshr нет
полноценного DSH subagent contract; другие плагины с git-источником теперь
идут через быстрый npm registry, если версия опубликована.

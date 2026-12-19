Русский | [English](054-full-access-ack.en.md)

# 054. Full access: серверный ack, аудит и видимые опасные режимы (D-4)

- **Статус:** Accepted
- **Дата:** 2026-12-18
- **Влияет на:** server, CLI, API, `/legacy`, PRODUCT-READINESS-PLAN (D-4, C-5, E-2)

## Контекст

`PUT /v1/sessions/{id}/permission` и `POST /v1/sessions/{id}/turns` принимали
`access: "danger_full"` без какого-либо подтверждения: клиент мог включить
полный доступ одной строкой JSON, а сервер не оставлял следа. Опасные режимы
(`--danger`, `--allow-unsafe-eval`, `sandbox.read_scope: unrestricted`) не были
видны из `/v1/health` и `dshr doctor`, `dshr run/serve/tui --danger` не
предупреждали. D-4 требует серверный `acknowledge: "full-access"` для
`danger_full` и обновление `/legacy`/тестов.

## Решение

1. **Ack на сервере.** `PUT /v1/sessions/{id}/permission` с
   `access: "danger_full"` требует ровно `acknowledge: "full-access"`.
   Отсутствие поля или любое другое значение — `400`, состояние сессии не
   меняется, запись в аудит не пишется. Тот же токен требуется для
   `POST /v1/sessions/{id}/turns` с явным `access: "danger_full"`, иначе
   эскалацию можно было бы обойти в обход permission-эндпоинта.
2. **Ack ничего не ослабляет.** Сначала проверяются обычные ограничения:
   read-only сервер по-прежнему отвечает `403` даже с правильным
   `acknowledge`, неизвестный preset/level — `400`, preset-ограничения и
   sandbox-политика не меняются. Ack — подтверждение выбора, а не грант.
3. **Аудит.** Каждое принятое изменение, входящее в `danger_full` или
   выходящее из него, дописывается JSON-строкой в
   `<home>/security-audit.jsonl` (0600 на Unix):
   `{at, event:"permission_change", surface:"server", session, from, to,
   full_access, acknowledge}`. Запрос, оставляющий access прежним (`from ==
   to`), изменением не считается и записи не создаёт: повторный выбор того же
   уровня и preset-only запрос на danger-сессии не аудируются. `POST /turns` с
   реальным изменением access пишет туда же.
   Ошибка записи логируется и не меняет HTTP-ответ. Запуск
   `run`/`serve`/`tui --danger` пишет `{event:"cli_full_access", surface,
   mode:"danger_full", execution:"unconfined", acknowledge:"--danger"}`.
4. **Health-контракт для UI.** `/v1/health` (публичный, как и раньше) получает
   объект `access`:
   ```json
   {
     "mode": "danger_full",
     "full_access": true,
     "unsafe_eval": false,
     "unrestricted_reads": false,
     "acknowledge": { "danger_full": "full-access" },
     "banners": [
       { "code": "full_access", "severity": "danger" }
     ]
   }
   ```
   `banners` содержит только активные режимы: `full_access` (`danger`),
   `unsafe_eval` (`warning`), `unrestricted_reads` (`warning`). Существующие
   `permission_mode` и `unsafe_eval` сохранены для совместимости.
5. **CLI и doctor.** `run`/`serve`/`tui --danger` печатают в stderr явное
   предупреждение до запуска инструментов. `dshr doctor --json` (и
   человекочитаемый вывод) получает секцию `access` с эффективным режимом,
   `read_scope`, списками `unconfined_sandbox`/`native_addons` и `banners`.
   Опасные значения из merged-конфига отражаются всегда; `doctor --danger` и
   `doctor --allow-unsafe-eval` позволяют увидеть режим, который получит
   сервер/раннер с теми же флагами. Doctor ничего не запускает.
6. **Legacy.** `/legacy` добавляет `acknowledge: "full-access"` при выборе
   `danger_full`; существующий risk gate остаётся. UI Task 3 на `/` использует
   тот же контракт (отдельная задача client-engineer).

## Следствия

- Прямые API-клиенты, выбиравшие `danger_full` без ack, получают `400`; это
  осознанно ломающее изменение (D-4).
- Ack — не граница против локального клиента, у которого уже есть bearer-токен:
  он фиксирует явное согласие и делает эскалацию проверяемой. Защищённость
  read-only/песочницы обеспечивают существующие проверки, а не токен.
- Аудит локальный, без ротации; секреты и тела запросов в него не пишутся.
- Баннеры в health описывают серверные опасные режимы; текущий уровень
  конкретной сессии по-прежнему читается из `GET /permission` и ответа `PUT`.

## Альтернативы

- Только UI-gate без серверной проверки — отклонено D-4: любой другой клиент
  или прямой вызов API обходил бы подтверждение.
- Ack в заголовке/query — отклонено: тело `PUT permission` уже является
  контрактом, а query попадает в логи/историю.
- Требовать ack на каждый ход в `danger_full` — отклонено: согласие даётся
  один раз при выборе уровня; повторно подтверждать каждый turn — шум.

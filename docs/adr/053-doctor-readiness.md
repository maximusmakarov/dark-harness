Русский | [English](053-doctor-readiness.en.md)

# 053. Готовность `dshr doctor`: `ready`, `validated` и exit codes (D-7)

- **Статус:** Accepted
- **Дата:** 2026-12-18
- **Влияет на:** PRODUCT-READINESS-PLAN (D-7, C-1, M1), INSTALL, DEVELOPMENT
- **Контекст:** `dshr doctor` проверял только окружение и отдавал `status: ok`
  даже без ключа и без учёта `credentials.json`/`desktop.env`. Для Задачи 2
  нужен честный ответ «готов ли провайдер», но без сетевого вызова по
  умолчанию и без поломки внешних скриптов, которые смотрят на `status` и
  exit code офлайн-команды. D-7 в плане — рекомендуемое решение; оно принято
  для продолжения Task 2.

## Решение

1. **`status` не меняется.** Это `ok` при валидном `config.yaml` и
   разрешимом профиле провайдера (`models.yaml`/каталог) и `error` при
   ошибке конфигурации; поле `error` по-прежнему содержит текст ошибки.
2. **Офлайн-режим (`dshr doctor`, без `--check`)** ничего не отправляет в
   сеть. `validated: false`. `configured: true` = валидный конфиг +
   разрешимый credential для активного route (источник найден, значение не
   проверяется). `ready: true` = `configured` + доступный backend песочницы.
   Без ключа `ready: false`. Credential ищется в порядке process env (включая
   login env, переданный desktop) → `<home>/desktop.env` →
   `<home>/credentials.json`; в отчёт попадают только наличие и имя источника
   (`env`/`desktop.env`/`credentials.json`), никогда значение.
3. **`--check` — явный live-режим.** `validated: true`; выполняется один
   ограниченный по времени (по умолчанию 10 с, `DSHR_DOCTOR_TIMEOUT_MS`)
   запрос через обычное разрешение провайдера. Результат раскладывается в
   типизированные проверки `checks[]` с `kind` ∈ `auth`/`network`/`model` и
   `status` ∈ `ok`/`failed`/`skipped`. `401/403` → `auth_rejected`; ошибка
   транспорта или таймаут → `network_unreachable`; прочий HTTP-ответ или
   нечитаемый ответ → `model_unavailable`. HTTP-тела и ключи в отчёт не
   копируются. `ready` в этом режиме = `configured` + доступная песочница +
   все три проверки `ok`. Если ключа нет, проверки `skipped` с кодом
   `credential_missing`, `ready: false`.
4. **Exit codes.** Офлайн: `0` при `status: ok` (в том числе при
   `ready: false` — историческое поведение скриптов), `1` при `status:
   error`. В `--check`: `0` — все обязательные проверки `ok` и `ready`;
   `1` — ошибка конфигурации/сборки провайдера; `2` — needs attention
   (нет ключа, отклонённый ключ, недоступная сеть, непригодная модель,
   недоступная песочница при `status: ok`).
5. **Остальные секции отчёта статичны.** `sandbox_info` (backend, available,
   network, policy) дополняет историческую строку `sandbox`; `plugins`
   перечисляет настроенные MCP/Cordis/WASM-плагины без запуска; `updates`
   читает состояние desktop-апдейтера без сетевой проверки. `issues[]`
   содержит коды и действия для каждой причины неготовности.

## Последствия

- Офлайн `ready: true` не означает «ключ рабочий»; работоспособность
  проверяется только `dshr doctor --check` (M1).
- Внешние скрипты, читающие `status`/exit code офлайн-вызова, не ломаются;
  новые поля аддитивны. `--check` намеренно возвращает `2` вместо `0`, когда
  обязательные live-проверки не прошли.
- Desktop и CLI используют один резолвер credentials: ключ из `desktop.env`
  теперь виден и локальным командам (`run`/`tui`/`serve`) в том же home.
- Проверки: `doctor_reports_credentials_from_env_config_and_desktop_env`,
  `doctor_ready_is_false_without_key`,
  `doctor_ready_offline_means_configured_not_validated`,
  `doctor_check_classifies_rejected_key_and_network`,
  `doctor_check_classifies_model_failure`,
  `doctor_check_ready_reflects_live_result` в `crates/cli/tests/doctor.rs`;
  live-проверки используют локальный stub, реальный ключ/сеть не нужны.

## Альтернативы

- Всегда ходить в сеть из `doctor` — отклонено: диагностика должна работать
  офлайн, а внешние скрипты ожидают дешёвый локальный вызов.
- Сделать офлайн `ready: false` возвращающим exit code `2` — отклонено:
  меняет поведение существующих скриптов; `2` зарезервирован для явного
  `--check`.
- Считать `configured` равным `ready` — отклонено: недоступная песочница
  делает установку неготовой, хотя провайдер настроен.

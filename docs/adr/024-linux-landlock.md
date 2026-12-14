Русский | [English](024-linux-landlock.en.md)

# 024. Linux Landlock: helper и границы изоляции

- **Статус:** Accepted
- **Дата:** 2026-11-13

## Контекст

После M5 Linux оставался fail-closed: `bash` и jobs отказывали, потому что не было бэкенда. Это ломало основной сценарий на Linux/CI и делало автономные расписания с shell бесполезными.

## Решение

1. **Landlock через helper-процесс.** Бэкенд подменяет команду на сам бинарь `dshr` с скрытым аргументом `__sandbox-exec`; helper применяет ruleset и делает `exec` целевой команды. Это избегает `unsafe` `pre_exec` и работает с одним бинарём.
2. **Правила (ABI V3):** чтение/исполнение `/`; для `workspace-write` — запись в workspace, `temp_dir` и `/dev/null`. `read-only` не даёт записи, кроме `/dev/null`.
3. **Fail-closed:** если Landlock не enforced полностью (ABI v3), helper завершается с кодом 125 и команда не выполняется; частичное enforcement не допускается.
4. **Сеть ограничивается seccomp** ([ADR-027](027-linux-seccomp-network.md)); файловая политика Landlock при этом полностью enforced.
5. **Windows** остаётся fail-closed; ACL/Job Objects — отдельный срез.

## Последствия

- Shell и jobs на Linux работают в ограниченном workspace; escape-тесты проверяют запись вне workspace и успешную запись внутри.
- Один бинарь: helper не нужно устанавливать отдельно.
- Сетевые ограничения на Linux пока отсутствуют; для них нужен seccomp/network-слой.

## Альтернативы

- `pre_exec` с `landlock` в дочернем процессе — отклонено: `unsafe` в кодовой базе.
- Отдельный бинарь `dshr-sandbox-exec` — отклонено: ломает single-binary поставку.
- `bwrap` — отклонено: внешняя зависимость, часто недоступна в CI.

## Обновление (раунд 347)

Изначально helper просил `ABI::V1`. Теперь он требует права ABI v3
(REFER/TRUNCATE) и отклоняет `PartiallyEnforced`/`NotEnforced`: на ядрах ≥ 6.2
`truncate(2)`/`ftruncate(2)` вне workspace запрещены (проверено на Ubuntu 24.04,
kernel 6.8), на 5.13–6.1 песочница отказывает fail-closed вместо молчаливой
деградации. `ioctl` (ABI v5) не покрыт; сеть по-прежнему на seccomp —
[ADR-027](027-linux-seccomp-network.md). Запись в `temp_dir` при
`workspace-write` разрешена намеренно, поэтому тест truncate указывает
`TMPDIR` в отдельный каталог внутри home.

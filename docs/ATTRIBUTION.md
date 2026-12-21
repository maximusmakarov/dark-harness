Русский | [English](ATTRIBUTION.en.md)

# Атрибуция и происхождение проекта

**Dark Harness** — независимая Rust-реализация концепции DeepSeek Harness. Проект исторически вырос как идейный клон и clean-room переосмысление DeepSeek Harness: он вдохновлён его архитектурой, пользовательскими сценариями и публичными контрактами плагинов, но не является форком исходного кода DSH и не содержит скопированного кода DeepSeek Harness.

Исключение — явно перечисленные в [THIRD_PARTY_NOTICES](../THIRD_PARTY_NOTICES.md) вендоренные компоненты UI и дизайн-системы (React, официальный design-system и Cordis-брандл), используемые по их MIT/BSD-лицензиям; уведомления и тексты лицензий сохранены рядом с файлами.

Названия **DeepSeek Harness** и **DeepSeek** принадлежат их владельцам. Dark Harness не связан с DeepSeek и не одобрен ими; название используется только для указания происхождения идеи и совместимости.

Публичное имя продукта — **Dark Harness**, репозиторий — `https://github.com/maximusmakarov/dark-harness`. Технические идентификаторы `dshr`, крейты `dshr-*`, переменные `DSHR_*` и каталог `~/.dshr` сохранены как исторические для обратной совместимости.

Официальная оболочка Settings DSH 0.3.0-rc.4 скопирована без изменений из npm-пакета `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4` (MIT, репозиторий `deepseek-ai/deepseek-harness`, тег `dsh-v0.3.0-rc.4`, коммит `22a53e17f6b4c38096bfa655da76c46f2f9887b3`, путь `packages/client/ui-settings-general`) и лежит в `crates/server/assets/vendor/ui-settings-general/` вместе с лицензией. Страницы Dark Harness для Settings (`crates/server/assets/next/settings-panels.js`) — оригинальный код, зарегистрированный через тот же официальный slot-ledger, а не копия upstream-пакетов.

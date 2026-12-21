Русский | [English](README.en.md)

# Dark Harness — Rust Edition

Финальный логотип проекта. Это развитие последнего знака Harness Mark в визуальном языке Rust: оранжевая шестерня, тёмно-синее поле, крупная слэб-антиква и технические подписи.

![Dark Harness — Rust Edition](./00-presentation.png)

## Файлы

| Файл | Что это |
|---|---|
| [dark-harness-rust-logo.svg](./dark-harness-rust-logo.svg) · [PNG](./dark-harness-rust-logo.png) | Основной квадратный логотип, 1200×1200, тёмная версия |
| [dark-harness-rust-logo-light.svg](./dark-harness-rust-logo-light.svg) · [PNG](./dark-harness-rust-logo-light.png) | Светлая версия на бумажном фоне, 1200×1200 |
| [dark-harness-rust-icon.svg](./dark-harness-rust-icon.svg) · [PNG](./dark-harness-rust-icon.png) | Отдельная иконка без подписей, 1024×1024, RGBA, прозрачные углы |
| [dark-harness-rust-icon-light.svg](./dark-harness-rust-icon-light.svg) · [PNG](./dark-harness-rust-icon-light.png) | Светлая иконка без подписей, 1024×1024, RGBA, выбрана для AppManager |
| [dark-harness-rust-horizontal.svg](./dark-harness-rust-horizontal.svg) · [PNG](./dark-harness-rust-horizontal.png) | Горизонтальный lockup, 1600×560 |
| [00-presentation.svg](./00-presentation.svg) · [PNG](./00-presentation.png) | Презентационный лист: версии, палитра, шрифты |

Все SVG — чистый вектор, надписи переведены в кривые. Внешние шрифты и изображения не требуются.

## Идея

- **Шестерня** — отсылка к Rust и одновременно к механике: это не магия, а собранный инструмент. Геометрия собственная: 24 зуба, шесть круглых отверстий.
- **H в центре** — бывший Harness Mark: две вертикальные лямки, оранжевая перемычка проходит поверх левой и под правой, сверху видны насечки шва и прорезь пряжки.
- **Три цвета** — оранжевый Rust, тёмно-синий Rust Dark Blue и тёплый светлый Bone. Плюс два вторичных цвета из палитры Rust Foundation для презентаций.
- **Типографика** — как на rust-lang.org: Alfa Slab One для `DARK HARNESS` и Fira Sans для подписей.

Логотип не использует официальную букву R и не является официальным знаком Rust Foundation. Это самостоятельный знак проекта Dark Harness, указывающий на Rust как на язык реализации.

## Палитра

| Цвет | HEX | Где используется |
|---|---|---|
| Rust Orange | `#D34516` | шестерня, перемычка, акцентная линия |
| Rust Dark Blue | `#1E2650` | основной фон тёмной версии, текст на светлой |
| Bone | `#F5F0E7` | лямки H, wordmark, светлый фон |
| Rust Blue | `#28607F` | вторичный акцент в презентации |
| Rust Silver | `#67737A` | вторичный акцент в презентации |

Основные три цвета дают контраст для текста 12.8:1 и 6.1:1 (Bone / Dark Blue и приглушённый URL-текст соответственно).

Ориентиры: [Rust Foundation Brand Guide](https://rustfoundation.org/brand-guide/) и [rust-lang.org](https://www.rust-lang.org/). Палитра и шрифты — из этих источников; формы шестерни и H — оригинальные.

## Как использовать

- **README, сайт, презентация** — основной тёмный квадрат или горизонтальный lockup.
- **Светлая тема и документы** — light-версия.
- **Favicon, аватар, иконка приложения** — `dark-harness-rust-icon`; для AppManager пользователя maksim выбрана светлая версия `dark-harness-rust-icon-light`.
- **Шапка README / соцсети** — `dark-harness-rust-horizontal`.

## Что стало с прошлыми вариантами

Четыре исходных направления с оркой и тюленем, а также первая версия Harness Mark перенесены в [архив](../_archive/round-1-orca-and-harness/) и в финальный архив не входят. Исходные файлы проекта не изменялись.

## Шрифты и лицензии

- **Alfa Slab One** — Ana Sanfelippo, SIL Open Font License 1.1.
- **Fira Sans** — Erik Spiekermann и соавторы, SIL Open Font License 1.1.

В логотипах используются только векторные контуры этих шрифтов; файлы шрифтов в пакет не входят. Rust и Cargo — товарные знаки Rust Foundation; этот логотип не подразумевает одобрения или аффилированности с Rust Foundation.

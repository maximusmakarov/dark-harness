Русский | [English](full-parity-final-2026-12-18.en.md)

# Итоговый отчёт полного паритета (t15, 18.12.2026)

Итог трека t15: документация актуализирована по результатам t2–t18 и полной
верификации t14; все 21 строки [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.md)
закрыты либо зафиксированы как решение владельца/навсегда граница; открытых
строк кода нет. Верификационная база — [full-parity-2026-12-18.json](full-parity-2026-12-18.json)
(t14: 36 гейтов, 35 зелёных, 1 внешний блокер стенда).

## 1. Итог матрицы FP-1…FP-21

| ID | Пункт | Итог | Доказательство/отчёт |
|---|---|---|---|
| FP-1 | 24 feature `ui-*` пакета | Закрыто t2 | 38 из 67 reference-пакетов вендорены (14 ядра + 24 feature), `check-vendor-inventory.py`, `vendor-ui-smoke` |
| FP-2 | Leptos vs официальный React shell | Закрыто t4, t16, t18 | `/` и desktop — официальный shell; plugin-кадры/слоты, chain/anchor/builtin-capture; `/legacy` — fallback |
| FP-3 | SlotCore, builtin-capture, mounted-model | Закрыто t3, t18 | builtin-capture, shadowing, event-driven mounted-model; conformance 11/11 |
| FP-4 | Mutating `configEditor` | Закрыто t5 | профиль v2, слои/схемы/ревизии/миграции, revision-fence, lock; тесты `config_editor_*` |
| FP-5 | Projection-unit registry, event-log, thread RPC | Закрыто t6 | реестр units, persisted cache, event-log/thread RPC, синхронный `onChanged` |
| FP-6 | pnpm-менеджер, транзитивный git, top-level file/git | Закрыто t8 | собственный pnpm-совместимый резолвер; legacy npm только `http(s)://…tgz` и root `workspace:`; `dshr-npm` 27+18 |
| FP-7 | Native addons | Закрыто t8 | `--no-addons` по умолчанию, opt-in с предупреждением; тесты sidecar |
| FP-8 | Локаль plugin-фреймов | Закрыто t12 | `ctx.locale` следует `host-state.language` (ru/en, fallback en), live |
| FP-9 | Server error texts | Закрыто t7 | `message`/`message_key`/`code` ru/en, английский `error`/`--json` сохранены; тесты `localization` |
| FP-10 | MCP/Cordis вне песочницы | Закрыто t9, уточнено t17 | Sandbox по умолчанию; Node/Cordis в AppContainer; остаточный B8 (QEMU-стенд) |
| FP-11 | Read-scope всего диска | Закрыто t10, подтверждено t14 | `read_scope: protected` по умолчанию, `unrestricted` opt-out; live macOS/Linux/Windows; фикс t14 |
| FP-12 | Auto-update Windows/Linux | Закрыто t11 | setup.exe/`.deb`/portable tar, SHA256SUMS/подпись, user-initiated; отчёт updater |
| FP-13 | i18n нативных окон и трея | Закрыто t12 | `ui_lang()`: env → `ui.language` → система; live-пересборка трея |
| FP-14 | Official bundles (1 из 30) | Закрыто t13 | 1 совместим (badge), 29 с `reason`/`missing`/`owner`; отчёт official-bundles |
| FP-15 | Plugin market: нет официального индекса | Зафиксировано t15 | OR-1; сторонний DSH.SO по умолчанию, заменяемый/удаляемый |
| FP-16 | Plugin market: недоверенные индексы | Зафиксировано t15 | preview + `confirm: true`, валидатор, `engines.dsh`; федерация отзывов |
| FP-17 | Plugin market: HTTP только opt-in | Зафиксировано t15 | `allow_insecure_market_indexes` по умолчанию false |
| FP-18 | Plugin market: git-индексы | Закрыто/подтверждено t14 | `git+https`/`git+ssh`/`git+file`, `?path=&ref=`, лимиты/кэш; live-тест |
| FP-19 | Plugin market: lifecycle только opt-in | Зафиксировано t15 | `npm_config_ignore_scripts=1`, `allow_lifecycle_scripts`/`approvedBuilds` |
| FP-20 | Подпись: B1/B2 не планируются | Зафиксировано t15 | Windows без подписи, Apple ad-hoc; опциональный пайплайн и dry-run |
| FP-21 | Ключи модели | Зафиксировано t15 | внешняя граница; ключи из env, не в кассетах/логах/репозитории |

## 2. Решения владельца и реальные остатки

Зафиксировано в [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.md) §2:
OR-1 — официального индекса DeepSeek нет; OR-2 — B1/B2 не переоткрываются;
OR-3 — HTTP-индексы и lifecycle-скрипты только явный opt-in; OR-4 — MCP/Cordis
остаются доверенным кодом (песочница ограничивает радиус поражения, но не
является границей для недоверенного кода); OR-5 — read-scope `protected` по
умолчанию; OR-6 — ключи модели вне harness.

Остаточные границы (не открытый код, а обоснованные границы/внешний стенд):

| ID | Граница | Владелец/что нужно |
|---|---|---|
| B8 | Полный Cordis-sidecar в Windows AppContainer на QEMU/TCG VM: два прогона t14 завершились штатным 30-с таймаутом MCP; Node 24.21.0 и Cordis `plugin.mjs` в AppContainer работают | platform-engineer/QA: стабильная гипервизорная VM или увеличенный таймаут стенда; повторная проверка helper ACE и batch-шимов |
| AB-T14 | Linux ABI v3 downgrade path не переключается live на kernel 7.0 (ABI v8); v5 `IOCTL_DEV` проверен live, маппинг ABI покрыт отчётом t10 и кодом | стенд/окружение; на ABI v3/v4 `ioctl` не опосредуется — принятая граница |
| Official bundles | 29 из 30 `compatible:false` с `reason`/`missing`/`owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`) | plugin-engineer; `dshr-host`/`dshr-runtime`/`dshr-desktop` — отдельные задачи при появлении требований |
| Plugin host | chain-слот при отказе всех plugin-кандидатов не подставляет stock fallback; `panel`/dshr-слоты без official region не рендерятся | принятая граница t18 (не блокирует default `/`) |
| Read-scope | новые файлы в разбитом каталоге Linux, пропуск `node_modules`/`target`/`.git`, кэши целиком, Windows `unrestricted` не открывает диск; секреты под другими именами | принятая граница t10; для недоверенного контента — VM/контейнер |
| MCP/Cordis sandbox | `network: allow` на Unix без ограничения; Windows `deny-only`; доверенный код OR-4; batch-шимы `npx.cmd`/`cmd /c` вне workspace не проверены отдельно | принятая граница t9/t17; при отказе — явный `danger-full-access` |
| Updater | ошибки helper после выхода приложения не попадают в статус; Windows portable обновляется установкой в `%LOCALAPPDATA%`; Linux `.deb` требует `xdg-open`; aarch64 `.deb` не публикуется | принятая граница t11; [desktop-updater-2026-12-17.md](desktop-updater-2026-12-17.md) |
| B1/B2, market, model keys | подпись не планируется; официального индекса нет; HTTP/lifecycle только opt-in; ключи модели внешние | решения владельца OR-1…OR-3, OR-6; не переоткрываются |

## 3. Список всех прогонов

Полная верификация t14 (36 гейтов; 35 зелёных, 1 внешний блокер) записана в
[full-parity-2026-12-18.json](full-parity-2026-12-18.json):

- статические: `cargo fmt --all -- --check`; fmt web/desktop; `cargo clippy --workspace --all-targets -- -D warnings`; clippy web; clippy desktop; `cargo deny check`; `check-platform-branches.py` (18 items); `audit-unwraps.py --check` (production=0, test=1318); `check-doc-pairs.py` (121 пар); `repo-hygiene.py --check`; `check-vendor-inventory.py` (40 пакетов, 38/67, 29 решений); `vendor-ui-smoke.mjs` (349 exports, 48 modules, 38 пакетов); `check-runtime-assets.sh`; `test-sync-homebrew-tap.sh`; `test-web-fetch-distill-gate.py`;
- тесты: `cargo test --workspace` (841 passed, 0 failed, 116 suites); doctests (37 suites); web 74 + wasm32 check; desktop 63 unit + 3 single_instance; `dshr-cli` 96; `dshr-sandbox` 20; evals 10/10; targeted `plugin_index` (live), `plugins_market`, `reviews_federation`, `official_bundles`, `plugins_live`, `localization`, `dshr-i18n` 22, `dshr-config` 40, `dshr-prompt` 4, `dshr-agent` 42, `dshr-npm` 45;
- live/e2e: macOS Seatbelt 19/19; `web-e2e` 142/142; `plugin-smoke` 177/177; `approval-e2e` OK; `shell-approval-e2e` OK; perf-бюджеты 1 test passed; conformance 11/11 (install=0/mount=0);
- стенды: Linux Lima (Ubuntu 24.04, kernel 7.0.0-44, Landlock ABI v8): запись/read-only/сеть/truncate/symlink/protected secrets/unrestricted/v5 IOCTL — все проверки; Windows 11 VM: 13 live-проверок + doctor (AppContainer запись/отказ, network deny-only/allow fail-closed, protected `.env`/`credentials.json`/sub, ACL restore, Node 24.21.0 в AppContainer); Windows GUI smoke 7/7 ([windows-gui-smoke-2026-12-18.json](windows-gui-smoke-2026-12-18.json));
- cross-builds: `x86_64-pc-windows-gnu` CLI и desktop release, `x86_64-unknown-linux-gnu` CLI — passed;
- t15 (документы): `python3 scripts/check-doc-pairs.py` — 122 пары (финальный прогон после обновления документов); `python3 scripts/repo-hygiene.py --check` — clean; `python3 scripts/audit-unwraps.py --check` — production=0; `python3 scripts/check-vendor-inventory.py` — clean (40 пакетов, 38/67, 29 решений).

Дополнительные отчёты треков:
[official-bundles-2026-12-18.md](official-bundles-2026-12-18.md) (t13, 30 записей),
[desktop-updater-2026-12-17.md](desktop-updater-2026-12-17.md) (t11),
[mcp-cordis-sandbox-2026-12-17.md](mcp-cordis-sandbox-2026-12-17.md) (t9/t17),
[read-scope-2026-12-17.md](read-scope-2026-12-17.md) (t10),
[linux-landlock-2026-12-17.json](linux-landlock-2026-12-17.json) (t10).

## 4. Что изменил t15

Только документация (код не менялся):
[FULL-PARITY-PLAN.md](../history/FULL-PARITY-PLAN.md) и `.en.md`,
[COMPATIBILITY-GAPS.md](../COMPATIBILITY-GAPS.md) и `.en.md`,
[TECH-DEBT.md](../TECH-DEBT.md) и `.en.md`,
[PARITY.md](../PARITY.md) и `.en.md`,
[PLUGINS.md](../PLUGINS.md) и `.en.md`,
[LIMITATIONS.md](../LIMITATIONS.md) и `.en.md`,
[COMPATIBILITY.md](../COMPATIBILITY.md) и `.en.md`,
[DESKTOP.md](../DESKTOP.md) и `.en.md`,
[SECURITY.md](../../SECURITY.md) и `.en.md`,
[README.md](../../README.md) и `.en.md`,
[C-FULL-ACCEPTANCE.md](../C-FULL-ACCEPTANCE.md) и `.en.md`,
ADR-040/042 и этот отчёт.

## 5. Воспроизведение

```bash
python3 scripts/check-doc-pairs.py
python3 scripts/repo-hygiene.py --check
python3 scripts/audit-unwraps.py --check
python3 scripts/check-vendor-inventory.py
```

Документация не противоречит коду и тестам: все 21 строки матрицы закрыты или
зафиксированы как обоснованные границы, внешний остаток — B8 (Windows Cordis
AppContainer на QEMU/TCG), doc-гейты зелёные.

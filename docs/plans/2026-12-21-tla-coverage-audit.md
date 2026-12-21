Русский | [English](2026-12-21-tla-coverage-audit.en.md)

# Аудит покрытия TLA+ после паритета DSH 0.3.0-rc.4 (2026-12-21)

> **Статус на 22.12.2026 (I4/t5): пробелы закрыты.** Добавлены
> `formal/TurnDelivery.tla` (+ `TurnDelivery.cfg`, `TurnDeliveryLive.cfg`),
> `formal/MarketInstall.tla` (+ cfg/Live) и `formal/SettingsWrite.tla` (+ cfg),
> негативные контроли `formal/counterexamples/*` и witness-состояния
> `formal/witnesses/*`; все пары в `formal/run_tlc.sh`, отчёт —
> [`docs/plans/2026-12-22-tla-coverage.md`](2026-12-22-tla-coverage.md).
> Утверждения ниже — исторический срез аудита на 21.12.2026: turn loop,
> очередь, `ask_user`, retry/timeout/cancel, магазин и запись Settings теперь
> покрыты TLA (Liveness — «в конце концов при fairness»); реальные секунды
> по-прежнему не выражаются TLA и проверяются timed-тестами.

**Вопрос:** покрывает ли формальная спецификация TLA+ долгий ответ агента на
запрос пользователя (например, «дай ссылку на документ баги»), когда ответ
приходит не сразу?

**Вывод: нет.** TLA+ покрывает три протокола — approval-gate, capability-билеты
и жизненный цикл Cordis-сайдкаров. Модели агентного turn'а, вызова LLM,
SSE-доставки, очереди сообщений и ожидания ответа пользователя (`ask_user`) в
`formal/` нет. Задержку ответа TLA+ не доказывает и не опровергает.

## 1. Что проверено

- `formal/*.tla` — ровно три модели: `ApprovalGate.tla`, `ClientAssets.tla`,
  `CordisSupervisor.tla`; пять конфигураций (`ApprovalGate.cfg`,
  `ApprovalGateLive.cfg`, `ClientAssets.cfg`, `CordisSupervisor.cfg`,
  `CordisSupervisorLiveness.cfg`).
- `./formal/run_tlc.sh` → `all models checked` (2026-12-21).
- Таблица покрытия `docs/formal/README.md` §«Модели» и
  `docs/formal/AUDIT.md` §4.

## 2. Что именно покрыто

| Модель | Моделируемый протокол | Не моделирует |
|---|---|---|
| `ApprovalGate.tla` | `mode`, `proposed`, `pending`, `approved`, `denied`, `executed`: approval-gate, отмену и завершение turn'а | LLM, стриминг, очередь, `ask_user`, доставку ответа, время |
| `ClientAssets.tla` | capability-билеты: scope, происхождение, TTL | LLM, диалог, доставку |
| `CordisSupervisor.tla` | жизненный цикл sidecar'ов, zero-downtime reload, генерации реестра инструментов | LLM, диалог, доставку |

## 3. Пробелы относительно жалобы

1. **Turn loop / LLM / SSE.** В `docs/formal/AUDIT.md` (строка 118) слой LLM
   отмечен «— (сеть, SSE)»: только wire/replay/mock-тесты, не TLA. Шаги
   `agent`, таймауты и повторы, потоковые события и доставка сообщения в UI в
   моделях отсутствуют. `ApprovalGate` заканчивается на `mode` и множествах
   approval-решений — стендового времени, числа шагов и «ответ рано или поздно
   придёт» там нет.
2. **`ask_user` / pending question.** `ApprovalGate` содержит только `pending`
   approvals (строка 9: `mode, proposed, pending, approved, denied, executed`).
   Вопроса пользователю, ответа на него и возобновления turn'а в TLA нет —
   только Rust-тесты (`cancellation_clears_a_pending_question` и др.,
   `docs/testing/test-cases.md`).
3. **Liveness не про задержку.** `PendingEventuallyDecided` и `Fairness`
   (`WF_vars(Approve(c)) /\ WF_vars(Deny(c))`, `ApprovalGate.tla:108-115`),
   по комментарию, действуют, «когда UI остаётся отзывчивым». В TLA+ нет
   часов: свойство «ответ за N секунд» выразить нельзя, только
   «в конце концов при условии справедливости».
4. **Новые поверхности 0.3.0-rc.4** (file sidebar, «/»-меню, `/plan`,
   `/feedback`, MCP-параллельный старт) TLA-моделями не покрыты — это
   вне текущего объёма `docs/formal/README.md`.

## 4. Наблюдение 2026-12-21

В сессии `ses_01a294a7-4673-7386-8591-9fcb0849c7fe` после `tool_result` seq 92
(`2026-12-21T11:44:34Z`) следующего `assistant_message` не было ни через
2 мин 17 с (наблюдение в 11:46:51Z), ни позже. Turn не завершён. Это класс
«нет/задержка ответа» — вне TLA; формальная модель не даёт здесь гарантии.

## 5. Что нужно, чтобы закрыть

- Добавить модель вроде `TurnDelivery.tla` (или `QuestionGate.tla`): действия
  `UserSend`, `BeginStep`, `AskUser`, `Answer`, `Continue`, `Finish`, `Cancel`,
  `Fail`; инварианты «нет pending-вопроса у завершённого turn'а», «ответ не
  теряется», liveness «при справедливости пользователя и провайдера ожидание
  вопроса/ответа завершается». Затем добавить пару в `formal/run_tlc.sh` и
  таблицу покрытия.
- Для фактической задержки нужны отдельные измерения/таймауты (SSE-тайминги,
  профилирование, 120-секундный таймаут `llm-deepseek`), а не TLA.

Пока новой модели нет — считать задержку ответа **вне формально проверенного
контракта**, а не «покрытой TLA+».

**Закрыто 22.12.2026:** `TurnDelivery` покрывает turn loop, очередь,
`ask_user`, retry/timeout/cancel и liveness; `MarketInstall` и `SettingsWrite`
закрывают магазин и запись Settings; см. отчёт
[`2026-12-22-tla-coverage.md`](2026-12-22-tla-coverage.md). Задержка в секундах
по-прежнему проверяется timed-тестами, а не TLA.

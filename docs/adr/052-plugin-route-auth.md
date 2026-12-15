Русский | [English](052-plugin-route-auth.en.md)

# 052. Аутентификация plugin-маршрутов как в reference: auth-политика и per-frame capability

- **Статус:** Accepted
- **Дата:** 2026-12-14
- **Влияет на:** PLUGINS, SECURITY, TECH-DEBT, ADR-047

## Контекст

[ADR-047](047-plugin-route-auth.md) принимал plugin-маршруты без
per-request аутентификации: границей были loopback и проверка `Origin`.
Sandboxed-кадр плагина имеет opaque origin (`Origin: null`), поэтому такая
граница не отличала кадр от sandboxed iframe любого сайта. Оригинальный
harness устроен иначе: `WebServer` по умолчанию требует аутентифицированного
Peer (`auth: 'required'`), маршрут может объявить `auth: 'anonymous'` или
`auth: 'deny'`, а браузер получает подписанную cookie после обмена launch
token. Владелец решил привести plugin-маршруты dshr к этой модели.

## Решение

1. **Политика маршрута берётся из регистрации.** Sidecar сохраняет
   `auth` из `webServer.register`/`registerUpgrade`/`registerFallback`:
   `required` (значение по умолчанию), `anonymous` или `deny`. Function
   selector через границу sidecar не передаётся и трактуется как `required`
   (fail-closed). Политика входит в `__dshr_routes`; статус плагина по-прежнему перечисляет только пути.
2. **Прокси проверяет auth после выбора маршрута.** `anonymous` проходит без
   учётных данных; `deny` всегда получает 403; `required` принимает либо
   обычные учётные данные оболочки (bearer или cookie), либо capability
   конкретного кадра. Preflight `OPTIONS` обрабатывается до проверки.
3. **Per-frame capability.** При выдаче host-страницы кадра сервер создаёт
   случайный токен на 30 дней, привязанный к имени плагина, и кладёт его в
   `__DSHR_FRAME__.routeToken` (не в URL). Мост в кадре добавляет его в
   same-origin `fetch`/`XMLHttpRequest` заголовком `x-dshr-frame-token`, а в
   same-origin `WebSocket`/`EventSource`/`sendBeacon` — параметром
   `__dshr_frame_token`. Прокси принимает токен только для маршрутов этого
   плагина и вырезает параметр до sidecar; upgrade-запросы не получают от
   браузера `Authorization`/`Cookie`/`x-dshr-frame-token`. Токен умирает при
   рестарте сервера, как launch token reference. Fetch внутри blob-Worker,
   созданного плагином, не оборачивается — плагин должен использовать
   anonymous-маршрут или передать токен сам.
4. **Источник запроса.** Чужой origin по-прежнему получает 403
   `cross-origin plugin request`; loopback-only политика и
   `--allow-lan-plugin-routes` сохраняются. Обработчик `Origin: null` без
   capability теперь получает 401.
5. **ADR-047** сохраняется как история и помечается superseded.

## Последствия

- Любая веб-страница больше не может достучаться до `required`-маршрутов
  через sandboxed iframe: нужен секретный per-frame токен, который получает
  только выданная сервером host-страница.
- Реальные плагины, регистрирующие маршруты без `auth`, продолжают работать:
  мост автоматически добавляет capability к их same-origin запросам.
- Маршруты с `auth: 'anonymous'` остаются доступны без токена (по решению
  плагина), в том числе из sandboxed iframe любой веб-страницы (`Origin: null`):
  это свойство `anonymous`, не кладите туда секреты.
- Локальный процесс на той же машине без bearer/cookie/токена теперь получает
  401 вместо доступа по одному факту loopback.
- Capability привязан к плагину и живёт до рестарта сервера или 30 дней;
  перезагрузка кадра получает новый токен, старый истекает.

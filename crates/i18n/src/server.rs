//! Localized user-facing error text for the HTTP/SSE server.
//!
//! The server keeps its English diagnostics and machine codes stable for
//! existing clients and `--json` consumers; every JSON error additionally
//! carries a localized `message` and a stable `message_key`/`code` selected by
//! the active `ui.language` (`ru`/`en`). Dynamic validator diagnostics keep the
//! technical detail as a fallback after a localized prefix.

use crate::Lang;

/// Stable key, machine code and localized human-readable message for one error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerErrorText {
    /// Stable machine-readable code.
    pub code: &'static str,
    /// Stable message key clients can translate themselves.
    pub key: &'static str,
    /// Localized human-readable message.
    pub message: String,
}

impl Lang {
    /// Generic localized message for an HTTP error status without a body.
    #[must_use]
    pub fn server_status(self, status: u16) -> ServerErrorText {
        let (code, key, ru, en) = match status {
            400 => (
                "http.bad_request",
                "http.bad_request",
                "Некорректный запрос",
                "bad request",
            ),
            401 => (
                "auth.unauthorized",
                "auth.unauthorized",
                "Требуется авторизация",
                "unauthorized",
            ),
            403 => (
                "auth.forbidden",
                "auth.forbidden",
                "Доступ запрещён",
                "forbidden",
            ),
            404 => (
                "http.not_found",
                "http.not_found",
                "Не найдено",
                "not found",
            ),
            405 => (
                "http.method_not_allowed",
                "http.method_not_allowed",
                "Метод не поддерживается",
                "method not allowed",
            ),
            409 => (
                "http.conflict",
                "http.conflict",
                "Конфликт состояния",
                "conflict",
            ),
            413 => (
                "http.payload_too_large",
                "http.payload_too_large",
                "Слишком большой запрос",
                "payload too large",
            ),
            415 => (
                "http.unsupported_media_type",
                "http.unsupported_media_type",
                "Неподдерживаемый тип содержимого",
                "unsupported media type",
            ),
            422 => (
                "http.unprocessable_entity",
                "http.unprocessable_entity",
                "Не удалось обработать запрос",
                "unprocessable entity",
            ),
            429 => (
                "http.rate_limited",
                "http.rate_limited",
                "Слишком много запросов: повторите позже",
                "rate limit exceeded",
            ),
            500 => (
                "http.internal_error",
                "http.internal_error",
                "Внутренняя ошибка сервера",
                "internal server error",
            ),
            502 => (
                "http.bad_gateway",
                "http.bad_gateway",
                "Ошибка внешнего сервиса",
                "bad gateway",
            ),
            503 => (
                "http.unavailable",
                "http.unavailable",
                "Сервис недоступен",
                "service unavailable",
            ),
            504 => (
                "http.gateway_timeout",
                "http.gateway_timeout",
                "Внешний сервис не ответил вовремя",
                "gateway timeout",
            ),
            _ => (
                "http.error",
                "http.error",
                "Ошибка запроса",
                "request failed",
            ),
        };
        self.server_text(code, key, ru, en)
    }

    #[allow(clippy::unused_self)]
    fn server_text(
        self,
        code: &'static str,
        key: &'static str,
        ru: &str,
        en: &str,
    ) -> ServerErrorText {
        ServerErrorText {
            code,
            key,
            message: if self.is_ru() {
                ru.to_owned()
            } else {
                en.to_owned()
            },
        }
    }

    fn server_fixed(
        self,
        code: &'static str,
        key: &'static str,
        ru: &str,
        en: &str,
    ) -> ServerErrorText {
        self.server_text(code, key, ru, en)
    }

    /// Localize one server diagnostic. The English diagnostic stays the
    /// fallback; recognized messages receive a specific key/code and a full
    /// Russian translation, unknown validator diagnostics keep their detail
    /// after a localized status prefix.
    #[must_use]
    pub fn server_error(self, status: u16, english: &str) -> ServerErrorText {
        let english = english.trim();
        let en = |code, key, ru: &str| self.server_fixed(code, key, ru, english);

        match english {
            "unauthorized" => {
                return self.server_fixed(
                    "auth.unauthorized",
                    "auth.unauthorized",
                    "Требуется авторизация",
                    "unauthorized",
                );
            }
            "forbidden" => {
                return self.server_fixed(
                    "auth.forbidden",
                    "auth.forbidden",
                    "Доступ запрещён",
                    "forbidden",
                );
            }
            "missing or invalid bearer token" => {
                return self.server_fixed(
                    "auth.invalid_token",
                    "auth.invalid_token",
                    "Отсутствует или неверный bearer-токен",
                    "missing or invalid bearer token",
                );
            }
            "rate limit exceeded" => {
                return self.server_fixed(
                    "http.rate_limited",
                    "http.rate_limited",
                    "Слишком много запросов: повторите позже",
                    "rate limit exceeded",
                );
            }
            "invalid plugin name" => {
                return en(
                    "plugin.invalid_name",
                    "plugin.invalid_name",
                    "Некорректное имя плагина",
                );
            }
            "invalid plugin name or version" => {
                return en(
                    "market.invalid_target",
                    "market.invalid_target",
                    "Некорректное имя плагина или версия",
                );
            }
            "no plugin supervisor is attached to this server" => {
                return en(
                    "plugin.no_supervisor",
                    "plugin.no_supervisor",
                    "К этому серверу не подключён менеджер плагинов",
                );
            }
            "plugin install timed out" => {
                return en(
                    "plugin.install_timeout",
                    "plugin.install_timeout",
                    "Установка плагина не завершилась вовремя",
                );
            }
            "official bundle install timed out" => {
                return en(
                    "plugin.official_timeout",
                    "plugin.official_timeout",
                    "Установка официального bundle не завершилась вовремя",
                );
            }
            "plugin is not listed in the index" => {
                return en(
                    "market.plugin_not_listed",
                    "market.plugin_not_listed",
                    "Плагин не указан в индексе",
                );
            }
            "version is not listed in the index" => {
                return en(
                    "market.version_not_listed",
                    "market.version_not_listed",
                    "Версия не указана в индексе",
                );
            }
            "index URL is not a configured source" => {
                return en(
                    "market.index_not_configured",
                    "market.index_not_configured",
                    "URL индекса не является настроенным источником",
                );
            }
            "index is not an object" => {
                return en(
                    "market.index_invalid_object",
                    "market.index_invalid_object",
                    "Индекс должен быть JSON-объектом",
                );
            }
            "config is not an object" => {
                return en(
                    "config.invalid_object",
                    "config.invalid_object",
                    "Конфигурация должна быть JSON-объектом",
                );
            }
            "plugins is not an object" => {
                return en(
                    "config.plugins_invalid_object",
                    "config.plugins_invalid_object",
                    "Раздел plugins должен быть JSON-объектом",
                );
            }
            "plain http:// market indexes are disabled; set plugins.allow_insecure_market_indexes: true in the user config to allow them" =>
            {
                return en(
                    "market.insecure_index_disabled",
                    "market.insecure_index_disabled",
                    "HTTP-индексы market отключены; установите plugins.allow_insecure_market_indexes: true в пользовательской конфигурации, чтобы разрешить их",
                );
            }
            "direction must be \"asc\" or \"desc\"" => {
                return en(
                    "market.invalid_direction",
                    "market.invalid_direction",
                    "Направление сортировки должно быть \"asc\" или \"desc\"",
                );
            }
            "limit must be an integer from 1 to 100" => {
                return en(
                    "market.invalid_limit",
                    "market.invalid_limit",
                    "limit должен быть целым числом от 1 до 100",
                );
            }
            "settings moved to a newer revision" => {
                return en(
                    "settings.revision_conflict",
                    "settings.revision_conflict",
                    "Настройки изменены в более новой ревизии",
                );
            }
            "context must be a JSON object" => {
                return en(
                    "plugin.context_not_object",
                    "plugin.context_not_object",
                    "Параметр context должен быть JSON-объектом",
                );
            }
            "ownerProps must be a JSON object" => {
                return en(
                    "plugin.owner_props_not_object",
                    "plugin.owner_props_not_object",
                    "Параметр ownerProps должен быть JSON-объектом",
                );
            }
            "slot is required in slot mode" => {
                return en(
                    "plugin.slot_required",
                    "plugin.slot_required",
                    "В режиме slot требуется параметр slot",
                );
            }
            "id is required in slot mode" => {
                return en(
                    "plugin.id_required",
                    "plugin.id_required",
                    "В режиме slot требуется параметр id",
                );
            }
            "failed to read the plugin runtime" => {
                return en(
                    "plugin.runtime_read_failed",
                    "plugin.runtime_read_failed",
                    "Не удалось прочитать runtime плагина",
                );
            }
            "failed to read the plugin bundle" => {
                return en(
                    "plugin.bundle_read_failed",
                    "plugin.bundle_read_failed",
                    "Не удалось прочитать bundle плагина",
                );
            }
            "the plugin runtime is larger than 8 MiB" => {
                return en(
                    "plugin.runtime_too_large",
                    "plugin.runtime_too_large",
                    "Runtime плагина превышает 8 МиБ",
                );
            }
            "the plugin runtime contains an unescaped </script>" => {
                return en(
                    "plugin.runtime_unescaped_script",
                    "plugin.runtime_unescaped_script",
                    "Runtime плагина содержит неэкранированный </script>",
                );
            }
            "invalid provider route" => {
                return en(
                    "models.invalid_route",
                    "models.invalid_route",
                    "Некорректный маршрут провайдера",
                );
            }
            "unknown provider protocol" => {
                return en(
                    "models.unknown_protocol",
                    "models.unknown_protocol",
                    "Неизвестный протокол провайдера",
                );
            }
            "invalid API key variable" => {
                return en(
                    "models.invalid_key_variable",
                    "models.invalid_key_variable",
                    "Некорректное имя переменной API-ключа",
                );
            }
            "invalid welcome version" => {
                return en(
                    "models.invalid_welcome_version",
                    "models.invalid_welcome_version",
                    "Некорректная версия welcome-состояния",
                );
            }
            "at most 64 references" => {
                return en(
                    "models.too_many_references",
                    "models.too_many_references",
                    "Допускается не более 64 ссылок",
                );
            }
            "no profile for that provider" => {
                return en(
                    "models.provider_not_found",
                    "models.provider_not_found",
                    "Для этого провайдера нет профиля",
                );
            }
            _ => {}
        }

        if let Some(tail) = english.strip_prefix("plugin '") {
            if let Some(name) = tail.strip_suffix("' is not running") {
                return self.server_fixed(
                    "plugin.not_running",
                    "plugin.not_running",
                    &format!("Плагин '{name}' не запущен"),
                    english,
                );
            }
            if let Some(name) = tail.strip_suffix("' is not configured") {
                return self.server_fixed(
                    "plugin.not_configured",
                    "plugin.not_configured",
                    &format!("Плагин '{name}' не настроен"),
                    english,
                );
            }
            if let Some(name) = tail.strip_suffix("' has no client half") {
                return self.server_fixed(
                    "plugin.no_client_half",
                    "plugin.no_client_half",
                    &format!("У плагина '{name}' нет клиентской половины"),
                    english,
                );
            }
        }
        if let Some(tail) = english.strip_prefix("settings namespace '")
            && let Some(ns) = tail.strip_suffix("' is not registered")
        {
            return self.server_fixed(
                "settings.not_registered",
                "settings.not_registered",
                &format!("Пространство настроек '{ns}' не зарегистрировано"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("'")
            && let Some(name) = tail.strip_suffix("' is not an official DSH bundle")
        {
            return self.server_fixed(
                "plugin.official_unknown",
                "plugin.official_unknown",
                &format!("'{name}' не является официальным DSH bundle"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("official bundle '") {
            if let Some(name) = tail.strip_suffix("' has no install target") {
                return self.server_fixed(
                    "plugin.official_no_target",
                    "plugin.official_no_target",
                    &format!("У официального bundle '{name}' нет цели установки"),
                    english,
                );
            }
            if let Some((name, reason)) = tail.split_once("' is not compatible with dshr: ") {
                return self.server_fixed(
                    "plugin.official_incompatible",
                    "plugin.official_incompatible",
                    &format!("Официальный bundle '{name}' несовместим с dshr: {reason}"),
                    english,
                );
            }
        }
        if let Some(tail) = english.strip_prefix("plugin install requires explicit confirmation") {
            let _ = tail;
            return self.server_fixed(
                "market.confirm_required",
                "market.confirm_required",
                "Установка плагина требует явного подтверждения: получите preview, проверьте цель и повторите запрос с \"confirm\": true",
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("index source listed twice: ") {
            return self.server_fixed(
                "market.duplicate_index",
                "market.duplicate_index",
                &format!("Источник индекса указан дважды: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("direction must be") {
            return self.server_fixed(
                "market.invalid_direction",
                "market.invalid_direction",
                &format!("Некорректное направление сортировки: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("limit must be") {
            return self.server_fixed(
                "market.invalid_limit",
                "market.invalid_limit",
                &format!("Некорректный limit: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("settings changed elsewhere") {
            return self.server_fixed(
                "settings.revision_conflict",
                "settings.revision_conflict",
                &format!("Настройки изменены в другом месте {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("invalid frame token") {
            return self.server_fixed(
                "plugin.invalid_frame_token",
                "plugin.invalid_frame_token",
                &format!("Некорректный frame-токен: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("invalid slot name") {
            return self.server_fixed(
                "plugin.invalid_slot_name",
                "plugin.invalid_slot_name",
                &format!("Некорректное имя слота: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("invalid registration id") {
            return self.server_fixed(
                "plugin.invalid_registration_id",
                "plugin.invalid_registration_id",
                &format!("Некорректный идентификатор регистрации: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("context must be at most") {
            return self.server_fixed(
                "plugin.context_too_large",
                "plugin.context_too_large",
                &format!("Слишком большой context: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("ownerProps must be at most") {
            return self.server_fixed(
                "plugin.owner_props_too_large",
                "plugin.owner_props_too_large",
                &format!("Слишком большой ownerProps: {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("cannot reach ") {
            return self.server_fixed(
                "models.unreachable",
                "models.unreachable",
                &format!("Не удалось подключиться к {tail}"),
                english,
            );
        }
        if let Some(tail) = english.strip_prefix("invalid model listing: ") {
            return self.server_fixed(
                "models.invalid_listing",
                "models.invalid_listing",
                &format!("Некорректный список моделей: {tail}"),
                english,
            );
        }
        // Settings/models revision conflicts share one message shape.
        if english.starts_with("settings changed elsewhere")
            || english.starts_with("credentials changed elsewhere")
        {
            return self.server_fixed(
                "settings.revision_conflict",
                "settings.revision_conflict",
                &format!("Данные изменены в другом месте: {english}"),
                english,
            );
        }
        // A status canonical reason (`SettingsError::from(StatusCode)`) keeps
        // its status-derived key while getting the same Russian text as the
        // status-only fallback; the English reason stays the English text.
        if let Some(status) = status_from_reason(english) {
            let base = self.server_status(status);
            return ServerErrorText {
                code: base.code,
                key: base.key,
                message: if self.is_ru() {
                    base.message
                } else {
                    english.to_owned()
                },
            };
        }
        // Newly recognized server diagnostics keep their previous status-based
        // code/key (only `message` becomes Russian).
        if let Some(ru) = localize_server_detail(english) {
            let base = self.server_status(status);
            return ServerErrorText {
                code: base.code,
                key: base.key,
                message: if self.is_ru() { ru } else { english.to_owned() },
            };
        }

        let base = self.server_status(status);
        ServerErrorText {
            code: base.code,
            key: base.key,
            message: if self.is_ru() {
                format!("{}: {english}", base.message)
            } else if english.is_empty() {
                base.message
            } else {
                english.to_owned()
            },
        }
    }

    /// Localize one agent turn failure emitted on the session SSE stream.
    #[must_use]
    pub fn turn_error(self, kind: &str, detail: &str) -> ServerErrorText {
        match kind {
            "max_steps" => self.server_fixed(
                "turn.max_steps",
                "turn.max_steps",
                "Достигнут максимум шагов: ход остановлен досрочно; отправьте следующее сообщение или увеличьте --max-steps",
                "maximum steps reached (the turn stopped early; send a follow-up message to continue, or raise --max-steps)",
            ),
            "budget" => self.server_fixed(
                "turn.budget_exhausted",
                "turn.budget_exhausted",
                "Бюджет токенов исчерпан",
                "token budget exhausted",
            ),
            "denied" => self.server_fixed(
                "turn.denied",
                "turn.denied",
                &format!("Действие отклонено: {detail}"),
                &format!("denied: {detail}"),
            ),
            "credential_missing" => self.server_fixed(
                "turn.credential_missing",
                "turn.credential_missing",
                &format!("Провайдер не настроен: {detail}"),
                &format!("provider is not configured: {detail}"),
            ),
            "llm" => self.server_fixed(
                "turn.llm_failed",
                "turn.llm_failed",
                &format!("Ошибка модели: {detail}"),
                &format!("llm: {detail}"),
            ),
            "session" => self.server_fixed(
                "turn.session_failed",
                "turn.session_failed",
                &format!("Ошибка сессии: {detail}"),
                &format!("session: {detail}"),
            ),
            "tool" => self.server_fixed(
                "turn.tool_failed",
                "turn.tool_failed",
                &format!("Ошибка инструмента: {detail}"),
                &format!("tool: {detail}"),
            ),
            _ => self.server_fixed(
                "turn.failed",
                "turn.failed",
                &format!("Ошибка хода: {detail}"),
                detail,
            ),
        }
    }

    /// Localize one JSON-RPC error message; the numeric JSON-RPC code stays
    /// stable in `error.code` and the localized text plus key go in `data`.
    #[must_use]
    pub fn rpc_error(self, message: &str) -> (&'static str, String) {
        let message = message.trim();
        if message == "params.id is required" {
            return (
                "rpc.missing_id",
                if self.is_ru() {
                    "Требуется params.id".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if message == "params.from_seq must be a number" {
            return (
                "rpc.invalid_from_seq",
                if self.is_ru() {
                    "params.from_seq должен быть числом".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if message == "params.to_seq must be a number" {
            return (
                "rpc.invalid_to_seq",
                if self.is_ru() {
                    "params.to_seq должен быть числом".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if message == "params.at must be a number" {
            return (
                "rpc.invalid_at",
                if self.is_ru() {
                    "params.at должен быть числом".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if message == "params.origin must be 'side' or 'rewind'" {
            return (
                "rpc.invalid_origin",
                if self.is_ru() {
                    "params.origin должен быть 'side' или 'rewind'".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if message == "params.keep_turns must be a non-negative number" {
            return (
                "rpc.invalid_keep_turns",
                if self.is_ru() {
                    "params.keep_turns должен быть неотрицательным числом".to_owned()
                } else {
                    message.to_owned()
                },
            );
        }
        if let Some(method) = message.strip_prefix("method '")
            && let Some(name) = method.strip_suffix("' not found")
        {
            return (
                "rpc.method_not_found",
                if self.is_ru() {
                    format!("Метод '{name}' не найден")
                } else {
                    message.to_owned()
                },
            );
        }
        (
            "rpc.error",
            if self.is_ru() {
                format!("Ошибка запроса: {message}")
            } else {
                message.to_owned()
            },
        )
    }

    /// Localize one typed setup / provider-check diagnostic message.
    ///
    /// The `code` field stays with the caller (it is the stable machine code
    /// and doubles as `message_key`); the English diagnostic stays available as
    /// `fallback`. Unknown or future codes keep the English text unchanged in
    /// both languages instead of leaking an untranslated key.
    #[must_use]
    pub fn setup_message(self, code: &str, english: &str) -> String {
        let english = english.trim();
        if !self.is_ru() {
            return english.to_owned();
        }
        match code {
            "credential_missing" => {
                if let Some(rest) = english.strip_prefix("no credential configured for provider '")
                    && let Some((route, hint)) = rest.split_once("' (")
                    && let Some(hint) = hint.strip_suffix(')')
                {
                    let hint = if let Some(reference) =
                        hint.strip_prefix("set ").and_then(|value| {
                            value.strip_suffix(
                                " in the environment or save it in Settings -> Models",
                            )
                        }) {
                        format!(
                            "задайте {reference} в окружении или сохраните его в Settings -> Models"
                        )
                    } else if hint == "save an API key in Settings -> Models" {
                        "сохраните API-ключ в Settings -> Models".to_owned()
                    } else {
                        hint.to_owned()
                    };
                    return format!(
                        "Для провайдера '{route}' не настроены учётные данные ({hint})"
                    );
                }
                format!("Учётные данные не настроены: {english}")
            }
            "auth_rejected" => {
                if let Some(status) = english
                    .strip_prefix("the provider rejected the credential (HTTP ")
                    .and_then(|value| value.strip_suffix(')'))
                {
                    format!("Провайдер отклонил учётные данные (HTTP {status})")
                } else {
                    format!("Провайдер отклонил учётные данные: {english}")
                }
            }
            "http_error" => {
                if let Some(status) = english.strip_prefix("the provider answered HTTP ") {
                    format!("Провайдер ответил HTTP {status}")
                } else {
                    format!("Провайдер вернул ошибку HTTP: {english}")
                }
            }
            "protocol_error" => {
                if let Some(status) = english
                    .strip_prefix("the endpoint answered HTTP ")
                    .and_then(|value| value.strip_suffix(" but not with a JSON model listing"))
                {
                    format!("Endpoint ответил HTTP {status}, но не вернул JSON-список моделей")
                } else if let Some(status) = english
                    .strip_prefix("the endpoint answered HTTP ")
                    .and_then(|value| value.strip_suffix(" without a model listing"))
                {
                    format!("Endpoint ответил HTTP {status} без списка моделей")
                } else {
                    format!("Нарушение протокола при проверке провайдера: {english}")
                }
            }
            "network_error" => {
                if let Some(seconds) = english
                    .strip_prefix("the provider check timed out after ")
                    .and_then(|value| value.strip_suffix(" seconds"))
                {
                    format!("Проверка провайдера не завершилась за {seconds} секунд")
                } else if let Some(detail) = english.strip_prefix("cannot reach the provider: ") {
                    format!("Не удалось подключиться к провайдеру: {detail}")
                } else {
                    format!("Сетевая ошибка при проверке провайдера: {english}")
                }
            }
            "apply_failed" => format!("Не удалось применить настройки: {english}"),
            // Unknown/future key: keep the English diagnostic untouched.
            _ => english.to_owned(),
        }
    }
}

/// Map a status canonical reason (any capitalization) to its status code.
fn status_from_reason(reason: &str) -> Option<u16> {
    match reason.to_ascii_lowercase().as_str() {
        "bad request" => Some(400),
        "unauthorized" => Some(401),
        "forbidden" => Some(403),
        "not found" => Some(404),
        "method not allowed" => Some(405),
        "conflict" => Some(409),
        "payload too large" => Some(413),
        "unsupported media type" => Some(415),
        "unprocessable entity" => Some(422),
        "too many requests" => Some(429),
        "internal server error" => Some(500),
        "bad gateway" => Some(502),
        "service unavailable" => Some(503),
        "gateway timeout" => Some(504),
        _ => None,
    }
}

/// Russian text for server-owned diagnostics that are not part of the old
/// fixed mapping. Returns `None` for unknown shapes so the caller can keep the
/// English diagnostic as the fallback.
fn localize_server_detail(english: &str) -> Option<String> {
    match english {
        "plugin route denies access" => return Some("Маршрут плагина запрещает доступ".to_owned()),
        "plugin route unauthorized" => {
            return Some("Маршрут плагина требует авторизации".to_owned());
        }
        "index URL must not be empty" => {
            return Some("URL индекса не должен быть пустым".to_owned());
        }
        "index URLs must not contain a user name or password" => {
            return Some("URL индексов не должны содержать имя пользователя или пароль".to_owned());
        }
        "index URLs must not contain a # fragment" => {
            return Some("URL индексов не должны содержать фрагмент #".to_owned());
        }
        "index URLs must use https://, http://, git+https://, git+ssh:// or git+file://" => {
            return Some(
                "URL индексов должны использовать https://, http://, git+https://, git+ssh:// или git+file://"
                    .to_owned(),
            );
        }
        "git index addresses must start with git+https://, git+ssh:// or git+file://" => {
            return Some(
                "Git-адреса индексов должны начинаться с git+https://, git+ssh:// или git+file://"
                    .to_owned(),
            );
        }
        "git index addresses must use git+https://, git+ssh:// or git+file://" => {
            return Some(
                "Git-адреса индексов должны использовать git+https://, git+ssh:// или git+file://"
                    .to_owned(),
            );
        }
        "git index addresses must not contain whitespace or backslashes" => {
            return Some(
                "Git-адреса индексов не должны содержать пробелы или обратные слэши".to_owned(),
            );
        }
        "git index addresses cannot contain a # fragment" => {
            return Some("Git-адреса индексов не могут содержать фрагмент #".to_owned());
        }
        "git index addresses cannot contain credentials; SSH addresses include an SSH user" => {
            return Some(
                "Git-адреса индексов не могут содержать учётные данные; SSH-адрес включает SSH-пользователя"
                    .to_owned(),
            );
        }
        "use a Git repository address with a host and repository path" => {
            return Some("Укажите адрес Git-репозитория с хостом и путём к репозиторию".to_owned());
        }
        "use the GitHub repository address and specify the index file separately" => {
            return Some(
                "Укажите адрес GitHub-репозитория, а файл индекса задайте отдельно".to_owned(),
            );
        }
        "use an index file path relative to the repository root" => {
            return Some("Укажите путь к файлу индекса относительно корня репозитория".to_owned());
        }
        "use a Git branch name or a full commit SHA" => {
            return Some("Укажите имя Git-ветки или полный SHA коммита".to_owned());
        }
        "a Git index address accepts one path and one ref option" => {
            return Some("Git-адрес индекса принимает только опции path и ref".to_owned());
        }
        "unsupported market source type" => {
            return Some("Неподдерживаемый тип источника рынка".to_owned());
        }
        "version source is not an object" => {
            return Some("Источник версии не является объектом".to_owned());
        }
        "invalid index URL" => return Some("Некорректный URL индекса".to_owned()),
        "invalid review feed URL" => return Some("Некорректный URL ленты отзывов".to_owned()),
        "review feed URL must have a host and no credentials" => {
            return Some(
                "URL ленты отзывов должен содержать хост и не содержать учётных данных".to_owned(),
            );
        }
        // Settings and Models request validation (models_api).
        "a route outside the catalog must declare its protocol" => {
            return Some("Маршрут вне каталога должен объявить свой протокол".to_owned());
        }
        "the route's protocol is fixed by its adapter" => {
            return Some(
                "Протокол маршрута задаётся его адаптером и не может быть изменён".to_owned(),
            );
        }
        "the base URL must start with http:// or https://" => {
            return Some("Базовый URL должен начинаться с http:// или https://".to_owned());
        }
        "a route outside the catalog needs a base URL" => {
            return Some("Маршруту вне каталога нужен базовый URL".to_owned());
        }
        "a catalog route cannot rename itself" => {
            return Some("Маршрут из каталога нельзя переименовать".to_owned());
        }
        "invalid provider display name" => {
            return Some("Некорректное отображаемое имя провайдера".to_owned());
        }
        "invalid credential reference" => {
            return Some("Некорректная ссылка на учётные данные".to_owned());
        }
        "the key must be 1-4096 printable ASCII characters, not a NAME=value line or a quoted value" =>
        {
            return Some(
                "Ключ должен состоять из 1–4096 печатных ASCII-символов; это не строка NAME=value и не значение в кавычках"
                    .to_owned(),
            );
        }
        "the account route has no editable profile" => {
            return Some("У аккаунтного маршрута нет редактируемого профиля".to_owned());
        }
        "could not read the saved settings" => {
            return Some("Не удалось прочитать сохранённые настройки".to_owned());
        }
        "a model id must be 1-128 characters without whitespace" => {
            return Some(
                "Идентификатор модели должен состоять из 1–128 символов без пробелов".to_owned(),
            );
        }
        _ => {}
    }

    // Plugin host-frame query diagnostics.
    if let Some(other) = english
        .strip_prefix("invalid mode '")
        .and_then(|value| value.strip_suffix("' (expected 'registry' or 'slot')"))
    {
        return Some(format!(
            "Некорректный режим '{other}' (ожидается 'registry' или 'slot')"
        ));
    }
    if let Some(size) = english
        .strip_prefix("ownerProps is larger than ")
        .and_then(|value| value.strip_suffix(" characters"))
    {
        return Some(format!("ownerProps превышает лимит в {size} символов"));
    }
    if let Some(size) = english
        .strip_prefix("context is larger than ")
        .and_then(|value| value.strip_suffix(" characters"))
    {
        return Some(format!("context превышает лимит в {size} символов"));
    }
    if let Some(tail) =
        english.strip_prefix("a Git index address accepts one path and one ref option, not ")
    {
        return Some(format!(
            "Git-адрес индекса принимает только опции path и ref, а не {tail}"
        ));
    }
    if let Some(tail) = english.strip_prefix("index URL is not absolute: ") {
        return Some(format!("URL индекса не является абсолютным: {tail}"));
    }
    if let Some(tail) = english.strip_prefix("git index address is not a valid URL: ") {
        return Some(format!(
            "Git-адрес индекса не является корректным URL: {tail}"
        ));
    }
    if let Some(tail) = english.strip_prefix("fetching ") {
        if let Some(url) = tail.strip_suffix(" timed out") {
            return Some(format!("Истекло время ожидания загрузки {url}"));
        }
        if let Some((url, error)) = tail.split_once(": ") {
            return Some(format!("Не удалось загрузить {url}: {error}"));
        }
    }
    if let Some(tail) = english.strip_prefix("could not read ")
        && let Some((url, error)) = tail.split_once(": ")
    {
        return Some(format!("Не удалось прочитать {url}: {error}"));
    }
    if let Some(tail) = english.strip_prefix("could not run git: ") {
        return Some(format!("Не удалось запустить git: {tail}"));
    }
    if let Some(tail) = english.strip_prefix("could not create a temporary directory for git: ") {
        return Some(format!(
            "Не удалось создать временный каталог для git: {tail}"
        ));
    }
    if let Some(tail) = english.strip_prefix("could not create a temporary git repository: ") {
        return Some(format!(
            "Не удалось создать временный git-репозиторий: {tail}"
        ));
    }
    if let Some(tail) = english.strip_prefix("git fetch resolved no commit for ") {
        return Some(format!("git fetch не определил коммит для {tail}"));
    }
    if let Some(tail) = english.strip_prefix("no regular index file at ") {
        return Some(format!("Обычный файл индекса не найден: {tail}"));
    }
    if let Some(tail) = english.strip_prefix("git reported an invalid size for ") {
        return Some(format!("git сообщил некорректный размер для {tail}"));
    }
    if let Some(tail) = english.strip_prefix("write user config: ") {
        return Some(format!(
            "Не удалось записать пользовательскую конфигурацию: {tail}"
        ));
    }
    if let Some(tail) = english
        .strip_prefix("serialize models: ")
        .or_else(|| english.strip_prefix("serialize credentials: "))
    {
        return Some(format!("Не удалось сериализовать данные настроек: {tail}"));
    }
    if let Some(tail) = english.strip_prefix("HTTP client: ") {
        return Some(format!("Ошибка HTTP-клиента: {tail}"));
    }
    if let Some(tail) = english.strip_prefix("http client: ") {
        return Some(format!("Ошибка HTTP-клиента: {tail}"));
    }
    if let Some(tail) = english
        .strip_prefix("unknown provider route '")
        .and_then(|value| value.strip_suffix('\''))
    {
        return Some(format!("Неизвестный маршрут провайдера '{tail}'"));
    }
    if let Some(rest) = english.strip_prefix("the endpoint returned no model listing (last status ")
        && let Some(status) = rest.strip_suffix(')')
    {
        return Some(format!(
            "Endpoint не вернул список моделей (последний статус {status})"
        ));
    }
    if english.starts_with("the endpoint returned no model listing") {
        return Some("Endpoint не вернул список моделей".to_owned());
    }
    if let Some(tail) = english.strip_prefix("could not fetch ")
        && let Some((url, error)) = tail.split_once(": ")
    {
        return Some(format!("Не удалось загрузить {url}: {error}"));
    }
    if let Some(tail) = english.strip_prefix("could not read review feed ")
        && let Some((url, error)) = tail.split_once(": ")
    {
        return Some(format!("Не удалось прочитать ленту отзывов {url}: {error}"));
    }
    if let Some(tail) = english.strip_prefix("could not fetch review feed ")
        && let Some((url, error)) = tail.split_once(": ")
    {
        return Some(format!("Не удалось загрузить ленту отзывов {url}: {error}"));
    }
    if let Some(tail) = english.strip_prefix("invalid review feed URL: ") {
        return Some(format!("Некорректный URL ленты отзывов: {tail}"));
    }
    if let Some(rest) = english.strip_prefix("review feed token_env ") {
        if let Some(name) = rest.strip_suffix(" is empty") {
            return Some(format!("Переменная review feed token_env {name} пуста"));
        }
        if let Some(name) = rest.strip_suffix(" is not set") {
            return Some(format!("Переменная review feed token_env {name} не задана"));
        }
    }
    if let Some(tail) = english.strip_prefix("review feed HTTP client: ") {
        return Some(format!("Ошибка HTTP-клиента ленты отзывов: {tail}"));
    }
    if let Some(rest) = english.strip_prefix("review feed ") {
        if let Some((url, tail)) = rest.split_once(" answered HTTP ") {
            return Some(format!("Лента отзывов {url} ответила HTTP {tail}"));
        }
        if let Some((url, _)) = rest.split_once(" is larger than 2 MiB") {
            return Some(format!("Лента отзывов {url} больше 2 МиБ"));
        }
        if let Some((url, tail)) = rest.split_once(" is not valid JSON: ") {
            return Some(format!(
                "Лента отзывов {url} не является корректным JSON: {tail}"
            ));
        }
        if let Some((url, _)) = rest.split_once(" must use https://") {
            return Some(format!(
                "Лента отзывов {url} должна использовать https:// (обычный http:// требует plugins.review_federation.allow_insecure_sources: true)"
            ));
        }
        if let Some((url, tail)) = rest.split_once(" has unsupported schema ") {
            return Some(format!(
                "Лента отзывов {url} использует неподдерживаемую схему {tail}"
            ));
        }
        if let Some((url, tail)) = rest.split_once(": package ") {
            if let Some((name, _)) = tail.split_once(" has a rating outside 1..=5") {
                return Some(format!(
                    "Лента отзывов {url}: у пакета {name} оценка вне диапазона 1..=5"
                ));
            }
            if let Some((name, _)) = tail.split_once(" has a review longer than 2000 characters") {
                return Some(format!(
                    "Лента отзывов {url}: отзыв пакета {name} длиннее 2000 символов"
                ));
            }
        }
    }

    // `{url} answered HTTP {status}` / `{url} answered {status}: {detail}`.
    if let Some((url, tail)) = english.split_once(" answered ") {
        if let Some(status) = tail.strip_prefix("HTTP ") {
            return Some(format!("{url} ответил HTTP {status}"));
        }
        if let Some((status, detail)) = tail.split_once(": ") {
            return Some(format!("{url} ответил {status}: {detail}"));
        }
    }
    // `{url} exceeds the {n}-byte index limit` and the git file variant.
    if let Some((subject, tail)) = english.split_once(" exceeds the ")
        && let Some(size) = tail
            .strip_suffix("-byte index limit")
            .or_else(|| tail.strip_suffix("-byte limit"))
    {
        return Some(format!("{subject} превышает лимит в {size} байт"));
    }
    if let Some((subject, tail)) = english.split_once(" inline icon exceeds ")
        && let Some(size) = tail.strip_suffix(" bytes")
    {
        return Some(format!(
            "{subject}: встроенная иконка превышает {size} байт"
        ));
    }
    // `{name}@{version} is not compatible with dshr: {reason}` — only a
    // capability block refuses an install; an engines.dsh mismatch is advisory
    // and never produces this diagnostic.
    if let Some((target, reason)) = english.split_once(" is not compatible with dshr: ")
        && target.contains('@')
    {
        return Some(format!("Плагин {target} несовместим с dshr: {reason}"));
    }

    if let Some(rest) = english.strip_prefix("credentials revision conflict: expected ")
        && let Some((expected, actual)) = rest.split_once(", actual ")
    {
        return Some(format!(
            "Конфликт ревизии credentials: ожидалась {expected}, сохранена {actual}"
        ));
    }
    if let Some(ru) = localize_models_validation(english) {
        return Some(ru);
    }
    if let Some(ru) = localize_index_schema(english) {
        return Some(ru);
    }
    None
}

/// Profile/model validation diagnostics from the config crate.
fn localize_models_validation(english: &str) -> Option<String> {
    if let Some(rest) = english.strip_prefix("models document: ") {
        return localize_models_validation(rest).map(|ru| format!("Документ models: {ru}"));
    }
    if let Some(rest) = english.strip_prefix("models revision conflict: expected ")
        && let Some((expected, actual)) = rest.split_once(", actual ")
    {
        return Some(format!(
            "Конфликт ревизии models: ожидалась {expected}, сохранена {actual}"
        ));
    }
    if let Some(rest) = english.strip_prefix("unsupported models version ")
        && let Some((version, tail)) = rest.split_once(" (expected ")
        && let Some(expected) = tail.strip_suffix(')')
    {
        return Some(format!(
            "Неподдерживаемая версия models {version} (ожидается {expected})"
        ));
    }
    if let Some(route) = english
        .strip_prefix("invalid provider route '")
        .and_then(|value| value.strip_suffix('\''))
    {
        return Some(format!("Некорректный маршрут провайдера '{route}'"));
    }
    if let Some(rest) = english.strip_prefix("provider '")
        && let Some((route, rest)) = rest.split_once("' ")
    {
        let ru = match rest {
            "is not in the catalog and declares no protocol" => {
                format!("Провайдер '{route}' отсутствует в каталоге и не объявляет протокол")
            }
            "is in the catalog and cannot rename it" => {
                format!("Провайдер '{route}' есть в каталоге, его нельзя переименовать")
            }
            "has an invalid display name" => {
                format!("Провайдер '{route}' имеет некорректное отображаемое имя")
            }
            "has an invalid base URL" => {
                format!("Провайдер '{route}' имеет некорректный базовый URL")
            }
            "has an invalid API key variable name" => {
                format!("Провайдер '{route}' имеет некорректное имя переменной API-ключа")
            }
            "lists more than 200 models" => {
                format!("Провайдер '{route}' перечисляет больше 200 моделей")
            }
            "retry policy lists no retryable codes" => {
                format!("Провайдер '{route}': политика повторов не перечисляет кодов для повтора")
            }
            "has an invalid retry initial delay" => {
                format!("Провайдер '{route}' имеет некорректную начальную задержку повтора")
            }
            "has an invalid retry maximum delay" => {
                format!("Провайдер '{route}' имеет некорректную максимальную задержку повтора")
            }
            "retry initial delay exceeds the maximum delay" => {
                format!("Провайдер '{route}': начальная задержка повтора превышает максимальную")
            }
            "retry jitter must be between 0 and 1" => {
                format!("Провайдер '{route}': jitter повтора должен быть от 0 до 1")
            }
            other => {
                if let Some(id) = other
                    .strip_prefix("repeats model '")
                    .and_then(|value| value.strip_suffix('\''))
                {
                    format!("Провайдер '{route}' повторяет модель '{id}'")
                } else if let Some(code) = other
                    .strip_prefix("has an invalid retry code '")
                    .and_then(|value| value.strip_suffix('\''))
                {
                    format!("Провайдер '{route}' имеет некорректный код повтора '{code}'")
                } else {
                    let code = other
                        .strip_prefix("repeats retry code '")
                        .and_then(|value| value.strip_suffix('\''))?;
                    format!("Провайдер '{route}' повторяет код повтора '{code}'")
                }
            }
        };
        return Some(ru);
    }
    if let Some(rest) = english.strip_prefix("model '")
        && let Some((id, rest)) = rest.split_once("' ")
    {
        let ru = match rest {
            "has an empty or oversized name" => {
                format!("Модель '{id}' имеет пустое или слишком длинное имя")
            }
            "has a zero context window" => {
                format!("Модель '{id}' имеет нулевое контекстное окно")
            }
            "has a zero output limit" => format!("Модель '{id}' имеет нулевой лимит вывода"),
            "declares reasoning without any level" => {
                format!("Модель '{id}' объявляет reasoning без единого уровня")
            }
            "declares no reasoning levels" => {
                format!("Модель '{id}' не объявляет уровней reasoning")
            }
            other => {
                if let Some(input) = other
                    .strip_prefix("names an unknown input type '")
                    .and_then(|value| value.strip_suffix('\''))
                {
                    format!("Модель '{id}' указывает неизвестный тип входных данных '{input}'")
                } else if let Some(level) = other
                    .strip_prefix("names an unknown reasoning level '")
                    .and_then(|value| value.strip_suffix('\''))
                {
                    format!("Модель '{id}' указывает неизвестный уровень reasoning '{level}'")
                } else if let Some(level) = other
                    .strip_prefix("has an empty value for reasoning level '")
                    .and_then(|value| value.strip_suffix('\''))
                {
                    format!("Модель '{id}' имеет пустое значение уровня reasoning '{level}'")
                } else if let Some(level) = other
                    .strip_prefix("marks reasoning level '")
                    .and_then(|value| value.strip_suffix("' as unsupported"))
                {
                    format!(
                        "Модель '{id}' помечает уровень reasoning '{level}' как неподдерживаемый"
                    )
                } else {
                    let level = other
                        .strip_prefix("does not declare reasoning level '")
                        .and_then(|value| value.strip_suffix('\''))?;
                    format!("Модель '{id}' не объявляет уровень reasoning '{level}'")
                }
            }
        };
        return Some(ru);
    }
    None
}

/// Schema/path validation diagnostics of a market index (`$.plugins[0]...`).
fn localize_index_schema(english: &str) -> Option<String> {
    if let Some(subject) = english.strip_suffix(" is required")
        && subject.starts_with("$.")
    {
        return Some(format!("{subject} — обязательное поле"));
    }
    if let Some((subject, tail)) = english.split_once(" duplicates ")
        && subject.starts_with("$.")
    {
        return Some(format!("{subject} дублирует {tail}"));
    }
    if let Some((subject, tail)) = english.split_once(" references undeclared id ")
        && subject.starts_with("$.")
    {
        return Some(format!("{subject} ссылается на необъявленный id {tail}"));
    }
    if let Some(subject) = english.strip_suffix(" contains an invalid path segment")
        && subject.starts_with("$.")
    {
        return Some(format!("{subject} содержит некорректный сегмент пути"));
    }
    if let Some(subject) = english.strip_suffix(" has invalid base64 payload")
        && subject.starts_with("$.")
    {
        return Some(format!("{subject}: некорректные данные base64"));
    }
    let (subject, rest) = english.split_once(" must ")?;
    if !(subject.starts_with("$.")
        || subject == "index URL"
        || subject == "index URLs"
        || subject == "git index address"
        || subject == "git index addresses")
    {
        return None;
    }
    let verb = if subject.ends_with('s') {
        "должны"
    } else {
        "должен"
    };
    if let Some(protocols) = rest.strip_prefix("use ") {
        let phrase = match rest {
            "use https: or http:" => "использовать https: или http:".to_owned(),
            "use git+https://, git+ssh:// or git+file://" => {
                "использовать git+https://, git+ssh:// или git+file://".to_owned()
            }
            "use https://, http://, git+https://, git+ssh:// or git+file://" => {
                "использовать https://, http://, git+https://, git+ssh:// или git+file://"
                    .to_owned()
            }
            _ => format!("использовать {}", protocols.replace(" or ", " или ")),
        };
        return Some(format!("{subject} {verb} {phrase}"));
    }
    let phrase = match rest {
        "be 1" => "быть равным 1",
        "be a SemVer range" => "быть диапазоном SemVer",
        "be a URL reference" => "быть ссылкой URL",
        "be a base64 SVG, PNG, JPEG, or WebP data URL" => {
            "быть data URL в base64 с SVG, PNG, JPEG или WebP"
        }
        "be a base64 data URL" => "быть data URL в base64",
        "be a canonical URL" => "быть каноническим URL",
        "be a finite number or null" => "быть конечным числом или null",
        "be a lowercase 40-hex-digit commit SHA" => {
            "быть commit SHA из 40 шестнадцатеричных цифр в нижнем регистре"
        }
        "be a non-empty string" => "быть непустой строкой",
        "be a relative POSIX path" => "быть относительным POSIX-путём",
        "be a string" => "быть строкой",
        "be a valid npm package name" => "быть корректным именем npm-пакета",
        "be an SVG, PNG, JPEG or WebP data URL" => "быть data URL с SVG, PNG, JPEG или WebP",
        "be an absolute HTTPS URL or a data URL for git indexes" => {
            "быть абсолютным HTTPS URL или data URL для git-индексов"
        }
        "be an absolute URL" => "быть абсолютным URL",
        "be an array" => "быть массивом",
        "be an exact SemVer version" => "быть точной версией SemVer",
        "be an integer from 1 to 100" => "быть целым числом от 1 до 100",
        "be an integer number of Unix seconds in [0, 10^11)" => {
            "быть целым числом секунд Unix в [0, 10^11)"
        }
        "be an object" => "быть объектом",
        "be keyed by a lowercase language id" => {
            "быть объектом с идентификаторами языков в нижнем регистре"
        }
        "contain en" => "содержать en",
        "list at least one version" => "перечислять хотя бы одну версию",
        "name a repository with at least two path segments" => {
            "указывать репозиторий как минимум с двумя сегментами пути"
        }
        "name a repository, not a tarball" => "указывать репозиторий, а не tarball",
        "not be a workspace: range" => "не быть диапазоном workspace:",
        "not be empty" => "не быть пустым",
        "not contain a # fragment" => "не содержать фрагмент #",
        "not contain a query or fragment" => "не содержать query или fragment",
        "not contain a user name or password" => "не содержать имя пользователя или пароль",
        "not contain credentials" => "не содержать учётные данные",
        "not contain empty or dot segments" => "не содержать пустых сегментов или сегментов .",
        "not contain whitespace or backslashes" => "не содержать пробелы или обратные слэши",
        "not declare an empty id" => "не объявлять пустой id",
        "not repeat a label" => "не повторять метку",
        "resolve to https:// or the index origin" => "указывать на https:// или origin индекса",
        "start with git+https://, git+ssh:// or git+file://" => {
            "начинаться с git+https://, git+ssh:// или git+file://"
        }
        _ => return None,
    };
    Some(format!("{subject} {verb} {phrase}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_cyrillic(text: &str) -> bool {
        text.chars()
            .any(|character| ('\u{0400}'..='\u{04FF}').contains(&character))
    }

    #[test]
    fn server_errors_are_localized_with_stable_codes() {
        let cases = [
            (401, "unauthorized", "auth.unauthorized"),
            (403, "forbidden", "auth.forbidden"),
            (429, "rate limit exceeded", "http.rate_limited"),
            (400, "invalid plugin name", "plugin.invalid_name"),
            (400, "plugin 'demo' is not running", "plugin.not_running"),
            (
                400,
                "plugin 'demo' is not configured",
                "plugin.not_configured",
            ),
            (
                400,
                "settings namespace 'demo' is not registered",
                "settings.not_registered",
            ),
            (
                409,
                "settings moved to a newer revision",
                "settings.revision_conflict",
            ),
            (400, "plugin install timed out", "plugin.install_timeout"),
            (
                400,
                "plugin install requires explicit confirmation: call preview first",
                "market.confirm_required",
            ),
            (
                400,
                "plain http:// market indexes are disabled; set plugins.allow_insecure_market_indexes: true in the user config to allow them",
                "market.insecure_index_disabled",
            ),
            (
                404,
                "plugin is not listed in the index",
                "market.plugin_not_listed",
            ),
            (
                400,
                "official bundle 'demo' is not compatible with dshr: needs C-full",
                "plugin.official_incompatible",
            ),
            (
                400,
                "@nanmicoder/dsh-agent-teams@0.1.34 is not compatible with dshr: needs C-full",
                "http.bad_request",
            ),
            (
                400,
                "context must be a JSON object",
                "plugin.context_not_object",
            ),
            (
                400,
                "the plugin runtime contains an unescaped </script>",
                "plugin.runtime_unescaped_script",
            ),
            (400, "invalid provider route", "models.invalid_route"),
            (
                400,
                "completely unknown validator detail",
                "http.bad_request",
            ),
        ];
        for (status, english, expected_code) in cases {
            let ru = Lang::Ru.server_error(status, english);
            let en = Lang::En.server_error(status, english);
            assert_eq!(ru.code, expected_code, "{english}");
            assert_eq!(ru.code, en.code, "{english}");
            assert_eq!(ru.key, en.key, "{english}");
            assert_ne!(ru.message, en.message, "{english}");
            assert!(
                !has_cyrillic(&en.message),
                "English message must stay Latin: {}",
                en.message
            );
            assert!(
                !ru.message.is_empty() && !en.message.is_empty(),
                "{english}"
            );
        }
    }

    #[test]
    fn english_diagnostic_is_preserved_as_fallback() {
        let english = "custom diagnostic detail";
        let en = Lang::En.server_error(400, english);
        assert_eq!(en.message, english);
        assert_eq!(en.code, "http.bad_request");
        let ru = Lang::Ru.server_error(400, english);
        assert_ne!(ru.message, en.message);
        assert!(ru.message.contains(english), "{}", ru.message);
        assert!(ru.message.starts_with("Некорректный запрос"));
    }

    #[test]
    fn status_fallbacks_are_localized() {
        for status in [
            400, 401, 403, 404, 409, 413, 415, 422, 429, 500, 502, 503, 504,
        ] {
            let ru = Lang::Ru.server_status(status);
            let en = Lang::En.server_status(status);
            assert_eq!(ru.code, en.code);
            assert_ne!(ru.message, en.message);
            assert!(!has_cyrillic(&en.message));
        }
    }

    #[test]
    fn turn_errors_are_localized_with_stable_codes() {
        let cases = [
            ("max_steps", "", "turn.max_steps"),
            ("budget", "", "turn.budget_exhausted"),
            ("denied", "tool policy", "turn.denied"),
            ("llm", "transport", "turn.llm_failed"),
            (
                "credential_missing",
                "missing credentials: set DEEPSEEK_API_KEY",
                "turn.credential_missing",
            ),
            ("session", "journal", "turn.session_failed"),
            ("tool", "grep", "turn.tool_failed"),
            ("unknown", "detail", "turn.failed"),
        ];
        for (kind, detail, code) in cases {
            let ru = Lang::Ru.turn_error(kind, detail);
            let en = Lang::En.turn_error(kind, detail);
            assert_eq!(ru.code, code, "{kind}");
            assert_eq!(ru.code, en.code, "{kind}");
            assert_ne!(ru.message, en.message, "{kind}");
            assert!(!has_cyrillic(&en.message), "{kind}: {}", en.message);
        }
    }

    #[test]
    fn rpc_errors_are_localized() {
        let (key, ru) = Lang::Ru.rpc_error("params.id is required");
        let (key_en, en) = Lang::En.rpc_error("params.id is required");
        assert_eq!(key, "rpc.missing_id");
        assert_eq!(key, key_en);
        assert_ne!(ru, en);
        assert_eq!(
            Lang::En.rpc_error("method 'session.unknown' not found").0,
            "rpc.method_not_found"
        );
    }

    #[test]
    fn newly_covered_server_diagnostics_keep_codes_and_english_fallback() {
        let cases = [
            (
                400,
                "provider 'custom' has an invalid base URL",
                "http.bad_request",
            ),
            (
                400,
                "model 'm' has a zero context window",
                "http.bad_request",
            ),
            (400, "index URL must not be empty", "http.bad_request"),
            (
                400,
                "index URLs must not contain a user name or password",
                "http.bad_request",
            ),
            (
                400,
                "$.plugins[0].name must be a valid npm package name",
                "http.bad_request",
            ),
            (400, "$.plugins[0].version is required", "http.bad_request"),
            (
                502,
                "could not fetch https://example.test/index.json: connection refused",
                "http.bad_gateway",
            ),
            (
                502,
                "https://example.test/index.json answered HTTP 500",
                "http.bad_gateway",
            ),
            (
                502,
                "could not fetch review feed https://example.test/feed: timeout",
                "http.bad_gateway",
            ),
            (404, "unknown provider route 'missing-gw'", "http.not_found"),
            (409, "Conflict", "http.conflict"),
            (
                400,
                "invalid mode 'x' (expected 'registry' or 'slot')",
                "http.bad_request",
            ),
            (
                400,
                "a route outside the catalog must declare its protocol",
                "http.bad_request",
            ),
            (400, "invalid credential reference", "http.bad_request"),
            (
                400,
                "review feed https://example.test/feed must use https:// (plain http:// requires plugins.review_federation.allow_insecure_sources: true)",
                "http.bad_request",
            ),
        ];
        for (status, english, expected_code) in cases {
            let ru = Lang::Ru.server_error(status, english);
            let en = Lang::En.server_error(status, english);
            assert_eq!(ru.code, expected_code, "{english}");
            assert_eq!(ru.code, en.code, "{english}");
            assert_eq!(ru.key, en.key, "{english}");
            assert_eq!(en.message, english, "{english}");
            assert_ne!(ru.message, en.message, "{english}");
            assert!(has_cyrillic(&ru.message), "{english}: {}", ru.message);
            assert!(
                !has_cyrillic(&en.message),
                "English message must stay Latin: {}",
                en.message
            );
        }
    }

    #[test]
    fn setup_messages_are_localized_with_stable_code_and_english_fallback() {
        let credential_missing = "no credential configured for provider 'deepseek-account' (set DSH_DEEPSEEK_TOKEN in the environment or save it in Settings -> Models)";
        let cases = [
            ("credential_missing", credential_missing),
            (
                "auth_rejected",
                "the provider rejected the credential (HTTP 401)",
            ),
            ("http_error", "the provider answered HTTP 500"),
            (
                "protocol_error",
                "the endpoint answered HTTP 200 but not with a JSON model listing",
            ),
            (
                "protocol_error",
                "the endpoint answered HTTP 200 without a model listing",
            ),
            (
                "network_error",
                "the provider check timed out after 8 seconds",
            ),
            (
                "network_error",
                "cannot reach the provider: connection refused",
            ),
            ("apply_failed", "models.yaml: invalid profile"),
        ];
        for (code, english) in cases {
            let ru = Lang::Ru.setup_message(code, english);
            let en = Lang::En.setup_message(code, english);
            assert_eq!(en, english, "{code}");
            assert_ne!(ru, en, "{code}");
            assert!(has_cyrillic(&ru), "{code}: {ru}");
            assert!(!ru.contains(code), "no raw key in text: {code}: {ru}");
            assert!(!has_cyrillic(&en), "{code}: {en}");
        }
        let ru = Lang::Ru.setup_message("credential_missing", credential_missing);
        assert!(ru.contains("deepseek-account"), "{ru}");
        assert!(ru.contains("DSH_DEEPSEEK_TOKEN"), "{ru}");
        assert!(
            !ru.contains("sk-"),
            "must not invent or echo key values: {ru}"
        );
    }

    #[test]
    fn unknown_setup_codes_fall_back_to_english() {
        let english = "a future provider diagnostic";
        assert_eq!(
            Lang::Ru.setup_message("future_code", english),
            english,
            "unknown keys keep the English fallback instead of leaking the key"
        );
        assert_eq!(Lang::En.setup_message("future_code", english), english);
    }

    #[test]
    fn engines_dsh_refusal_is_no_longer_a_server_diagnostic() {
        assert!(
            localize_server_detail(
                "demo@1.0.0 requires DSH >=9.0.0 (engines.dsh), but this runtime is 0.3.0 and does not satisfy it"
            )
            .is_none()
        );
        let localized = localize_server_detail(
            "@nanmicoder/dsh-agent-teams@0.1.34 is not compatible with dshr: needs C-full",
        )
        .expect("capability-block diagnostic is localized");
        assert!(
            localized.contains("@nanmicoder/dsh-agent-teams@0.1.34"),
            "{localized}"
        );
        assert!(localized.contains("несовместим с dshr"), "{localized}");
    }
}

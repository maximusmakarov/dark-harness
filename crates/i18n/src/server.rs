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
}

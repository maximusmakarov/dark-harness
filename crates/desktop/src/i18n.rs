//! Desktop shell strings: `ui.language` from `<home>/config.yaml` chooses the
//! language (FP-13, t12), with `DSHR_DESKTOP_LANG` as an explicit override and
//! the system locale as the fallback when no `ui.language` is configured.
//! Unknown keys fall back to English.
//!
//! The tray/menu strings go through [`tr_for`] / [`tr`]. The Settings window
//! template (`ui/settings.html`) uses `{{T_*}}` placeholders filled from
//! [`settings_strings`], and the updater/recovery helpers below localize the
//! dynamic messages those surfaces show.

use std::path::Path;

/// Language selection order: explicit `DSHR_DESKTOP_LANG` override, then the
/// configured `ui.language` (`ru`/`en`), then the system locale.
pub(crate) fn desktop_lang(
    explicit: Option<&str>,
    configured: Option<&str>,
    locale: &str,
) -> &'static str {
    if let Some(value) = explicit.map(str::trim).filter(|value| !value.is_empty()) {
        return if value.to_ascii_lowercase().starts_with("ru") {
            "ru"
        } else {
            "en"
        };
    }
    if let Some(value) = configured.map(str::trim) {
        match value.to_ascii_lowercase().as_str() {
            "ru" => return "ru",
            "en" => return "en",
            _ => {}
        }
    }
    if locale.to_ascii_lowercase().starts_with("ru") {
        "ru"
    } else {
        "en"
    }
}

/// Reads `ui.language` from the user config; unknown/missing values are ignored
/// so the system-locale fallback applies.
pub(crate) fn configured_ui_language(home: &Path) -> Option<&'static str> {
    let config = dshr_config::read_user_config(home);
    let value = config
        .get("ui")
        .and_then(|ui| ui.get("language"))
        .and_then(|language| language.as_str())?
        .trim()
        .to_ascii_lowercase();
    match value.as_str() {
        "ru" => Some("ru"),
        "en" => Some("en"),
        _ => None,
    }
}

/// Shell language: `DSHR_DESKTOP_LANG` wins, otherwise `ui.language` from the
/// dshr home, otherwise the system locale decides between Russian and English.
pub(crate) fn ui_lang() -> &'static str {
    let explicit = std::env::var("DSHR_DESKTOP_LANG")
        .ok()
        .filter(|value| !value.trim().is_empty());
    if explicit.is_some() {
        return desktop_lang(explicit.as_deref(), None, "");
    }
    let configured = configured_ui_language(&crate::lifecycle::home_dir());
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG", "AppleLocale"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
        .unwrap_or_default();
    desktop_lang(None, configured, &locale)
}

/// Shell strings for the current language; unknown keys fall back to English.
pub(crate) fn tr_for(lang: &str, text: &'static str) -> &'static str {
    if lang != "ru" {
        return text;
    }
    match text {
        "Show window" => "Показать окно",
        "Hide window" => "Скрыть окно",
        "Open in browser" => "Открыть в браузере",
        "Open terminal" => "Открыть терминал",
        "New profile…" => "Новый профиль…",
        "Settings…" => "Настройки…",
        "Check for updates…" => "Проверить обновления…",
        "Rollback profile" => "Откатить профиль",
        "Quit" => "Выход",
        "Set port…" => "Задать порт…",
        "Profile" => "Профиль",
        "Window" => "Окно",
        "Network" => "Сеть",
        "About dshr" => "О dshr",
        "Developer tools" => "Инструменты разработчика",
        "Open config folder" => "Открыть папку конфигурации",
        "Open project folder…" => "Открыть папку проекта…",
        "Export diagnostics…" => "Экспорт диагностики…",
        "Install CLI command…" => "Установить команду CLI…",
        "Restart in safe mode" => "Перезапуск в безопасном режиме",
        "Restart normally" => "Обычный перезапуск",
        "Download update…" => "Скачать обновление…",
        "Install downloaded update…" => "Установить скачанное обновление…",
        "Local only" => "Только локально",
        "LAN" => "Локальная сеть",
        "Updates" => "Обновления",
        "Stable" => "Стабильный",
        "Beta (prereleases)" => "Бета (пререлизы)",
        "LAN (0.0.0.0)" => "Локальная сеть (0.0.0.0)",
        "Compatibility" => "Совместимость",
        "Enhanced" => "Улучшенный",
        "Extended" => "Расширенный",
        "Material" => "Material",
        "New profile" => "Новый профиль",
        "Profile name" => "Имя профиля",
        "Local web port" => "Локальный веб-порт",
        "Port (0 = random)" => "Порт (0 = случайный)",
        "LAN access" => "Доступ из локальной сети",
        "The server will bind 0.0.0.0. The bearer token is still required, but every host on the network can reach the UI." => {
            "Сервер будет слушать 0.0.0.0. Bearer-токен по-прежнему обязателен, но UI станет доступен с любого хоста сети."
        }
        "You are running the latest version" => "Установлена последняя версия",
        "Update channel: stable" => "Канал обновлений: стабильный",
        "Update channel: beta" => "Канал обновлений: бета",
        "No last-known-good profile yet" => "Последнего удачного профиля ещё нет",
        "First run: home initialized" => "Первый запуск: домашний каталог создан",
        "diagnostics exported" => "диагностика экспортирована",
        "diagnostics failed" => "не удалось экспортировать диагностику",
        "dshr settings" => "dshr — настройки",
        "dshr recovery" => "dshr — восстановление",
        "not configured" => "не настроено",
        "server folder (not chosen)" => "папка сервера (не выбрана)",
        "embedded" => "встроенный",
        "attach" => "подключение",
        "127.0.0.1 · supervised" => "127.0.0.1 · под управлением",
        "remote dshr serve" => "удалённый dshr serve",
        "dshr could not start" => "dshr не удалось запустить",
        "Retry after fixing the provider/config, or start in safe mode (external plugins disabled)." => {
            "Повторите попытку после исправления провайдера/конфигурации или запустите безопасный режим (внешние плагины отключены)."
        }
        "Retry" => "Повторить",
        "Safe mode" => "Безопасный режим",
        "Export diagnostics" => "Экспорт диагностики",
        "Disable plugins" => "Отключить плагины",
        "Enable plugins" => "Включить плагины",
        "Profiles" => "Профили",
        "Cordis plugins" => "Плагины Cordis",
        "Disable" => "Отключить",
        "Enable" => "Включить",
        "Cancel" => "Отмена",
        "OK" => "OK",
        "invalid port: " => "некорректный порт: ",
        "Installed " => "Установлено ",
        "Install failed: " => "Установка не удалась: ",
        "Replacing " => "Замена ",
        " and restarting" => " и перезапуск",
        other => other,
    }
}

pub(crate) fn tr(text: &'static str) -> &'static str {
    tr_for(ui_lang(), text)
}

/// Localized text for one Settings-window placeholder key (`T_*`).
#[cfg(test)]
pub(crate) fn settings_string(lang: &str, key: &str) -> &'static str {
    settings_strings()
        .iter()
        .find(|(name, _, _)| *name == key)
        .map(|(_, en, ru)| if lang == "ru" { *ru } else { *en })
        .unwrap_or_default()
}

/// `(placeholder key, English, Russian)` for the Settings window template.
pub(crate) fn settings_strings() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("T_TITLE", "dshr settings", "dshr — настройки"),
        ("T_SETTINGS", "Settings", "Настройки"),
        (
            "T_INTRO",
            "Choose how dshr reaches a model, then where its server runs. Credentials stay on this Mac in <code>~/.dshr/desktop.env</code> (0600).",
            "Выберите, как dshr обращается к модели, а затем где работает его сервер. Ключи хранятся на этом Mac в <code>~/.dshr/desktop.env</code> (0600).",
        ),
        ("T_EDIT", "Edit", "Изменить"),
        ("T_DEEPSEEK_ACCOUNT", "account", "аккаунт"),
        ("T_API_KEY_TAG", "api key", "ключ API"),
        ("T_MODEL", "Model", "Модель"),
        ("T_AUTHENTICATION", "Authentication", "Аутентификация"),
        (
            "T_AUTH_ACCOUNT",
            "DeepSeek account token",
            "Токен аккаунта DeepSeek",
        ),
        ("T_API_KEY", "API key", "Ключ API"),
        ("T_SHOW_KEY", "Show key", "Показать ключ"),
        ("T_HIDE_KEY", "Hide key", "Скрыть ключ"),
        ("T_APPLY", "Apply", "Применить"),
        ("T_CANCEL", "Cancel", "Отмена"),
        ("T_BASE_URL", "Base URL", "Базовый URL"),
        (
            "T_OPENAI_COMPATIBLE",
            "OpenAI-compatible",
            "OpenAI-совместимый",
        ),
        ("T_PROJECT_FOLDER", "Project folder", "Папка проекта"),
        ("T_WORKSPACE_TAG", "workspace", "рабочая папка"),
        ("T_CHOOSE", "Choose…", "Выбрать…"),
        ("T_SERVER", "Server", "Сервер"),
        (
            "T_WHERE_HARNESS",
            "Where the harness runs",
            "Где работает harness",
        ),
        (
            "T_RUN_EMBEDDED",
            "Run the embedded server (default)",
            "Запускать встроенный сервер (по умолчанию)",
        ),
        (
            "T_ATTACH_SERVE",
            "Attach to a running dshr serve",
            "Подключиться к работающему dshr serve",
        ),
        ("T_SERVER_URL", "Server URL", "URL сервера"),
        ("T_SERVER_TOKEN", "Server token", "Токен сервера"),
        (
            "T_TOKEN_PLACEHOLDER",
            "token printed by dshr serve",
            "токен, напечатанный dshr serve",
        ),
        ("T_SHOW_TOKEN", "Show token", "Показать токен"),
        ("T_UPDATES", "Updates", "Обновления"),
        ("T_CHANNEL", "Channel", "Канал"),
        ("T_STABLE", "Stable", "Стабильный"),
        ("T_BETA", "Beta", "Бета"),
        ("T_APPLY_CHANNEL", "Apply channel", "Применить канал"),
        ("T_CHECK_NOW", "Check now", "Проверить сейчас"),
        ("T_DOWNLOAD", "Download", "Скачать"),
        ("T_INSTALL", "Install", "Установить"),
        ("T_SIGN_IN", "Sign in with DeepSeek", "Войти через DeepSeek"),
        ("T_APP_SETTINGS", "App settings…", "Настройки приложения…"),
        ("T_SAVING", "saving…", "сохранение…"),
        (
            "T_WAITING_BROWSER",
            "waiting for the browser…",
            "ожидание браузера…",
        ),
        (
            "T_UPDATE_CHANNEL_SAVED",
            "update channel saved",
            "канал обновлений сохранён",
        ),
        ("T_WORKING", "working…", "выполняется…"),
        (
            "T_UPDATE_FAILED_PREFIX",
            "update failed: ",
            "ошибка обновления: ",
        ),
        ("T_GITHUB_RELEASES", "GitHub Releases", "Релизы GitHub"),
    ]
}

/// Translates the `{{LANG}}` and `{{T_*}}` placeholders of the Settings window.
pub(crate) fn localize_settings_template(lang: &str, template: &str) -> String {
    let mut out = template.replace("{{LANG}}", lang);
    for (key, en, ru) in settings_strings() {
        let text = if lang == "ru" { *ru } else { *en };
        out = out.replace(&format!("{{{{{key}}}}}"), text);
    }
    out
}

/// Localized settings-form validation errors (rendered in the Settings window).
pub(crate) fn error_attach_url_required(lang: &str) -> String {
    if lang == "ru" {
        "В режиме подключения требуется URL сервера".to_owned()
    } else {
        "A server URL is required in attach mode".to_owned()
    }
}

pub(crate) fn error_url_scheme(lang: &str) -> String {
    if lang == "ru" {
        "URL сервера должен начинаться с http:// или https://".to_owned()
    } else {
        "The server URL must start with http:// or https://".to_owned()
    }
}

pub(crate) fn error_server_unreachable(lang: &str, url: &str, detail: &str) -> String {
    if lang == "ru" {
        format!("сервер {url} недоступен: {detail}")
    } else {
        format!("server {url} is not reachable: {detail}")
    }
}

pub(crate) fn error_invalid_port(lang: &str, error: &str) -> String {
    if lang == "ru" {
        format!("некорректный порт: {error}")
    } else {
        format!("invalid port: {error}")
    }
}

pub(crate) fn error_unknown_update_channel(lang: &str, channel: &str) -> String {
    if lang == "ru" {
        format!("неизвестный канал обновлений: {channel}")
    } else {
        format!("unknown update channel: {channel}")
    }
}

pub(crate) fn error_profile_name(lang: &str) -> &'static str {
    if lang == "ru" {
        "имя профиля: 1–64 ASCII-буквы, цифры, '.', '-' или '_', не 'default'"
    } else {
        "profile name must be 1-64 ASCII letters, digits, '.', '-' or '_' and not 'default'"
    }
}

pub(crate) fn error_profile_exists(lang: &str, name: &str) -> String {
    if lang == "ru" {
        format!("профиль '{name}' уже существует")
    } else {
        format!("profile '{name}' already exists")
    }
}

pub(crate) fn error_folder_missing(lang: &str, path: &str) -> String {
    if lang == "ru" {
        format!("папка не существует: {path}")
    } else {
        format!("folder does not exist: {path}")
    }
}

pub(crate) fn error_not_folder(lang: &str, path: &str) -> String {
    if lang == "ru" {
        format!("не папка: {path}")
    } else {
        format!("not a folder: {path}")
    }
}

pub(crate) fn error_folder_access(lang: &str, path: &str, error: &str) -> String {
    if lang == "ru" {
        format!("папка {path}: {error}")
    } else {
        format!("folder {path}: {error}")
    }
}

/// Updater status details (stored in `desktop-update-state.json` and shown in
/// the Settings window and tray notifications).
pub(crate) fn update_not_checked(lang: &str) -> &'static str {
    if lang == "ru" {
        "Ещё не проверялось"
    } else {
        "Not checked yet"
    }
}

pub(crate) fn update_checking(lang: &str) -> &'static str {
    if lang == "ru" {
        "Проверка релизов GitHub"
    } else {
        "Checking GitHub releases"
    }
}

pub(crate) fn update_available(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("Доступно обновление {version}")
    } else {
        format!("Update {version} is available")
    }
}

pub(crate) fn update_latest(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("dshr {version} — последняя версия")
    } else {
        format!("dshr {version} is the latest version")
    }
}

pub(crate) fn update_downloading(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("Загрузка {version}")
    } else {
        format!("Downloading {version}")
    }
}

pub(crate) fn update_downloaded(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("Загружено {version} — готово к установке")
    } else {
        format!("Downloaded {version} — ready to install")
    }
}

pub(crate) fn update_installing(lang: &str) -> &'static str {
    if lang == "ru" {
        "Установка загруженного обновления"
    } else {
        "Installing the downloaded update"
    }
}

pub(crate) fn update_replacing(lang: &str, bundle: &str) -> String {
    if lang == "ru" {
        format!("Замена {bundle} и перезапуск")
    } else {
        format!("Replacing {bundle} and restarting")
    }
}

pub(crate) fn update_github_error(lang: &str, detail: &str) -> String {
    if lang == "ru" {
        format!("Ошибка GitHub API HTTP: {detail}")
    } else {
        format!("GitHub API HTTP error: {detail}")
    }
}

pub(crate) fn update_channel_status(lang: &str, channel: &str) -> String {
    if lang == "ru" {
        format!("Канал обновлений: {channel}")
    } else {
        format!("Update channel: {channel}")
    }
}

pub(crate) fn update_available_notification(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("{version} доступна")
    } else {
        format!("{version} is available")
    }
}

pub(crate) fn update_opening_release(lang: &str, version: &str) -> String {
    if lang == "ru" {
        format!("{version} — открываю страницу релиза")
    } else {
        format!("{version} — opening the release page")
    }
}

pub(crate) fn update_quit_and_replace(lang: &str, path: &str) -> String {
    if lang == "ru" {
        format!("{path} — выйдите из приложения и замените его")
    } else {
        format!("{path} — quit and replace the app")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_language_follows_ui_language_with_explicit_override() {
        // Explicit DSHR_DESKTOP_LANG wins over ui.language and the locale.
        assert_eq!(desktop_lang(Some("en"), Some("ru"), "ru_RU"), "en");
        assert_eq!(desktop_lang(Some("ru"), Some("en"), "en_US"), "ru");
        // Otherwise ui.language chooses the native surfaces.
        assert_eq!(desktop_lang(None, Some("ru"), "en_US"), "ru");
        assert_eq!(desktop_lang(None, Some("en"), "ru_RU"), "en");
        // No ui.language keeps the system-locale fallback.
        assert_eq!(desktop_lang(None, None, "ru_RU"), "ru");
        assert_eq!(desktop_lang(None, None, "en_US"), "en");
        assert_eq!(desktop_lang(None, Some("unknown"), "ru_RU"), "ru");
    }

    #[test]
    fn config_ui_language_is_read_from_home() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            "version: 1\nui:\n  language: ru\n",
        )
        .expect("config");
        assert_eq!(configured_ui_language(dir.path()), Some("ru"));
        std::fs::write(
            dir.path().join("config.yaml"),
            "version: 1\nui:\n  language: en\n",
        )
        .expect("config");
        assert_eq!(configured_ui_language(dir.path()), Some("en"));
        std::fs::write(dir.path().join("config.yaml"), "version: 1\n").expect("config");
        assert_eq!(configured_ui_language(dir.path()), None);
        std::fs::write(
            dir.path().join("config.yaml"),
            "version: 1\nui:\n  language: de\n",
        )
        .expect("config");
        assert_eq!(configured_ui_language(dir.path()), None);
    }

    #[test]
    fn russian_shell_strings_differ_from_english() {
        for (english, russian) in [
            ("Settings…", "Настройки…"),
            ("Quit", "Выход"),
            ("Updates", "Обновления"),
            ("Stable", "Стабильный"),
            ("dshr settings", "dshr — настройки"),
            ("dshr recovery", "dshr — восстановление"),
            ("dshr could not start", "dshr не удалось запустить"),
            ("Retry", "Повторить"),
            ("Disable plugins", "Отключить плагины"),
            ("not configured", "не настроено"),
        ] {
            assert_eq!(tr_for("ru", english), russian);
            assert_eq!(tr_for("en", english), english);
        }
        assert_eq!(
            tr_for("ru", "Unknown key stays English"),
            "Unknown key stays English",
            "unknown keys fall back to English"
        );
    }

    #[test]
    fn settings_strings_are_complete_and_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for (key, en, ru) in settings_strings() {
            assert!(seen.insert(*key), "duplicate settings key {key}");
            assert!(!en.is_empty(), "{key} has no English text");
            assert!(!ru.is_empty(), "{key} has no Russian text");
            assert!(
                !en.chars().any(|ch| ('\u{0400}'..='\u{04FF}').contains(&ch)),
                "{key} leaks Cyrillic into English: {en}"
            );
            assert_ne!(en, ru, "{key} is not translated");
        }
        assert_eq!(settings_string("ru", "T_SETTINGS"), "Настройки");
        assert_eq!(settings_string("en", "T_SETTINGS"), "Settings");
    }

    #[test]
    fn settings_template_uses_only_known_translation_keys() {
        let template = include_str!("../ui/settings.html");
        let mut keys = 0;
        for chunk in template.split("{{").skip(1) {
            let Some(key) = chunk.split("}}").next() else {
                continue;
            };
            if !key.starts_with("T_") {
                continue;
            }
            keys += 1;
            assert!(
                settings_strings().iter().any(|(name, _, _)| *name == key),
                "template placeholder {{{{{key}}}}} has no translation"
            );
        }
        assert!(
            keys > 40,
            "expected the template to localize its labels, saw {keys}"
        );
        assert!(
            !template.contains(">Settings<"),
            "hardcoded Settings label remains"
        );
        let ru = localize_settings_template("ru", template);
        assert!(
            ru.contains(">Настройки<"),
            "Russian template keeps Settings"
        );
        assert!(ru.contains("lang=\"ru\""));
        let en = localize_settings_template("en", template);
        assert!(en.contains(">Settings<"));
        assert!(en.contains("lang=\"en\""));
        assert!(!ru.contains(">Edit<"));
        assert!(!ru.contains(">Sign in with DeepSeek<"));
    }

    #[test]
    fn updater_messages_are_localized() {
        for (ru, en) in [
            (
                update_available("ru", "1.2.0"),
                update_available("en", "1.2.0"),
            ),
            (update_latest("ru", "0.3.0"), update_latest("en", "0.3.0")),
            (
                update_downloading("ru", "1.2.0"),
                update_downloading("en", "1.2.0"),
            ),
            (
                update_downloaded("ru", "1.2.0"),
                update_downloaded("en", "1.2.0"),
            ),
            (
                update_replacing("ru", "a.app"),
                update_replacing("en", "a.app"),
            ),
            (
                update_github_error("ru", "503"),
                update_github_error("en", "503"),
            ),
            (
                update_channel_status("ru", "stable"),
                update_channel_status("en", "stable"),
            ),
            (
                update_available_notification("ru", "1.2.0"),
                update_available_notification("en", "1.2.0"),
            ),
            (
                error_attach_url_required("ru"),
                error_attach_url_required("en"),
            ),
            (error_url_scheme("ru"), error_url_scheme("en")),
            (
                error_server_unreachable("ru", "http://x", "refused"),
                error_server_unreachable("en", "http://x", "refused"),
            ),
            (
                error_invalid_port("ru", "bad"),
                error_invalid_port("en", "bad"),
            ),
        ] {
            assert_ne!(ru, en);
            assert!(!ru.is_empty() && !en.is_empty());
            assert!(!en.chars().any(|ch| ('\u{0400}'..='\u{04FF}').contains(&ch)));
        }
        assert_ne!(update_not_checked("ru"), update_not_checked("en"));
        assert_ne!(update_checking("ru"), update_checking("en"));
        assert_ne!(update_installing("ru"), update_installing("en"));
    }
}

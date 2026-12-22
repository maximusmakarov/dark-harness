//! Display strings for the web shell screens (Quality, Settings, Plugins and
//! generated plugin settings) and their status/error messages.
//!
//! Wire keys, enum values, class names and server error bodies stay in the
//! components; only human-readable text lives here. Every field is filled for
//! both languages and an English translation must not contain Cyrillic.

use crate::Lang;

/// Display labels for Settings → Quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualityLabels {
    pub heading: &'static str,
    pub intro: &'static str,
    pub source_models: &'static str,
    pub source_recommended: &'static str,
    pub source_provider: &'static str,
    pub instructions_note: &'static str,
    pub no_agents: &'static str,
    pub no_skills: &'static str,
    pub discovered_skills: &'static str,
    pub max_steps: &'static str,
    pub max_tokens: &'static str,
    pub output_limit: &'static str,
    pub compaction_threshold: &'static str,
    pub keep_last_turns: &'static str,
    pub max_summary: &'static str,
    pub save: &'static str,
    pub reset: &'static str,
    pub saving: &'static str,
    pub restoring: &'static str,
    pub saved: &'static str,
    pub restored: &'static str,
    pub conflict: &'static str,
}

/// Display labels for the Settings dialog (all tabs except Models, which has
/// its own [`crate::ModelsLabels`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsLabels {
    pub title: &'static str,
    pub close_title: &'static str,
    pub close: &'static str,
    pub tab_account: &'static str,
    pub tab_general: &'static str,
    pub tab_presets: &'static str,
    pub tab_connection: &'static str,
    pub tab_quality: &'static str,
    pub tab_models: &'static str,
    pub tab_search: &'static str,
    pub tab_plugins: &'static str,
    pub account_intro: &'static str,
    pub version: &'static str,
    pub profile: &'static str,
    pub home: &'static str,
    pub workspace: &'static str,
    pub permission: &'static str,
    pub license: &'static str,
    pub desktop_shell: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub account_note: &'static str,
    pub refresh: &'static str,
    pub open_models: &'static str,
    pub open_connection: &'static str,
    pub connection_intro: &'static str,
    pub server: &'static str,
    pub project_folder: &'static str,
    pub tray_hint: &'static str,
    pub choose_folder: &'static str,
    pub project_folder_note: &'static str,
    pub credentials_title: &'static str,
    pub credentials_note: &'static str,
    pub general_intro: &'static str,
    pub theme: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub language: &'static str,
    pub credential_onboarding: &'static str,
    pub onboarding_title: &'static str,
    pub onboarding_note: &'static str,
    pub desktop_update: &'static str,
    pub enter: &'static str,
    pub enter_title: &'static str,
    pub enter_note: &'static str,
    pub presets_intro: &'static str,
    pub uses_access: &'static str,
    pub set_default_title: &'static str,
    pub default_badge: &'static str,
    pub default_for_new_sessions: &'static str,
    pub set_as_default: &'static str,
    pub presets_note: &'static str,
    pub brave_key: &'static str,
    pub brave_placeholder: &'static str,
    pub save_key: &'static str,
    pub plugins_intro: &'static str,
    pub enabled: &'static str,
    pub disabled: &'static str,
    pub disable_plugin: &'static str,
    pub enable_plugin: &'static str,
    pub open_plugins: &'static str,
    pub plugin_settings_title: &'static str,
    pub plugin_settings_intro: &'static str,
}

/// Display labels for the Plugins dialog, its Discover cards and the official
/// DSH bundles catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginsLabels {
    pub title: &'static str,
    pub intro: &'static str,
    pub close_title: &'static str,
    pub close: &'static str,
    pub tab_discover: &'static str,
    pub tab_market: &'static str,
    pub tab_installed: &'static str,
    pub tab_builtin: &'static str,
    pub search_placeholder: &'static str,
    pub search: &'static str,
    pub featured: &'static str,
    pub search_results: &'static str,
    pub no_plugins: &'static str,
    pub installed_title: &'static str,
    pub checking: &'static str,
    pub check_updates: &'static str,
    pub no_installed: &'static str,
    pub version_unknown: &'static str,
    pub stopped: &'static str,
    pub not_running: &'static str,
    pub disable_plugin: &'static str,
    pub enable_plugin: &'static str,
    pub up_to_date: &'static str,
    pub update_check_failed: &'static str,
    pub remove: &'static str,
    pub client_panels: &'static str,
    pub no_client_panels: &'static str,
    pub open: &'static str,
    pub reload: &'static str,
    pub agent_tools: &'static str,
    pub install: &'static str,
    pub info: &'static str,
    pub review: &'static str,
    pub experimental: &'static str,
    pub compatible: &'static str,
    pub incompatible: &'static str,
    pub installed_tag: &'static str,
    pub kind_optional: &'static str,
    pub kind_on_demand: &'static str,
    pub kind_connector: &'static str,
    pub kind_official: &'static str,
    pub official_title: &'static str,
    pub official_intro: &'static str,
    pub loading_official: &'static str,
    pub close_plugin_details: &'static str,
    pub homepage: &'static str,
    pub repository: &'static str,
    pub rating_prompt: &'static str,
    pub review_prompt: &'static str,
}

/// Display labels for the generated plugin settings page inside Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginSettingsLabels {
    pub nothing_to_save: &'static str,
    pub saving: &'static str,
    pub saved: &'static str,
    pub save: &'static str,
    pub refresh: &'static str,
    pub no_pages: &'static str,
    pub nested_secret: &'static str,
    pub secret_placeholder: &'static str,
}

impl Lang {
    /// Display labels for Settings → Quality.
    #[must_use]
    pub fn quality_labels(self) -> QualityLabels {
        match self {
            Self::Ru => QualityLabels {
                heading: "Качество",
                intro: "Лимиты применяются к следующему ходу без перезапуска. Пустые значения недопустимы; используйте «Сбросить», чтобы вернуть значения сервера по умолчанию.",
                source_models: "задано в Models",
                source_recommended: "рекомендовано по умолчанию",
                source_provider: "по умолчанию провайдера",
                instructions_note: "Инструкции проекта (AGENTS.md) и навыки читаются с диска на каждом ходу; чтобы изменить их, отредактируйте файлы в редакторе.",
                no_agents: "AGENTS.md не найден.",
                no_skills: "Навыки не найдены.",
                discovered_skills: "Найденные навыки:",
                max_steps: "Максимум шагов за ход",
                max_tokens: "Максимум выходных токенов за запрос",
                output_limit: "Лимит вывода инструментов (символов)",
                compaction_threshold: "Сжатие при (токенов)",
                keep_last_turns: "Хранить последние ходы после сжатия",
                max_summary: "Максимум токенов сводки",
                save: "Сохранить",
                reset: "Сбросить к значениям по умолчанию",
                saving: "Сохранение…",
                restoring: "Восстановление значений по умолчанию…",
                saved: "Сохранено; применится к следующему ходу.",
                restored: "Значения по умолчанию восстановлены; применится к следующему ходу.",
                conflict: "Настройки изменены в другом месте; перезагружены. Проверьте значения и сохраните снова.",
            },
            Self::En => QualityLabels {
                heading: "Quality",
                intro: "Runtime limits are applied to the next turn without a restart. Empty values are not allowed; use Reset to return to the server defaults.",
                source_models: "set in Models",
                source_recommended: "recommended default",
                source_provider: "provider default",
                instructions_note: "Project instructions (AGENTS.md) and skills are read from disk on every turn; edit the files in your editor to change them.",
                no_agents: "No AGENTS.md found.",
                no_skills: "No skills discovered.",
                discovered_skills: "Discovered skills:",
                max_steps: "Max steps per turn",
                max_tokens: "Max output tokens per request",
                output_limit: "Tool output limit (chars)",
                compaction_threshold: "Compact at (tokens)",
                keep_last_turns: "Keep last turns after compaction",
                max_summary: "Max summary tokens",
                save: "Save",
                reset: "Reset to defaults",
                saving: "Saving…",
                restoring: "Restoring defaults…",
                saved: "Saved; applies to the next turn.",
                restored: "Defaults restored; applies to the next turn.",
                conflict: "Settings changed elsewhere; reloaded. Review the values and save again.",
            },
        }
    }

    #[must_use]
    pub fn quality_summary(self, provider: &str, model: &str, level: &str, source: &str) -> String {
        match self {
            Self::Ru => {
                format!("Активная модель: {provider} · {model} · рассуждения: {level} ({source})")
            }
            Self::En => {
                format!("Active model: {provider} · {model} · reasoning: {level} ({source})")
            }
        }
    }

    #[must_use]
    pub fn quality_defaults(self, steps: u64, tokens: u64, chars: u64, compaction: u64) -> String {
        match self {
            Self::Ru => format!(
                "По умолчанию: шагов — {steps}, выходных токенов — {tokens}, символов вывода — {chars}, сжатие при {compaction} токенах."
            ),
            Self::En => format!(
                "Defaults: {steps} steps, {tokens} output tokens, {chars} output chars, compaction at {compaction} tokens."
            ),
        }
    }

    #[must_use]
    pub fn quality_number_error(self, field: &str) -> String {
        match self {
            Self::Ru => format!("{field}: нужно целое число"),
            Self::En => format!("{field} must be a whole number"),
        }
    }

    /// Display labels for the Settings dialog.
    #[must_use]
    pub fn settings_labels(self) -> SettingsLabels {
        match self {
            Self::Ru => SettingsLabels {
                title: "Настройки",
                close_title: "Закрыть настройки",
                close: "Закрыть",
                tab_account: "Аккаунт",
                tab_general: "Общие",
                tab_presets: "Пресеты агентов",
                tab_connection: "Подключение",
                tab_quality: "Качество",
                tab_models: "Модели",
                tab_search: "Веб-поиск",
                tab_plugins: "Встроенные плагины",
                account_intro: "У dshr нет облачного аккаунта: этот home — локальная идентичность, с которой работает сервер. Ключи провайдеров и вход находятся в Models или в настольном окне настроек.",
                version: "Версия",
                profile: "Профиль",
                home: "Каталог",
                workspace: "Рабочая папка",
                permission: "Права доступа",
                license: "Лицензия",
                desktop_shell: "Настольная оболочка",
                yes: "да",
                no: "нет",
                account_note: "Просмотр файлов и подтверждения инструментов ограничены рабочей папкой выше.",
                refresh: "Обновить",
                open_models: "Открыть «Модели»",
                open_connection: "Открыть «Подключение»",
                connection_intro: "Локальные сессии (loopback) аутентифицируются автоматически. Для удалённого сервера откройте его URL с ?token=… или используйте настройки подключения в настольном приложении.",
                server: "Сервер",
                project_folder: "Папка проекта",
                tray_hint: "Изменить её можно в трее → «Настройки…» → «Папка проекта».",
                choose_folder: "Выбрать папку…",
                project_folder_note: "Новые сессии запускаются в этой папке; старые остаются в папке, где были созданы. В настольном приложении её меняют через трей → «Настройки…» → «Папка проекта» или кнопкой выше.",
                credentials_title: "Ключи и режим сервера",
                credentials_note: "Ключ API, провайдер и режим сервера задаются в настольном окне настроек (вход через DeepSeek, desktop.env / desktop-server.json). Этот экран показывает текущее состояние подключения.",
                general_intro: "Оформление и язык применяются сразу в этом браузере; ui.language хранится в config.yaml, поэтому его видят все клиенты этого home.",
                theme: "Тема",
                theme_dark: "Тёмная",
                theme_light: "Светлая",
                language: "Язык",
                credential_onboarding: "Знакомство с ключом",
                onboarding_title: "Показывать первый шаг с ключом DeepSeek",
                onboarding_note: "Применится при следующей загрузке страницы.",
                desktop_update: "Обновление приложения",
                enter: "Клавиша Enter",
                enter_title: "Enter отправляет сообщение",
                enter_note: "Вкл.: Enter отправляет, Shift+Enter — новая строка. Выкл.: Enter — новая строка, Ctrl/Cmd+Enter отправляет.",
                presets_intro: "Композер выполняет ход под одной ролью. Plan, Question и Orchestration работают только на чтение; Coding использует уровень доступа, выбранный рядом с чипом режима.",
                uses_access: "Использует выбранный уровень доступа",
                set_default_title: "Сделать значением по умолчанию для новых сессий",
                default_badge: "По умолчанию",
                default_for_new_sessions: "По умолчанию для новых сессий",
                set_as_default: "Сделать по умолчанию",
                presets_note: "Значение по умолчанию применяется к новым сессиям; открытая сессия сохраняет свой режим. Режим одного хода меняется чипом в композере.",
                brave_key: "Ключ API Brave Search",
                brave_placeholder: "оставьте пустым, чтобы сохранить текущий ключ",
                save_key: "Сохранить ключ",
                plugins_intro: "Просмотрите плагины, которые поставляет эта сборка. Настроить или установить другие можно на странице Plugins.",
                enabled: "Включён",
                disabled: "Отключён",
                disable_plugin: "Отключить плагин",
                enable_plugin: "Включить плагин",
                open_plugins: "Открыть плагины",
                plugin_settings_title: "Настройки плагинов",
                plugin_settings_intro: "Сгенерированные страницы для пространств настроек, которые предоставляют плагины. Плагин со своей страницей отключает их автоматически.",
            },
            Self::En => SettingsLabels {
                title: "Settings",
                close_title: "Close settings",
                close: "Close",
                tab_account: "Account",
                tab_general: "General",
                tab_presets: "Agent presets",
                tab_connection: "Connection",
                tab_quality: "Quality",
                tab_models: "Models",
                tab_search: "Web search",
                tab_plugins: "Built-in plugins",
                account_intro: "dshr has no cloud account: this home is the local identity the server runs with. Provider credentials and sign-in live in Models or in the desktop Settings window.",
                version: "Version",
                profile: "Profile",
                home: "Home",
                workspace: "Workspace",
                permission: "Permission",
                license: "License",
                desktop_shell: "Desktop shell",
                yes: "yes",
                no: "no",
                account_note: "File inspection and tool approvals stay inside the workspace above.",
                refresh: "Refresh",
                open_models: "Open Models",
                open_connection: "Open Connection",
                connection_intro: "Loopback sessions authenticate automatically. For a remote server, open its URL with ?token=… or use the desktop attach settings.",
                server: "Server",
                project_folder: "Project folder",
                tray_hint: "Use the tray → Settings… → Project folder to change it.",
                choose_folder: "Choose folder…",
                project_folder_note: "New sessions run in this folder; old sessions keep the folder where they were created. In the desktop app, change it from the tray → Settings… → Project folder or with the button above.",
                credentials_title: "Credentials and server mode",
                credentials_note: "The API key, provider and server mode are configured in the desktop Settings window (Sign in with DeepSeek, desktop.env / desktop-server.json). This screen shows the live connection state.",
                general_intro: "Appearance and language apply immediately in this browser; ui.language is stored in config.yaml so every client of this home sees it.",
                theme: "Theme",
                theme_dark: "Dark",
                theme_light: "Light",
                language: "Language",
                credential_onboarding: "Credential onboarding",
                onboarding_title: "Offer the first-run DeepSeek key step",
                onboarding_note: "Applies to the next page load.",
                desktop_update: "Desktop update",
                enter: "Enter",
                enter_title: "Enter sends the message",
                enter_note: "On: Enter sends, Shift+Enter is a newline. Off: Enter is a newline, Ctrl/Cmd+Enter sends.",
                presets_intro: "The composer runs a turn under one role. Plan, Question and Orchestration are read-only; Coding uses the access level selected next to the mode chip.",
                uses_access: "Uses the access level",
                set_default_title: "Set as the default for new sessions",
                default_badge: "Default",
                default_for_new_sessions: "Default for new sessions",
                set_as_default: "Set as default",
                presets_note: "The default applies to new sessions; an open session keeps the mode persisted for it. Change one turn's mode from the chip in the composer.",
                brave_key: "Brave Search API key",
                brave_placeholder: "leave empty to keep the saved key",
                save_key: "Save key",
                plugins_intro: "Inspect the plugins this deployment ships. Configure or install more on the Plugins page.",
                enabled: "Enabled",
                disabled: "Disabled",
                disable_plugin: "Disable plugin",
                enable_plugin: "Enable plugin",
                open_plugins: "Open Plugins",
                plugin_settings_title: "Plugin settings",
                plugin_settings_intro: "Generated pages for the settings namespaces plugins expose. A plugin that ships its own page opts out automatically.",
            },
        }
    }

    #[must_use]
    pub fn settings_preset_default(self, value: &str) -> String {
        match self {
            Self::Ru => format!("По умолчанию для новых сессий: {value}"),
            Self::En => format!("Default for new sessions: {value}"),
        }
    }

    #[must_use]
    pub fn settings_status_language(self, language: &str, default_preset: &str) -> String {
        match self {
            Self::Ru => format!("язык: {language} · по умолчанию: {default_preset}"),
            Self::En => format!("language: {language} · default: {default_preset}"),
        }
    }

    #[must_use]
    pub fn settings_status_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка: {error}"),
            Self::En => format!("error: {error}"),
        }
    }

    #[must_use]
    pub fn settings_status_conflict(self) -> &'static str {
        match self {
            Self::Ru => "Настройки изменены в другом месте; перезагружены. Повторите попытку.",
            Self::En => "Settings changed elsewhere; reloaded. Try again.",
        }
    }

    #[must_use]
    pub fn settings_status_enter(self, enabled: bool) -> &'static str {
        match (self, enabled) {
            (Self::Ru, true) => "Enter отправляет",
            (Self::Ru, false) => "Enter вставляет новую строку",
            (Self::En, true) => "Enter sends",
            (Self::En, false) => "Enter inserts a newline",
        }
    }

    #[must_use]
    pub fn settings_status_default_preset(self, value: &str, open_session: bool) -> String {
        match (self, open_session) {
            (Self::Ru, true) => format!(
                "По умолчанию для новых сессий: {value}. Эта открытая сессия сохраняет свой режим."
            ),
            (Self::Ru, false) => format!("По умолчанию для новых сессий: {value}."),
            (Self::En, true) => format!(
                "Default for new sessions: {value}. This open session keeps its current mode."
            ),
            (Self::En, false) => format!("Default for new sessions: {value}."),
        }
    }

    #[must_use]
    pub fn settings_status_default_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("Не удалось изменить пресет по умолчанию: {error}"),
            Self::En => format!("Could not change the default preset: {error}"),
        }
    }

    #[must_use]
    pub fn settings_status_language_saved(self, language: &str) -> String {
        match self {
            Self::Ru => format!("язык сохранён: {language}"),
            Self::En => format!("language saved: {language}"),
        }
    }

    #[must_use]
    pub fn settings_status_onboarding(self, enabled: bool) -> String {
        match (self, enabled) {
            (Self::Ru, true) => "знакомство с ключом: вкл.".to_owned(),
            (Self::Ru, false) => "знакомство с ключом: выкл.".to_owned(),
            (Self::En, true) => "credential onboarding: on".to_owned(),
            (Self::En, false) => "credential onboarding: off".to_owned(),
        }
    }

    #[must_use]
    pub fn settings_status_saved(self) -> &'static str {
        match self {
            Self::Ru => "сохранено",
            Self::En => "saved",
        }
    }

    #[must_use]
    pub fn settings_search_not_set(self) -> &'static str {
        match self {
            Self::Ru => "не задан",
            Self::En => "not set",
        }
    }

    #[must_use]
    pub fn settings_search_configured(self, source: &str, base: &str) -> String {
        match self {
            Self::Ru => format!("настроено ({source}){base}"),
            Self::En => format!("configured ({source}){base}"),
        }
    }

    #[must_use]
    pub fn settings_search_missing(self) -> &'static str {
        match self {
            Self::Ru => "Ключ Brave Search не задан: web_search вернёт ошибку",
            Self::En => "Brave Search key is not configured: web_search will return an error",
        }
    }

    #[must_use]
    pub fn settings_server_unknown(self) -> &'static str {
        match self {
            Self::Ru => "неизвестно",
            Self::En => "unknown",
        }
    }

    #[must_use]
    pub fn settings_server_reasoning(self, level: &str) -> String {
        match self {
            Self::Ru => format!(" · рассуждения {level}"),
            Self::En => format!(" · reasoning {level}"),
        }
    }

    #[must_use]
    pub fn settings_server_summary(self, origin: &str, health: &str, model: &str) -> String {
        match self {
            Self::Ru => format!(
                "{origin} · состояние: {health} · активная: {model}\nРежим сервера (встроенный / attach) и URL задаются в настольном окне настроек."
            ),
            Self::En => format!(
                "{origin} · health: {health} · active: {model}\nServer mode (embedded / attach) and URL are set in the desktop Settings window."
            ),
        }
    }

    #[must_use]
    pub fn access_label(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::Ru, "read_only") => "Только чтение",
            (Self::Ru, "danger_full") => "Полный доступ",
            (Self::Ru, "auto_review") => "Автопроверка",
            (Self::Ru, _) => "Запись в рабочей папке",
            (Self::En, "read_only") => "Read only",
            (Self::En, "danger_full") => "Full access",
            (Self::En, "auto_review") => "Auto review",
            (Self::En, _) => "Workspace write",
        }
    }

    #[must_use]
    pub fn preset_label(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::Ru, "plan") => "План",
            (Self::Ru, "coding") => "Кодинг",
            (Self::Ru, "question") => "Вопрос",
            (Self::Ru, "orchestration") => "Оркестрация",
            (Self::Ru, _) => "Кодинг",
            (Self::En, "plan") => "Plan",
            (Self::En, "coding") => "Coding",
            (Self::En, "question") => "Question",
            (Self::En, "orchestration") => "Orchestration",
            (Self::En, _) => "Coding",
        }
    }

    #[must_use]
    pub fn preset_role(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::Ru, "plan") => "Планировщик",
            (Self::Ru, "coding") => "Инженер",
            (Self::Ru, "question") => "Исследователь",
            (Self::Ru, "orchestration") => "Оркестратор",
            (Self::Ru, _) => "Инженер",
            (Self::En, "plan") => "Planner",
            (Self::En, "coding") => "Engineer",
            (Self::En, "question") => "Researcher",
            (Self::En, "orchestration") => "Orchestrator",
            (Self::En, _) => "Engineer",
        }
    }

    #[must_use]
    pub fn preset_description(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::Ru, "plan") => "Анализ только для чтения; без правок, патчей и shell-команд.",
            (Self::Ru, "coding") => {
                "Редактирует рабочую папку и запускает команды с подтверждениями."
            }
            (Self::Ru, "question") => "Отвечает на вопросы, читая данные только на чтение.",
            (Self::Ru, "orchestration") => {
                "Разбивает работу и делегирует; без прямых правок и shell."
            }
            (Self::Ru, _) => "Редактирует рабочую папку и запускает команды с подтверждениями.",
            (Self::En, "plan") => "Read-only analysis; no edits, patches or shell commands.",
            (Self::En, "coding") => "Edit the workspace and run commands with approvals.",
            (Self::En, "question") => "Answer questions from read-only inspection.",
            (Self::En, "orchestration") => "Decompose work and delegate; no direct edits or shell.",
            (Self::En, _) => "Edit the workspace and run commands with approvals.",
        }
    }

    /// Display labels for the Plugins dialog, its cards and the official
    /// bundles catalog.
    #[must_use]
    pub fn plugins_labels(self) -> PluginsLabels {
        match self {
            Self::Ru => PluginsLabels {
                title: "Плагины",
                intro: "Расширяйте dshr плагинами Cordis, инструментами MCP и клиентскими панелями.",
                close_title: "Закрыть плагины",
                close: "Закрыть",
                tab_discover: "Обзор",
                tab_market: "Маркет",
                tab_installed: "Установленные",
                tab_builtin: "Встроенные",
                search_placeholder: "Поиск плагинов…",
                search: "Найти",
                featured: "Рекомендуемые",
                search_results: "Результаты поиска",
                no_plugins: "Плагины не найдены.",
                installed_title: "Установленные плагины",
                checking: "Проверка…",
                check_updates: "Проверить обновления",
                no_installed: "Плагины Cordis не установлены.",
                version_unknown: "версия неизвестна",
                stopped: "Остановлен",
                not_running: "Не запущен",
                disable_plugin: "Отключить плагин",
                enable_plugin: "Включить плагин",
                up_to_date: "Актуально",
                update_check_failed: "Проверка обновлений не удалась",
                remove: "Удалить",
                client_panels: "Клиентские панели",
                no_client_panels: "Клиентские панели не подключены.",
                open: "Открыть",
                reload: "Перезагрузить",
                agent_tools: "Инструменты агента",
                install: "Установить",
                info: "Подробнее",
                review: "Отзыв",
                experimental: "Экспериментальный",
                compatible: "Совместим",
                incompatible: "Несовместим",
                installed_tag: "Установлен",
                kind_optional: "Необязательный",
                kind_on_demand: "По запросу",
                kind_connector: "Коннектор",
                kind_official: "Официальный",
                official_title: "Официальные бандлы DSH",
                official_intro: "Необязательные бандлы и бандлы по запросу, поставляемые DeepSeek Harness. Записи, которым нужны host-сервисы, запись сессий, композиция bundle-patch, нативные рантаймы или desktop-only frame-forwarding, помечены как несовместимые с причиной, недостающими возможностями и ответственным компонентом.",
                loading_official: "Загрузка официальных бандлов…",
                close_plugin_details: "Закрыть сведения о плагине",
                homepage: "Домашняя страница",
                repository: "Репозиторий",
                rating_prompt: "Оценка 1–5",
                review_prompt: "Отзыв (необязательно)",
            },
            Self::En => PluginsLabels {
                title: "Plugins",
                intro: "Extend dshr with Cordis plugins, MCP tools and client panels.",
                close_title: "Close plugins",
                close: "Close",
                tab_discover: "Discover",
                tab_market: "Market",
                tab_installed: "Installed",
                tab_builtin: "Built-in",
                search_placeholder: "Search plugins…",
                search: "Search",
                featured: "Featured",
                search_results: "Search results",
                no_plugins: "No plugins found.",
                installed_title: "Installed plugins",
                checking: "Checking…",
                check_updates: "Check for updates",
                no_installed: "No Cordis plugins installed.",
                version_unknown: "version unknown",
                stopped: "Stopped",
                not_running: "Not running",
                disable_plugin: "Disable plugin",
                enable_plugin: "Enable plugin",
                up_to_date: "Up to date",
                update_check_failed: "Update check failed",
                remove: "Remove",
                client_panels: "Client panels",
                no_client_panels: "No client panels are mounted.",
                open: "Open",
                reload: "Reload",
                agent_tools: "Agent tools",
                install: "Install",
                info: "Info",
                review: "Review",
                experimental: "Experimental",
                compatible: "Compatible",
                incompatible: "Incompatible",
                installed_tag: "Installed",
                kind_optional: "Optional",
                kind_on_demand: "On demand",
                kind_connector: "Connector",
                kind_official: "Official",
                official_title: "Official DSH bundles",
                official_intro: "Optional and on-demand bundles shipped by DeepSeek Harness. Entries that need host services, session writes, bundle-patch composition, native runtimes or desktop-only frame forwarding are marked incompatible with the reason, missing capabilities and owning component.",
                loading_official: "Loading official bundles…",
                close_plugin_details: "Close plugin details",
                homepage: "Homepage",
                repository: "Repository",
                rating_prompt: "Rating 1-5",
                review_prompt: "Review (optional)",
            },
        }
    }

    #[must_use]
    pub fn plugin_running(self, tools: usize, generation: u64) -> String {
        match self {
            Self::Ru => format!("Работает · инструментов: {tools} · поколение {generation}"),
            Self::En => format!("Running · {tools} tool(s) · generation {generation}"),
        }
    }

    #[must_use]
    pub fn plugin_update_to(self, latest: &str) -> String {
        match self {
            Self::Ru => format!("Обновить до {latest}"),
            Self::En => format!("Update to {latest}"),
        }
    }

    #[must_use]
    pub fn plugin_not_installable(self, reason: &str) -> String {
        match self {
            Self::Ru => format!("Не устанавливается в dshr: {reason}"),
            Self::En => format!("Not installable in dshr: {reason}"),
        }
    }

    #[must_use]
    pub fn official_owner(self, owner: &str) -> String {
        match self {
            Self::Ru => format!("Ответственный компонент: {owner}"),
            Self::En => format!("Owning component: {owner}"),
        }
    }

    #[must_use]
    pub fn plugin_reloading(self, name: &str) -> String {
        match self {
            Self::Ru => format!("перезагрузка {name}…"),
            Self::En => format!("reloading {name}…"),
        }
    }

    #[must_use]
    pub fn plugin_reloaded(self) -> &'static str {
        match self {
            Self::Ru => "перезагружено",
            Self::En => "reloaded",
        }
    }

    #[must_use]
    pub fn plugin_reload_failed(self, detail: &str) -> String {
        match self {
            Self::Ru => format!("не удалось перезагрузить: {detail}"),
            Self::En => format!("reload failed: {detail}"),
        }
    }

    #[must_use]
    pub fn plugin_reload_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка перезагрузки: {error}"),
            Self::En => format!("reload error: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_installing(self, name: &str) -> String {
        match self {
            Self::Ru => format!("установка {name}…"),
            Self::En => format!("installing {name}…"),
        }
    }

    #[must_use]
    pub fn plugin_installed_from_catalog(self, name: &str) -> String {
        match self {
            Self::Ru => format!("{name} установлен — он появится после перезагрузки конфигурации"),
            Self::En => {
                format!("installed {name} — it will appear once the config watcher reloads")
            }
        }
    }

    #[must_use]
    pub fn plugin_install_failed_http(self, status: impl std::fmt::Display) -> String {
        match self {
            Self::Ru => format!("установка не удалась: HTTP {status}"),
            Self::En => format!("install failed: HTTP {status}"),
        }
    }

    #[must_use]
    pub fn plugin_install_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка установки: {error}"),
            Self::En => format!("install error: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_loading(self, name: &str) -> String {
        match self {
            Self::Ru => format!("загрузка {name}…"),
            Self::En => format!("loading {name}…"),
        }
    }

    #[must_use]
    pub fn plugin_info_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка сведений: {error}"),
            Self::En => format!("info error: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_checked_updates(self, checked: usize) -> String {
        match self {
            Self::Ru => format!("проверено обновлений плагинов: {checked}"),
            Self::En => format!("checked {checked} plugin update(s)"),
        }
    }

    #[must_use]
    pub fn plugin_update_check_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка проверки обновлений: {error}"),
            Self::En => format!("update check error: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_updating(self, name: &str) -> String {
        match self {
            Self::Ru => format!("обновление {name}…"),
            Self::En => format!("updating {name}…"),
        }
    }

    #[must_use]
    pub fn plugin_update_done(self, name: &str) -> String {
        match self {
            Self::Ru => format!("{name} обновлён"),
            Self::En => format!("updated {name}"),
        }
    }

    #[must_use]
    pub fn plugin_update_done_version(self, name: &str, version: &str) -> String {
        match self {
            Self::Ru => format!("{name} обновлён до v{version}"),
            Self::En => format!("updated {name} to v{version}"),
        }
    }

    #[must_use]
    pub fn plugin_update_failed(self, detail: &str) -> String {
        match self {
            Self::Ru => format!("обновление не удалось: {detail}"),
            Self::En => format!("update failed: {detail}"),
        }
    }

    #[must_use]
    pub fn plugin_update_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка обновления: {error}"),
            Self::En => format!("update error: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_review_saved(self) -> &'static str {
        match self {
            Self::Ru => "отзыв сохранён",
            Self::En => "review saved",
        }
    }

    #[must_use]
    pub fn plugin_working(self) -> &'static str {
        match self {
            Self::Ru => "выполняется…",
            Self::En => "working…",
        }
    }

    #[must_use]
    pub fn plugin_done(self) -> &'static str {
        match self {
            Self::Ru => "готово",
            Self::En => "done",
        }
    }

    #[must_use]
    pub fn plugin_failed_http(self, status: impl std::fmt::Display) -> String {
        match self {
            Self::Ru => format!("ошибка: HTTP {status}"),
            Self::En => format!("failed: HTTP {status}"),
        }
    }

    #[must_use]
    pub fn plugin_failed(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка: {error}"),
            Self::En => format!("failed: {error}"),
        }
    }

    #[must_use]
    pub fn plugin_searching(self) -> &'static str {
        match self {
            Self::Ru => "поиск…",
            Self::En => "searching…",
        }
    }

    #[must_use]
    pub fn plugin_packages(self, count: usize) -> String {
        match self {
            Self::Ru => format!("пакетов: {count}"),
            Self::En => format!("{count} package(s)"),
        }
    }

    #[must_use]
    pub fn plugin_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка: {error}"),
            Self::En => format!("error: {error}"),
        }
    }

    #[must_use]
    pub fn official_catalog_error(self, message: &str) -> String {
        match self {
            Self::Ru => format!("ошибка каталога официальных бандлов: {message}"),
            Self::En => format!("official catalog error: {message}"),
        }
    }

    #[must_use]
    pub fn official_installing(self, name: &str) -> String {
        match self {
            Self::Ru => format!("установка официального бандла {name}…"),
            Self::En => format!("installing official bundle {name}…"),
        }
    }

    #[must_use]
    pub fn official_installed(self, name: &str) -> String {
        match self {
            Self::Ru => format!(
                "официальный бандл {name} установлен — он появится после перезагрузки плагинов"
            ),
            Self::En => format!(
                "installed official bundle {name} — it will appear once the plugin watcher reloads"
            ),
        }
    }

    #[must_use]
    pub fn official_install_failed(self, detail: &str) -> String {
        match self {
            Self::Ru => format!("установка официального бандла не удалась: {detail}"),
            Self::En => format!("official install failed: {detail}"),
        }
    }

    #[must_use]
    pub fn official_install_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка установки официального бандла: {error}"),
            Self::En => format!("official install error: {error}"),
        }
    }

    /// Display labels for the generated plugin settings page.
    #[must_use]
    pub fn plugin_settings_labels(self) -> PluginSettingsLabels {
        match self {
            Self::Ru => PluginSettingsLabels {
                nothing_to_save: "Нечего сохранять",
                saving: "Сохранение…",
                saved: "Сохранено",
                save: "Сохранить",
                refresh: "Обновить",
                no_pages: "Ни один плагин не предоставляет сгенерированную страницу настроек.",
                nested_secret: "Секретное поле вложено в JSON-группу; редактирование группы заменит его.",
                secret_placeholder: "сохранённый секрет — оставьте пустым, чтобы сохранить",
            },
            Self::En => PluginSettingsLabels {
                nothing_to_save: "Nothing to save",
                saving: "Saving…",
                saved: "Saved",
                save: "Save",
                refresh: "Refresh",
                no_pages: "No plugin exposes a generated settings page.",
                nested_secret: "A secret field is nested inside a JSON group; editing that group replaces it.",
                secret_placeholder: "saved secret — leave empty to keep",
            },
        }
    }

    #[must_use]
    pub fn plugin_settings_moved(self, revision: u64) -> String {
        match self {
            Self::Ru => format!("Настройки перешли на ревизию {revision}; обновите и повторите"),
            Self::En => format!("Moved to revision {revision}; refresh and retry"),
        }
    }

    #[must_use]
    pub fn plugin_settings_not_number(self, field: &str) -> String {
        match self {
            Self::Ru => format!("'{field}' — не число"),
            Self::En => format!("'{field}' is not a number"),
        }
    }

    #[must_use]
    pub fn plugin_settings_not_json(self, field: &str, error: &str) -> String {
        match self {
            Self::Ru => format!("'{field}' — некорректный JSON: {error}"),
            Self::En => format!("'{field}' is not valid JSON: {error}"),
        }
    }
}

/// Display labels for the main web shell (sidebar, chat feed, composer,
/// dialogs, command palette). Every string is rendered through this struct so
/// the `ui.language` switch applies live across the whole shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellLabels {
    pub new_session: &'static str,
    pub settings: &'static str,
    pub theme: &'static str,
    pub search_sessions: &'static str,
    pub clear_search: &'static str,
    pub toggle_sidebar: &'static str,
    pub open_sidebar: &'static str,
    pub no_matching_sessions: &'static str,
    pub no_project: &'static str,
    pub workspaces: &'static str,
    pub add_project_folder: &'static str,
    pub plugins: &'static str,
    pub export: &'static str,
    pub export_markdown_title: &'static str,
    pub open_project_folder: &'static str,
    pub resize_sidebar: &'static str,
    pub rename_session: &'static str,
    pub delete_session: &'static str,
    pub chat_resize_title: &'static str,
    pub select_or_create_session: &'static str,
    pub scroll_to_latest: &'static str,
    pub todo_title: &'static str,
    pub todo_status_done: &'static str,
    pub todo_status_active: &'static str,
    pub todo_status_pending: &'static str,
    pub hero_title: &'static str,
    pub hero_subtitle: &'static str,
    pub reasoning: &'static str,
    pub copy_message: &'static str,
    pub copied: &'static str,
    pub copy_failed: &'static str,
    pub show_tool_details: &'static str,
    pub tool_ok: &'static str,
    pub tool_error: &'static str,
    pub tool_running: &'static str,
    pub turn_no_answer: &'static str,
    pub queued_attachment: &'static str,
    pub mode: &'static str,
    pub mode_hint: &'static str,
    pub no_matching_mode: &'static str,
    pub access_level: &'static str,
    pub access_unavailable: &'static str,
    pub access_experimental_title: &'static str,
    pub access_note: &'static str,
    pub remove_attachment: &'static str,
    pub ask_placeholder: &'static str,
    pub model_updated: &'static str,
    pub context_suffix: &'static str,
    pub attach_image: &'static str,
    pub turn_mode: &'static str,
    pub working: &'static str,
    pub model_working: &'static str,
    pub queue_message: &'static str,
    pub send: &'static str,
    pub queue: &'static str,
    pub cancel: &'static str,
    pub stop_generating: &'static str,
    pub exp_badge: &'static str,
    pub queued_messages: &'static str,
    pub sent_when_finished: &'static str,
    pub clear: &'static str,
    pub image_attachment: &'static str,
    pub file_attachment: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub edit_queued: &'static str,
    pub remove_queued: &'static str,
    pub full_access_title: &'static str,
    pub full_access_desc: &'static str,
    pub full_access_ack: &'static str,
    pub enable_full_access: &'static str,
    pub project_folder: &'static str,
    pub folder_desc: &'static str,
    pub expand: &'static str,
    pub use_folder: &'static str,
    pub folder_error: &'static str,
    pub rename: &'static str,
    pub delete_session_title: &'static str,
    pub delete_session_desc: &'static str,
    pub delete: &'static str,
    pub close: &'static str,
    pub loading: &'static str,
    pub tool_call: &'static str,
    pub home: &'static str,
    pub question_title: &'static str,
    pub answer_placeholder: &'static str,
    pub approval_required: &'static str,
    pub allow: &'static str,
    pub deny: &'static str,
    pub palette_action: &'static str,
    pub palette_session: &'static str,
    pub toggle_theme: &'static str,
    pub export_session_action: &'static str,
    pub palette_placeholder: &'static str,
    pub no_matching_commands: &'static str,
    pub connected: &'static str,
    pub events_error: &'static str,
    pub resync: &'static str,
    pub resynced: &'static str,
    pub done: &'static str,
    pub cancelled: &'static str,
    pub creating_session: &'static str,
    pub session_deleted: &'static str,
    pub plugin_notification: &'static str,
    pub open_file_empty: &'static str,
    pub truncated_preview: &'static str,
    pub attachment_limit: &'static str,
    pub date_older: &'static str,
    pub tools: &'static str,
}

impl Lang {
    /// Display labels for the main web shell.
    #[must_use]
    pub fn shell_labels(self) -> ShellLabels {
        match self {
            Self::Ru => ShellLabels {
                new_session: "Новая сессия",
                settings: "Настройки",
                theme: "Тема",
                search_sessions: "Поиск сессий",
                clear_search: "Очистить поиск",
                toggle_sidebar: "Показать или скрыть боковую панель",
                open_sidebar: "Открыть боковую панель",
                no_matching_sessions: "Нет подходящих сессий",
                no_project: "Без проекта",
                workspaces: "Рабочие папки",
                add_project_folder: "Добавить папку проекта",
                plugins: "Плагины",
                export: "Экспорт",
                export_markdown_title: "Экспортировать сессию как Markdown",
                open_project_folder: "Открыть папку проекта",
                resize_sidebar: "Изменить ширину боковой панели",
                rename_session: "Переименовать сессию",
                delete_session: "Удалить сессию",
                chat_resize_title: "Потяните, чтобы изменить ширину вывода (двойной клик — сброс)",
                select_or_create_session: "Выберите сессию или создайте новую",
                scroll_to_latest: "Прокрутить к последним сообщениям",
                todo_title: "План",
                todo_status_done: "готово",
                todo_status_active: "в работе",
                todo_status_pending: "ожидает",
                hero_title: "Чем помочь?",
                hero_subtitle: "Спросите что угодно или создайте новую сессию в боковой панели.",
                reasoning: "Рассуждения",
                copy_message: "Копировать текст сообщения",
                copied: "скопировано",
                copy_failed: "не удалось скопировать",
                show_tool_details: "Показать детали инструмента",
                tool_ok: "ок",
                tool_error: "ошибка",
                tool_running: "выполняется",
                turn_no_answer: "Ход завершился без текстового ответа.",
                queued_attachment: "Вложение из очереди",
                mode: "Режим",
                mode_hint: "введите / для переключения",
                no_matching_mode: "Нет подходящего режима",
                access_level: "Уровень доступа",
                access_unavailable: "Недоступно в этом режиме разрешений сервера",
                access_experimental_title: "Экспериментально: подтверждения автоматически решает ревьюер",
                access_note: "План, Вопрос и Оркестрация работают только на чтение; этот уровень применяется к Кодингу и делегированным исполнителям.",
                remove_attachment: "Удалить вложение",
                ask_placeholder: "Спросите dshr… (введите / для режимов)",
                model_updated: "модель обновлена",
                context_suffix: "контекст",
                attach_image: "Прикрепить файл или изображение",
                turn_mode: "Режим хода",
                working: "Работает",
                model_working: "Модель работает",
                queue_message: "Поставить в очередь",
                send: "Отправить",
                queue: "В очередь",
                cancel: "Отмена",
                stop_generating: "Остановить генерацию",
                exp_badge: "ЭКСП",
                queued_messages: "Сообщения в очереди",
                sent_when_finished: "Отправится после завершения текущего хода",
                clear: "Очистить",
                image_attachment: "Вложение-изображение",
                file_attachment: "Вложение-файл",
                move_up: "Переместить выше",
                move_down: "Переместить ниже",
                edit_queued: "Редактировать сообщение в очереди",
                remove_queued: "Удалить сообщение из очереди",
                full_access_title: "Включить полный доступ?",
                full_access_desc: "Полный доступ сокращает цикл подтверждений и позволяет агенту напрямую выполнять больше действий, включая чувствительные операции, изменение файлов и внешние команды. Используйте его только если доверяете текущей задаче.",
                full_access_ack: "Я понимаю риски и хочу продолжить",
                enable_full_access: "Включить полный доступ",
                project_folder: "Папка проекта",
                folder_desc: "Укажите абсолютный путь к папке проекта. Новые сессии будут работать в ней.",
                expand: "Развернуть",
                use_folder: "Выбрать папку",
                folder_error: "Укажите абсолютный путь, например /Users/you/project.",
                rename: "Переименовать",
                delete_session_title: "Удалить сессию?",
                delete_session_desc: "Сессия и её журнал будут удалены. Папка проекта не затрагивается.",
                delete: "Удалить",
                close: "Закрыть",
                loading: "загрузка…",
                tool_call: "Вызов инструмента",
                home: "Домой",
                question_title: "Вопрос",
                answer_placeholder: "Ответ",
                approval_required: "Требуется подтверждение",
                allow: "Разрешить",
                deny: "Запретить",
                palette_action: "Действие",
                palette_session: "Сессия",
                toggle_theme: "Переключить тему",
                export_session_action: "Экспортировать сессию как Markdown",
                palette_placeholder: "Введите команду или сессию…",
                no_matching_commands: "Нет подходящих команд",
                connected: "подключено",
                events_error: "ошибка событий",
                resync: "пересинхронизация…",
                resynced: "синхронизировано",
                done: "готово",
                cancelled: "отменено",
                creating_session: "создание сессии…",
                session_deleted: "сессия удалена",
                plugin_notification: "уведомление плагина",
                open_file_empty: "openFile: пустой путь",
                truncated_preview: "обрезано до лимита предпросмотра",
                attachment_limit: "Не более 5 вложений на сообщение",
                date_older: "Ранее",
                tools: "инструменты",
            },
            Self::En => ShellLabels {
                new_session: "New session",
                settings: "Settings",
                theme: "Theme",
                search_sessions: "Search sessions",
                clear_search: "Clear search",
                toggle_sidebar: "Toggle sidebar",
                open_sidebar: "Open sidebar",
                no_matching_sessions: "No matching sessions",
                no_project: "No project",
                workspaces: "Workspaces",
                add_project_folder: "Add project folder",
                plugins: "Plugins",
                export: "Export",
                export_markdown_title: "Export this session as Markdown",
                open_project_folder: "Open project folder",
                resize_sidebar: "Resize sidebar",
                rename_session: "Rename session",
                delete_session: "Delete session",
                chat_resize_title: "Drag to resize the output (double-click to reset)",
                select_or_create_session: "Select or create a session",
                scroll_to_latest: "Scroll to latest",
                todo_title: "Plan",
                todo_status_done: "done",
                todo_status_active: "in progress",
                todo_status_pending: "pending",
                hero_title: "What can I help you with?",
                hero_subtitle: "Ask anything, or start a new session from the sidebar.",
                reasoning: "Reasoning",
                copy_message: "Copy message text",
                copied: "copied",
                copy_failed: "copy failed",
                show_tool_details: "Show tool details",
                tool_ok: "ok",
                tool_error: "error",
                tool_running: "running",
                turn_no_answer: "Turn finished without a text answer.",
                queued_attachment: "Queued attachment",
                mode: "Mode",
                mode_hint: "type / to switch",
                no_matching_mode: "No matching mode",
                access_level: "Access level",
                access_unavailable: "Not available with this server permission mode",
                access_experimental_title: "Experimental: a reviewer decides approvals automatically",
                access_note: "Plan, Question and Orchestration run read-only; this level applies to Coding and delegated workers.",
                remove_attachment: "Remove attachment",
                ask_placeholder: "Ask dshr… (type / for modes)",
                model_updated: "model updated",
                context_suffix: "ctx",
                attach_image: "Attach image",
                turn_mode: "Turn mode",
                working: "Working",
                model_working: "Model is working",
                queue_message: "Queue message",
                send: "Send",
                queue: "Queue",
                cancel: "Cancel",
                stop_generating: "Stop generating",
                exp_badge: "EXP",
                queued_messages: "Queued messages",
                sent_when_finished: "Sent when the current turn finishes",
                clear: "Clear",
                image_attachment: "Image attachment",
                file_attachment: "File attachment",
                move_up: "Move up",
                move_down: "Move down",
                edit_queued: "Edit queued message",
                remove_queued: "Remove queued message",
                full_access_title: "Enable full access?",
                full_access_desc: "Full access shortens the approval loop and lets the agent perform more actions directly, including sensitive operations, file changes and external commands. Use it only when you trust the current task.",
                full_access_ack: "I understand the risks and want to continue",
                enable_full_access: "Enable full access",
                project_folder: "Project folder",
                folder_desc: "Enter the absolute path of the project folder. New sessions will run there.",
                expand: "Expand",
                use_folder: "Use folder",
                folder_error: "Use an absolute path, for example /Users/you/project.",
                rename: "Rename",
                delete_session_title: "Delete session?",
                delete_session_desc: "This removes the session and its journal. The project folder is not touched.",
                delete: "Delete",
                close: "Close",
                loading: "loading…",
                tool_call: "Tool call",
                home: "Home",
                question_title: "Question",
                answer_placeholder: "Answer",
                approval_required: "Approval required",
                allow: "Allow",
                deny: "Deny",
                palette_action: "Action",
                palette_session: "Session",
                toggle_theme: "Toggle theme",
                export_session_action: "Export session as Markdown",
                palette_placeholder: "Type a command or session…",
                no_matching_commands: "No matching commands",
                connected: "connected",
                events_error: "events: error",
                resync: "resync…",
                resynced: "resynced",
                done: "done",
                cancelled: "cancelled",
                creating_session: "creating session…",
                session_deleted: "session deleted",
                plugin_notification: "plugin notification",
                open_file_empty: "openFile: empty path",
                truncated_preview: "truncated to the preview limit",
                attachment_limit: "At most 5 attachments per message",
                date_older: "Older",
                tools: "tools",
            },
        }
    }

    #[must_use]
    pub fn access_description(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::Ru, "read_only") => "Смотрит файлы; правки и shell запрещены.",
            (Self::Ru, "workspace_write") => {
                "Правит внутри рабочей папки; shell спрашивает подтверждение."
            }
            (Self::Ru, "danger_full") => "Все инструменты и shell без подтверждений.",
            (Self::Ru, "auto_review") => "Экспериментальная автоматическая проверка подтверждений.",
            (Self::Ru, _) => "Правит внутри рабочей папки; shell спрашивает подтверждение.",
            (Self::En, "read_only") => "Inspect files; edits and shell are denied.",
            (Self::En, "workspace_write") => "Edit inside the workspace; shell asks for approval.",
            (Self::En, "danger_full") => "All tools and shell without approval.",
            (Self::En, "auto_review") => "Experimental automatic approval review.",
            (Self::En, _) => "Edit inside the workspace; shell asks for approval.",
        }
    }

    #[must_use]
    pub fn session_meta(self, model: &str, turns: usize) -> String {
        match self {
            Self::Ru => format!("{model} · {turns} ходов"),
            Self::En => format!("{model} · {turns} turns"),
        }
    }

    #[must_use]
    pub fn conversation_meta(self, model: &str, turns: usize, tokens: Option<&str>) -> String {
        match (self, tokens) {
            (Self::Ru, Some(tokens)) => format!("{model} · {turns} ходов · {tokens} токенов"),
            (Self::Ru, None) => format!("{model} · {turns} ходов"),
            (Self::En, Some(tokens)) => format!("{model} · {turns} turns · {tokens} tokens"),
            (Self::En, None) => format!("{model} · {turns} turns"),
        }
    }

    #[must_use]
    pub fn todo_summary(self, done: usize, active: usize, pending: usize) -> String {
        let parts: Vec<String> = match self {
            Self::Ru => [
                (done > 0).then(|| format!("готово: {done}")),
                (active > 0).then(|| format!("в работе: {active}")),
                (pending > 0).then(|| format!("ожидает: {pending}")),
            ]
            .into_iter()
            .flatten()
            .collect(),
            Self::En => [
                (done > 0).then(|| format!("{done} done")),
                (active > 0).then(|| format!("{active} active")),
                (pending > 0).then(|| format!("{pending} pending")),
            ]
            .into_iter()
            .flatten()
            .collect(),
        };
        parts.join(" · ")
    }

    #[must_use]
    pub fn turn_jump(self, turn: usize) -> String {
        match self {
            Self::Ru => format!("Ход {turn}"),
            Self::En => format!("Turn {turn}"),
        }
    }

    #[must_use]
    pub fn server_label(self, access: &str) -> String {
        match self {
            Self::Ru => format!("сервер: {}", self.access_label(access)),
            Self::En => format!("server: {}", self.access_label(access)),
        }
    }

    #[must_use]
    pub fn file_title(self, path: &str) -> String {
        match self {
            Self::Ru => format!("Файл · {path}"),
            Self::En => format!("File · {path}"),
        }
    }

    #[must_use]
    pub fn error_status(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка: {error}"),
            Self::En => format!("error: {error}"),
        }
    }

    #[must_use]
    pub fn session_status(self, id: &str) -> String {
        match self {
            Self::Ru => format!("сессия {id}"),
            Self::En => format!("session {id}"),
        }
    }

    #[must_use]
    pub fn queued_count(self, count: usize) -> String {
        match self {
            Self::Ru => format!("В очереди ({count})"),
            Self::En => format!("Queued ({count})"),
        }
    }

    #[must_use]
    pub fn image_count(self, count: usize) -> String {
        match self {
            Self::Ru => format!("изобр.: {count}"),
            Self::En => format!("{count} img"),
        }
    }

    #[must_use]
    pub fn file_count(self, count: usize) -> String {
        match self {
            Self::Ru => format!("файлов: {count}"),
            Self::En => format!("{count} file"),
        }
    }

    #[must_use]
    pub fn context_title(self, input: u64, output: u64, steps: u64) -> String {
        match self {
            Self::Ru => format!("Контекст: {input} вход / {output} выход токенов · шагов: {steps}"),
            Self::En => format!("Context: {input} input / {output} output tokens · {steps} steps"),
        }
    }

    #[must_use]
    pub fn turn_failed(self, message: &str) -> String {
        match self {
            Self::Ru => format!("Ход завершился с ошибкой: {message}"),
            Self::En => format!("Turn failed: {message}"),
        }
    }

    #[must_use]
    pub fn auto_review_status(self, tool: &str, allowed: bool, reason: &str) -> String {
        match (self, allowed) {
            (Self::Ru, true) => format!("автопроверка · {tool} · разрешено · {reason}"),
            (Self::Ru, false) => format!("автопроверка · {tool} · запрещено · {reason}"),
            (Self::En, true) => format!("auto review · {tool} · allowed · {reason}"),
            (Self::En, false) => format!("auto review · {tool} · denied · {reason}"),
        }
    }

    #[must_use]
    pub fn session_renamed(self, title: &str) -> String {
        match self {
            Self::Ru => format!("переименовано: {title}"),
            Self::En => format!("renamed: {title}"),
        }
    }

    #[must_use]
    pub fn rename_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка переименования: {error}"),
            Self::En => format!("rename error: {error}"),
        }
    }

    #[must_use]
    pub fn delete_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка удаления: {error}"),
            Self::En => format!("delete error: {error}"),
        }
    }

    #[must_use]
    pub fn resync_error(self, error: &str) -> String {
        match self {
            Self::Ru => format!("ошибка синхронизации: {error}"),
            Self::En => format!("resync error: {error}"),
        }
    }

    #[must_use]
    pub fn fork_point(self, id: &str) -> String {
        match self {
            Self::Ru => format!("точка ветвления {id}"),
            Self::En => format!("fork point {id}"),
        }
    }

    #[must_use]
    pub fn attachment_too_large(self, name: &str) -> String {
        match self {
            Self::Ru => format!("{name}: больше 8 МиБ"),
            Self::En => format!("{name} is larger than 8 MiB"),
        }
    }

    #[must_use]
    pub fn attachment_unsupported(self, name: &str) -> String {
        match self {
            Self::Ru => format!("{name}: неподдерживаемый тип"),
            Self::En => format!("{name} has an unsupported type"),
        }
    }

    #[must_use]
    pub fn inspect_unknown(self, call_id: &str) -> String {
        match self {
            Self::Ru => format!("inspectCall: неизвестный вызов '{call_id}'"),
            Self::En => format!("inspectCall: unknown call '{call_id}'"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pair(ru: &str, en: &str) {
        assert!(!ru.is_empty(), "Russian text is empty");
        assert!(!en.is_empty(), "English text is empty");
        assert!(
            !en.chars().any(|ch| ('\u{0400}'..='\u{04FF}').contains(&ch)),
            "English text leaks Cyrillic: {en}"
        );
        assert_ne!(ru, en, "Russian translation is identical to English: {en}");
    }

    #[test]
    fn quality_labels_are_complete() {
        let ru = Lang::Ru.quality_labels();
        let en = Lang::En.quality_labels();
        let pairs = [
            (ru.heading, en.heading),
            (ru.intro, en.intro),
            (ru.source_models, en.source_models),
            (ru.source_recommended, en.source_recommended),
            (ru.source_provider, en.source_provider),
            (ru.instructions_note, en.instructions_note),
            (ru.no_agents, en.no_agents),
            (ru.no_skills, en.no_skills),
            (ru.discovered_skills, en.discovered_skills),
            (ru.max_steps, en.max_steps),
            (ru.max_tokens, en.max_tokens),
            (ru.output_limit, en.output_limit),
            (ru.compaction_threshold, en.compaction_threshold),
            (ru.keep_last_turns, en.keep_last_turns),
            (ru.max_summary, en.max_summary),
            (ru.save, en.save),
            (ru.reset, en.reset),
            (ru.saving, en.saving),
            (ru.restoring, en.restoring),
            (ru.saved, en.saved),
            (ru.restored, en.restored),
            (ru.conflict, en.conflict),
        ];
        for (ru_text, en_text) in pairs {
            assert_pair(ru_text, en_text);
        }
    }

    #[test]
    fn settings_labels_are_complete() {
        let ru = Lang::Ru.settings_labels();
        let en = Lang::En.settings_labels();
        let pairs = [
            (ru.title, en.title),
            (ru.close_title, en.close_title),
            (ru.close, en.close),
            (ru.tab_account, en.tab_account),
            (ru.tab_general, en.tab_general),
            (ru.tab_presets, en.tab_presets),
            (ru.tab_connection, en.tab_connection),
            (ru.tab_quality, en.tab_quality),
            (ru.tab_models, en.tab_models),
            (ru.tab_search, en.tab_search),
            (ru.tab_plugins, en.tab_plugins),
            (ru.account_intro, en.account_intro),
            (ru.version, en.version),
            (ru.profile, en.profile),
            (ru.home, en.home),
            (ru.workspace, en.workspace),
            (ru.permission, en.permission),
            (ru.license, en.license),
            (ru.desktop_shell, en.desktop_shell),
            (ru.yes, en.yes),
            (ru.no, en.no),
            (ru.account_note, en.account_note),
            (ru.refresh, en.refresh),
            (ru.open_models, en.open_models),
            (ru.open_connection, en.open_connection),
            (ru.connection_intro, en.connection_intro),
            (ru.server, en.server),
            (ru.project_folder, en.project_folder),
            (ru.tray_hint, en.tray_hint),
            (ru.choose_folder, en.choose_folder),
            (ru.project_folder_note, en.project_folder_note),
            (ru.credentials_title, en.credentials_title),
            (ru.credentials_note, en.credentials_note),
            (ru.general_intro, en.general_intro),
            (ru.theme, en.theme),
            (ru.theme_dark, en.theme_dark),
            (ru.theme_light, en.theme_light),
            (ru.language, en.language),
            (ru.credential_onboarding, en.credential_onboarding),
            (ru.onboarding_title, en.onboarding_title),
            (ru.onboarding_note, en.onboarding_note),
            (ru.desktop_update, en.desktop_update),
            (ru.enter, en.enter),
            (ru.enter_title, en.enter_title),
            (ru.enter_note, en.enter_note),
            (ru.presets_intro, en.presets_intro),
            (ru.uses_access, en.uses_access),
            (ru.set_default_title, en.set_default_title),
            (ru.default_badge, en.default_badge),
            (ru.default_for_new_sessions, en.default_for_new_sessions),
            (ru.set_as_default, en.set_as_default),
            (ru.presets_note, en.presets_note),
            (ru.brave_key, en.brave_key),
            (ru.brave_placeholder, en.brave_placeholder),
            (ru.save_key, en.save_key),
            (ru.plugins_intro, en.plugins_intro),
            (ru.enabled, en.enabled),
            (ru.disabled, en.disabled),
            (ru.disable_plugin, en.disable_plugin),
            (ru.enable_plugin, en.enable_plugin),
            (ru.open_plugins, en.open_plugins),
            (ru.plugin_settings_title, en.plugin_settings_title),
            (ru.plugin_settings_intro, en.plugin_settings_intro),
        ];
        for (ru_text, en_text) in pairs {
            assert_pair(ru_text, en_text);
        }
    }

    #[test]
    fn plugins_labels_are_complete() {
        let ru = Lang::Ru.plugins_labels();
        let en = Lang::En.plugins_labels();
        let pairs = [
            (ru.title, en.title),
            (ru.intro, en.intro),
            (ru.close_title, en.close_title),
            (ru.close, en.close),
            (ru.tab_discover, en.tab_discover),
            (ru.tab_market, en.tab_market),
            (ru.tab_installed, en.tab_installed),
            (ru.tab_builtin, en.tab_builtin),
            (ru.search_placeholder, en.search_placeholder),
            (ru.search, en.search),
            (ru.featured, en.featured),
            (ru.search_results, en.search_results),
            (ru.no_plugins, en.no_plugins),
            (ru.installed_title, en.installed_title),
            (ru.checking, en.checking),
            (ru.check_updates, en.check_updates),
            (ru.no_installed, en.no_installed),
            (ru.version_unknown, en.version_unknown),
            (ru.stopped, en.stopped),
            (ru.not_running, en.not_running),
            (ru.disable_plugin, en.disable_plugin),
            (ru.enable_plugin, en.enable_plugin),
            (ru.up_to_date, en.up_to_date),
            (ru.update_check_failed, en.update_check_failed),
            (ru.remove, en.remove),
            (ru.client_panels, en.client_panels),
            (ru.no_client_panels, en.no_client_panels),
            (ru.open, en.open),
            (ru.reload, en.reload),
            (ru.agent_tools, en.agent_tools),
            (ru.install, en.install),
            (ru.info, en.info),
            (ru.review, en.review),
            (ru.experimental, en.experimental),
            (ru.compatible, en.compatible),
            (ru.incompatible, en.incompatible),
            (ru.installed_tag, en.installed_tag),
            (ru.kind_optional, en.kind_optional),
            (ru.kind_on_demand, en.kind_on_demand),
            (ru.kind_connector, en.kind_connector),
            (ru.kind_official, en.kind_official),
            (ru.official_title, en.official_title),
            (ru.official_intro, en.official_intro),
            (ru.loading_official, en.loading_official),
            (ru.close_plugin_details, en.close_plugin_details),
            (ru.homepage, en.homepage),
            (ru.repository, en.repository),
            (ru.rating_prompt, en.rating_prompt),
            (ru.review_prompt, en.review_prompt),
        ];
        for (ru_text, en_text) in pairs {
            assert_pair(ru_text, en_text);
        }
    }

    #[test]
    fn plugin_settings_labels_are_complete() {
        let ru = Lang::Ru.plugin_settings_labels();
        let en = Lang::En.plugin_settings_labels();
        let pairs = [
            (ru.nothing_to_save, en.nothing_to_save),
            (ru.saving, en.saving),
            (ru.saved, en.saved),
            (ru.save, en.save),
            (ru.refresh, en.refresh),
            (ru.no_pages, en.no_pages),
            (ru.nested_secret, en.nested_secret),
            (ru.secret_placeholder, en.secret_placeholder),
        ];
        for (ru_text, en_text) in pairs {
            assert_pair(ru_text, en_text);
        }
    }

    #[test]
    fn web_messages_are_localized() {
        let localized = [
            (
                Lang::Ru.quality_summary("p", "m", "high", "x"),
                Lang::En.quality_summary("p", "m", "high", "x"),
            ),
            (
                Lang::Ru.quality_defaults(1, 2, 3, 4),
                Lang::En.quality_defaults(1, 2, 3, 4),
            ),
            (
                Lang::Ru.quality_number_error("f"),
                Lang::En.quality_number_error("f"),
            ),
            (
                Lang::Ru.settings_preset_default("coding"),
                Lang::En.settings_preset_default("coding"),
            ),
            (
                Lang::Ru.settings_status_language("en", "coding"),
                Lang::En.settings_status_language("en", "coding"),
            ),
            (
                Lang::Ru.settings_status_error("boom"),
                Lang::En.settings_status_error("boom"),
            ),
            (
                Lang::Ru.settings_status_default_preset("coding", true),
                Lang::En.settings_status_default_preset("coding", true),
            ),
            (
                Lang::Ru.settings_status_default_error("boom"),
                Lang::En.settings_status_default_error("boom"),
            ),
            (
                Lang::Ru.settings_status_language_saved("en"),
                Lang::En.settings_status_language_saved("en"),
            ),
            (
                Lang::Ru.settings_status_onboarding(true),
                Lang::En.settings_status_onboarding(true),
            ),
            (
                Lang::Ru.settings_server_reasoning("high"),
                Lang::En.settings_server_reasoning("high"),
            ),
            (
                Lang::Ru.settings_server_summary("o", "h", "m"),
                Lang::En.settings_server_summary("o", "h", "m"),
            ),
            (Lang::Ru.plugin_running(2, 3), Lang::En.plugin_running(2, 3)),
            (
                Lang::Ru.plugin_update_to("1.0.0"),
                Lang::En.plugin_update_to("1.0.0"),
            ),
            (
                Lang::Ru.plugin_reloading("p"),
                Lang::En.plugin_reloading("p"),
            ),
            (
                Lang::Ru.plugin_reload_failed("x"),
                Lang::En.plugin_reload_failed("x"),
            ),
            (
                Lang::Ru.plugin_installing("p"),
                Lang::En.plugin_installing("p"),
            ),
            (
                Lang::Ru.plugin_install_failed_http(500),
                Lang::En.plugin_install_failed_http(500),
            ),
            (
                Lang::Ru.plugin_checked_updates(3),
                Lang::En.plugin_checked_updates(3),
            ),
            (
                Lang::Ru.plugin_update_done_version("p", "1.0.0"),
                Lang::En.plugin_update_done_version("p", "1.0.0"),
            ),
            (
                Lang::Ru.plugin_update_failed("x"),
                Lang::En.plugin_update_failed("x"),
            ),
            (Lang::Ru.plugin_packages(4), Lang::En.plugin_packages(4)),
            (
                Lang::Ru.official_catalog_error("x"),
                Lang::En.official_catalog_error("x"),
            ),
            (
                Lang::Ru.official_installed("p"),
                Lang::En.official_installed("p"),
            ),
            (
                Lang::Ru.plugin_settings_moved(4),
                Lang::En.plugin_settings_moved(4),
            ),
            (
                Lang::Ru.plugin_settings_not_number("f"),
                Lang::En.plugin_settings_not_number("f"),
            ),
            (
                Lang::Ru.plugin_settings_not_json("f", "x"),
                Lang::En.plugin_settings_not_json("f", "x"),
            ),
        ];
        for (ru, en) in localized {
            assert_pair(&ru, &en);
        }
        assert_eq!(Lang::En.preset_label("coding"), "Coding");
        assert_eq!(Lang::Ru.preset_label("coding"), "Кодинг");
        assert_eq!(Lang::En.access_label("danger_full"), "Full access");
        assert_eq!(Lang::Ru.access_label("danger_full"), "Полный доступ");
        assert_eq!(Lang::En.settings_status_enter(true), "Enter sends");
        assert_eq!(
            Lang::Ru.settings_status_enter(false),
            "Enter вставляет новую строку"
        );
        assert_eq!(Lang::En.settings_status_saved(), "saved");
        assert_eq!(Lang::Ru.settings_status_saved(), "сохранено");
        assert!(!Lang::En.settings_status_conflict().is_empty());
        assert_eq!(Lang::En.plugin_done(), "done");
        assert_eq!(Lang::Ru.plugin_done(), "готово");
    }
    #[test]
    fn shell_labels_are_complete() {
        let ru = Lang::Ru.shell_labels();
        let en = Lang::En.shell_labels();
        let pairs = [
            (ru.new_session, en.new_session),
            (ru.settings, en.settings),
            (ru.theme, en.theme),
            (ru.search_sessions, en.search_sessions),
            (ru.clear_search, en.clear_search),
            (ru.toggle_sidebar, en.toggle_sidebar),
            (ru.open_sidebar, en.open_sidebar),
            (ru.no_matching_sessions, en.no_matching_sessions),
            (ru.no_project, en.no_project),
            (ru.workspaces, en.workspaces),
            (ru.add_project_folder, en.add_project_folder),
            (ru.plugins, en.plugins),
            (ru.export, en.export),
            (ru.export_markdown_title, en.export_markdown_title),
            (ru.open_project_folder, en.open_project_folder),
            (ru.resize_sidebar, en.resize_sidebar),
            (ru.rename_session, en.rename_session),
            (ru.delete_session, en.delete_session),
            (ru.chat_resize_title, en.chat_resize_title),
            (ru.select_or_create_session, en.select_or_create_session),
            (ru.scroll_to_latest, en.scroll_to_latest),
            (ru.todo_title, en.todo_title),
            (ru.todo_status_done, en.todo_status_done),
            (ru.todo_status_active, en.todo_status_active),
            (ru.todo_status_pending, en.todo_status_pending),
            (ru.hero_title, en.hero_title),
            (ru.hero_subtitle, en.hero_subtitle),
            (ru.reasoning, en.reasoning),
            (ru.copy_message, en.copy_message),
            (ru.copied, en.copied),
            (ru.copy_failed, en.copy_failed),
            (ru.show_tool_details, en.show_tool_details),
            (ru.tool_ok, en.tool_ok),
            (ru.tool_error, en.tool_error),
            (ru.tool_running, en.tool_running),
            (ru.turn_no_answer, en.turn_no_answer),
            (ru.queued_attachment, en.queued_attachment),
            (ru.mode, en.mode),
            (ru.mode_hint, en.mode_hint),
            (ru.no_matching_mode, en.no_matching_mode),
            (ru.access_level, en.access_level),
            (ru.access_unavailable, en.access_unavailable),
            (ru.access_experimental_title, en.access_experimental_title),
            (ru.access_note, en.access_note),
            (ru.remove_attachment, en.remove_attachment),
            (ru.ask_placeholder, en.ask_placeholder),
            (ru.model_updated, en.model_updated),
            (ru.context_suffix, en.context_suffix),
            (ru.attach_image, en.attach_image),
            (ru.turn_mode, en.turn_mode),
            (ru.working, en.working),
            (ru.model_working, en.model_working),
            (ru.queue_message, en.queue_message),
            (ru.send, en.send),
            (ru.queue, en.queue),
            (ru.cancel, en.cancel),
            (ru.stop_generating, en.stop_generating),
            (ru.exp_badge, en.exp_badge),
            (ru.queued_messages, en.queued_messages),
            (ru.sent_when_finished, en.sent_when_finished),
            (ru.clear, en.clear),
            (ru.image_attachment, en.image_attachment),
            (ru.file_attachment, en.file_attachment),
            (ru.move_up, en.move_up),
            (ru.move_down, en.move_down),
            (ru.edit_queued, en.edit_queued),
            (ru.remove_queued, en.remove_queued),
            (ru.full_access_title, en.full_access_title),
            (ru.full_access_desc, en.full_access_desc),
            (ru.full_access_ack, en.full_access_ack),
            (ru.enable_full_access, en.enable_full_access),
            (ru.project_folder, en.project_folder),
            (ru.folder_desc, en.folder_desc),
            (ru.expand, en.expand),
            (ru.use_folder, en.use_folder),
            (ru.folder_error, en.folder_error),
            (ru.rename, en.rename),
            (ru.delete_session_title, en.delete_session_title),
            (ru.delete_session_desc, en.delete_session_desc),
            (ru.delete, en.delete),
            (ru.close, en.close),
            (ru.loading, en.loading),
            (ru.tool_call, en.tool_call),
            (ru.home, en.home),
            (ru.question_title, en.question_title),
            (ru.answer_placeholder, en.answer_placeholder),
            (ru.approval_required, en.approval_required),
            (ru.allow, en.allow),
            (ru.deny, en.deny),
            (ru.palette_action, en.palette_action),
            (ru.palette_session, en.palette_session),
            (ru.toggle_theme, en.toggle_theme),
            (ru.export_session_action, en.export_session_action),
            (ru.palette_placeholder, en.palette_placeholder),
            (ru.no_matching_commands, en.no_matching_commands),
            (ru.connected, en.connected),
            (ru.events_error, en.events_error),
            (ru.resync, en.resync),
            (ru.resynced, en.resynced),
            (ru.done, en.done),
            (ru.cancelled, en.cancelled),
            (ru.creating_session, en.creating_session),
            (ru.session_deleted, en.session_deleted),
            (ru.plugin_notification, en.plugin_notification),
            (ru.open_file_empty, en.open_file_empty),
            (ru.truncated_preview, en.truncated_preview),
            (ru.attachment_limit, en.attachment_limit),
            (ru.date_older, en.date_older),
            (ru.tools, en.tools),
        ];
        for (ru_text, en_text) in pairs {
            assert_pair(ru_text, en_text);
        }
    }

    #[test]
    fn shell_dynamic_messages_translate() {
        assert_eq!(Lang::En.session_meta("m", 3), "m · 3 turns");
        assert_eq!(Lang::Ru.session_meta("m", 3), "m · 3 ходов");
        assert_eq!(
            Lang::En.conversation_meta("m", 2, Some("1K")),
            "m · 2 turns · 1K tokens"
        );
        assert_eq!(Lang::En.todo_summary(1, 0, 2), "1 done · 2 pending");
        assert_eq!(Lang::Ru.todo_summary(1, 0, 2), "готово: 1 · ожидает: 2");
        assert_eq!(Lang::En.turn_jump(2), "Turn 2");
        assert_eq!(Lang::Ru.turn_jump(2), "Ход 2");
        assert_eq!(Lang::En.server_label("danger_full"), "server: Full access");
        assert_eq!(Lang::Ru.error_status("boom"), "ошибка: boom");
        assert_eq!(Lang::En.session_status("s1"), "session s1");
        assert_eq!(Lang::En.queued_count(2), "Queued (2)");
        assert_eq!(Lang::Ru.queued_count(2), "В очереди (2)");
        assert_eq!(Lang::En.file_title("a.txt"), "File · a.txt");
        assert_eq!(Lang::Ru.file_title("a.txt"), "Файл · a.txt");
        assert_eq!(
            Lang::En.context_title(1, 2, 3),
            "Context: 1 input / 2 output tokens · 3 steps"
        );
        assert_eq!(Lang::En.turn_failed("x"), "Turn failed: x");
        assert_eq!(
            Lang::En.auto_review_status("bash", true, "ok"),
            "auto review · bash · allowed · ok"
        );
        assert_eq!(Lang::En.session_renamed("t"), "renamed: t");
        assert_eq!(Lang::En.fork_point("f"), "fork point f");
        assert_eq!(Lang::En.attachment_too_large("a"), "a is larger than 8 MiB");
        assert_eq!(
            Lang::En.inspect_unknown("c"),
            "inspectCall: unknown call 'c'"
        );
        assert_eq!(
            Lang::En.access_description("read_only"),
            "Inspect files; edits and shell are denied."
        );
        assert_eq!(
            Lang::Ru.access_description("read_only"),
            "Смотрит файлы; правки и shell запрещены."
        );
        assert_eq!(
            Lang::En.official_owner("dshr-host"),
            "Owning component: dshr-host"
        );
        assert_eq!(
            Lang::Ru.official_owner("dshr-runtime"),
            "Ответственный компонент: dshr-runtime"
        );
    }
}

/* Dark Harness Settings pages for the official DSH 0.3.0-rc.4 Settings shell.
 *
 * The shell itself (modal, 212px navigation, section factory, General groups,
 * Appearance/fonts/work-details/permission-independent rows, current version,
 * connection chrome) is the vendored official ui-settings-general package.
 * This module contributes the Dark Harness pages and the remaining official
 * General rows through the same official slot ledger:
 *
 *   settings.section            models (10), agent-presets (20),
 *                               remote-connection (25), account (-10)
 *   settings.general.item       language (0)
 *   settings.general.group.display.item
 *                               permission (0), action-cards (13),
 *                               new-file-preview (35)
 *   settings.general.group.data.item
 *                               session-log-deepseek (90)
 *
 * Every page reads and writes the real Host settings document through
 * `/v1/settings/*` (with its revision fence) or the existing Host provider /
 * credential / UI-config APIs. Nothing here is a placeholder: values persist
 * in `<home>/settings.json`, `models.yaml`, `credentials.json` or
 * `config.yaml`, and errors/conflicts are surfaced from the Host response.
 */
(function () {
  "use strict";

  var MESSAGES = {
    en: {
      "language.title": "Language",
      "language.error": "Could not save the language.",
      "permission.title": "Default session permission",
      "permission.description": "The permission new sessions start with",
      "permission.read-only": "Read Only",
      "permission.workspace-write": "Workspace Write",
      "permission.danger-full-access": "Full access",
      "permission.confirm.title": "Enable Full access?",
      "permission.confirm.description": "Full access lets new sessions reduce confirmation steps and perform more actions directly, including sensitive operations, file changes, or external commands. Only use it when you trust subsequent tasks.",
      "permission.confirm.check": "I understand the risks and want to continue",
      "permission.confirm.enable": "Enable Full access",
      "permission.confirm.cancel": "Cancel",
      "action-cards.title": "Personalized recommendations",
      "action-cards.description": "Shows recommendation cards below the answer. Turn off to hide them.",
      "new-file-preview.title": "Enable new file preview",
      "new-file-preview.description": "Opens source files in a read-only editor with Find in file.",
      "session-log.title": "Upload session log when using the official model API",
      "session-log.description": "Sends a diagnostic copy of this session when the official DeepSeek model API is used. Stored on this Host; applied by the runtime where supported.",
      "import.title": "Import DeepSeek chats",
      "import.description": "Bring exported chats from chat.deepseek.com into a workspace as Sessions.",
      "import.open": "Import",
      "import.dialogTitle": "Import DeepSeek chats",
      "import.fromAccount": "From account",
      "import.uploadZip": "Upload ZIP file",
      "import.accountUnavailable": "DeepSeek account sign-in is not available on this Host. Use an exported deepseek_data ZIP file.",
      "import.accountImport": "Import from account",
      "import.into": "Import into",
      "import.workspace": "Workspace",
      "import.chooseFile": "Choose deepseek_data ZIP file",
      "import.changeFile": "Change",
      "import.note": "The import runs once; later chats on the DeepSeek website are not synced.",
      "import.submit": "Import",
      "import.cancel": "Cancel",
      "import.close": "Close",
      "import.importing": "Importing…",
      "import.done": "Imported chats: {count}",
      "import.fileRequired": "Choose a deepseek_data ZIP file first.",
      "import.noWorkspaces": "No workspaces are available.",
      "import.reading": "Reading the archive…",
      "models.nav": "Models",
      "models.title": "Models",
      "models.loading": "Loading models…",
      "models.retry": "Retry",
      "models.readonly": "This Home is read-only; settings cannot be saved.",
      "models.addProvider": "Add model provider",
      "models.addCustom": "Custom model API",
      "models.apply": "Apply",
      "models.cancel": "Cancel",
      "models.delete": "Delete provider",
      "models.deleteConfirm": "Delete this provider and its page-managed key?",
      "models.restore": "Restore defaults",
      "models.models": "Models",
      "models.addModel": "Add model",
      "models.removeModel": "Remove",
      "models.use": "Use",
      "models.activeModel": "Active model",
      "models.apiKey": "API key",
      "models.apiKeyMissing": "API key missing",
      "models.configured": "Configured",
      "models.signedIn": "Signed in",
      "models.showSecret": "Show secret",
      "models.hideSecret": "Hide secret",
      "models.replaceKey": "Replace API key",
      "models.clearKey": "Clear API key",
      "models.clearKeyStaged": "API key will be cleared on Apply",
      "models.newKey": "New API key",
      "models.advanced": "Advanced settings",
      "models.baseUrl": "Base URL",
      "models.retryPolicy": "Retry policy",
      "models.retryInherit": "Inherited (adapter default)",
      "models.retryNormal": "Transient errors",
      "models.retryAlways": "All errors",
      "models.maxRetries": "Maximum retries",
      "models.codes": "Retryable error codes (comma separated)",
      "models.initialDelay": "Initial delay (ms)",
      "models.maxDelay": "Maximum delay (ms)",
      "models.jitter": "Jitter ratio (0–1)",
      "models.retryBudgetLabel": "Estimated wait budget",
      "models.retryBudget": "Worst-case wait: ~{seconds} s ({attempts} attempts × 20 s + backoff + 30 s idle tail)",
      "models.retryBudgetUnlimited": "Retries continue until success or cancel (no fixed wait budget).",
      "models.fetchModels": "Fetch available models",
      "models.fetching": "Fetching…",
      "models.discovered": "Available models",
      "models.addSelected": "Add selected",
      "models.remove": "Remove",
      "models.discoveredEmpty": "The endpoint returned no models.",
      "models.providerId": "Provider ID",
      "models.displayName": "Display name",
      "models.protocol": "API protocol",
      "models.createProvider": "Create provider",
      "models.idRequired": "Provider ID is required (lowercase letters, digits, dashes).",
      "models.nameRequired": "Display name is required.",
      "models.urlRequired": "API address must start with http:// or https://.",
      "models.keyRequired": "API key is required for a custom provider.",
      "models.modelIdRequired": "Every model needs a unique ID.",
      "models.numberInvalid": "Numeric fields must be positive integers.",
      "models.saved": "Saved",
      "models.conflict": "These settings changed in another window. Your draft is kept; review it and apply again.",
      "models.restored": "Defaults restored in the draft. Apply to save.",
      "agentPresets.nav": "Agent presets",
      "agentPresets.title": "Agent presets",
      "agentPresets.description": "Choose the preset new sessions use. Built-in presets ship with the Host.",
      "agentPresets.builtin": "Built-in",
      "agentPresets.default": "Default",
      "agentPresets.makeDefault": "Set as default",
      "agentPresets.viewConfig": "View configuration",
      "agentPresets.close": "Close",
      "agentPresets.loading": "Loading presets…",
      "agentPresets.saved": "Default preset saved",
      "account.nav": "Account",
      "account.title": "Account",
      "account.description": "The model credential this Host uses for the official DeepSeek provider.",
      "account.signedIn": "Signed in",
      "account.signedOut": "Not signed in",
      "account.keyMasked": "Stored API key",
      "account.signIn": "Sign in with an API key",
      "account.signOut": "Sign out",
      "account.signOutConfirm": "Remove the stored DeepSeek API key from this Host?",
      "account.goModels": "Open Models",
      "account.noBalance": "Balance, usage and top-up are not exposed by this Host. Only the local credential is shown.",
      "account.loading": "Loading account…",
      "remote.nav": "Remote connection",
      "remote.title": "Remote connection",
      "remote.description": "Access this Host from another device with a one-time QR login, approve pairing requests and manage paired devices.",
      "remote.address": "Access address",
      "remote.copy": "Copy",
      "remote.copied": "Copied",
      "remote.unavailable": "Remote pairing is unavailable on this Host. The address below is the one this page is connected to.",
      "plugins.tabs.installed": "Installed",
      "plugins.tabs.discover": "Discover",
      "plugins.builtin": "Built-in plugin settings",
      "plugins.back": "All plugins",
      "plugins.readOnly": "Read-only settings — the Host does not accept writes right now.",
      "plugins.saved": "Saved",
      "plugins.reset": "Reset to default",
      "plugins.save": "Save",
      "plugins.saving": "Saving…",
      "plugins.invalidNumber": "Enter a whole number, or leave the field empty to inherit the default.",
      "page.subagent.title": "Subagent",
      "page.subagent.summary": "Delegation limits and the models subagents may use.",
      "page.subagent.maxDepth": "Maximum recursion depth",
      "page.subagent.maxDepthHint": "How many levels of subagents may be nested (0 disables further delegation).",
      "page.subagent.maxActive": "Subagent parallelism limit",
      "page.subagent.maxActiveHint": "Maximum number of child agents running at the same time.",
      "page.subagent.modelEnabled": "Allow agents to choose models for Subagents",
      "page.subagent.allowedModels": "Models agents may choose",
      "page.subagent.defaultModel": "Default Subagent model",
      "page.subagent.sameAsParent": "Same as parent agent",
      "page.subagent.unavailable": "Saved but currently unavailable",
      "page.subagent.allowedRequired": "Select at least one allowed model, or turn off model selection.",
      "page.subagent.defaultNotAllowed": "The default subagent model must be one of the allowed models.",
      "page.subagent.noModels": "No models are available in the configured providers.",
      "page.subagent.limits": "Subagent limits",
      "page.subagent.models": "Allowed models",
      "page.web.title": "Web search and fetch",
      "page.web.summary": "Provider selection, result limits and billing for web tools.",
      "page.web.searchProvider": "Web search provider",
      "page.web.fetchProvider": "Web fetch provider",
      "page.web.auto": "Automatic",
      "page.web.notLoaded": "(not loaded)",
      "page.web.results": "Results per search",
      "page.web.maxSearches": "Maximum searches per request",
      "page.web.billing": "Billing",
      "page.web.billingAuto": "Automatic",
      "page.web.billingAccount": "Signed-in DeepSeek account",
      "page.web.billingKey": "DeepSeek API key",
      "page.web.legacyKey": "Legacy search API key",
      "page.web.legacyBase": "Legacy search base URL",
      "page.web.legacyConfigured": "Key configured",
      "page.web.legacyMissing": "No key configured",
      "page.agentLoop.title": "Agent loop",
      "page.agentLoop.summary": "How the agent loop schedules tool calls.",
      "page.agentLoop.maxParallel": "Parallel tool calls",
      "page.agentLoop.maxParallelHint": "Upper bound on parallel-safe tool calls per step.",
      "page.shell.title": "Shell",
      "page.shell.summary": "Timeouts and output limits of the shell executor.",
      "page.shell.timeout": "Command timeout (ms)",
      "page.shell.timeoutHint": "How long one command may run before it is terminated.",
      "page.shell.outputCap": "Output cap per stream (bytes)",
      "page.shell.outputCapHint": "Larger output spills to a temporary file.",
      "overridden": "Overridden"
      ,"models.reasoningLevels": "Reasoning levels",
      "models.reasoningAdd": "Add level",
      "models.reasoningOn": "Reasoning",
      "models.reasoningLevel": "level",
      "models.reasoningValue": "API value",
      "models.reasoningRequired": "Add at least one reasoning level or turn reasoning off.",
      "models.levelRequired": "Every reasoning level needs a unique name.",
      "models.dragHint": "Drag rows to reorder (or use ↑/↓).",
      "models.moveUp": "↑",
      "models.moveDown": "↓",
      "models.thirdPartyTab": "Third-party model provider",
      "models.customTab": "Custom model API",
      "models.catalogProvider": "Installed provider",
      "models.createThirdParty": "Configure provider",
      "models.protocolResponses": "OpenAI Responses",
      "models.protocolGemini": "Gemini API",
      "models.protocolNote": "Responses and Gemini choices require a Host adapter that implements them; this Host currently routes OpenAI Chat Completions and Anthropic Messages and returns a typed error for the other two.",
      "agentPresets.custom": "Custom",
      "agentPresets.customEmpty": "No custom presets yet. Use Creator to make the first one.",
      "agentPresets.creator": "Creator",
      "agentPresets.creatorHint": "Start a new task with the orchestration preset.",
      "agentPresets.creatorStarted": "Creator task started",
      "agentPresets.codingOff": "Show coding view is off: PTC and Minimal are hidden and reset to Coding.",
      "agentPresets.noConfig": "Configuration unavailable",
      "remote.createQr": "Create QR code",
      "remote.regenerating": "Regenerating QR code…",
      "remote.expiresIn": "Expires in {seconds}s",
      "remote.expired": "QR code expired",
      "remote.cancelQr": "Cancel QR code",
      "remote.qrHint": "Scan the QR code to sign in from another device. The code is single-use.",
      "remote.qrLink": "Login link",
      "remote.pairingRequests": "Pairing requests",
      "remote.noPairingRequests": "No pending pairing requests",
      "remote.approve": "Approve",
      "remote.deny": "Deny",
      "remote.fullAccessWarning": "Approving grants this device full access to this Host.",
      "remote.deviceManagement": "Device management",
      "remote.reload": "Reload",
      "remote.signOut": "Sign out",
      "remote.signOutConfirm": "Sign out this device?",
      "remote.signedOut": "Device signed out",
      "remote.online": "Online",
      "remote.waiting": "Waiting for connection",
      "remote.pairing": "Pairing",
      "remote.lastSignIn": "Last sign-in",
      "remote.currentDevice": "This device",
      "remote.requestError": "Could not load pairing requests",
      "remote.retry": "Retry",
      "desktop.updateChannel": "Update channel",
      "desktop.updateChannelDescription": "Stable is suitable for everyday use. Development offers early access to new features but may be unstable.",
      "desktop.stable": "Stable",
      "desktop.development": "Development",
      "desktop.channelChanged": "Update channel changed",
      "desktop.unavailable": "The desktop update service is not available in this window.",
      "desktop.nightly": "Nightly",
      "desktop.unlockTitle": "Switch to nightly updates?",
      "desktop.unlockDescription": "Nightly builds contain changes that have not been fully tested. They may crash, behave unexpectedly, or make sessions and local data incompatible with other versions. Back up important data before switching.",
      "desktop.unlockConfirm": "Switch to nightly",
      "desktop.confirmTitle": "Switch update channel?",
      "desktop.confirmDescription": "Switch the update channel from {from} to {to}?",
      "desktop.confirmSwitch": "Switch channel",
      "desktop.saving": "Saving…",
      "desktop.cancel": "Cancel",
      "desktop.loading": "Loading update channel…",
      "desktop.saveFailed": "Could not save the update channel."
    },
    ru: {
      "language.title": "Язык",
      "language.error": "Не удалось сохранить язык.",
      "permission.title": "Разрешение сеанса по умолчанию",
      "permission.description": "С каким разрешением начинаются новые сеансы",
      "permission.read-only": "Только чтение",
      "permission.workspace-write": "Запись в рабочей области",
      "permission.danger-full-access": "Полный доступ",
      "permission.confirm.title": "Включить полный доступ?",
      "permission.confirm.description": "Полный доступ позволяет новым сеансам сократить количество шагов подтверждения и напрямую выполнять больше действий, включая конфиденциальные операции, изменение файлов или внешние команды. Используйте его только в том случае, если вы доверяете последующим задачам.",
      "permission.confirm.check": "Я понимаю риски и хочу продолжить",
      "permission.confirm.enable": "Включить полный доступ",
      "permission.confirm.cancel": "Отмена",
      "action-cards.title": "Персональные рекомендации",
      "action-cards.description": "Показывает карточки рекомендаций под ответом. Выключите, чтобы скрыть их.",
      "new-file-preview.title": "Включить предпросмотр новых файлов",
      "new-file-preview.description": "Открывает исходные файлы в редакторе только для чтения с поиском по файлу.",
      "session-log.title": "Отправлять журнал сеанса при использовании официального API модели",
      "session-log.description": "Отправляет диагностическую копию этого сеанса при использовании официального API DeepSeek. Хранится на этом хосте и применяется средой выполнения, где поддерживается.",
      "import.title": "Импорт чатов DeepSeek",
      "import.description": "Перенести экспортированные чаты chat.deepseek.com в рабочую папку как сеансы.",
      "import.open": "Импорт",
      "import.dialogTitle": "Импорт чатов DeepSeek",
      "import.fromAccount": "Из аккаунта",
      "import.uploadZip": "Загрузить ZIP-файл",
      "import.accountUnavailable": "Вход в аккаунт DeepSeek недоступен на этом хосте. Используйте экспортированный ZIP-файл deepseek_data.",
      "import.accountImport": "Импортировать из аккаунта",
      "import.into": "Куда импортировать",
      "import.workspace": "Рабочая папка",
      "import.chooseFile": "Выберите ZIP-файл deepseek_data",
      "import.changeFile": "Изменить",
      "import.note": "Импорт выполняется один раз; последующие чаты с сайта DeepSeek не синхронизируются.",
      "import.submit": "Импортировать",
      "import.cancel": "Отмена",
      "import.close": "Закрыть",
      "import.importing": "Импорт…",
      "import.done": "Импортировано чатов: {count}",
      "import.fileRequired": "Сначала выберите ZIP-файл deepseek_data.",
      "import.noWorkspaces": "Нет доступных рабочих папок.",
      "import.reading": "Чтение архива…",
      "models.nav": "Модели",
      "models.title": "Модели",
      "models.loading": "Загрузка моделей…",
      "models.retry": "Повторить",
      "models.readonly": "Домашний каталог доступен только для чтения; настройки сохранить нельзя.",
      "models.addProvider": "Добавить провайдера моделей",
      "models.addCustom": "Собственный API модели",
      "models.apply": "Применить",
      "models.cancel": "Отмена",
      "models.delete": "Удалить провайдера",
      "models.deleteConfirm": "Удалить этого провайдера и управляемый этой страницей ключ?",
      "models.restore": "Восстановить значения по умолчанию",
      "models.models": "Модели",
      "models.addModel": "Добавить модель",
      "models.removeModel": "Удалить",
      "models.use": "Использовать",
      "models.activeModel": "Активная модель",
      "models.apiKey": "API-ключ",
      "models.apiKeyMissing": "API-ключ не задан",
      "models.configured": "Настроено",
      "models.signedIn": "Выполнен вход",
      "models.showSecret": "Показать секрет",
      "models.hideSecret": "Скрыть секрет",
      "models.replaceKey": "Заменить API-ключ",
      "models.clearKey": "Очистить API-ключ",
      "models.clearKeyStaged": "API-ключ будет очищен при применении",
      "models.newKey": "Новый API-ключ",
      "models.advanced": "Дополнительные настройки",
      "models.baseUrl": "Базовый URL",
      "models.retryPolicy": "Политика повторов",
      "models.retryInherit": "Наследуется (значение адаптера)",
      "models.retryNormal": "Временные ошибки",
      "models.retryAlways": "Все ошибки",
      "models.maxRetries": "Максимум повторов",
      "models.codes": "Коды повторяемых ошибок (через запятую)",
      "models.initialDelay": "Начальная задержка (мс)",
      "models.maxDelay": "Максимальная задержка (мс)",
      "models.jitter": "Коэффициент разброса (0–1)",
      "models.retryBudgetLabel": "Оценка бюджета ожидания",
      "models.retryBudget": "Худший случай ожидания: ~{seconds} с ({attempts} попыток × 20 с + backoff + 30 с idle-хвост)",
      "models.retryBudgetUnlimited": "Повторы продолжаются до успеха или отмены (без фиксированного бюджета).",
      "models.fetchModels": "Получить доступные модели",
      "models.fetching": "Загрузка…",
      "models.discovered": "Доступные модели",
      "models.addSelected": "Добавить выбранные",
      "models.remove": "Удалить",
      "models.discoveredEmpty": "Эндпоинт не вернул моделей.",
      "models.providerId": "ID провайдера",
      "models.displayName": "Отображаемое имя",
      "models.protocol": "Протокол API",
      "models.createProvider": "Создать провайдера",
      "models.idRequired": "Нужен ID провайдера (строчные буквы, цифры, дефисы).",
      "models.nameRequired": "Нужно отображаемое имя.",
      "models.urlRequired": "Адрес API должен начинаться с http:// или https://.",
      "models.keyRequired": "Для собственного провайдера нужен API-ключ.",
      "models.modelIdRequired": "У каждой модели должен быть уникальный ID.",
      "models.numberInvalid": "Числовые поля должны быть положительными целыми числами.",
      "models.saved": "Сохранено",
      "models.conflict": "Эти настройки изменены в другом окне. Ваш черновик сохранён; проверьте его и примените снова.",
      "models.restored": "Значения по умолчанию восстановлены в черновике. Примените, чтобы сохранить.",
      "agentPresets.nav": "Пресеты агента",
      "agentPresets.title": "Пресеты агента",
      "agentPresets.description": "Выберите пресет для новых сеансов. Встроенные пресеты поставляются с хостом.",
      "agentPresets.builtin": "Встроенные",
      "agentPresets.default": "По умолчанию",
      "agentPresets.makeDefault": "Сделать по умолчанию",
      "agentPresets.viewConfig": "Просмотр конфигурации",
      "agentPresets.close": "Закрыть",
      "agentPresets.loading": "Загрузка пресетов…",
      "agentPresets.saved": "Пресет по умолчанию сохранён",
      "account.nav": "Аккаунт",
      "account.title": "Аккаунт",
      "account.description": "Учётные данные модели, которые этот хост использует для официального провайдера DeepSeek.",
      "account.signedIn": "Выполнен вход",
      "account.signedOut": "Вход не выполнен",
      "account.keyMasked": "Сохранённый API-ключ",
      "account.signIn": "Войти по API-ключу",
      "account.signOut": "Выйти",
      "account.signOutConfirm": "Удалить сохранённый API-ключ DeepSeek с этого хоста?",
      "account.goModels": "Открыть «Модели»",
      "account.noBalance": "Баланс, использование и пополнение этим хостом не предоставляются. Показан только локальный ключ.",
      "account.loading": "Загрузка аккаунта…",
      "remote.nav": "Удалённое подключение",
      "remote.title": "Удалённое подключение",
      "remote.description": "Подключайтесь к этому хосту с другого устройства через одноразовый QR-вход, подтверждайте заявки на сопряжение и управляйте устройствами.",
      "remote.address": "Адрес доступа",
      "remote.copy": "Копировать",
      "remote.copied": "Скопировано",
      "remote.unavailable": "Удалённое сопряжение на этом хосте недоступно. Ниже — адрес, к которому подключена эта страница.",
      "plugins.tabs.installed": "Установленные",
      "plugins.tabs.discover": "Обнаружить",
      "plugins.builtin": "Настройки встроенных плагинов",
      "plugins.back": "Все плагины",
      "plugins.readOnly": "Настройки только для чтения — хост сейчас не принимает записи.",
      "plugins.saved": "Сохранено",
      "plugins.reset": "Сбросить значение",
      "plugins.save": "Сохранить",
      "plugins.saving": "Сохранение…",
      "plugins.invalidNumber": "Введите целое число или оставьте поле пустым, чтобы наследовать значение по умолчанию.",
      "page.subagent.title": "Субагент",
      "page.subagent.summary": "Лимиты делегирования и модели, доступные субагентам.",
      "page.subagent.maxDepth": "Максимальная глубина рекурсии",
      "page.subagent.maxDepthHint": "Сколько уровней субагентов можно вложить (0 запрещает дальнейшее делегирование).",
      "page.subagent.maxActive": "Лимит параллельных субагентов",
      "page.subagent.maxActiveHint": "Максимум одновременно работающих дочерних агентов.",
      "page.subagent.modelEnabled": "Разрешить агентам выбирать модели для субагентов",
      "page.subagent.allowedModels": "Модели, доступные агентам",
      "page.subagent.defaultModel": "Модель субагента по умолчанию",
      "page.subagent.sameAsParent": "Как у родительского агента",
      "page.subagent.unavailable": "Сохранено, но сейчас недоступно",
      "page.subagent.allowedRequired": "Выберите хотя бы одну разрешённую модель или отключите выбор моделей.",
      "page.subagent.defaultNotAllowed": "Модель субагента по умолчанию должна входить в разрешённые.",
      "page.subagent.noModels": "В настроенных провайдерах нет доступных моделей.",
      "page.subagent.limits": "Лимиты субагента",
      "page.subagent.models": "Разрешённые модели",
      "page.web.title": "Веб-поиск и загрузка",
      "page.web.summary": "Выбор провайдеров, лимиты результатов и оплата веб-инструментов.",
      "page.web.searchProvider": "Провайдер веб-поиска",
      "page.web.fetchProvider": "Провайдер загрузки страниц",
      "page.web.auto": "Автоматически",
      "page.web.notLoaded": "(не загружен)",
      "page.web.results": "Результатов на запрос",
      "page.web.maxSearches": "Максимум поисков на запрос",
      "page.web.billing": "Оплата",
      "page.web.billingAuto": "Автоматически",
      "page.web.billingAccount": "Аккаунт DeepSeek со входом",
      "page.web.billingKey": "API-ключ DeepSeek",
      "page.web.legacyKey": "Старый API-ключ поиска",
      "page.web.legacyBase": "Старый базовый URL поиска",
      "page.web.legacyConfigured": "Ключ задан",
      "page.web.legacyMissing": "Ключ не задан",
      "page.agentLoop.title": "Цикл агента",
      "page.agentLoop.summary": "Как цикл агента планирует вызовы инструментов.",
      "page.agentLoop.maxParallel": "Параллельные вызовы инструментов",
      "page.agentLoop.maxParallelHint": "Верхняя граница параллельных вызовов инструментов за шаг.",
      "page.shell.title": "Оболочка",
      "page.shell.summary": "Таймауты и лимиты вывода исполнителя команд.",
      "page.shell.timeout": "Таймаут команды (мс)",
      "page.shell.timeoutHint": "Сколько может выполняться одна команда до завершения.",
      "page.shell.outputCap": "Лимит вывода на поток (байты)",
      "page.shell.outputCapHint": "Больший вывод сбрасывается во временный файл.",
      "overridden": "Переопределено"
      ,"models.reasoningLevels": "Уровни рассуждений",
      "models.reasoningAdd": "Добавить уровень",
      "models.reasoningOn": "Рассуждения",
      "models.reasoningLevel": "уровень",
      "models.reasoningValue": "Значение API",
      "models.reasoningRequired": "Добавьте хотя бы один уровень рассуждений или выключите рассуждения.",
      "models.levelRequired": "У каждого уровня рассуждений должно быть уникальное имя.",
      "models.dragHint": "Перетаскивайте строки для порядка (или ↑/↓).",
      "models.moveUp": "↑",
      "models.moveDown": "↓",
      "models.thirdPartyTab": "Сторонний провайдер моделей",
      "models.customTab": "Собственный API модели",
      "models.catalogProvider": "Установленный провайдер",
      "models.createThirdParty": "Настроить провайдера",
      "models.protocolResponses": "OpenAI Responses",
      "models.protocolGemini": "Gemini API",
      "models.protocolNote": "Выбор Responses и Gemini требует адаптера Host, который их реализует; этот Host маршрутизирует OpenAI Chat Completions и Anthropic Messages и возвращает типизированную ошибку для двух других.",
      "agentPresets.custom": "Пользовательские",
      "agentPresets.customEmpty": "Пользовательских пресетов пока нет. Создайте первый через Creator.",
      "agentPresets.creator": "Creator",
      "agentPresets.creatorHint": "Запустить новую задачу с пресетом оркестрации.",
      "agentPresets.creatorStarted": "Задача Creator запущена",
      "agentPresets.codingOff": "Показ кода выключен: PTC и Minimal скрыты, значение сброшено на Coding.",
      "agentPresets.noConfig": "Конфигурация недоступна",
      "remote.createQr": "Создать QR-код",
      "remote.regenerating": "Создание QR-кода…",
      "remote.expiresIn": "Истекает через {seconds} с",
      "remote.expired": "QR-код истёк",
      "remote.cancelQr": "Отменить QR-код",
      "remote.qrHint": "Отсканируйте QR-код, чтобы войти с другого устройства. Код одноразовый.",
      "remote.qrLink": "Ссылка входа",
      "remote.pairingRequests": "Заявки на сопряжение",
      "remote.noPairingRequests": "Нет ожидающих заявок",
      "remote.approve": "Разрешить",
      "remote.deny": "Отклонить",
      "remote.fullAccessWarning": "Одобрение даёт этому устройству полный доступ к хосту.",
      "remote.deviceManagement": "Управление устройствами",
      "remote.reload": "Обновить",
      "remote.signOut": "Выйти",
      "remote.signOutConfirm": "Завершить сеанс этого устройства?",
      "remote.signedOut": "Устройство отключено",
      "remote.online": "В сети",
      "remote.waiting": "Ожидает подключения",
      "remote.pairing": "Сопряжение",
      "remote.lastSignIn": "Последний вход",
      "remote.currentDevice": "Это устройство",
      "remote.requestError": "Не удалось загрузить заявки на сопряжение",
      "remote.retry": "Повторить",
      "desktop.updateChannel": "Канал обновлений",
      "desktop.updateChannelDescription": "Стабильный канал подходит для повседневного использования. Канал разработки позволяет раньше попробовать новые функции, но может быть нестабильным.",
      "desktop.stable": "Стабильный",
      "desktop.development": "Разработка",
      "desktop.channelChanged": "Канал обновлений изменён",
      "desktop.unavailable": "Служба обновлений рабочего стола недоступна в этом окне.",
      "desktop.nightly": "Ночная сборка",
      "desktop.unlockTitle": "Переключиться на ночные обновления?",
      "desktop.unlockDescription": "Ночные сборки содержат изменения, которые не прошли полную проверку. Возможны сбои, ошибки функций и несовместимость сессий или локальных данных с другими версиями. Перед переключением создайте резервную копию важных данных.",
      "desktop.unlockConfirm": "Переключиться на ночные сборки",
      "desktop.confirmTitle": "Переключить канал обновлений?",
      "desktop.confirmDescription": "Переключить канал обновлений с {from} на {to}?",
      "desktop.confirmSwitch": "Переключить канал",
      "desktop.saving": "Сохранение…",
      "desktop.cancel": "Отмена",
      "desktop.loading": "Загрузка канала обновлений…",
      "desktop.saveFailed": "Не удалось сохранить канал обновлений."
    }
  };

  window.__DSHR_SETTINGS_PANELS__ = function (env) {
    var h = env.h;
    var React = env.React;
    var token = env.token;

    function translate(key) {
      var lang = env.uiLanguage();
      var table = MESSAGES[lang] || MESSAGES.en;
      if (typeof table[key] === "string") return table[key];
      return MESSAGES.en[key] != null ? MESSAGES.en[key] : key;
    }

    function formatMessage(template, params) {
      return String(template).replace(/\{(\w+)\}/g, function (all, key) {
        return params[key] === undefined ? all : String(params[key]);
      });
    }

    function request(method, path, body) {
      var headers = { Authorization: "Bearer " + token };
      if (body !== undefined) headers["Content-Type"] = "application/json";
      return fetch(path, {
        method: method,
        headers: headers,
        body: body === undefined ? undefined : JSON.stringify(body),
      }).then(function (response) {
        return response.text().then(function (text) {
          var data = null;
          try { data = text ? JSON.parse(text) : null; } catch (ignored) { data = { text: text }; }
          if (!response.ok) {
            var message = data && typeof data.message === "string" && data.message
              ? data.message
              : data && typeof data.error === "string" && data.error
                ? data.error
                : "HTTP " + response.status;
            var error = new Error(message);
            error.status = response.status;
            error.code = data && typeof data.code === "string" ? data.code : (data && typeof data.error === "string" ? data.error : "");
            error.revision = data && typeof data.revision === "number" ? data.revision : undefined;
            error.data = data;
            throw error;
          }
          return data;
        });
      });
    }

    function useHostSettings() {
      return React.useSyncExternalStore(
        function (listener) { return env.hostSettings.subscribe(listener); },
        function () { return env.hostSettings.state(); },
        function () { return env.hostSettings.state(); },
      );
    }

    function rowOf(state, ns) {
      if (!state || !state.view || !Array.isArray(state.view.namespaces)) return null;
      for (var i = 0; i < state.view.namespaces.length; i += 1) {
        if (state.view.namespaces[i] && state.view.namespaces[i].ns === ns) return state.view.namespaces[i];
      }
      return null;
    }

    function mutateNamespace(ns, ops, expected, okMessage) {
      var body = { ns: ns, ops: ops };
      if (typeof expected === "number") body.expectedRevision = expected;
      return request("POST", "/v1/settings/mutate", body).then(function (view) {
        env.hostSettings.accept(view);
        return view;
      }).catch(function (error) {
        if (error.status === 409) error.message = translate("models.conflict");
        try { env.hostSettings.load(); } catch (ignored) {}
        throw error;
      });
    }

    // ------------------------------------------------------------------
    // Shared primitives (official look via the --dsw-alias-* tokens).
    // ------------------------------------------------------------------
    var S = {
      page: { padding: "0 0 24px", color: "var(--dsw-alias-label-primary, #eee)", fontSize: "13px", lineHeight: 1.45 },
      h2: { fontSize: "18px", fontWeight: 600, margin: "18px 0 12px" },
      description: { fontSize: "12px", color: "var(--dsw-alias-label-secondary, #aaa)", margin: "0 0 12px", lineHeight: 1.5 },
      card: {
        border: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.1))",
        borderRadius: "12px",
        padding: "4px 14px",
        marginBottom: "12px",
        background: "var(--dsw-alias-bg-layer-1, transparent)",
      },
      row: { display: "flex", alignItems: "center", gap: "16px", padding: "12px 0", borderBottom: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.08))" },
      rowLast: { display: "flex", alignItems: "center", gap: "16px", padding: "12px 0" },
      grow: { flex: 1, minWidth: 0 },
      title: { fontSize: "14px", fontWeight: 500 },
      hint: { fontSize: "12px", color: "var(--dsw-alias-label-secondary, #aaa)", marginTop: "2px", lineHeight: 1.45 },
      input: {
        height: "32px", boxSizing: "border-box", borderRadius: "8px",
        border: "1px solid var(--dsw-alias-border-l2, #444)",
        background: "var(--dsw-alias-bg-layer-2, transparent)",
        color: "inherit", padding: "0 10px", fontSize: "13px", outline: "none",
      },
      select: {
        height: "32px", boxSizing: "border-box", borderRadius: "8px",
        border: "1px solid var(--dsw-alias-border-l2, #444)",
        background: "var(--dsw-alias-bg-layer-2, transparent)",
        color: "inherit", padding: "0 8px", fontSize: "13px", minWidth: "120px",
      },
      primary: {
        height: "32px", padding: "0 14px", borderRadius: "8px", border: "none",
        background: "#4176e6", color: "#fff",
        fontSize: "13px", fontWeight: 500, cursor: "pointer", whiteSpace: "nowrap",
      },
      ghost: {
        height: "32px", padding: "0 14px", borderRadius: "8px",
        border: "1px solid var(--dsw-alias-border-l2, #444)", background: "transparent",
        color: "inherit", fontSize: "13px", cursor: "pointer", whiteSpace: "nowrap",
      },
      danger: {
        height: "32px", padding: "0 14px", borderRadius: "8px",
        border: "1px solid var(--dsw-alias-state-error-primary, #ef4444)", background: "transparent",
        color: "var(--dsw-alias-state-error-primary, #ef4444)", fontSize: "13px", cursor: "pointer",
      },
      error: { color: "var(--dsw-alias-state-error-primary, #ef4444)", fontSize: "12px", marginTop: "6px" },
      ok: { color: "var(--dsw-alias-state-success-primary, #22c55e)", fontSize: "12px", marginTop: "6px" },
      section: { fontSize: "13px", fontWeight: 600, margin: "14px 0 6px" },
      label: { fontSize: "12px", color: "var(--dsw-alias-label-secondary, #aaa)", display: "block", marginBottom: "4px" },
      field: { marginBottom: "10px" },
      inline: { display: "flex", alignItems: "center", gap: "8px", flexWrap: "wrap" },
      badge: {
        display: "inline-block", fontSize: "11px", padding: "1px 7px", borderRadius: "999px",
        border: "1px solid var(--dsw-alias-border-l2, #444)", color: "var(--dsw-alias-label-secondary, #aaa)",
      },
      dot: { width: "8px", height: "8px", borderRadius: "50%", display: "inline-block", marginRight: "6px" },
    };

    function ErrorBanner(props) {
      if (!props.error) return null;
      return h("div", { role: "alert", "data-settings-error": "true", style: Object.assign({}, S.error, { margin: "0 0 10px" }) }, String(props.error));
    }

    function NoticeText(props) {
      if (!props.notice) return null;
      return h("div", { role: "status", "data-settings-notice": "true", style: Object.assign({}, S.ok, { margin: "0 0 10px" }) }, String(props.notice));
    }

    function Switch(props) {
      return h("button", {
        type: "button",
        role: "switch",
        "aria-checked": props.checked ? "true" : "false",
        "aria-label": props.label,
        "data-setting": props.setting || undefined,
        disabled: !!props.disabled,
        onClick: function () { if (!props.disabled) props.onChange(!props.checked); },
        style: {
          width: "36px", height: "20px", borderRadius: "999px", border: "none", padding: "2px",
          cursor: props.disabled ? "default" : "pointer", flex: "none",
          background: props.checked
            ? "var(--dsw-alias-brand-primary, #4d8dff)"
            : "var(--dsw-alias-border-l2, #555)",
          position: "relative", opacity: props.disabled ? 0.6 : 1,
        },
      }, h("span", {
        style: {
          display: "block", width: "16px", height: "16px", borderRadius: "50%",
          background: "#fff", transform: props.checked ? "translateX(16px)" : "translateX(0)",
          transition: "transform .12s ease",
        },
      }));
    }

    function Modal(props) {
      if (!props.open) return null;
      return h("div", {
        style: {
          position: "fixed", inset: 0, zIndex: 1200, background: "rgba(0,0,0,.45)",
          display: "flex", alignItems: "center", justifyContent: "center",
        },
        onMouseDown: function (event) { if (event.target === event.currentTarget && props.onCancel) props.onCancel(); },
      }, h("div", {
        role: "dialog",
        "aria-modal": "true",
        "aria-label": props.title,
        "data-dshr-dialog": props.name || "true",
        style: {
          width: "min(440px, calc(100vw - 32px))", boxSizing: "border-box",
          padding: "18px", borderRadius: "14px",
          border: "1px solid var(--dsw-alias-border-l2, #444)",
          background: "var(--dsw-alias-bg-overlay, #2c2c2e)",
          color: "var(--dsw-alias-label-primary, #eee)",
          boxShadow: "0 18px 48px rgba(0,0,0,.45)", fontSize: "13px",
        },
        onKeyDown: function (event) { if (event.key === "Escape" && props.onCancel) { event.preventDefault(); event.stopPropagation(); props.onCancel(); } },
      }, props.children));
    }

    // ------------------------------------------------------------------
    // Language row (official `locale.preference`, mirrored to `ui.language`
    // so the existing server-side language handling stays the single truth).
    // ------------------------------------------------------------------
    var LANGUAGES = [
      { id: "en", label: "English" },
      { id: "zh", label: "中文" },
      { id: "ja", label: "日本語" },
      { id: "es", label: "Español" },
      { id: "fr", label: "Français" },
      { id: "de", label: "Deutsch" },
      { id: "ru", label: "Русский" },
      { id: "pt", label: "Português" },
    ];

    function LanguageRow(props) {
      var initial = React.useState({ phase: "loading", revision: 0, language: env.uiLanguage(), saving: false, error: "" });
      var state = initial[0];
      var setState = initial[1];
      React.useEffect(function () {
        var alive = true;
        request("GET", "/v1/config/ui").then(function (data) {
          if (alive) setState({ phase: "ready", revision: data.revision || 0, language: data.language || "en", saving: false, error: "" });
        }).catch(function (error) {
          if (alive) setState(function (prev) { return Object.assign({}, prev, { phase: "error", error: error.message }); });
        });
        return function () { alive = false; };
      }, []);
      function choose(event) {
        var language = event.target.value;
        setState(function (prev) { return Object.assign({}, prev, { saving: true, error: "" }); });
        request("POST", "/v1/config/ui", { language: language, expected_revision: state.revision }).then(function (data) {
          setState({
            phase: "ready",
            revision: data && typeof data.revision === "number" ? data.revision : state.revision,
            language: language, saving: false, error: "",
          });
          env.setLanguage(language);
          var current = rowOf(env.hostSettings.state(), "locale");
          var opsBody = { ns: "locale", value: { preference: language } };
          if (current && typeof current.revision === "number") opsBody.expectedRevision = current.revision;
          return request("POST", "/v1/settings/update", opsBody).then(function (view) {
            env.hostSettings.accept(view);
          }).catch(function () {});
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { saving: false, error: error.message }); });
        });
      }
      return h("div", { "data-settings-row": "language", style: S.row },
        h("div", { style: S.grow },
          h("div", { style: S.title }, props.t ? props.t("language.title") : translate("language.title")),
          state.error ? h("div", { role: "alert", style: S.error }, state.error) : null,
        ),
        h("select", {
          id: "dshr-settings-language",
          "data-setting": "language",
          "aria-label": props.t ? props.t("language.title") : translate("language.title"),
          value: state.language,
          // Wait for GET /v1/config/ui: the revision fence must come from the
          // Host, not from the optimistic initial value.
          disabled: state.saving || state.phase === "loading",
          onChange: choose,
          style: S.select,
        }, LANGUAGES.map(function (language) {
          return h("option", { key: language.id, value: language.id }, language.label);
        })),
      );
    }

    // ------------------------------------------------------------------
    // Default session permission row (official `permission.defaultPreset`).
    // ------------------------------------------------------------------
    var PERMISSION_OPTIONS = ["read-only", "workspace-write", "danger-full-access"];

    function PermissionRow(props) {
      var host = useHostSettings();
      var row = rowOf(host, "permission");
      var pending = React.useState("");
      var confirm = pending[0];
      var setConfirm = pending[1];
      var saving = React.useState(false);
      var busy = saving[0];
      var setBusy = saving[1];
      var failure = React.useState("");
      var error = failure[0];
      var setError = failure[1];
      var current = row && row.value && typeof row.value.defaultPreset === "string"
        ? row.value.defaultPreset : "workspace-write";
      function save(value) {
        setBusy(true);
        setError("");
        mutateNamespace("permission", [{ op: "set", path: ["defaultPreset"], value: value }], row ? row.revision : undefined)
          .catch(function (problem) { setError(problem.message); })
          .then(function () { setBusy(false); });
      }
      function choose(event) {
        var value = event.target.value;
        if (value === "danger-full-access") { setConfirm(value); return; }
        save(value);
      }
      var checked = React.useState(false);
      var acknowledged = checked[0];
      var setAcknowledged = checked[1];
      return h("div", { "data-settings-row": "permission", style: S.row },
        h("div", { style: S.grow },
          h("div", { style: S.title }, props.t ? props.t("permission.title") : translate("permission.title")),
          h("div", { style: S.hint }, props.t ? props.t("permission.description") : translate("permission.description")),
          error ? h("div", { role: "alert", style: S.error }, error) : null,
        ),
        h("select", {
          "data-setting": "permission",
          "aria-label": props.t ? props.t("permission.title") : translate("permission.title"),
          value: confirm === "danger-full-access" ? current : current,
          disabled: busy || (row && host.view && host.view.writable === false),
          onChange: choose,
          style: S.select,
        }, PERMISSION_OPTIONS.map(function (option) {
          return h("option", { key: option, value: option },
            props.t ? props.t("permission." + option) : translate("permission." + option));
        })),
        h(Modal, {
          open: confirm === "danger-full-access",
          name: "permission-full-access",
          title: translate("permission.confirm.title"),
          onCancel: function () { setConfirm(""); setAcknowledged(false); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "8px" } }, translate("permission.confirm.title")),
          h("div", { style: { color: "var(--dsw-alias-label-secondary, #aaa)", lineHeight: 1.5 } }, translate("permission.confirm.description")),
          h("label", { style: { display: "flex", gap: "8px", alignItems: "flex-start", margin: "14px 0" } },
            h("input", {
              id: "dshr-full-access-risk", type: "checkbox", checked: acknowledged,
              onChange: function (event) { setAcknowledged(event.target.checked); },
            }),
            h("span", null, translate("permission.confirm.check")),
          ),
          h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px" } },
            h("button", { type: "button", style: S.ghost, onClick: function () { setConfirm(""); setAcknowledged(false); } }, translate("permission.confirm.cancel")),
            h("button", {
              type: "button", id: "dshr-full-access-enable", style: S.primary, disabled: !acknowledged || busy,
              onClick: function () { setConfirm(""); save("danger-full-access"); },
            }, translate("permission.confirm.enable")),
          ),
        ),
      );
    }

    // ------------------------------------------------------------------
    // Generic boolean rows backed by a settings namespace field.
    // ------------------------------------------------------------------
    function makeToggleRow(options) {
      return function ToggleRow(props) {
        var host = useHostSettings();
        var row = rowOf(host, options.ns);
        var value = !!(row && row.value && row.value[options.field] === true);
        var saving = React.useState(false);
        var busy = saving[0];
        var setBusy = saving[1];
        var failure = React.useState("");
        var error = failure[0];
        var setError = failure[1];
        function change(next) {
          setBusy(true);
          setError("");
          mutateNamespace(options.ns, [{ op: "set", path: [options.field], value: next === true }], row ? row.revision : undefined)
            .catch(function (problem) { setError(problem.message); })
            .then(function () { setBusy(false); });
        }
        return h("div", { "data-settings-row": options.rowId, style: S.row },
          h("div", { style: S.grow },
            h("div", { style: S.title }, props.t ? props.t(options.titleKey) : translate(options.titleKey)),
            h("div", { style: S.hint }, props.t ? props.t(options.descriptionKey) : translate(options.descriptionKey)),
            error ? h("div", { role: "alert", style: S.error }, error) : null,
          ),
          h(Switch, {
            checked: value, disabled: busy || (host.view && host.view.writable === false),
            label: props.t ? props.t(options.titleKey) : translate(options.titleKey),
            setting: options.setting,
            onChange: change,
          }),
        );
      };
    }

    // ------------------------------------------------------------------
    // Models page: providers, credentials, model rows, retry policy.
    // ------------------------------------------------------------------
    function sortedProviders(providers) {
      var list = (providers || []).slice();
      function rank(provider) {
        if (provider.account) return 0;
        if (provider.id === "deepseek") return 1;
        if (provider.id === "deepseek-official") return 2;
        return 3;
      }
      return list.map(function (provider, index) { return { provider: provider, index: index }; })
        .sort(function (a, b) { return rank(a.provider) - rank(b.provider) || a.index - b.index; })
        .map(function (entry) { return entry.provider; });
    }

    function reasoningFromHost(value) {
      if (value && typeof value === "object" && !Array.isArray(value)) {
        var levels = Object.keys(value).map(function (level) {
          var wire = value[level];
          return { level: level, value: wire == null ? "" : String(wire) };
        });
        return { enabled: true, levels: levels };
      }
      return { enabled: false, levels: [] };
    }

    function reasoningFromHostModel(model) {
      return reasoningFromHost(model && model.reasoning_efforts);
    }

    function draftFromProvider(provider) {
      var retry = provider.retry || null;
      var backoff = retry && retry.backoff ? retry.backoff : {};
      return {
        id: provider.id,
        baseUrl: provider.base_url || "",
        displayName: provider.display_name || "",
        models: (provider.models || []).map(function (model) {
          return {
            id: model.id || "", name: model.name || "",
            context_window: model.context_window == null ? "" : String(model.context_window),
            max_tokens: model.max_tokens == null ? "" : String(model.max_tokens),
            input: Array.isArray(model.input) && model.input.length ? model.input.slice() : [],
            reasoning: reasoningFromHostModel(model),
          };
        }),
        retryMode: retry && retry.mode === "always" ? "always" : retry ? "normal" : "inherit",
        maxRetries: retry && retry.max_retries != null ? String(retry.max_retries) : "",
        retryableCodes: retry && Array.isArray(retry.retryable_codes) ? retry.retryable_codes.join(", ") : "",
        initialDelay: backoff.initial_delay_ms != null ? String(backoff.initial_delay_ms) : "",
        maxDelay: backoff.max_delay_ms != null ? String(backoff.max_delay_ms) : "",
        jitter: backoff.jitter_ratio != null ? String(backoff.jitter_ratio) : "",
        apiKey: "", keyEditing: false, replaceKey: false, clearKey: false, reveal: false,
        advanced: false, confirmDelete: false, error: "", notice: "", busy: false,
        discover: null, discoverError: "", discovering: false, selectedDiscovered: {},
      };
    }

    function positiveInteger(text) {
      var value = String(text == null ? "" : text).trim();
      if (value === "") return { empty: true };
      if (!/^\d+$/.test(value)) return { invalid: true };
      var number = Number(value);
      if (!Number.isFinite(number) || number <= 0 || !Number.isSafeInteger(number)) return { invalid: true };
      return { value: number };
    }

    function retryFromDraft(draft) {
      if (draft.retryMode === "inherit") return { retry: null };
      var retry = { mode: draft.retryMode === "always" ? "always" : "normal" };
      var max = positiveInteger(draft.maxRetries);
      if (max.invalid) return { error: translate("models.numberInvalid") };
      if (!max.empty) retry.max_retries = max.value;
      var codes = draft.retryableCodes.split(/[,\s]+/).map(function (code) { return code.trim(); }).filter(Boolean);
      if (codes.length) retry.retryable_codes = codes;
      var backoff = {};
      var initial = positiveInteger(draft.initialDelay);
      if (initial.invalid) return { error: translate("models.numberInvalid") };
      if (!initial.empty) backoff.initial_delay_ms = initial.value;
      var ceiling = positiveInteger(draft.maxDelay);
      if (ceiling.invalid) return { error: translate("models.numberInvalid") };
      if (!ceiling.empty) backoff.max_delay_ms = ceiling.value;
      if (draft.jitter.trim() !== "") {
        var ratio = Number(draft.jitter);
        if (!Number.isFinite(ratio) || ratio < 0 || ratio > 1) return { error: translate("models.numberInvalid") };
        backoff.jitter_ratio = ratio;
      }
      if (Object.keys(backoff).length) retry.backoff = backoff;
      return { retry: retry };
    }

    // Mirrors the Host terminal budget (worst_case_terminal_budget): each
    // attempt may wait 20 s for response headers (DEFAULT_ATTEMPT_TIMEOUT),
    // every retry adds its (jitter-maximized) backoff, and the last attempt
    // may stall for the 30 s per-chunk idle timeout (DEFAULT_STREAM_IDLE_TIMEOUT).
    // Defaults (inherited policy, 5 retries): 6*20 + 17.05 + 30 = 167.05 s,
    // displayed as ~168 s (ceil), under the 180 s bound; raising max_retries
    // visibly raises this number.
    var RETRY_ATTEMPT_TIMEOUT_SECONDS = 20;
    var RETRY_STREAM_IDLE_SECONDS = 30;
    function retryBudget(draft) {
      var mode = draft.retryMode === "inherit" ? "normal" : draft.retryMode;
      if (mode === "always") return { unlimited: true, seconds: 0, attempts: 0 };
      var max = positiveInteger(draft.maxRetries);
      var retries = max.empty || max.invalid ? 5 : max.value;
      var initial = positiveInteger(draft.initialDelay);
      var initialMs = initial.empty || initial.invalid ? 500 : initial.value;
      var ceiling = positiveInteger(draft.maxDelay);
      var maxMs = ceiling.empty || ceiling.invalid ? 10000 : ceiling.value;
      if (initialMs > maxMs) initialMs = maxMs;
      var ratio = draft.jitter.trim() === "" ? 0.1 : Number(draft.jitter);
      if (!isFinite(ratio) || ratio < 0 || ratio > 1) ratio = 0.1;
      var total = (retries + 1) * RETRY_ATTEMPT_TIMEOUT_SECONDS;
      for (var i = 1; i <= retries; i += 1) {
        var base = Math.min(initialMs * Math.pow(2, Math.min(i - 1, 16)), maxMs);
        total += (base / 1000) * (1 + ratio);
      }
      total += RETRY_STREAM_IDLE_SECONDS;
      return { unlimited: false, seconds: Math.ceil(total), attempts: retries + 1 };
    }

    function modelsFromDraft(draft) {
      var list = [];
      var seen = {};
      for (var i = 0; i < draft.models.length; i += 1) {
        var model = draft.models[i];
        var id = String(model.id || "").trim();
        if (!id || seen[id]) return { error: translate("models.modelIdRequired") };
        seen[id] = true;
        var context = positiveInteger(model.context_window);
        if (context.invalid) return { error: translate("models.numberInvalid") };
        var max = positiveInteger(model.max_tokens);
        if (max.invalid) return { error: translate("models.numberInvalid") };
        var entry = { id: id };
        var name = String(model.name || "").trim();
        if (name) entry.name = name;
        if (!context.empty) entry.context_window = context.value;
        if (!max.empty) entry.max_tokens = max.value;
        entry.input = Array.isArray(model.input) ? model.input.filter(function (value) { return value === "text" || value === "image"; }) : [];
        var reasoning = model.reasoning;
        if (reasoning && reasoning.enabled === true) {
          var levels = Array.isArray(reasoning.levels) ? reasoning.levels : [];
          var efforts = {};
          var seenLevels = {};
          for (var j = 0; j < levels.length; j += 1) {
            var level = String(levels[j].level || "").trim();
            if (!level || seenLevels[level]) return { error: translate("models.levelRequired") };
            seenLevels[level] = true;
            var apiValue = String(levels[j].value == null ? "" : levels[j].value).trim();
            efforts[level] = apiValue === "" ? null : apiValue;
          }
          if (Object.keys(efforts).length === 0) return { error: translate("models.reasoningRequired") };
          entry.reasoning_efforts = efforts;
        }
        list.push(entry);
      }
      return { models: list };
    }

    function providerWriteBody(provider, draft, snapshotRevision) {
      var body = { expected_revision: snapshotRevision };
      if (provider.declared) {
        // Hand-declared route: the profile owns protocol, display name,
        // endpoint and key reference.
        body.protocol = provider.protocol;
        body.display_name = String(draft.displayName || "").trim();
        body.base_url = String(draft.baseUrl || "").trim();
        body.api_key_env = provider.key_reference;
      } else {
        // Catalog routes (configured or not) keep their own protocol/name and
        // must never send display_name (the Host rejects a rename).
        body.base_url = String(draft.baseUrl || "").trim() || null;
      }
      var parsed = modelsFromDraft(draft);
      if (parsed.error) return parsed;
      var retry = retryFromDraft(draft);
      if (retry.error) return retry;
      body.models = parsed.models;
      body.retry = retry.retry;
      return { body: body };
    }

    function SaveFailed(error, setDraft) {
      if (error && error.status === 409) {
        setDraft(function (prev) { return Object.assign({}, prev, { error: translate("models.conflict"), busy: false }); });
        try { env.hostSettings.load(); } catch (ignored) {}
        return;
      }
      setDraft(function (prev) { return Object.assign({}, prev, { error: error && error.message ? error.message : String(error), busy: false }); });
    }

    function ModelRow(props) {
      var model = props.model;
      var draft = props.draft;
      var disabled = props.disabled;
      var dragging = React.useState(false);
      var isDragging = dragging[0];
      var setDragging = dragging[1];
      function update(key, value) {
        props.update(function (list) {
          var next = list.slice();
          next[props.index] = Object.assign({}, next[props.index], { });
          next[props.index][key] = value;
          return next;
        });
      }
      function toggleInput(kind, checked) {
        var current = Array.isArray(model.input) ? model.input.slice() : [];
        if (checked && current.indexOf(kind) < 0) current.push(kind);
        if (!checked) current = current.filter(function (value) { return value !== kind; });
        update("input", current);
      }
      var reasoning = model.reasoning || { enabled: false, levels: [] };
      function setReasoning(next) { update("reasoning", next); }
      function toggleReasoning(enabled) {
        var next = { enabled: enabled, levels: reasoning.levels ? reasoning.levels.slice() : [] };
        if (enabled && next.levels.length === 0) {
          next.levels.push({ level: "high", value: "high" });
        }
        setReasoning(next);
      }
      function setLevel(index, key, value) {
        var levels = (reasoning.levels || []).map(function (row) { return { level: row.level, value: row.value }; });
        if (!levels[index]) return;
        levels[index][key] = value;
        setReasoning({ enabled: true, levels: levels });
      }
      function addLevel() {
        var levels = (reasoning.levels || []).slice();
        levels.push({ level: "", value: "" });
        setReasoning({ enabled: true, levels: levels });
      }
      function removeLevel(index) {
        var levels = (reasoning.levels || []).filter(function (_row, at) { return at !== index; });
        setReasoning({ enabled: levels.length > 0, levels: levels });
      }
      return h("div", {
        "data-model-row": model.id || props.index,
        "data-model-index": String(props.index),
        draggable: !disabled,
        onDragStart: function (event) {
          setDragging(true);
          try { event.dataTransfer.effectAllowed = "move"; event.dataTransfer.setData("text/plain", String(props.index)); } catch (ignored) {}
          if (props.onDragStart) props.onDragStart(props.index);
        },
        onDragEnd: function () { setDragging(false); },
        onDragOver: function (event) { event.preventDefault(); },
        onDrop: function (event) {
          event.preventDefault();
          setDragging(false);
          if (props.onDropRow) props.onDropRow(props.index);
        },
        style: {
          borderTop: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.08))",
          padding: "10px 0",
          opacity: isDragging ? 0.55 : 1,
        },
      },
        h("div", { style: S.inline },
          h("span", { "aria-hidden": "true", title: translate("models.dragHint"), style: { cursor: disabled ? "default" : "grab", color: "var(--dsw-alias-label-secondary, #aaa)" } }, "⋮⋮"),
          h("input", {
            "aria-label": "Model ID", placeholder: "Model ID", value: model.id, disabled: disabled,
            "data-model-field": "id", onChange: function (event) { update("id", event.target.value); }, style: Object.assign({}, S.input, { flex: "1", minWidth: "130px" }),
          }),
          h("input", {
            "aria-label": "Display name", placeholder: "Display name", value: model.name, disabled: disabled,
            "data-model-field": "name", onChange: function (event) { update("name", event.target.value); }, style: Object.assign({}, S.input, { flex: "1", minWidth: "110px" }),
          }),
          h("button", { type: "button", style: Object.assign({}, S.ghost, { padding: "0 8px" }), disabled: disabled || props.index === 0, "aria-label": translate("models.moveUp"), "data-model-move-up": String(props.index), onClick: function () { props.onMove(props.index, props.index - 1); } }, translate("models.moveUp")),
          h("button", { type: "button", style: Object.assign({}, S.ghost, { padding: "0 8px" }), disabled: disabled || props.index === props.modelCount - 1, "aria-label": translate("models.moveDown"), "data-model-move-down": String(props.index), onClick: function () { props.onMove(props.index, props.index + 1); } }, translate("models.moveDown")),
          h("button", { type: "button", style: S.danger, disabled: disabled, "data-model-remove": String(props.index), onClick: function () { props.remove(props.index); } }, translate("models.removeModel")),
        ),
        h("div", { style: Object.assign({}, S.inline, { marginTop: "6px" }) },
          h("input", {
            "aria-label": "Context window", placeholder: "Context window", value: model.context_window, disabled: disabled,
            "data-model-field": "context_window", inputMode: "numeric", onChange: function (event) { update("context_window", event.target.value); },
            style: Object.assign({}, S.input, { width: "130px" }),
          }),
          h("input", {
            "aria-label": "Max tokens", placeholder: "Max tokens", value: model.max_tokens, disabled: disabled,
            "data-model-field": "max_tokens", inputMode: "numeric", onChange: function (event) { update("max_tokens", event.target.value); },
            style: Object.assign({}, S.input, { width: "110px" }),
          }),
          h("label", { style: Object.assign({}, S.inline, { fontSize: "12px" }) },
            h("input", { type: "checkbox", checked: (model.input || []).indexOf("text") >= 0, disabled: disabled, onChange: function (event) { toggleInput("text", event.target.checked); } }),
            "Text",
          ),
          h("label", { style: Object.assign({}, S.inline, { fontSize: "12px" }) },
            h("input", { type: "checkbox", checked: (model.input || []).indexOf("image") >= 0, disabled: disabled, onChange: function (event) { toggleInput("image", event.target.checked); } }),
            "Image",
          ),
          h("button", {
            type: "button", style: S.ghost, disabled: disabled,
            "data-model-use": model.id,
            onClick: function () { props.onUse(model.id); },
          }, props.active ? "✓ " + translate("models.use") : translate("models.use")),
        ),
        h("div", { "data-model-reasoning": String(props.index), style: { marginTop: "8px", padding: "8px 10px", borderRadius: "8px", border: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.08))" } },
          h("div", { style: S.inline },
            h("span", { style: Object.assign({}, S.title, { fontSize: "12px" }) }, translate("models.reasoningLevels")),
            h(Switch, {
              checked: reasoning.enabled === true, disabled: disabled,
              label: translate("models.reasoningOn") + " " + (model.id || props.index),
              setting: "model-reasoning-enabled-" + props.index,
              onChange: toggleReasoning,
            }),
          ),
          reasoning.enabled === true ? h("div", { style: { marginTop: "6px" } },
            (reasoning.levels || []).map(function (row, levelIndex) {
              return h("div", { key: levelIndex, style: Object.assign({}, S.inline, { marginBottom: "4px" }), "data-reasoning-row": String(levelIndex) },
                h("input", {
                  "aria-label": translate("models.reasoningLevel"), placeholder: translate("models.reasoningLevel"),
                  value: row.level, disabled: disabled, "data-reasoning-level": String(levelIndex),
                  onChange: function (event) { setLevel(levelIndex, "level", event.target.value); },
                  style: Object.assign({}, S.input, { width: "130px" }),
                }),
                h("input", {
                  "aria-label": translate("models.reasoningValue"), placeholder: translate("models.reasoningValue"),
                  value: row.value, disabled: disabled, "data-reasoning-value": String(levelIndex),
                  onChange: function (event) { setLevel(levelIndex, "value", event.target.value); },
                  style: Object.assign({}, S.input, { width: "150px" }),
                }),
                h("button", { type: "button", style: S.ghost, disabled: disabled, "data-reasoning-remove": String(levelIndex), onClick: function () { removeLevel(levelIndex); } }, translate("models.removeModel")),
              );
            }),
            h("button", { type: "button", style: Object.assign({}, S.ghost, { height: "26px", fontSize: "12px" }), disabled: disabled, "data-reasoning-add": String(props.index), onClick: addLevel }, translate("models.reasoningAdd")),
          ) : null,
        ),
      );
    }

    function ProviderEditor(props) {
      var provider = props.provider;
      var snapshot = props.snapshot;
      var initial = React.useState(function () { var first = draftFromProvider(provider); first.dirty = false; return first; });
      var draft = initial[0];
      var setDraft = initial[1];
      var writable = snapshot.writable !== false;
      var disabled = draft.busy || !writable;
      var revisionRef = React.useRef(snapshot.revision);
      function setField(key, value) {
        setDraft(function (prev) { var next = Object.assign({}, prev, { dirty: prev.dirty || (key !== "busy" && key !== "discover" && key !== "selectedDiscovered") }); next[key] = value; return next; });
      }
      function updateModels(updater) {
        setDraft(function (prev) { return Object.assign({}, prev, { dirty: true, models: updater(prev.models) }); });
      }
      // External revision refreshes never remount this editor (its key is the
      // provider id). A clean draft adopts the fresh snapshot; a dirty draft is
      // preserved and the revision fence is updated for the next Apply.
      React.useEffect(function () {
        if (revisionRef.current === snapshot.revision) return;
        revisionRef.current = snapshot.revision;
        setDraft(function (prev) {
          if (!prev.dirty) {
            var fresh = draftFromProvider(provider);
            fresh.dirty = false;
            fresh.notice = prev.notice;
            return fresh;
          }
          return Object.assign({}, prev, { externalChange: true });
        });
      }, [snapshot.revision]);
      var dragFrom = React.useRef(null);
      function moveModel(from, to) {
        updateModels(function (list) {
          if (from === to || from < 0 || to < 0 || from >= list.length || to >= list.length) return list;
          var next = list.slice();
          var moved = next.splice(from, 1)[0];
          next.splice(to, 0, moved);
          return next;
        });
      }
      var hasOverriddenRetry = provider.retry != null;
      function apply() {
        var base = String(draft.baseUrl || "").trim();
        if (provider.declared) {
          if (!String(draft.displayName || "").trim()) { setField("error", translate("models.nameRequired")); return; }
          if (!(base.indexOf("https://") === 0 || base.indexOf("http://") === 0)) { setField("error", translate("models.urlRequired")); return; }
        } else if (base && !(base.indexOf("https://") === 0 || base.indexOf("http://") === 0)) {
          setField("error", translate("models.urlRequired")); return;
        }
        var built = providerWriteBody(provider, draft, snapshot.revision);
        if (built.error) { setField("error", built.error); return; }
        setDraft(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        var chain = Promise.resolve();
        if (draft.apiKey !== "") {
          chain = chain.then(function () {
            return request("PUT", "/v1/credentials/" + encodeURIComponent(provider.key_reference), { value: draft.apiKey });
          });
        } else if (draft.clearKey) {
          chain = chain.then(function () {
            return request("DELETE", "/v1/credentials/" + encodeURIComponent(provider.key_reference));
          });
        }
        chain.then(function () {
          return request("PUT", "/v1/config/providers/" + encodeURIComponent(provider.id), built.body);
        }).then(function () {
          props.onSaved(translate("models.saved"));
        }).catch(function (error) {
          if (error && error.status === 409 && typeof props.onConflict === "function") props.onConflict();
          SaveFailed(error, setDraft);
        });
      }
      function remove() {
        setDraft(function (prev) { return Object.assign({}, prev, { busy: true, error: "" }); });
        request("DELETE", "/v1/config/providers/" + encodeURIComponent(provider.id) + "?expected_revision=" + encodeURIComponent(String(snapshot.revision)))
          .then(function () { props.onSaved(translate("models.saved")); })
          .catch(function (error) { SaveFailed(error, setDraft); });
      }
      function restore() {
        setDraft(function (prev) {
          return Object.assign({}, prev, {
            models: [], retryMode: "inherit", maxRetries: "", retryableCodes: "",
            initialDelay: "", maxDelay: "", jitter: "",
            baseUrl: provider.declared ? prev.baseUrl : "",
            notice: translate("models.restored"), error: "",
          });
        });
      }
      function fetchModels() {
        var base = String(draft.baseUrl || provider.base_url || "").trim();
        if (!(base.indexOf("https://") === 0 || base.indexOf("http://") === 0)) {
          setField("discoverError", translate("models.urlRequired")); return;
        }
        setDraft(function (prev) { return Object.assign({}, prev, { discovering: true, discoverError: "", discover: null, selectedDiscovered: {} }); });
        request("POST", "/v1/config/providers/discover", {
          protocol: provider.protocol, base_url: base, api_key_env: provider.key_reference,
        }).then(function (data) {
          setDraft(function (prev) { return Object.assign({}, prev, { discovering: false, discover: data && Array.isArray(data.models) ? data.models : [] }); });
        }).catch(function (error) {
          setDraft(function (prev) { return Object.assign({}, prev, { discovering: false, discoverError: error.message }); });
        });
      }
      function addDiscovered() {
        var selected = draft.selectedDiscovered || {};
        var additions = (draft.discover || []).filter(function (model) { return selected[model.id] === true; });
        if (!additions.length) return;
        updateModels(function (list) {
          var next = list.slice();
          additions.forEach(function (model) {
            if (next.some(function (row) { return row.id === model.id; })) return;
            next.push({
              id: model.id, name: model.name || "",
              context_window: model.context_window == null ? "" : String(model.context_window),
              max_tokens: model.max_tokens == null ? "" : String(model.max_tokens),
              input: Array.isArray(model.input) ? model.input.slice() : [],
              reasoning: reasoningFromHostModel(model),
            });
          });
          return next;
        });
        setDraft(function (prev) { return Object.assign({}, prev, { discover: null, selectedDiscovered: {} }); });
      }
      var keyConfigured = provider.credential_configured === true;
      var statusText = provider.account
        ? (provider.signed_in ? translate("models.signedIn") : translate("models.apiKeyMissing"))
        : (keyConfigured ? translate("models.configured") : translate("models.apiKeyMissing"));
      return h("div", { "data-provider-editor": provider.id, style: { padding: "8px 0 14px", borderTop: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.08))" } },
        h(ErrorBanner, { error: draft.error }),
        h(NoticeText, { notice: draft.notice }),
        h("div", { style: S.field },
          h("span", { style: S.label }, translate("models.apiKey") + " · " + provider.key_reference),
          keyConfigured && !draft.replaceKey
            ? h("div", { style: S.inline },
                h("code", { "data-api-key-masked": provider.id, style: { fontSize: "12px" } }, provider.credential_masked || "••••••••"),
                !provider.account ? h("button", { type: "button", style: S.ghost, disabled: disabled, onClick: function () { setField("replaceKey", true); } }, translate("models.replaceKey")) : null,
                !provider.account && !draft.clearKey
                  ? h("button", { type: "button", style: S.ghost, disabled: disabled, onClick: function () { setField("clearKey", true); } }, translate("models.clearKey"))
                  : null,
                draft.clearKey ? h("span", { style: S.error }, translate("models.clearKeyStaged")) : null,
              )
            : h("div", { style: S.inline },
                h("input", {
                  type: draft.reveal ? "text" : "password",
                  autoComplete: "new-password",
                  "aria-label": translate("models.newKey"),
                  "data-api-key-input": provider.id,
                  placeholder: translate("models.newKey"),
                  value: draft.apiKey,
                  disabled: disabled || provider.account,
                  onChange: function (event) { setField("apiKey", event.target.value); },
                  style: Object.assign({}, S.input, { flex: "1", minWidth: "200px" }),
                }),
                h("button", { type: "button", style: S.ghost, onClick: function () { setField("reveal", !draft.reveal); } },
                  draft.reveal ? translate("models.hideSecret") : translate("models.showSecret")),
                draft.replaceKey ? h("button", { type: "button", style: S.ghost, onClick: function () { setDraft(function (prev) { return Object.assign({}, prev, { replaceKey: false, apiKey: "", reveal: false }); }); } }, translate("models.cancel")) : null,
              ),
        ),
        provider.account ? null : h("div", null,
          h("div", { style: S.section }, translate("models.models")),
          h("div", { "data-model-list": provider.id },
            (draft.models || []).map(function (model, index) {
              return h(ModelRow, {
                key: index, index: index, model: model, draft: draft, disabled: disabled,
                active: snapshot.active && snapshot.active.provider === provider.id && snapshot.active.model === model.id,
                update: updateModels,
                remove: function (at) { updateModels(function (list) { return list.filter(function (_row, idx) { return idx !== at; }); }); },
                onUse: function (id) { props.onUse(id); },
                onDragStart: function (at) { dragFrom.current = at; },
                onDropRow: function (at) { if (dragFrom.current !== null) moveModel(dragFrom.current, at); dragFrom.current = null; },
                onMove: moveModel,
                modelCount: (draft.models || []).length,
              });
            }),
          ),
          h("div", { "data-drag-hint": "true", style: Object.assign({}, S.hint, { marginTop: "6px" }) }, translate("models.dragHint")),
          h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
            h("button", {
              type: "button", style: S.ghost, disabled: disabled, "data-add-model": provider.id,
              onClick: function () { updateModels(function (list) { return list.concat([{ id: "", name: "", context_window: "", max_tokens: "", input: ["text"], reasoning: { enabled: false, levels: [] } }]); }); },
            }, translate("models.addModel")),
            h("button", { type: "button", style: S.ghost, disabled: disabled, "data-restore-models": provider.id, onClick: restore }, translate("models.restore")),
          ),
        ),
        h("div", { style: S.section },
          h("button", {
            type: "button", style: Object.assign({}, S.ghost, { height: "26px", fontSize: "12px" }),
            "aria-expanded": draft.advanced ? "true" : "false",
            onClick: function () { setField("advanced", !draft.advanced); },
          }, translate("models.advanced")),
        ),
        draft.advanced ? h("div", { style: { paddingTop: "8px" } },
          provider.account ? null : h("div", { style: S.field },
            h("span", { style: S.label }, translate("models.baseUrl")),
            h("input", {
              "aria-label": translate("models.baseUrl"), "data-provider-base-url": provider.id,
              placeholder: provider.effective_base_url || "https://…",
              value: draft.baseUrl, disabled: disabled,
              onChange: function (event) { setField("baseUrl", event.target.value); },
              style: Object.assign({}, S.input, { width: "100%" }),
            }),
          ),
          provider.account ? null : h("div", { style: S.field },
            h("div", { style: S.section }, translate("models.retryPolicy")),
            h("select", {
              "aria-label": translate("models.retryPolicy"), "data-retry-mode": provider.id,
              value: draft.retryMode, disabled: disabled,
              onChange: function (event) { setField("retryMode", event.target.value); },
              style: S.select,
            },
              h("option", { value: "inherit" }, translate("models.retryInherit")),
              h("option", { value: "normal" }, translate("models.retryNormal")),
              h("option", { value: "always" }, translate("models.retryAlways")),
            ),
            hasOverriddenRetry ? h("span", { style: Object.assign({}, S.badge, { marginLeft: "8px" }) }, translate("overridden")) : null,
            draft.retryMode === "inherit" ? null : h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
              h("input", { "aria-label": translate("models.maxRetries"), placeholder: translate("models.maxRetries"), value: draft.maxRetries, disabled: disabled, "data-retry-field": "maxRetries", inputMode: "numeric", onChange: function (event) { setField("maxRetries", event.target.value); }, style: Object.assign({}, S.input, { width: "130px" }) }),
              h("input", { "aria-label": translate("models.initialDelay"), placeholder: translate("models.initialDelay"), value: draft.initialDelay, disabled: disabled, "data-retry-field": "initialDelay", inputMode: "numeric", onChange: function (event) { setField("initialDelay", event.target.value); }, style: Object.assign({}, S.input, { width: "150px" }) }),
              h("input", { "aria-label": translate("models.maxDelay"), placeholder: translate("models.maxDelay"), value: draft.maxDelay, disabled: disabled, "data-retry-field": "maxDelay", inputMode: "numeric", onChange: function (event) { setField("maxDelay", event.target.value); }, style: Object.assign({}, S.input, { width: "150px" }) }),
              h("input", { "aria-label": translate("models.jitter"), placeholder: translate("models.jitter"), value: draft.jitter, disabled: disabled, "data-retry-field": "jitter", inputMode: "decimal", onChange: function (event) { setField("jitter", event.target.value); }, style: Object.assign({}, S.input, { width: "130px" }) }),
              h("input", { "aria-label": translate("models.codes"), placeholder: translate("models.codes"), value: draft.retryableCodes, disabled: disabled, "data-retry-field": "retryableCodes", onChange: function (event) { setField("retryableCodes", event.target.value); }, style: Object.assign({}, S.input, { flex: "1", minWidth: "180px" }) }),
            ),
            draft.retryMode === "inherit" ? null : (function () {
              var budget = retryBudget(draft);
              return h("div", {
                "data-retry-budget": provider.id,
                style: { marginTop: "6px", fontSize: "12px", color: "var(--dsw-alias-label-tertiary, #999)" },
              }, translate("models.retryBudgetLabel") + ": " + (budget.unlimited
                ? translate("models.retryBudgetUnlimited")
                : formatMessage(translate("models.retryBudget"), { seconds: budget.seconds, attempts: budget.attempts })));
            })(),
          ),
          provider.account ? null : h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
            h("button", { type: "button", style: S.ghost, disabled: disabled || draft.discovering, "data-fetch-models": provider.id, onClick: fetchModels },
              draft.discovering ? translate("models.fetching") : translate("models.fetchModels")),
            draft.discoverError ? h("span", { role: "alert", style: S.error }, draft.discoverError) : null,
          ),
          draft.discover && draft.discover.length ? h("div", { "data-discovered-models": provider.id, style: { marginTop: "8px", border: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.1))", borderRadius: "8px", padding: "8px" } },
            h("div", { style: S.title }, translate("models.discovered") + " (" + draft.discover.length + ")"),
            draft.discover.map(function (model) {
              return h("label", { key: model.id, style: { display: "flex", gap: "8px", alignItems: "center", padding: "3px 0", fontSize: "12px" } },
                h("input", {
                  type: "checkbox", checked: !!draft.selectedDiscovered[model.id],
                  onChange: function (event) {
                    var box = Object.assign({}, draft.selectedDiscovered);
                    box[model.id] = event.target.checked;
                    setField("selectedDiscovered", box);
                  },
                }),
                h("code", null, model.id),
                h("span", { style: { color: "var(--dsw-alias-label-secondary, #aaa)" } }, model.name && model.name !== model.id ? model.name : ""),
              );
            }),
            h("button", { type: "button", style: Object.assign({}, S.primary, { marginTop: "6px" }), onClick: addDiscovered }, translate("models.addSelected")),
          ) : null,
        ) : null,
        h("div", { style: Object.assign({}, S.inline, { marginTop: "12px" }) },
          h("button", { type: "button", style: S.primary, disabled: disabled, "data-provider-apply": provider.id, onClick: apply },
            draft.busy ? "…" : translate("models.apply")),
          h("button", { type: "button", style: S.ghost, onClick: function () { props.onCancel(); } }, translate("models.cancel")),
          provider.removable || provider.declared ? h("button", {
            type: "button", style: S.danger, disabled: disabled, "data-provider-delete": provider.id,
            onClick: function () { setField("confirmDelete", true); },
          }, translate("models.delete")) : null,
        ),
        h(Modal, {
          open: draft.confirmDelete,
          name: "delete-provider",
          title: translate("models.delete"),
          onCancel: function () { setField("confirmDelete", false); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "8px" } }, translate("models.delete")),
          h("div", null, translate("models.deleteConfirm") + " (" + provider.id + ")"),
          h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px", marginTop: "14px" } },
            h("button", { type: "button", style: S.ghost, onClick: function () { setField("confirmDelete", false); } }, translate("models.cancel")),
            h("button", { type: "button", style: S.danger, "data-provider-delete-confirm": provider.id, onClick: remove }, translate("models.delete")),
          ),
        ),
      );
    }

    function AddProviderForm(props) {
      var catalogEntries = (props.catalog || []).filter(function (entry) { return entry && !entry.account; });
      var initial = React.useState({
        mode: "third-party",
        catalogId: catalogEntries.length ? catalogEntries[0].id : "",
        id: "", displayName: "", protocol: "openai-chat", baseUrl: "", apiKey: "",
        models: [], discovering: false, discover: null, discoverError: "", selectedDiscovered: {},
        error: "", notice: "", busy: false,
      });
      var draft = initial[0];
      var setDraft = initial[1];
      function setField(key, value) { setDraft(function (prev) { var next = Object.assign({}, prev); next[key] = value; return next; }); }
      function chooseMode(mode) {
        setDraft(function (prev) {
          return Object.assign({}, prev, { mode: mode, error: "", notice: "" });
        });
      }
      function selectedCatalog() {
        for (var i = 0; i < catalogEntries.length; i += 1) {
          if (catalogEntries[i].id === draft.catalogId) return catalogEntries[i];
        }
        return null;
      }
      function customReference() {
        return String(draft.id || "").toUpperCase().replace(/[^A-Z0-9]/g, "_") + "_API_KEY";
      }
      function fetchCustomModels() {
        var id = String(draft.id || "").trim();
        if (!/^[a-z0-9][a-z0-9-]{0,63}$/.test(id)) { setField("discoverError", translate("models.idRequired")); return; }
        var base = String(draft.baseUrl || "").trim();
        if (!(base.indexOf("https://") === 0 || base.indexOf("http://") === 0)) { setField("discoverError", translate("models.urlRequired")); return; }
        if (!String(draft.apiKey || "").trim()) { setField("discoverError", translate("models.keyRequired")); return; }
        var reference = customReference();
        setField("discovering", true); setField("discoverError", ""); setField("discover", null); setField("selectedDiscovered", {});
        // Discovery reads the key from the Host credential store, like the
        // official Models page: persist the reference first, then list models.
        request("PUT", "/v1/credentials/" + encodeURIComponent(reference), { value: draft.apiKey })
          .then(function () {
            return request("POST", "/v1/config/providers/discover", { protocol: draft.protocol, base_url: base, api_key_env: reference });
          })
          .then(function (data) {
            setDraft(function (prev) { return Object.assign({}, prev, { discovering: false, discover: data && Array.isArray(data.models) ? data.models : [] }); });
          })
          .catch(function (error) { setDraft(function (prev) { return Object.assign({}, prev, { discovering: false, discoverError: error.message }); }); });
      }
      function addCustomDiscovered() {
        var selected = draft.selectedDiscovered || {};
        var additions = (draft.discover || []).filter(function (model) { return selected[model.id] === true; });
        if (!additions.length) return;
        setDraft(function (prev) {
          var existing = (prev.models || []).slice();
          additions.forEach(function (model) {
            if (existing.some(function (row) { return row.id === model.id; })) return;
            existing.push({
              id: model.id, name: model.name || "",
              context_window: model.context_window == null ? "" : String(model.context_window),
              max_tokens: model.max_tokens == null ? "" : String(model.max_tokens),
              input: Array.isArray(model.input) ? model.input.slice() : [],
              reasoning: reasoningFromHostModel(model),
            });
          });
          return Object.assign({}, prev, { models: existing, discover: null, selectedDiscovered: {} });
        });
      }
      function create() {
        if (draft.mode === "third-party") {
          var entry = selectedCatalog();
          if (!entry) { setField("error", translate("models.idRequired")); return; }
          var baseValue = String(draft.baseUrl || "").trim() || String(entry.default_base_url || "");
          if (!(baseValue.indexOf("https://") === 0 || baseValue.indexOf("http://") === 0)) {
            setField("error", translate("models.urlRequired")); return;
          }
          var catalogRef = entry.api_key_env || (entry.id.toUpperCase().replace(/[^A-Z0-9]/g, "_") + "_API_KEY");
          if ((props.providers || []).some(function (provider) { return provider.id === entry.id && provider.configured; })) {
            setField("error", translate("models.idRequired")); return;
          }
          setField("busy", true);
          setField("error", "");
          var chain = Promise.resolve();
          if (String(draft.apiKey || "").trim() !== "") {
            chain = chain.then(function () {
              return request("PUT", "/v1/credentials/" + encodeURIComponent(catalogRef), { value: draft.apiKey });
            });
          }
          chain.then(function () {
            return request("GET", "/v1/config/providers").then(function (current) {
              return request("PUT", "/v1/config/providers/" + encodeURIComponent(entry.id), {
                expected_revision: current && typeof current.revision === "number" ? current.revision : props.revision,
                base_url: baseValue,
                api_key_env: catalogRef,
                models: [],
                retry: null,
              });
            });
          }).then(function () { props.onCreated(translate("models.saved")); })
            .catch(function (error) { setDraft(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
          return;
        }
        var id = String(draft.id || "").trim();
        if (!/^[a-z0-9][a-z0-9-]{0,63}$/.test(id)) { setField("error", translate("models.idRequired")); return; }
        if (!String(draft.displayName || "").trim()) { setField("error", translate("models.nameRequired")); return; }
        var base = String(draft.baseUrl || "").trim();
        if (!(base.indexOf("https://") === 0 || base.indexOf("http://") === 0)) { setField("error", translate("models.urlRequired")); return; }
        if (!String(draft.apiKey || "").trim()) { setField("error", translate("models.keyRequired")); return; }
        if ((props.providers || []).some(function (provider) { return provider.id === id; })) {
          setField("error", translate("models.idRequired")); return;
        }
        var reference = id.toUpperCase().replace(/[^A-Z0-9]/g, "_") + "_API_KEY";
        var converted = modelsFromDraft({ models: draft.models || [] });
        if (converted.error) { setField("error", converted.error); return; }
        setField("busy", true);
        setField("error", "");
        request("PUT", "/v1/credentials/" + encodeURIComponent(reference), { value: draft.apiKey })
          .then(function () {
            return request("GET", "/v1/config/providers").then(function (current) {
              return request("PUT", "/v1/config/providers/" + encodeURIComponent(id), {
                expected_revision: current && typeof current.revision === "number" ? current.revision : props.revision,
                protocol: draft.protocol,
                display_name: draft.displayName.trim(),
                base_url: base,
                api_key_env: reference,
                models: converted.models,
                retry: null,
              });
            });
          })
          .then(function () { props.onCreated(translate("models.saved")); })
          .catch(function (error) {
            setDraft(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); });
          });
      }
      var entry = selectedCatalog();
      return h("div", { "data-add-provider": "true", style: Object.assign({}, S.card, { padding: "12px 14px", marginTop: "12px" }) },
        h("div", { role: "tablist", style: { display: "flex", gap: "4px", marginBottom: "10px", borderBottom: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.1))" } },
          h("button", {
            type: "button", role: "tab", "data-add-provider-tab": "third-party",
            "aria-selected": draft.mode === "third-party" ? "true" : "false",
            onClick: function () { chooseMode("third-party"); },
            style: { padding: "6px 10px", background: "transparent", border: "none", borderBottom: draft.mode === "third-party" ? "2px solid #4176e6" : "2px solid transparent", color: "inherit", cursor: "pointer", fontWeight: 500 },
          }, translate("models.thirdPartyTab")),
          h("button", {
            type: "button", role: "tab", "data-add-provider-tab": "custom",
            "aria-selected": draft.mode === "custom" ? "true" : "false",
            onClick: function () { chooseMode("custom"); },
            style: { padding: "6px 10px", background: "transparent", border: "none", borderBottom: draft.mode === "custom" ? "2px solid #4176e6" : "2px solid transparent", color: "inherit", cursor: "pointer", fontWeight: 500 },
          }, translate("models.customTab")),
        ),
        h(ErrorBanner, { error: draft.error }),
        draft.mode === "third-party" ? h("div", { "data-add-provider-mode": "third-party" },
          h("div", { style: S.inline },
            h("label", { style: S.label }, translate("models.catalogProvider")),
            h("select", {
              "aria-label": translate("models.catalogProvider"), "data-add-provider-field": "catalogId",
              value: draft.catalogId, onChange: function (event) { setField("catalogId", event.target.value); }, style: S.select,
            }, catalogEntries.map(function (candidate) {
              return h("option", { key: candidate.id, value: candidate.id }, candidate.display_name + " (" + candidate.id + ")");
            })),
            h("span", { style: S.hint }, entry ? entry.protocol : ""),
          ),
          h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
            h("input", {
              placeholder: entry && entry.default_base_url ? entry.default_base_url : translate("models.baseUrl"),
              "aria-label": translate("models.baseUrl"), "data-add-provider-field": "baseUrl",
              value: draft.baseUrl, onChange: function (event) { setField("baseUrl", event.target.value); },
              style: Object.assign({}, S.input, { flex: "1", minWidth: "220px" }),
            }),
            h("input", {
              type: "password", autoComplete: "new-password", placeholder: translate("models.apiKey"), "aria-label": translate("models.apiKey"),
              "data-add-provider-field": "apiKey", value: draft.apiKey, onChange: function (event) { setField("apiKey", event.target.value); },
              style: Object.assign({}, S.input, { width: "180px" }),
            }),
            h("button", { type: "button", style: S.primary, disabled: draft.busy || !entry, "data-create-provider": "true", onClick: create }, translate("models.createThirdParty")),
            h("button", { type: "button", style: S.ghost, onClick: props.onCancel }, translate("models.cancel")),
          ),
          h("div", { style: Object.assign({}, S.hint, { marginTop: "8px" }) }, entry ? entry.summary || "" : ""),
        ) : h("div", { "data-add-provider-mode": "custom" },
          h("div", { style: S.section }, translate("models.addCustom")),
          h("div", { style: S.inline },
            h("input", { placeholder: translate("models.providerId"), "aria-label": translate("models.providerId"), "data-add-provider-field": "id", value: draft.id, onChange: function (event) { setField("id", event.target.value); }, style: Object.assign({}, S.input, { width: "150px" }) }),
            h("input", { placeholder: translate("models.displayName"), "aria-label": translate("models.displayName"), "data-add-provider-field": "displayName", value: draft.displayName, onChange: function (event) { setField("displayName", event.target.value); }, style: Object.assign({}, S.input, { width: "170px" }) }),
            h("select", { "aria-label": translate("models.protocol"), "data-add-provider-field": "protocol", value: draft.protocol, onChange: function (event) { setField("protocol", event.target.value); }, style: S.select },
              h("option", { value: "openai-chat" }, "OpenAI Chat Completions"),
              h("option", { value: "anthropic-messages" }, "Anthropic Messages"),
              h("option", { value: "openai-responses" }, translate("models.protocolResponses")),
              h("option", { value: "gemini-api" }, translate("models.protocolGemini")),
            ),
          ),
          h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
            h("input", { placeholder: translate("models.baseUrl"), "aria-label": translate("models.baseUrl"), "data-add-provider-field": "baseUrl", value: draft.baseUrl, onChange: function (event) { setField("baseUrl", event.target.value); }, style: Object.assign({}, S.input, { flex: "1", minWidth: "220px" }) }),
            h("input", { type: "password", autoComplete: "new-password", placeholder: translate("models.apiKey"), "aria-label": translate("models.apiKey"), "data-add-provider-field": "apiKey", value: draft.apiKey, onChange: function (event) { setField("apiKey", event.target.value); }, style: Object.assign({}, S.input, { width: "180px" }) }),
            h("button", { type: "button", style: S.primary, disabled: draft.busy, "data-create-provider": "true", onClick: create }, translate("models.createProvider")),
            h("button", { type: "button", style: S.ghost, onClick: props.onCancel }, translate("models.cancel")),
          ),
          h("div", { style: Object.assign({}, S.hint, { marginTop: "8px" }) }, translate("models.protocolNote")),
          h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
            h("button", { type: "button", style: S.ghost, disabled: draft.discovering || draft.busy, "data-add-provider-discover": "true", onClick: fetchCustomModels },
              draft.discovering ? translate("models.fetching") : translate("models.fetchModels")),
            draft.discoverError ? h("span", { role: "alert", "data-add-provider-discover-error": "true", style: S.error }, draft.discoverError) : null,
          ),
          draft.discover && draft.discover.length ? h("div", { "data-add-provider-discovered": "true", style: { marginTop: "8px", border: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.1))", borderRadius: "8px", padding: "8px" } },
            h("div", { style: S.title }, translate("models.discovered") + " (" + draft.discover.length + ")"),
            draft.discover.map(function (model) {
              return h("label", { key: model.id, style: { display: "flex", gap: "8px", alignItems: "center", padding: "3px 0", fontSize: "12px" } },
                h("input", {
                  type: "checkbox", "data-add-provider-discovered-model": model.id,
                  checked: !!draft.selectedDiscovered[model.id],
                  onChange: function (event) {
                    var box = Object.assign({}, draft.selectedDiscovered);
                    box[model.id] = event.target.checked;
                    setField("selectedDiscovered", box);
                  },
                }),
                h("code", null, model.id),
                h("span", { style: { color: "var(--dsw-alias-label-secondary, #aaa)" } }, model.name && model.name !== model.id ? model.name : ""),
              );
            }),
            h("button", { type: "button", style: Object.assign({}, S.primary, { marginTop: "6px" }), "data-add-provider-add-discovered": "true", onClick: addCustomDiscovered }, translate("models.addSelected")),
          ) : null,
          draft.discover && draft.discover.length === 0 ? h("div", { "data-add-provider-discovered-empty": "true", style: S.hint }, translate("models.discoveredEmpty")) : null,
          (draft.models || []).length ? h("div", { "data-add-provider-models": "true", style: { marginTop: "8px" } },
            h("div", { style: S.title }, translate("models.title") + " (" + draft.models.length + ")"),
            draft.models.map(function (model) {
              return h("div", { key: model.id, "data-add-provider-model": model.id, style: S.inline },
                h("code", null, model.id),
                h("button", { type: "button", style: S.ghost, "data-add-provider-model-remove": model.id, onClick: function () {
                  setDraft(function (prev) { return Object.assign({}, prev, { models: (prev.models || []).filter(function (row) { return row.id !== model.id; }) }); });
                } }, translate("models.remove")));
            }),
          ) : null,
        ),
      );
    }

    /// The Host's providers snapshot lists configured routes; the official
    /// Models page also lists every installed catalog adapter so one can be
    /// configured. Synthesize the missing catalog rows and read their
    /// credential state (masked preview only) from the credentials domain.
    function mergeCatalogProviders(data) {
      if (!data || !Array.isArray(data.providers) || !Array.isArray(data.catalog)) return Promise.resolve(data);
      var have = {};
      data.providers.forEach(function (provider) {
        have[provider.id] = true;
        if (provider.id === "deepseek") have["deepseek-account"] = true;
        if (provider.id === "deepseek-account") have["deepseek"] = true;
      });
      var missing = data.catalog.filter(function (entry) { return entry && !have[entry.id]; });
      if (!missing.length) return Promise.resolve(data);
      var references = missing.map(function (entry) {
        return entry.api_key_env || (String(entry.id).toUpperCase().replace(/[^A-Z0-9]/g, "_") + "_API_KEY");
      });
      return request("POST", "/v1/credentials/describe", { references: references }).then(function (described) {
        var credentials = described && described.credentials ? described.credentials : {};
        missing.forEach(function (entry) {
          var reference = entry.api_key_env || (String(entry.id).toUpperCase().replace(/[^A-Z0-9]/g, "_") + "_API_KEY");
          var state = credentials[reference] || {};
          data.providers.push({
            id: entry.id, display_name: entry.display_name, protocol: entry.protocol,
            configured: false, removable: false, active: false,
            base_url: null, effective_base_url: entry.default_base_url,
            api_key_env: entry.api_key_env, key_reference: reference,
            credential_configured: state.configured === true, credential_masked: state.masked || null,
            credential_source: state.source || null, account: entry.account === true,
            signed_in: false, usable: state.configured === true, declared: false,
            summary: entry.summary || "", retry: null, models_from_profile: false,
            models: (entry.models || []).map(function (model) {
              return { id: model.id, name: model.name || "", context_window: null, max_tokens: null, input: model.input || [], reasoning_efforts: null };
            }),
            editable: true, error: null,
          });
        });
        return data;
      }).catch(function () { return data; });
    }

    function ModelsSection() {
      var initial = React.useState({ phase: "loading", data: null, error: "", notice: "", openId: null, adding: false });
      var state = initial[0];
      var setState = initial[1];
      function load(notice) {
        setState(function (prev) { return Object.assign({}, prev, { phase: prev.data ? "ready" : "loading", error: "", notice: notice || "" }); });
        request("GET", "/v1/config/providers").then(function (data) {
          return mergeCatalogProviders(data).then(function (merged) {
            setState(function (prev) { return Object.assign({}, prev, { phase: "ready", data: merged, error: "" }); });
          });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { phase: prev.data ? "ready" : "error", error: error.message }); });
        });
      }
      React.useEffect(function () {
        load("");
        var last = "";
        var timer = setInterval(function () {
          if (document.hidden) return;
          request("GET", "/v1/config/providers").then(function (data) {
            return mergeCatalogProviders(data).then(function (merged) {
              var stamp = JSON.stringify([merged.revision, merged.active, merged.providers]);
              if (stamp === last) return;
              last = stamp;
              setState(function (prev) { return Object.assign({}, prev, { phase: "ready", data: merged }); });
            });
          }).catch(function () {});
        }, 4000);
        return function () { clearInterval(timer); };
      }, []);
      var hosts = useHostSettings();
      var writable = state.data ? state.data.writable !== false : true;
      var providers = sortedProviders(state.data && state.data.providers ? state.data.providers : []);
      if (state.phase === "loading" && !state.data) {
        return h("div", { "data-settings-section": "models", style: S.page },
          h("h2", { style: S.h2 }, translate("models.title")),
          h("div", { role: "status" }, translate("models.loading")),
        );
      }
      return h("div", { "data-settings-section": "models", style: S.page },
        h("h2", { style: S.h2 }, translate("models.title")),
        h(ErrorBanner, { error: state.error }),
        state.error ? h("button", { type: "button", style: S.ghost, onClick: function () { load(""); } }, translate("models.retry")) : null,
        h(NoticeText, { notice: state.notice }),
        writable ? null : h("div", { role: "alert", style: S.error }, translate("models.readonly")),
        h("div", { style: { marginTop: "8px" } },
          providers.map(function (provider) {
            var open = state.openId === provider.id;
            var statusDot = provider.account
              ? (provider.signed_in ? "#22c55e" : "#ef4444")
              : (provider.credential_configured === true ? "#22c55e" : "#ef4444");
            var statusText = provider.account
              ? (provider.signed_in ? translate("models.signedIn") : translate("models.apiKeyMissing"))
              : (provider.credential_configured === true ? translate("models.configured") : translate("models.apiKeyMissing"));
            return h("div", { key: provider.id, "data-provider-row": provider.id, style: S.card },
              h("div", {
                role: "button", tabIndex: 0,
                "aria-expanded": open ? "true" : "false",
                "data-provider-toggle": provider.id,
                onClick: function () { setState(function (prev) { return Object.assign({}, prev, { openId: open ? null : provider.id }); }); },
                onKeyDown: function (event) { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); setState(function (prev) { return Object.assign({}, prev, { openId: open ? null : provider.id }); }); } },
                style: Object.assign({}, S.rowLast, { cursor: "pointer" }),
              },
                h("div", { style: S.grow },
                  h("div", { style: Object.assign({}, S.title, S.inline) },
                    h("span", null, provider.display_name || provider.id),
                    provider.active ? h("span", { style: S.badge }, translate("models.activeModel")) : null,
                    provider.account ? h("span", { style: S.badge }, "Account") : null,
                  ),
                  h("div", { style: S.hint },
                    h("span", { style: Object.assign({}, S.dot, { background: statusDot }) }),
                    statusText + (provider.credential_masked ? " · " + provider.credential_masked : "") + " · " + provider.id,
                  ),
                ),
                h("span", { style: { color: "var(--dsw-alias-label-secondary, #aaa)" } }, open ? "▾" : "▸"),
              ),
              open ? h(ProviderEditor, {
                key: provider.id,
                provider: provider, snapshot: state.data,
                onConflict: function () { load(""); },
                onCancel: function () { setState(function (prev) { return Object.assign({}, prev, { openId: null }); }); },
                onSaved: function (notice) {
                  setState(function (prev) { return Object.assign({}, prev, { openId: null, notice: notice }); });
                  load(notice);
                },
                onUse: function (modelId) {
                  request("POST", "/v1/config/model", { provider: provider.id, model: modelId }).then(function () {
                    load(translate("models.saved"));
                  }).catch(function (error) {
                    setState(function (prev) { return Object.assign({}, prev, { error: error.message }); });
                  });
                },
              }) : null,
            );
          }),
        ),
        state.adding
          ? h(AddProviderForm, {
              providers: providers, revision: state.data ? state.data.revision : 0,
              catalog: state.data && Array.isArray(state.data.catalog) ? state.data.catalog : [],
              onCancel: function () { setState(function (prev) { return Object.assign({}, prev, { adding: false }); }); },
              onCreated: function (notice) { setState(function (prev) { return Object.assign({}, prev, { adding: false, notice: notice }); }); load(notice); },
            })
          : h("button", { type: "button", style: S.ghost, "data-add-provider-open": "true", onClick: function () { setState(function (prev) { return Object.assign({}, prev, { adding: true }); }); } },
              translate("models.addProvider")),
      );
    }

    // ------------------------------------------------------------------
    // Agent presets page: the real Host roster (agentPresets list / read /
    // composed), with built-in/custom groups, default selection, Creator and
    // the Show-coding-view gate for PTC/Minimal.
    // ------------------------------------------------------------------
    function AgentPresetsSection() {
      var host = useHostSettings();
      var codingRow = rowOf(host, "ui-settings");
      var codingTools = !codingRow || !codingRow.value || codingRow.value.enabled !== false;
      var initial = React.useState({
        phase: "loading", roster: null, error: "", notice: "", busy: false,
        view: null, viewPhase: "idle", viewError: "", creatorBusy: false,
      });
      var state = initial[0];
      var setState = initial[1];
      function load(notice) {
        setState(function (prev) { return Object.assign({}, prev, { phase: prev.roster ? "ready" : "loading", error: "", notice: notice || "" }); });
        request("GET", "/v1/agent-presets/composed").then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { phase: "ready", roster: data, error: "" }); });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { phase: prev.roster ? "ready" : "error", error: error.message }); });
        });
      }
      React.useEffect(function () { load(""); }, [codingTools]);
      function selectPreset(id) {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        request("POST", "/v1/agent-presets/select", { id: id }).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, roster: data, notice: translate("agentPresets.saved") }); });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); });
        });
      }
      function openConfiguration(id) {
        setState(function (prev) { return Object.assign({}, prev, { view: { id: id }, viewPhase: "loading", viewError: "" }); });
        request("GET", "/v1/agent-presets/read?id=" + encodeURIComponent(id)).then(function (data) {
          setState(function (prev) {
            if (!prev.view || prev.view.id !== id) return prev;
            return Object.assign({}, prev, { view: { id: id, data: data }, viewPhase: "ready", viewError: "" });
          });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { viewPhase: "error", viewError: error.message }); });
        });
      }
      function startCreator() {
        setState(function (prev) { return Object.assign({}, prev, { creatorBusy: true, error: "", notice: "" }); });
        request("POST", "/v1/agent-presets/creator", {}).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { creatorBusy: false, notice: translate("agentPresets.creatorStarted") + (data && data.sessionId ? " · " + data.sessionId : "") }); });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { creatorBusy: false, error: error.message }); });
        });
      }
      var roster = state.roster || {};
      var groups = Array.isArray(roster.groups) ? roster.groups : [];
      var defaultId = roster.default || "";
      var creatorEnabled = Array.isArray(roster.actions) && roster.actions.some(function (action) { return action && action.id === "creator" && action.enabled !== false; });
      // Creator belongs to the Custom group (alongside any user presets); the
      // Custom group stays visible even while the Host has no user presets.
      if (creatorEnabled && !groups.some(function (group) { return group && group.id === "custom"; })) {
        groups = groups.concat([{ id: "custom", label: "Custom", presets: [] }]);
      }
      var creatorCard = creatorEnabled ? h("div", {
        "data-agent-preset-creator-card": "true",
        style: Object.assign({}, S.card, { padding: "12px 14px" }),
      },
        h("div", { style: S.inline },
          h("div", { style: S.grow },
            h("div", { style: S.title }, translate("agentPresets.creator")),
            h("div", { style: S.hint }, translate("agentPresets.creatorHint")),
          ),
          h("button", {
            type: "button", style: S.primary, disabled: state.creatorBusy,
            "data-agent-preset-creator": "true",
            onClick: startCreator,
          }, translate("agentPresets.creator")),
        ),
      ) : null;
      var view = state.view;
      return h("div", { "data-settings-section": "agent-presets", style: S.page },
        h("h2", { style: S.h2 }, translate("agentPresets.title")),
        h("div", { style: S.description }, translate("agentPresets.description")),
        h(ErrorBanner, { error: state.error }),
        h(NoticeText, { notice: state.notice }),
        state.phase === "loading" && !state.roster ? h("div", { role: "status" }, translate("agentPresets.loading")) : null,
        !codingTools ? h("div", { "data-agent-presets-coding-off": "true", style: Object.assign({}, S.hint, { marginBottom: "8px" }) }, translate("agentPresets.codingOff")) : null,
        groups.map(function (group) {
          var presets = Array.isArray(group.presets) ? group.presets : [];
          // Only the built-in and custom groups are always shown; other
          // groups stay hidden while empty (official General-style rule).
          if (presets.length === 0 && group.id !== "builtin" && group.id !== "custom") return null;
          return h("div", { key: group.id, "data-agent-preset-group": group.id, style: { marginBottom: "10px" } },
            h("div", { style: S.section }, group.id === "custom" ? translate("agentPresets.custom") : translate("agentPresets.builtin")),
            presets.length === 0 ? h("div", { "data-agent-preset-group-empty": group.id, style: S.hint }, group.id === "custom" ? translate("agentPresets.customEmpty") : "—") : null,
            presets.map(function (preset) {
              var selected = defaultId === preset.id;
              return h("div", {
                key: preset.id, "data-agent-preset": preset.id, "data-selected": selected ? "true" : "false",
                "data-preset-requires-coding": preset.requiresCodingTools === true ? "true" : "false",
                style: Object.assign({}, S.card, { padding: "12px 14px" }),
              },
                h("div", { style: Object.assign({}, S.inline, { alignItems: "flex-start" }) },
                  h("div", { style: S.grow },
                    h("div", { style: Object.assign({}, S.title, S.inline) },
                      h("span", null, preset.name || preset.label || preset.id),
                      selected ? h("span", { style: S.badge }, translate("agentPresets.default")) : null,
                    ),
                    h("div", { style: S.hint }, preset.description || ""),
                  ),
                  h("div", { style: S.inline },
                    h("button", { type: "button", style: S.ghost, "data-agent-preset-view": preset.id, onClick: function () { openConfiguration(preset.id); } }, translate("agentPresets.viewConfig")),
                    h("button", {
                      type: "button", style: selected ? S.ghost : S.primary, disabled: selected || state.busy,
                      "data-agent-preset-select": preset.id,
                      onClick: function () { selectPreset(preset.id); },
                    }, selected ? translate("agentPresets.default") : translate("agentPresets.makeDefault")),
                  ),
                ),
              );
            }),
            group.id === "custom" ? creatorCard : null,
          );
        }),
        h(Modal, {
          open: view !== null,
          name: "preset-configuration",
          title: view ? translate("agentPresets.viewConfig") + ": " + view.id : "",
          onCancel: function () { setState(function (prev) { return Object.assign({}, prev, { view: null, viewPhase: "idle", viewError: "" }); }); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "8px" } }, view ? translate("agentPresets.viewConfig") + " — " + view.id : ""),
          state.viewPhase === "loading" ? h("div", { role: "status" }, translate("models.loading")) : null,
          state.viewPhase === "error" ? h("div", { role: "alert", style: S.error }, state.viewError || translate("agentPresets.noConfig")) : null,
          view && view.data && state.viewPhase === "ready"
            ? h("pre", {
                "data-agent-preset-yaml": view.id,
                style: { whiteSpace: "pre-wrap", fontSize: "12px", margin: 0, maxHeight: "320px", overflow: "auto", background: "var(--dsw-alias-bg-layer-2, rgba(0,0,0,.2))", padding: "10px", borderRadius: "8px" },
              }, view.data.yaml || "")
            : null,
          h("div", { style: { display: "flex", justifyContent: "flex-end", marginTop: "12px" } },
            h("button", { type: "button", style: S.ghost, "data-agent-preset-close": "true", autoFocus: true, onClick: function () { setState(function (prev) { return Object.assign({}, prev, { view: null, viewPhase: "idle", viewError: "" }); }); } }, translate("agentPresets.close")),
          ),
        ),
      );
    }

    // ------------------------------------------------------------------
    // Remote connection page (Web only): real Host pairing state machine —
    // QR ticket create/cancel/expiry, pairing requests Approve/Deny and the
    // persisted device list with Sign out/Reload.
    // ------------------------------------------------------------------
    function qrPattern(seed) {
      var cells = [];
      var text = String(seed || "ticket");
      var state = 2166136261;
      for (var n = 0; n < 21 * 21; n += 1) {
        state ^= text.charCodeAt(n % text.length) + n * 31;
        state = Math.imul(state, 16777619) >>> 0;
        var border = n < 21 || n >= 21 * 20 || n % 21 === 0 || n % 21 === 20;
        cells.push(border ? false : ((state >>> (n % 16)) & 1) === 1);
      }
      return cells;
    }

    function RemoteConnectionSection() {
      var initial = React.useState({ phase: "loading", data: null, error: "", notice: "", busy: false, confirmDevice: null, now: Date.now() });
      var state = initial[0];
      var setState = initial[1];
      var copied = React.useState(false);
      var didCopy = copied[0];
      var setCopied = copied[1];
      function load(silent) {
        if (!silent) setState(function (prev) { return Object.assign({}, prev, { phase: prev.data ? "ready" : "loading", error: "" }); });
        request("GET", "/v1/remote-connection/state?t=" + Date.now()).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { phase: "ready", data: data, error: "", now: Date.now() }); });
        }).catch(function (error) {
          setState(function (prev) { return Object.assign({}, prev, { phase: prev.data ? "ready" : "error", error: error.message }); });
        });
      }
      React.useEffect(function () {
        load(false);
        var timer = setInterval(function () {
          if (document.hidden) return;
          load(true);
          setState(function (prev) { return Object.assign({}, prev, { now: Date.now() }); });
        }, 1000);
        return function () { clearInterval(timer); };
      }, []);
      function createQr() {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        request("POST", "/v1/remote-connection/qr", {}).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, data: data, now: Date.now() }); });
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
      }
      function cancelQr() {
        var id = state.data && state.data.qr ? state.data.qr.id : undefined;
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        request("POST", "/v1/remote-connection/qr/cancel", id ? { id: id } : {}).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, data: data, now: Date.now() }); });
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
      }
      function decide(id, approve) {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        request("POST", "/v1/remote-connection/pairing/decide", { id: id, approve: approve === true }).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, data: data, now: Date.now() }); });
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
      }
      function reload() { load(false); }
      function signOut(id) {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        request("DELETE", "/v1/remote-connection/devices/" + encodeURIComponent(id)).then(function (data) {
          setState(function (prev) { return Object.assign({}, prev, { busy: false, data: data, confirmDevice: null, notice: translate("remote.signedOut") }); });
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message, confirmDevice: null }); }); });
      }
      var data = state.data || {};
      var address = data.address || (typeof location !== "undefined" ? location.origin : "");
      var qr = data.qr || null;
      var requests = Array.isArray(data.pairingRequests) ? data.pairingRequests : [];
      var devices = Array.isArray(data.devices) ? data.devices : [];
      var now = state.now;
      var remaining = qr ? Math.max(0, Math.ceil((qr.expiresAt - now) / 1000)) : 0;
      var expired = !!(qr && (qr.expired || remaining <= 0));
      return h("div", { "data-settings-section": "remote-connection", style: S.page },
        h("h2", { style: S.h2 }, translate("remote.title")),
        h("div", { style: S.description }, translate("remote.description")),
        h(ErrorBanner, { error: state.error }),
        h(NoticeText, { notice: state.notice }),
        state.phase === "loading" && !state.data ? h("div", { role: "status" }, translate("models.loading")) : null,
        state.error ? h("button", { type: "button", style: S.ghost, "data-remote-error-retry": "true", onClick: reload }, translate("remote.retry")) : null,
        h("div", { style: S.card },
          h("div", { style: S.section }, translate("remote.address")),
          h("div", { style: S.inline },
            h("code", { "data-remote-address": address, style: { fontSize: "12px", wordBreak: "break-all" } }, address),
            h("button", {
              type: "button", style: S.ghost, "data-remote-copy": "true",
              onClick: function () { try { navigator.clipboard.writeText(address); setCopied(true); } catch (ignored) {} },
            }, didCopy ? translate("remote.copied") : translate("remote.copy")),
          ),
        ),
        h("div", { style: S.card, "data-remote-qr-card": "true" },
          h("div", { style: S.section }, "QR login"),
          h("div", { style: S.hint }, translate("remote.qrHint")),
          qr && !expired ? h("div", { "data-remote-qr": qr.id, style: { display: "flex", gap: "14px", alignItems: "center", marginTop: "10px", flexWrap: "wrap" } },
            h("svg", { width: "132", height: "132", viewBox: "0 0 21 21", "data-remote-qr-svg": "true", role: "img", "aria-label": "QR login code", style: { background: "#fff", borderRadius: "6px", padding: "4px" } },
              qrPattern(qr.id + qr.url).map(function (on, index) {
                return on ? h("rect", { key: index, x: index % 21, y: Math.floor(index / 21), width: 1, height: 1, fill: "#111" }) : null;
              }),
            ),
            h("div", { style: { flex: 1, minWidth: "180px" } },
              h("div", { "data-remote-qr-countdown": "true", style: S.title }, translate("remote.expiresIn").replace("{seconds}", String(remaining))),
              h("div", { style: Object.assign({}, S.hint, { marginTop: "6px" }) }, translate("remote.qrLink")),
              h("code", { "data-remote-qr-link": "true", style: { fontSize: "11px", wordBreak: "break-all" } }, qr.url),
              h("div", { style: Object.assign({}, S.inline, { marginTop: "8px" }) },
                h("button", { type: "button", style: S.ghost, disabled: state.busy, "data-remote-qr-cancel": "true", onClick: cancelQr }, translate("remote.cancelQr")),
                h("button", { type: "button", style: S.ghost, disabled: state.busy, "data-remote-qr-regenerate": "true", onClick: createQr }, translate("remote.regenerating").replace("…", "")),
              ),
            ),
          ) : null,
          qr && expired ? h("div", { "data-remote-qr-expired": "true", role: "status", style: Object.assign({}, S.error, { marginTop: "8px" }) }, translate("remote.expired")) : null,
          (!qr || expired) ? h("div", { style: { marginTop: "10px" } },
            h("button", { type: "button", style: S.primary, disabled: state.busy, "data-remote-qr-create": "true", onClick: createQr },
              state.busy ? translate("remote.regenerating") : translate("remote.createQr")),
          ) : null,
        ),
        h("div", { style: S.card, "data-remote-pairings": "true" },
          h("div", { style: S.section }, translate("remote.pairingRequests")),
          requests.length === 0 ? h("div", { style: S.hint }, translate("remote.noPairingRequests")) : null,
          requests.map(function (request) {
            return h("div", { key: request.id, "data-pairing-request": request.id, style: S.row },
              h("div", { style: S.grow },
                h("div", { style: S.title }, request.deviceName || "Paired device"),
                h("div", { style: S.hint }, (request.sourceIp || "") + " · " + (request.authority || "")),
              ),
              h("div", { style: S.inline },
                h("button", { type: "button", style: S.primary, disabled: state.busy, "data-pairing-approve": request.id, onClick: function () { decide(request.id, true); } }, translate("remote.approve")),
                h("button", { type: "button", style: S.danger, disabled: state.busy, "data-pairing-deny": request.id, onClick: function () { decide(request.id, false); } }, translate("remote.deny")),
              ),
            );
          }),
          requests.length ? h("div", { style: Object.assign({}, S.hint, { marginTop: "6px" }) }, translate("remote.fullAccessWarning")) : null,
        ),
        h("div", { style: S.card, "data-remote-devices": "true" },
          h("div", { style: Object.assign({}, S.inline, { marginBottom: "6px" }) },
            h("div", { style: Object.assign({}, S.grow, S.section) }, translate("remote.deviceManagement")),
            h("button", { type: "button", style: S.ghost, "data-remote-reload": "true", onClick: reload }, translate("remote.reload")),
          ),
          devices.map(function (device) {
            var statusText = device.status === "online" ? translate("remote.online")
              : device.status === "pairing" ? translate("remote.pairing") : translate("remote.waiting");
            return h("div", { key: device.id, "data-device-id": device.id, "data-device-current": device.current === true ? "true" : "false", style: S.row },
              h("div", { style: S.grow },
                h("div", { style: Object.assign({}, S.title, S.inline) },
                  h("span", null, device.current ? translate("remote.currentDevice") : (device.name || device.id)),
                  device.current ? h("span", { style: S.badge }, translate("remote.currentDevice")) : null,
                ),
                h("div", { style: S.hint }, statusText + " · " + translate("remote.lastSignIn") + ": " + (device.lastSignIn ? new Date(device.lastSignIn).toLocaleString() : "—")),
              ),
              device.current ? null : h("button", {
                type: "button", style: S.danger, disabled: state.busy, "data-device-signout": device.id,
                onClick: function () { setState(function (prev) { return Object.assign({}, prev, { confirmDevice: device.id }); }); },
              }, translate("remote.signOut")),
            );
          }),
        ),
        h(Modal, {
          open: state.confirmDevice !== null,
          name: "remote-device-signout",
          title: translate("remote.signOut"),
          onCancel: function () { setState(function (prev) { return Object.assign({}, prev, { confirmDevice: null }); }); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "8px" } }, translate("remote.signOut")),
          h("div", null, translate("remote.signOutConfirm")),
          h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px", marginTop: "14px" } },
            h("button", { type: "button", style: S.ghost, onClick: function () { setState(function (prev) { return Object.assign({}, prev, { confirmDevice: null }); }); } }, translate("permission.confirm.cancel")),
            h("button", { type: "button", style: S.danger, "data-device-signout-confirm": "true", disabled: state.busy, onClick: function () { signOut(state.confirmDevice); } }, translate("remote.signOut")),
          ),
        ),
      );
    }

    // ------------------------------------------------------------------
    // Desktop-only General row: update channel through the Tauri commands
    // (`update_state` / `save_update_channel_form`). Plain Web never
    // registers it; a `?desktop=1` shell can render it for the e2e check.
    // ------------------------------------------------------------------
    function tauriInvoke(command, args) {
      try {
        if (window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function") {
          return Promise.resolve(window.__TAURI_INTERNALS__.invoke(command, args || {}));
        }
        if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function") {
          return Promise.resolve(window.__TAURI__.core.invoke(command, args || {}));
        }
      } catch (error) {
        return Promise.reject(error);
      }
      return Promise.reject(new Error(translate("desktop.unavailable")));
    }

    function DesktopUpdateChannelRow(props) {
      var initial = React.useState({
        phase: "loading", channel: "stable", unlocked: false, notice: "", error: "",
        busy: false, dialog: null, unlockClicks: 0,
      });
      var state = initial[0];
      var setState = initial[1];
      function normalizeChannel(value) {
        return value === "nightly" ? "nightly" : value === "beta" ? "beta" : "stable";
      }
      function channelLabel(value) {
        return value === "nightly" ? translate("desktop.nightly")
          : value === "beta" ? translate("desktop.development") : translate("desktop.stable");
      }
      function hasTauri() {
        return typeof window.__TAURI_INTERNALS__ !== "undefined" || typeof window.__TAURI__ !== "undefined";
      }
      function invokeChannel(channel) {
        if (!hasTauri()) return request("POST", "/v1/desktop/channel", { channel: channel });
        return tauriInvoke("save_update_channel_form", { channel: channel });
      }
      function invokeUnlock() {
        if (!hasTauri()) return request("POST", "/v1/desktop/unlock-nightly", {});
        return tauriInvoke("unlock_nightly_channel", {});
      }
      React.useEffect(function () {
        var alive = true;
        var load = hasTauri()
          ? tauriInvoke("update_state", {})
          : request("GET", "/v1/desktop/update");
        load.then(function (status) {
          if (!alive) return;
          setState(function (prev) {
            return Object.assign({}, prev, {
              phase: "ready",
              channel: normalizeChannel(status && status.channel),
              unlocked: !!(status && status.unlocked === true),
            });
          });
        }).catch(function (error) {
          if (alive) setState(function (prev) { return Object.assign({}, prev, { phase: "ready", channel: "stable", error: error.message }); });
        });
        return function () { alive = false; };
      }, []);
      function settle(status) {
        setState(function (prev) {
          return Object.assign({}, prev, {
            busy: false, dialog: null, error: "",
            channel: normalizeChannel(status && status.channel ? status.channel : prev.channel),
            unlocked: status && status.unlocked === true ? true : prev.unlocked,
            notice: translate("desktop.channelChanged"),
          });
        });
      }
      function fail(error) {
        setState(function (prev) {
          return Object.assign({}, prev, { busy: false, dialog: null, error: (error && error.message) || translate("desktop.saveFailed") });
        });
      }
      function applyChannel(channel, unlockFirst) {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, dialog: null, error: "", notice: "" }); });
        var minimum = new Promise(function (resolve) { setTimeout(resolve, 350); });
        var operation;
        if (unlockFirst) {
          operation = invokeUnlock().then(function () { return invokeChannel(channel); });
        } else {
          operation = invokeChannel(channel);
        }
        Promise.all([operation, minimum]).then(function (results) { settle(results[0]); }).catch(fail);
      }
      function choose(event) {
        var channel = normalizeChannel(event.target.value);
        if (channel === state.channel || state.busy) return;
        setState(function (prev) { return Object.assign({}, prev, { dialog: { kind: "confirm", channel: channel } }); });
      }
      function titleClick() {
        setState(function (prev) {
          if (prev.busy || prev.unlocked) return prev;
          var count = (prev.unlockClicks || 0) + 1;
          if (count >= 5) {
            return Object.assign({}, prev, { unlockClicks: 0, dialog: { kind: "unlock", channel: "nightly" } });
          }
          return Object.assign({}, prev, { unlockClicks: count });
        });
      }
      var dialog = state.dialog;
      var channels = ["stable", "beta"];
      if (state.unlocked) channels.push("nightly");
      return h("div", { "data-settings-row": "desktop-update-channel", style: S.row },
        h("div", { style: S.grow },
          h("div", {
            "data-desktop-channel-title": "true",
            onClick: titleClick,
            title: state.unlocked ? "" : "…",
            style: Object.assign({}, S.title, { cursor: state.unlocked ? "default" : "pointer", userSelect: "none" }),
          }, translate("desktop.updateChannel")),
          h("div", { style: S.hint }, translate("desktop.updateChannelDescription")),
          state.error ? h("div", { role: "alert", "data-desktop-channel-error": "true", style: S.error }, state.error) : null,
          state.notice ? h("div", { role: "status", "data-desktop-channel-toast": "true", style: S.ok }, state.notice) : null,
        ),
        state.busy ? h("span", {
          "data-desktop-channel-spinner": "true", role: "status", "aria-label": translate("desktop.saving"),
          style: { fontSize: "12px", color: "var(--dsw-alias-label-secondary, #aaa)", whiteSpace: "nowrap" },
        }, "⟳ " + translate("desktop.saving")) : null,
        h("select", {
          "data-setting": "desktop-update-channel", "aria-label": translate("desktop.updateChannel"),
          value: state.channel, disabled: state.busy || state.phase === "loading",
          onChange: choose, style: S.select,
        }, channels.map(function (channel) {
          return h("option", { key: channel, value: channel }, channelLabel(channel));
        })),
        h(Modal, {
          open: dialog !== null,
          name: dialog && dialog.kind === "unlock" ? "desktop-unlock-nightly" : "desktop-update-channel-confirm",
          title: dialog && dialog.kind === "unlock" ? translate("desktop.unlockTitle") : translate("desktop.confirmTitle"),
          onCancel: function () { if (!state.busy) setState(function (prev) { return Object.assign({}, prev, { dialog: null }); }); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "8px" } },
            dialog && dialog.kind === "unlock" ? translate("desktop.unlockTitle") : translate("desktop.confirmTitle")),
          h("div", { style: { color: "var(--dsw-alias-label-secondary, #aaa)", lineHeight: 1.5 } },
            dialog && dialog.kind === "unlock"
              ? translate("desktop.unlockDescription")
              : formatMessage(translate("desktop.confirmDescription"), {
                  from: channelLabel(state.channel),
                  to: channelLabel(dialog ? dialog.channel : state.channel),
                })),
          h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px", marginTop: "14px" } },
            h("button", {
              type: "button", style: S.ghost, disabled: state.busy,
              "data-desktop-channel-cancel": "true",
              onClick: function () { setState(function (prev) { return Object.assign({}, prev, { dialog: null }); }); },
            }, translate("desktop.cancel")),
            h("button", {
              type: "button", style: S.primary, disabled: state.busy,
              "data-desktop-channel-confirm": "true",
              "data-desktop-channel-unlock-confirm": dialog && dialog.kind === "unlock" ? "true" : undefined,
              onClick: function () {
                if (!dialog) return;
                if (dialog.kind === "unlock") applyChannel("nightly", true);
                else applyChannel(dialog.channel, false);
              },
            }, dialog && dialog.kind === "unlock" ? translate("desktop.unlockConfirm") : translate("desktop.confirmSwitch")),
          ),
        ),
      );
    }

    // ------------------------------------------------------------------
    // Built-in plugin settings pages (Plugins page, not settings.section).
    // Order: Subagent, Web search and fetch, Agent loop, Shell.
    // ------------------------------------------------------------------
    var PLUGIN_PAGES = [
      { id: "subagent", order: 1, titleKey: "page.subagent.title", summaryKey: "page.subagent.summary" },
      { id: "web-search", order: 2, titleKey: "page.web.title", summaryKey: "page.web.summary" },
      { id: "agent-loop", order: 3, titleKey: "page.agentLoop.title", summaryKey: "page.agentLoop.summary" },
      { id: "shell", order: 4, titleKey: "page.shell.title", summaryKey: "page.shell.summary" },
    ];

    function servedPluginPages(host) {
      var names = {};
      var view = host && host.view;
      if (view && Array.isArray(view.namespaces)) view.namespaces.forEach(function (row) { names[row.ns] = true; });
      return PLUGIN_PAGES.filter(function (page) {
        if (page.id === "subagent") return names["subagent"] || names["subagent-model-selection-settings"];
        if (page.id === "web-search") return names["web"];
        if (page.id === "agent-loop") return names["agent-loop"];
        if (page.id === "shell") return names["bash-sandbox"] || names["pwsh-sandbox"];
        return false;
      });
    }

    function userHas(row, field) {
      return !!(row && row.user && typeof row.user === "object" && Object.prototype.hasOwnProperty.call(row.user, field));
    }

    function rowNumberText(row, field) {
      if (!row) return "";
      if (userHas(row, field) && row.user[field] != null) return String(row.user[field]);
      return "";
    }

    function NumberSetting(props) {
      // props: label, hint, field, value (draft text), placeholder, onChange, overridden, disabled, setting, min, max
      return h("div", { style: S.row, "data-settings-field": props.field },
        h("div", { style: S.grow },
          h("div", { style: Object.assign({}, S.title, S.inline) },
            h("span", null, props.label),
            props.overridden ? h("span", { style: S.badge, "data-overridden": "true" }, translate("overridden")) : null,
          ),
          h("div", { style: S.hint }, props.hint),
        ),
        h("input", {
          type: "text", inputMode: "numeric", "aria-label": props.label,
          "data-setting": props.setting,
          placeholder: props.placeholder == null ? "" : String(props.placeholder),
          value: props.value, disabled: !!props.disabled,
          onChange: function (event) { props.onChange(event.target.value); },
          style: Object.assign({}, S.input, { width: "150px" }),
        }),
      );
    }

    function PageHeading(props) {
      return h("div", { style: { display: "flex", alignItems: "center", gap: "10px", margin: "14px 0 4px" } },
        h("button", { type: "button", style: Object.assign({}, S.ghost, { height: "28px" }), "data-plugin-page-back": "true", onClick: props.onBack }, translate("plugins.back")),
        h("h3", { style: { fontSize: "16px", margin: 0, fontWeight: 600 } }, props.title),
      );
    }

    function SubagentPage(props) {
      var host = useHostSettings();
      var limits = rowOf(host, "subagent") || {};
      var modelRow = rowOf(host, "subagent-model-selection-settings") || {};
      var initial = React.useState(null);
      var draft = initial[0];
      var setDraft = initial[1];
      var ui = React.useState({ error: "", notice: "", busy: false });
      var status = ui[0];
      var setStatus = ui[1];
      var catalogState = React.useState({ phase: "loading", models: [], error: "", retry: 0 });
      var catalog = catalogState[0];
      var setCatalog = catalogState[1];
      function loadCatalog() {
        setCatalog(function (prev) { return Object.assign({}, prev, { phase: "loading", error: "" }); });
        request("GET", "/v1/config/providers").then(function (data) {
          var rows = [];
          var seen = {};
          var providers = Array.isArray(data && data.providers) ? data.providers : [];
          providers.forEach(function (provider) {
            if (!provider || provider.account && !provider.signed_in) return;
            var models = Array.isArray(provider.models) ? provider.models : [];
            models.forEach(function (model) {
              if (!model || !model.id) return;
              var key = String(provider.id) + "/" + String(model.id);
              if (seen[key]) return;
              seen[key] = true;
              rows.push({ key: key, provider: provider.id, model: model.id, label: model.name && model.name !== model.id ? model.name + " (" + model.id + ")" : model.id });
            });
          });
          setCatalog(function (prev) { return Object.assign({}, prev, { phase: "ready", models: rows, error: "" }); });
        }).catch(function (error) {
          setCatalog(function (prev) { return Object.assign({}, prev, { phase: "error", models: [], error: error.message || String(error) }); });
        });
      }
      React.useEffect(function () { loadCatalog(); }, [catalog.retry]);
      React.useEffect(function () {
        if (draft !== null) return;
        var enabled = modelRow.value && modelRow.value.enabled === true;
        var allowed = modelRow.value && Array.isArray(modelRow.value.allowedModels) ? modelRow.value.allowedModels : [];
        var def = modelRow.value && modelRow.value.defaultModel;
        setDraft({
          maxDepth: rowNumberText(limits, "maxDepth"),
          maxActiveSubagents: rowNumberText(limits, "maxActiveSubagents"),
          enabled: enabled,
          allowedModels: allowed.filter(function (entry) { return entry && entry.provider && entry.model; }).map(function (entry) { return String(entry.provider) + "/" + String(entry.model); }),
          defaultModel: def && def.provider && def.model ? String(def.provider) + "/" + String(def.model) : "",
        });
      }, [limits && limits.revision, modelRow && modelRow.revision]);
      if (draft === null) return h("div", null, h(PageHeading, { title: translate("page.subagent.title"), onBack: props.onBack }), h("div", null, translate("models.loading")));
      function set(key, value) { setDraft(function (prev) { var next = Object.assign({}, prev); next[key] = value; return next; }); }
      function invalidNumber(text, minimum) {
        if (String(text).trim() === "") return false;
        return !/^\d+$/.test(String(text).trim()) || Number(text) < minimum;
      }
      function toggleModel(key, checked) {
        setDraft(function (prev) {
          var list = (prev.allowedModels || []).slice();
          var index = list.indexOf(key);
          if (checked && index < 0) list.push(key);
          if (!checked && index >= 0) list.splice(index, 1);
          var next = Object.assign({}, prev, { allowedModels: list });
          if (!checked && next.defaultModel === key) next.defaultModel = "";
          return next;
        });
      }
      function removeUnavailable(key) {
        setDraft(function (prev) {
          var next = Object.assign({}, prev, { allowedModels: (prev.allowedModels || []).filter(function (entry) { return entry !== key; }) });
          if (next.defaultModel === key) next.defaultModel = "";
          return next;
        });
      }
      function save() {
        if (invalidNumber(draft.maxDepth, 0) || invalidNumber(draft.maxActiveSubagents, 1)) {
          setStatus({ error: translate("plugins.invalidNumber"), notice: "", busy: false }); return;
        }
        var selected = draft.allowedModels || [];
        if (draft.enabled === true && selected.length === 0) {
          setStatus({ error: translate("page.subagent.allowedRequired"), notice: "", busy: false }); return;
        }
        if (draft.defaultModel && selected.indexOf(draft.defaultModel) < 0) {
          setStatus({ error: translate("page.subagent.defaultNotAllowed"), notice: "", busy: false }); return;
        }
        setStatus({ error: "", notice: "", busy: true });
        var limitOps = [];
        if (String(draft.maxDepth).trim() !== "") limitOps.push({ op: "set", path: ["maxDepth"], value: Number(draft.maxDepth) });
        else if (userHas(limits, "maxDepth")) limitOps.push({ op: "unset", path: ["maxDepth"] });
        if (String(draft.maxActiveSubagents).trim() !== "") limitOps.push({ op: "set", path: ["maxActiveSubagents"], value: Number(draft.maxActiveSubagents) });
        else if (userHas(limits, "maxActiveSubagents")) limitOps.push({ op: "unset", path: ["maxActiveSubagents"] });
        var modelOps = [{ op: "set", path: ["enabled"], value: draft.enabled === true }];
        if (selected.length) modelOps.push({ op: "set", path: ["allowedModels"], value: selected.map(function (key) { var cut = key.indexOf("/"); return { provider: key.slice(0, cut), model: key.slice(cut + 1) }; }) });
        else modelOps.push({ op: "unset", path: ["allowedModels"] });
        if (String(draft.defaultModel).trim() !== "") {
          var cut = draft.defaultModel.indexOf("/");
          modelOps.push({ op: "set", path: ["defaultModel"], value: { provider: draft.defaultModel.slice(0, cut), model: draft.defaultModel.slice(cut + 1) } });
        } else if (userHas(modelRow, "defaultModel")) modelOps.push({ op: "unset", path: ["defaultModel"] });
        // Each namespace is saved independently: a conflict/validation failure in
        // one leaves the other outcome visible and does not roll back its save.
        var tasks = [];
        if (limitOps.length) tasks.push(mutateNamespace("subagent", limitOps, limits.revision).then(function () { return { ns: "limits", ok: true }; }, function (error) { return { ns: "limits", error: error }; }));
        if (modelRow && typeof modelRow.revision === "number") tasks.push(mutateNamespace("subagent-model-selection-settings", modelOps, modelRow.revision).then(function () { return { ns: "models", ok: true }; }, function (error) { return { ns: "models", error: error }; }));
        Promise.all(tasks).then(function (outcomes) {
          var failed = outcomes.filter(function (outcome) { return !outcome.ok; });
          var saved = outcomes.length > failed.length;
          if (failed.length) {
            setStatus({ error: failed.map(function (outcome) { return (outcome.ns === "limits" ? translate("page.subagent.limits") : translate("page.subagent.models")) + ": " + outcome.error.message; }).join(" · "), notice: saved ? translate("plugins.saved") : "", busy: false });
          } else {
            setStatus({ error: "", notice: translate("plugins.saved"), busy: false });
          }
        });
      }
      function reset() {
        var limitOps = [];
        ["maxDepth", "maxActiveSubagents"].forEach(function (field) { if (userHas(limits, field)) limitOps.push({ op: "unset", path: [field] }); });
        var modelOps = [];
        ["enabled", "allowedModels", "defaultModel"].forEach(function (field) { if (userHas(modelRow, field)) modelOps.push({ op: "unset", path: [field] }); });
        setStatus({ error: "", notice: "", busy: true });
        var tasks = [];
        if (limitOps.length) tasks.push(mutateNamespace("subagent", limitOps, limits.revision).then(function () { return { ns: "limits", ok: true }; }, function (error) { return { ns: "limits", error: error }; }));
        if (modelOps.length) tasks.push(mutateNamespace("subagent-model-selection-settings", modelOps, modelRow.revision).then(function () { return { ns: "models", ok: true }; }, function (error) { return { ns: "models", error: error }; }));
        Promise.all(tasks).then(function (outcomes) {
          var failed = outcomes.filter(function (outcome) { return !outcome.ok; });
          var saved = outcomes.length > failed.length;
          if (saved) {
            setDraft(function (prev) { return Object.assign({}, prev, { maxDepth: "", maxActiveSubagents: "", enabled: false, allowedModels: [], defaultModel: "" }); });
          }
          setStatus({ error: failed.length ? failed.map(function (outcome) { return outcome.error.message; }).join(" · ") : "", notice: saved || !outcomes.length ? translate("plugins.saved") : "", busy: false });
        });
      }
      var allowedKeys = draft.allowedModels || [];
      var catalogKeys = {};
      (catalog.models || []).forEach(function (option) { catalogKeys[option.key] = true; });
      var unavailable = allowedKeys.filter(function (key) { return catalog.phase === "ready" && !catalogKeys[key]; });
      var defaultOptions = allowedKeys.slice();
      var writable = !host.view || host.view.writable !== false;
      return h("div", { "data-settings-section": "plugin-subagent" },
        h(PageHeading, { title: translate("page.subagent.title"), onBack: props.onBack }),
        h("div", { style: S.description }, translate("page.subagent.summary")),
        h(ErrorBanner, { error: status.error }),
        h(NoticeText, { notice: status.notice }),
        !writable ? h("div", { role: "alert", style: S.error }, translate("plugins.readOnly")) : null,
        h("div", { style: S.card },
          h(NumberSetting, { label: translate("page.subagent.maxDepth"), hint: translate("page.subagent.maxDepthHint"), field: "maxDepth", setting: "maxDepth", value: draft.maxDepth, placeholder: limits.value ? limits.value.maxDepth : "", overridden: userHas(limits, "maxDepth"), disabled: status.busy || !writable, onChange: function (v) { set("maxDepth", v); } }),
          h(NumberSetting, { label: translate("page.subagent.maxActive"), hint: translate("page.subagent.maxActiveHint"), field: "maxActiveSubagents", setting: "maxActiveSubagents", value: draft.maxActiveSubagents, placeholder: limits.value ? limits.value.maxActiveSubagents : "", overridden: userHas(limits, "maxActiveSubagents"), disabled: status.busy || !writable, onChange: function (v) { set("maxActiveSubagents", v); } }),
        ),
        h("div", { style: S.section }, translate("page.subagent.modelEnabled")),
        h("div", { style: Object.assign({}, S.card, { padding: "12px 14px" }) },
          h("div", { style: S.row },
            h("div", { style: S.grow }, h("div", { style: S.title }, translate("page.subagent.modelEnabled"))),
            h(Switch, { checked: draft.enabled === true, disabled: status.busy || !writable, label: translate("page.subagent.modelEnabled"), setting: "subagent-model-enabled", onChange: function (v) { set("enabled", v); } }),
          ),
          h("div", { style: { padding: "10px 0" } },
            h("label", { style: S.label }, translate("page.subagent.allowedModels")),
            catalog.phase === "loading" ? h("div", { role: "status", "data-subagent-catalog": "loading" }, translate("models.loading")) : null,
            catalog.phase === "error" ? h("div", { "data-subagent-catalog": "error" },
              h("div", { role: "alert", style: S.error }, catalog.error),
              h("button", { type: "button", style: S.ghost, "data-subagent-models-retry": "true", onClick: function () { setCatalog(function (prev) { return Object.assign({}, prev, { retry: (prev.retry || 0) + 1 }); }); } }, translate("models.retry")),
            ) : null,
            catalog.phase === "ready" ? h("div", { "data-subagent-models": "ready", style: { display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(220px, 1fr))", gap: "4px", marginTop: "6px" } },
              (catalog.models || []).length === 0 ? h("div", { style: S.hint }, translate("page.subagent.noModels")) : null,
              (catalog.models || []).map(function (option) {
                return h("label", { key: option.key, "data-subagent-models-option-row": option.key, style: { display: "flex", alignItems: "center", gap: "6px", fontSize: "12px" } },
                  h("input", {
                    type: "checkbox", "data-subagent-model-option": option.key,
                    checked: allowedKeys.indexOf(option.key) >= 0,
                    disabled: status.busy || !writable,
                    onChange: function (event) { toggleModel(option.key, event.target.checked); },
                  }),
                  h("code", null, option.key),
                  option.label !== option.model ? h("span", { style: { color: "var(--dsw-alias-label-secondary, #aaa)" } }, option.label) : null,
                );
              }),
            ) : null,
            unavailable.length ? h("div", { "data-subagent-unavailable-models": "true", style: { marginTop: "8px" } },
              h("div", { style: S.label }, translate("page.subagent.unavailable")),
              unavailable.map(function (key) {
                return h("div", { key: key, "data-subagent-unavailable-model": key, style: S.inline },
                  h("code", null, key),
                  h("button", { type: "button", style: S.ghost, disabled: status.busy || !writable, onClick: function () { removeUnavailable(key); } }, translate("models.remove")),
                );
              }),
            ) : null,
          ),
          h("div", { style: { padding: "0 0 10px" } },
            h("label", { style: S.label }, translate("page.subagent.defaultModel")),
            h("select", {
              "aria-label": translate("page.subagent.defaultModel"), "data-setting": "subagent-default-model",
              value: draft.defaultModel, disabled: status.busy || !writable,
              onChange: function (event) { set("defaultModel", event.target.value); }, style: S.select,
            },
              h("option", { value: "" }, translate("page.subagent.sameAsParent")),
              defaultOptions.map(function (key) { return h("option", { key: key, value: key }, key + (catalog.phase === "ready" && !catalogKeys[key] ? " — " + translate("page.subagent.unavailable") : "")); }),
              draft.defaultModel && defaultOptions.indexOf(draft.defaultModel) < 0
                ? h("option", { value: draft.defaultModel }, draft.defaultModel + " — " + translate("page.subagent.unavailable")) : null,
            ),
          ),
        ),
        h("div", { style: S.inline },
          h("button", { type: "button", style: S.primary, disabled: status.busy || !writable, "data-plugin-page-save": "subagent", onClick: save }, status.busy ? translate("plugins.saving") : translate("plugins.save")),
          h("button", { type: "button", style: S.ghost, disabled: status.busy || !writable, "data-plugin-page-reset": "subagent", onClick: reset }, translate("plugins.reset")),
        ),
      );
    }

    function WebSearchPage(props) {
      var host = useHostSettings();
      var web = rowOf(host, "web") || {};
      var api = rowOf(host, "web-deepseek-api") || {};
      var legacy = rowOf(host, "web-search-deepseek") || {};
      var initial = React.useState(null);
      var draft = initial[0];
      var setDraft = initial[1];
      var ui = React.useState({ error: "", notice: "", busy: false });
      var status = ui[0];
      var setStatus = ui[1];
      var creds = React.useState({ configured: false, masked: "" });
      var credential = creds[0];
      var setCredential = creds[1];
      var keyRef = (legacy.value && legacy.value.apiKeyEnv) || "DEEPSEEK_API_KEY";
      React.useEffect(function () {
        if (draft !== null) return;
        var webValue = web.value || {};
        var apiValue = api.value || {};
        var legacyValue = legacy.value || {};
        setDraft({
          searchProvider: webValue.searchProvider || "",
          fetchProvider: webValue.fetchProvider || "",
          count: apiValue.count == null ? "10" : String(apiValue.count),
          searchBilling: apiValue.searchBilling || "auto",
          fetchBilling: apiValue.fetchBilling || "auto",
          messagesBaseURL: legacyValue.baseURL || "",
          maxUses: legacyValue.maxUses == null ? "5" : String(legacyValue.maxUses),
          legacyKey: "",
        });
      }, [web && web.revision, api && api.revision, legacy && legacy.revision]);
      React.useEffect(function () {
        request("POST", "/v1/credentials/describe", { references: [keyRef] }).then(function (data) {
          var entry = data && data.credentials ? data.credentials[keyRef] : null;
          if (entry) setCredential({ configured: entry.configured === true, masked: entry.masked || "" });
        }).catch(function () {});
      }, [keyRef]);
      if (draft === null) return h("div", null, h(PageHeading, { title: translate("page.web.title"), onBack: props.onBack }), h("div", null, translate("models.loading")));
      function set(key, value) { setDraft(function (prev) { var next = Object.assign({}, prev); next[key] = value; return next; }); }
      function save() {
        var count = Number(String(draft.count).trim());
        var maxUses = Number(String(draft.maxUses).trim());
        if (!/^\d+$/.test(String(draft.count).trim()) || count < 1 || count > 50
          || !/^\d+$/.test(String(draft.maxUses).trim()) || maxUses < 1) {
          setStatus({ error: translate("plugins.invalidNumber"), notice: "", busy: false }); return;
        }
        if (String(draft.messagesBaseURL).trim() && !/^https?:\/\//.test(String(draft.messagesBaseURL).trim())) {
          setStatus({ error: translate("models.urlRequired"), notice: "", busy: false }); return;
        }
        setStatus({ error: "", notice: "", busy: true });
        var webOps = [];
        if (draft.searchProvider) webOps.push({ op: "set", path: ["searchProvider"], value: draft.searchProvider });
        else if (userHas(web, "searchProvider")) webOps.push({ op: "unset", path: ["searchProvider"] });
        if (draft.fetchProvider) webOps.push({ op: "set", path: ["fetchProvider"], value: draft.fetchProvider });
        else if (userHas(web, "fetchProvider")) webOps.push({ op: "unset", path: ["fetchProvider"] });
        var apiOps = [
          { op: "set", path: ["count"], value: count },
          { op: "set", path: ["searchBilling"], value: draft.searchBilling },
          { op: "set", path: ["fetchBilling"], value: draft.fetchBilling },
        ];
        var legacyOps = [
          { op: "set", path: ["baseURL"], value: String(draft.messagesBaseURL).trim() },
          { op: "set", path: ["maxUses"], value: maxUses },
        ];
        var chain = Promise.resolve();
        if (webOps.length) chain = chain.then(function () {
          return mutateNamespace("web", webOps, web.revision).then(function (view) {
            var updated = rowOf(Object.assign({}, env.hostSettings.state(), { view: null }), "web");
            void updated;
          });
        });
        chain = chain.then(function () { return mutateNamespace("web-deepseek-api", apiOps, api.revision); });
        chain = chain.then(function () { return mutateNamespace("web-search-deepseek", legacyOps, legacy.revision); });
        if (String(draft.legacyKey).trim() !== "") {
          chain = chain.then(function () { return request("PUT", "/v1/credentials/" + encodeURIComponent(keyRef), { value: draft.legacyKey }); });
        }
        chain.then(function () {
          setDraft(function (prev) { return Object.assign({}, prev, { legacyKey: "" }); });
          if (String(draft.legacyKey).trim() !== "") setCredential({ configured: true, masked: "••••••••" });
          setStatus({ error: "", notice: translate("plugins.saved"), busy: false });
        }).catch(function (error) { setStatus({ error: error.message, notice: "", busy: false }); });
      }
      function reset() {
        var webOps = [], apiOps = [], legacyOps = [];
        ["searchProvider", "fetchProvider"].forEach(function (field) { if (userHas(web, field)) webOps.push({ op: "unset", path: [field] }); });
        ["count", "searchBilling", "fetchBilling"].forEach(function (field) { if (userHas(api, field)) apiOps.push({ op: "unset", path: [field] }); });
        ["baseURL", "maxUses"].forEach(function (field) { if (userHas(legacy, field)) legacyOps.push({ op: "unset", path: [field] }); });
        if (!webOps.length && !apiOps.length && !legacyOps.length) { setStatus({ error: "", notice: translate("plugins.saved"), busy: false }); return; }
        setStatus({ error: "", notice: "", busy: true });
        var chain = Promise.resolve();
        if (webOps.length) chain = chain.then(function () { return mutateNamespace("web", webOps, web.revision); });
        if (apiOps.length) chain = chain.then(function () { return mutateNamespace("web-deepseek-api", apiOps, api.revision); });
        if (legacyOps.length) chain = chain.then(function () { return mutateNamespace("web-search-deepseek", legacyOps, legacy.revision); });
        chain.then(function () {
          setDraft(null);
          setStatus({ error: "", notice: translate("plugins.saved"), busy: false });
        }).catch(function (error) { setStatus({ error: error.message, notice: "", busy: false }); });
      }
      var writable = !host.view || host.view.writable !== false;
      var disabled = status.busy || !writable;
      var searchOptions = [["", translate("page.web.auto")], ["deepseek-search-api", "DeepSeek Search API"], ["deepseek-official", "DeepSeek server-side search"]];
      if (draft.searchProvider && !searchOptions.some(function (pair) { return pair[0] === draft.searchProvider; })) searchOptions.push([draft.searchProvider, draft.searchProvider + " " + translate("page.web.notLoaded")]);
      var fetchOptions = [["", translate("page.web.auto")], ["http", "Direct fetch"], ["deepseek-fetch-api", "DeepSeek Fetch API"]];
      if (draft.fetchProvider && !fetchOptions.some(function (pair) { return pair[0] === draft.fetchProvider; })) fetchOptions.push([draft.fetchProvider, draft.fetchProvider + " " + translate("page.web.notLoaded")]);
      function menu(field, label, options) {
        return h("div", { style: { padding: "10px 0" } },
          h("label", { style: S.label, htmlFor: "plugin-web-" + field }, label),
          h("select", {
            id: "plugin-web-" + field, "data-setting": field, "aria-label": label, value: draft[field], disabled: disabled,
            onChange: function (event) { set(field, event.target.value); }, style: Object.assign({}, S.select, { minWidth: "240px" }),
          }, options.map(function (pair) { return h("option", { key: pair[0] || "auto", value: pair[0] }, pair[1]); })),
        );
      }
      return h("div", { "data-settings-section": "plugin-web-search" },
        h(PageHeading, { title: translate("page.web.title"), onBack: props.onBack }),
        h("div", { style: S.description }, translate("page.web.summary")),
        h(ErrorBanner, { error: status.error }),
        h(NoticeText, { notice: status.notice }),
        !writable ? h("div", { role: "alert", style: S.error }, translate("plugins.readOnly")) : null,
        h("div", { style: S.card },
          h("div", { style: S.section }, translate("page.web.searchProvider")),
          menu("searchProvider", translate("page.web.searchProvider"), searchOptions),
          h("div", { style: S.hint }, "Which provider answers web searches."),
          h("div", { style: S.section }, translate("page.web.fetchProvider")),
          menu("fetchProvider", translate("page.web.fetchProvider"), fetchOptions),
          h("div", { style: S.hint }, "Which provider fetches page contents."),
        ),
        h("div", { style: S.card },
          h(NumberSetting, { label: translate("page.web.results"), hint: "1–50 results per search (default 10).", field: "count", setting: "web-count", value: draft.count, placeholder: "10", overridden: userHas(api, "count"), disabled: disabled, onChange: function (v) { set("count", v); } }),
          h(NumberSetting, { label: translate("page.web.maxSearches"), hint: "Maximum search tool calls per request.", field: "maxUses", setting: "web-max-uses", value: draft.maxUses, placeholder: "5", overridden: userHas(legacy, "maxUses"), disabled: disabled, onChange: function (v) { set("maxUses", v); } }),
        ),
        h("div", { style: S.card },
          h("div", { style: S.section }, translate("page.web.billing")),
          h("div", { style: { padding: "6px 0" } },
            h("label", { style: S.label }, "Search billing"),
            h("select", { "data-setting": "searchBilling", "aria-label": "Search billing", value: draft.searchBilling, disabled: disabled, onChange: function (event) { set("searchBilling", event.target.value); }, style: S.select },
              h("option", { value: "auto" }, translate("page.web.billingAuto")),
              h("option", { value: "account" }, translate("page.web.billingAccount")),
              h("option", { value: "api-key" }, translate("page.web.billingKey")),
            ),
          ),
          h("div", { style: { padding: "6px 0" } },
            h("label", { style: S.label }, "Fetch billing"),
            h("select", { "data-setting": "fetchBilling", "aria-label": "Fetch billing", value: draft.fetchBilling, disabled: disabled, onChange: function (event) { set("fetchBilling", event.target.value); }, style: S.select },
              h("option", { value: "auto" }, translate("page.web.billingAuto")),
              h("option", { value: "account" }, translate("page.web.billingAccount")),
              h("option", { value: "api-key" }, translate("page.web.billingKey")),
            ),
          ),
        ),
        h("div", { style: S.card },
          h("div", { style: S.section }, translate("page.web.legacyKey") + " (" + keyRef + ")"),
          h("div", { style: Object.assign({}, S.hint, { marginBottom: "6px" }) }, credential.configured ? translate("page.web.legacyConfigured") + (credential.masked ? " · " + credential.masked : "") : translate("page.web.legacyMissing")),
          h("input", {
            type: "password", autoComplete: "new-password", "aria-label": translate("page.web.legacyKey"), "data-setting": "legacy-search-key",
            placeholder: credential.configured ? translate("models.replaceKey") : translate("models.apiKey"),
            value: draft.legacyKey, disabled: disabled, onChange: function (event) { set("legacyKey", event.target.value); },
            style: Object.assign({}, S.input, { width: "100%", marginBottom: "8px" }),
          }),
          h("label", { style: S.label }, translate("page.web.legacyBase")),
          h("input", {
            "aria-label": translate("page.web.legacyBase"), "data-setting": "legacy-search-base",
            placeholder: "https://api.deepseek.com", value: draft.messagesBaseURL, disabled: disabled,
            onChange: function (event) { set("messagesBaseURL", event.target.value); }, style: Object.assign({}, S.input, { width: "100%" }),
          }),
        ),
        h("div", { style: S.inline },
          h("button", { type: "button", style: S.primary, disabled: disabled, "data-plugin-page-save": "web-search", onClick: save }, status.busy ? translate("plugins.saving") : translate("plugins.save")),
          h("button", { type: "button", style: S.ghost, disabled: disabled, "data-plugin-page-reset": "web-search", onClick: reset }, translate("plugins.reset")),
        ),
      );
    }

    function SingleNumberPage(factory) {
      return function SingleNumberPageComponent(props) {
        var host = useHostSettings();
        var ns = factory.namespace();
        var field = factory.field;
        var row = rowOf(host, ns) || {};
        var initial = React.useState({ value: "", error: "", notice: "", busy: false });
        var state = initial[0];
        var setState = initial[1];
        function loadDraft() {
          setState(function (prev) { return Object.assign({}, prev, { value: rowNumberText(row, field), error: "", notice: "" }); });
        }
        React.useEffect(function () { loadDraft(); }, [row && row.revision, ns]);
        var writable = !host.view || host.view.writable !== false;
        function save() {
          var text = String(state.value).trim();
          if (text !== "") {
            if (!/^\d+$/.test(text) || Number(text) < factory.minimum || Number(text) > factory.maximum) {
              setState(function (prev) { return Object.assign({}, prev, { error: translate("plugins.invalidNumber") }); }); return;
            }
          }
          setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
          var op = text === ""
            ? { op: "unset", path: [field] }
            : { op: "set", path: [field], value: Number(text) };
          mutateNamespace(ns, [op], row.revision).then(function () {
            setState(function (prev) { return Object.assign({}, prev, { busy: false, notice: translate("plugins.saved") }); });
          }).catch(function (error) {
            setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); });
          });
        }
        function reset() {
          setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
          var ops = userHas(row, field) ? [{ op: "unset", path: [field] }] : [];
          var chain = ops.length ? mutateNamespace(ns, ops, row.revision) : Promise.resolve();
          chain.then(function () {
            setState(function (prev) { return Object.assign({}, prev, { busy: false, value: "", notice: translate("plugins.saved") }); });
          }).catch(function (error) {
            setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); });
          });
        }
        var placeholder = row.value ? row.value[field] : "";
        return h("div", { "data-settings-section": "plugin-" + factory.id },
          h(PageHeading, { title: translate(factory.titleKey), onBack: props.onBack }),
          h("div", { style: S.description }, translate(factory.summaryKey)),
          h(ErrorBanner, { error: state.error }),
          h(NoticeText, { notice: state.notice }),
          !writable ? h("div", { role: "alert", style: S.error }, translate("plugins.readOnly")) : null,
          h("div", { style: S.card },
            h(NumberSetting, {
              label: translate(factory.labelKey), hint: translate(factory.hintKey),
              field: field, setting: factory.setting,
              value: state.value, placeholder: placeholder, overridden: userHas(row, field),
              disabled: state.busy || !writable,
              onChange: function (value) { setState(function (prev) { return Object.assign({}, prev, { value: value }); }); },
            }),
          ),
          h("div", { style: S.inline },
            h("button", { type: "button", style: S.primary, disabled: state.busy || !writable, "data-plugin-page-save": factory.id, onClick: save }, state.busy ? translate("plugins.saving") : translate("plugins.save")),
            h("button", { type: "button", style: S.ghost, disabled: state.busy || !writable, "data-plugin-page-reset": factory.id, onClick: reset }, translate("plugins.reset")),
          ),
        );
      };
    }

    var AgentLoopPage = SingleNumberPage({
      id: "agent-loop", namespace: function () { return "agent-loop"; },
      field: "maxParallelToolCalls", minimum: 1, maximum: 64,
      titleKey: "page.agentLoop.title", summaryKey: "page.agentLoop.summary",
      labelKey: "page.agentLoop.maxParallel", hintKey: "page.agentLoop.maxParallelHint", setting: "maxParallelToolCalls",
    });
    var ShellPage = SingleNumberPage({
      id: "shell", namespace: function () {
        var platform = String((navigator && navigator.platform) || "").toLowerCase();
        return platform.indexOf("win") >= 0 ? "pwsh-sandbox" : "bash-sandbox";
      },
      field: "timeoutMs", minimum: 1, maximum: 2147483647,
      titleKey: "page.shell.title", summaryKey: "page.shell.summary",
      labelKey: "page.shell.timeout", hintKey: "page.shell.timeoutHint", setting: "timeoutMs",
    });

    function ShellOutputCapField() { return null; }

    // Shell has two fields; compose the single-field page with an additional
    // output-cap field by wrapping it in a tiny dedicated component.
    function ShellPageWithCap(props) {
      var host = useHostSettings();
      var platform = String((navigator && navigator.platform) || "").toLowerCase();
      var ns = platform.indexOf("win") >= 0 ? "pwsh-sandbox" : "bash-sandbox";
      var row = rowOf(host, ns) || {};
      var initial = React.useState({ timeoutMs: "", maxOutputBytes: "", error: "", notice: "", busy: false });
      var state = initial[0];
      var setState = initial[1];
      React.useEffect(function () {
        setState(function (prev) {
          return Object.assign({}, prev, {
            timeoutMs: rowNumberText(row, "timeoutMs"), maxOutputBytes: rowNumberText(row, "maxOutputBytes"),
            error: "", notice: "",
          });
        });
      }, [row && row.revision, ns]);
      var writable = !host.view || host.view.writable !== false;
      function set(key, value) { setState(function (prev) { var next = Object.assign({}, prev); next[key] = value; return next; }); }
      function save() {
        var ops = [];
        var fields = [["timeoutMs", 1], ["maxOutputBytes", 1]];
        for (var i = 0; i < fields.length; i += 1) {
          var field = fields[i][0];
          var text = String(state[field]).trim();
          if (text !== "") {
            if (!/^\d+$/.test(text) || Number(text) < fields[i][1] || Number(text) > 2147483647) {
              setState(function (prev) { return Object.assign({}, prev, { error: translate("plugins.invalidNumber") }); }); return;
            }
            ops.push({ op: "set", path: [field], value: Number(text) });
          } else if (userHas(row, field)) ops.push({ op: "unset", path: [field] });
        }
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        var chain = ops.length ? mutateNamespace(ns, ops, row.revision) : Promise.resolve();
        chain.then(function () { setState(function (prev) { return Object.assign({}, prev, { busy: false, notice: translate("plugins.saved") }); }); })
          .catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
      }
      function reset() {
        var ops = [];
        ["timeoutMs", "maxOutputBytes"].forEach(function (field) { if (userHas(row, field)) ops.push({ op: "unset", path: [field] }); });
        setState(function (prev) { return Object.assign({}, prev, { busy: true, error: "", notice: "" }); });
        var chain = ops.length ? mutateNamespace(ns, ops, row.revision) : Promise.resolve();
        chain.then(function () { setState(function (prev) { return Object.assign({}, prev, { busy: false, timeoutMs: "", maxOutputBytes: "", notice: translate("plugins.saved") }); }); })
          .catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, error: error.message }); }); });
      }
      var disabled = state.busy || !writable;
      return h("div", { "data-settings-section": "plugin-shell" },
        h(PageHeading, { title: translate("page.shell.title"), onBack: props.onBack }),
        h("div", { style: S.description }, translate("page.shell.summary")),
        h(ErrorBanner, { error: state.error }),
        h(NoticeText, { notice: state.notice }),
        !writable ? h("div", { role: "alert", style: S.error }, translate("plugins.readOnly")) : null,
        h("div", { style: S.card },
          h(NumberSetting, { label: translate("page.shell.timeout"), hint: translate("page.shell.timeoutHint"), field: "timeoutMs", setting: "timeoutMs", value: state.timeoutMs, placeholder: row.value ? row.value.timeoutMs : "", overridden: userHas(row, "timeoutMs"), disabled: disabled, onChange: function (v) { set("timeoutMs", v); } }),
          h(NumberSetting, { label: translate("page.shell.outputCap"), hint: translate("page.shell.outputCapHint"), field: "maxOutputBytes", setting: "maxOutputBytes", value: state.maxOutputBytes, placeholder: row.value ? row.value.maxOutputBytes : "", overridden: userHas(row, "maxOutputBytes"), disabled: disabled, onChange: function (v) { set("maxOutputBytes", v); } }),
        ),
        h("div", { style: S.inline },
          h("button", { type: "button", style: S.primary, disabled: disabled, "data-plugin-page-save": "shell", onClick: save }, state.busy ? translate("plugins.saving") : translate("plugins.save")),
          h("button", { type: "button", style: S.ghost, disabled: disabled, "data-plugin-page-reset": "shell", onClick: reset }, translate("plugins.reset")),
        ),
      );
    }

    function PluginSettingsPage(props) {
      var host = useHostSettings();
      var pages = servedPluginPages(host);
      func: {
        if (props.pageId === "subagent") return h(SubagentPage, { onBack: props.onBack });
        if (props.pageId === "web-search") return h(WebSearchPage, { onBack: props.onBack });
        if (props.pageId === "agent-loop") return h(AgentLoopPage, { onBack: props.onBack });
        if (props.pageId === "shell") return h(ShellPageWithCap, { onBack: props.onBack });
      }
      return h("div", null,
        h(PageHeading, { title: translate("plugins.builtin"), onBack: props.onBack }),
        pages.length ? null : h("div", null, "No built-in plugin settings are served by this Host."),
      );
    }

    function ImportSessionsRow() {
      var host = useHostSettings();
      var namespaces = [];
      try { namespaces = (host && host.view && host.view.namespaces) || []; } catch (ignored) {}
      var served = namespaces.some(function (row) { return row && row.ns === "deepseek-chat-import"; });
      var initial = React.useState({
        open: false, source: "zip", file: null, fileName: "", fileSize: 0,
        workspaces: [], workspace: "", phase: "idle", error: "", result: null, busy: false,
      });
      var state = initial[0];
      var setState = initial[1];
      if (!served) return null;
      function open() {
        setState(function (prev) { return Object.assign({}, prev, { open: true, source: "zip", error: "", result: null, phase: "idle", file: null, fileName: "", fileSize: 0 }); });
        request("GET", "/v1/workspaces").then(function (data) {
          var rows = Array.isArray(data && data.workspaces) ? data.workspaces : [];
          if (rows.length) return rows;
          // A fresh home has no saved workspaces yet; the server's current
          // workspace is still a real import target.
          return request("GET", "/v1/health").then(function (health) {
            var current = health && (health.workspace || health.workspaceRoot || (health.host && health.host.workspace));
            return current ? [{ path: current, title: current }] : [];
          }).catch(function () { return []; });
        }).then(function (rows) {
          setState(function (prev) {
            var chosen = prev.workspace && rows.some(function (row) { return row.path === prev.workspace; }) ? prev.workspace : (rows[0] ? rows[0].path : "");
            return Object.assign({}, prev, { workspaces: rows, workspace: chosen, error: rows.length ? "" : translate("import.noWorkspaces") });
          });
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { error: error.message }); }); });
      }
      function close() { setState(function (prev) { return Object.assign({}, prev, { open: false, busy: false }); }); }
      function onFile(event) {
        var file = event.target.files && event.target.files[0];
        if (!file) return;
        setState(function (prev) { return Object.assign({}, prev, { file: file, fileName: file.name, fileSize: file.size, error: "", result: null, phase: "idle" }); });
      }
      function importZip() {
        if (!state.file) { setState(function (prev) { return Object.assign({}, prev, { error: translate("import.fileRequired") }); }); return; }
        if (!state.workspace) { setState(function (prev) { return Object.assign({}, prev, { error: translate("import.noWorkspaces") }); }); return; }
        setState(function (prev) { return Object.assign({}, prev, { busy: true, phase: "reading", error: "", result: null }); });
        var reader = new FileReader();
        reader.onerror = function () { setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "error", error: "could not read the ZIP file" }); }); };
        reader.onload = function () {
          var text = String(reader.result || "");
          var archive = text.indexOf(",") >= 0 ? text.slice(text.indexOf(",") + 1) : text;
          setState(function (prev) { return Object.assign({}, prev, { phase: "importing" }); });
          request("POST", "/v1/deepseek-chat-import/upload", { workspace: state.workspace, archive: archive, name: state.fileName })
            .then(function (data) {
              if (data && data.ok) {
                var result = data.result || {};
                setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "done", result: result, error: "" }); });
              } else {
                var message = data && data.error && data.error.message ? data.error.message : "import failed";
                setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "error", error: message }); });
              }
            })
            .catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "error", error: error.message }); }); });
        };
        reader.readAsDataURL(state.file);
      }
      function importAccount() {
        setState(function (prev) { return Object.assign({}, prev, { busy: true, phase: "importing", error: "", result: null }); });
        request("POST", "/v1/deepseek-chat-import/account", {}).then(function (data) {
          if (data && data.ok) {
            var result = data.result || {};
            setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "done", result: result }); });
          } else {
            setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "error", error: data && data.error ? data.error.message : "import failed" }); });
          }
        }).catch(function (error) { setState(function (prev) { return Object.assign({}, prev, { busy: false, phase: "error", error: error.message }); }); });
      }
      return h("div", { "data-settings-row": "deepseek-chat-import", style: S.row },
        h("div", { style: S.grow },
          h("div", { style: S.title }, translate("import.title")),
          h("div", { style: S.hint }, translate("import.description")),
        ),
        h("button", { type: "button", style: S.ghost, "data-import-open": "true", onClick: open }, translate("import.open")),
        h(Modal, {
          open: state.open, name: "deepseek-chat-import", title: translate("import.dialogTitle"), onCancel: function () { if (!state.busy) close(); },
        },
          h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "10px" } }, translate("import.dialogTitle")),
          h("div", { role: "tablist", style: { display: "flex", gap: "4px", marginBottom: "10px", borderBottom: "1px solid var(--dsw-alias-border-l1, rgba(255,255,255,.1))" } },
            h("button", { type: "button", role: "tab", "data-import-source": "account", "aria-selected": state.source === "account" ? "true" : "false", disabled: state.busy, onClick: function () { setState(function (prev) { return Object.assign({}, prev, { source: "account", error: "", result: null, phase: "idle" }); }); }, style: { padding: "6px 10px", background: "transparent", border: "none", borderBottom: state.source === "account" ? "2px solid #4176e6" : "2px solid transparent", color: "inherit", cursor: "pointer" } }, translate("import.fromAccount")),
            h("button", { type: "button", role: "tab", "data-import-source": "zip", "aria-selected": state.source === "zip" ? "true" : "false", disabled: state.busy, onClick: function () { setState(function (prev) { return Object.assign({}, prev, { source: "zip", error: "", result: null, phase: "idle" }); }); }, style: { padding: "6px 10px", background: "transparent", border: "none", borderBottom: state.source === "zip" ? "2px solid #4176e6" : "2px solid transparent", color: "inherit", cursor: "pointer" } }, translate("import.uploadZip")),
          ),
          state.source === "account" ? h("div", { "data-import-account-panel": "true" },
            h("div", { style: S.hint }, translate("import.accountUnavailable")),
            h("button", { type: "button", style: Object.assign({}, S.primary, { marginTop: "8px" }), disabled: state.busy, "data-import-account-submit": "true", onClick: importAccount }, translate("import.accountImport")),
          ) : h("div", { "data-import-zip-panel": "true" },
            h("label", { style: S.label }, translate("import.chooseFile")),
            h("input", { type: "file", accept: ".zip,application/zip", "data-import-file": "true", disabled: state.busy, onChange: onFile, style: { display: "block", marginBottom: "6px" } }),
            state.fileName ? h("div", { "data-import-file-card": "true", style: S.hint }, state.fileName + " · " + Math.max(1, Math.round(state.fileSize / 1024)) + " KB") : null,
          ),
          h("div", { style: { marginTop: "10px" } },
            h("label", { style: S.label }, translate("import.into")),
            h("select", { "data-import-workspace": "true", "aria-label": translate("import.workspace"), disabled: state.busy, value: state.workspace, onChange: function (event) { setState(function (prev) { return Object.assign({}, prev, { workspace: event.target.value }); }); }, style: Object.assign({}, S.select, { maxWidth: "100%" }) },
              (state.workspaces || []).map(function (row) { return h("option", { key: row.path, value: row.path }, row.title || row.path); }),
            ),
          ),
          h("div", { style: Object.assign({}, S.hint, { marginTop: "8px" }) }, translate("import.note")),
          state.busy || state.phase === "importing" || state.phase === "reading" ? h("div", { role: "status", "data-import-progress": state.phase, style: { marginTop: "10px" } },
            h("div", null, state.phase === "reading" ? translate("import.reading") : translate("import.importing")),
            h("div", { style: { height: "4px", marginTop: "6px", background: "var(--dsw-alias-bg-layer-2, rgba(255,255,255,.1))", borderRadius: "2px", overflow: "hidden" } },
              h("div", { style: { height: "100%", width: "45%", background: "#4176e6" } })),
          ) : null,
          state.phase === "done" && state.result ? h("div", { role: "status", "data-import-result": "true", style: Object.assign({}, S.ok, { marginTop: "10px" }) },
            formatMessage(translate("import.done"), { count: String(state.result.imported == null ? 0 : state.result.imported) }) + (state.result.skipped ? " (" + state.result.skipped + " skipped)" : "")) : null,
          state.error ? h("div", { role: "alert", "data-import-error": "true", style: Object.assign({}, S.error, { marginTop: "10px" }) }, state.error) : null,
          h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px", marginTop: "14px" } },
            h("button", { type: "button", style: S.ghost, "data-import-cancel": "true", onClick: close }, state.phase === "done" ? translate("import.close") : translate("import.cancel")),
            state.source === "zip" ? h("button", { type: "button", style: S.primary, disabled: state.busy, "data-import-submit": "true", onClick: importZip }, state.busy ? translate("import.importing") : translate("import.submit")) : null,
          ),
        ),
      );
    }

    // ------------------------------------------------------------------
    // Install into the official slot ledger.
    // ------------------------------------------------------------------
    function install(ctx) {
      var registered = env.registerLocale("dshr-settings", MESSAGES);
      ctx.inject(["slots", "locale"], function (scope) {
        function section(id, order, labelKey, Component) {
          scope.slots.inject("settings.section", function () {
            return scope.slots.register({
              name: "settings.section", id: id, order: order,
              label: function () { return translate(labelKey); },
              locale: "dshr-settings",
            }, Component);
          });
        }
        function row(slot, id, order, labelKey, Component) {
          scope.slots.inject(slot, function () {
            return scope.slots.register({
              name: slot, id: id, order: order,
              label: function () { return translate(labelKey); },
              locale: "dshr-settings",
            }, Component);
          });
        }
        // No real DeepSeek account credential/service is composed by this
        // Host, so the official conditional `settings.section account` is not
        // registered (it stays hidden while loading and after sign-out). The
        // custom local-credential page was removed for the same reason.
        section("models", 10, "models.nav", ModelsSection);
        section("agent-presets", 20, "agentPresets.nav", AgentPresetsSection);
        var desktop = !!(env.isDesktop && env.isDesktop());
        if (!desktop) {
          // Remote connection is Web-only; the Desktop window never registers
          // it. Desktop instead contributes its Update channel row.
          section("remote-connection", 25, "remote.nav", RemoteConnectionSection);
        } else {
          row("settings.general.group.updates.item", "desktop-update-channel", 100, "desktop.updateChannel", DesktopUpdateChannelRow);
        }
        row("settings.general.item", "language", 0, "language.title", LanguageRow);
        row("settings.general.group.display.item", "permission", 0, "permission.title", PermissionRow);
        row("settings.general.group.display.item", "action-cards", 13, "action-cards.title",
          makeToggleRow({ ns: "action-cards", field: "enabled", rowId: "action-cards", titleKey: "action-cards.title", descriptionKey: "action-cards.description", setting: "action-cards" }));
        row("settings.general.group.display.item", "new-file-preview", 35, "new-file-preview.title",
          makeToggleRow({ ns: "ui-sidebar-documentpreview", field: "newFilePreview", rowId: "new-file-preview", titleKey: "new-file-preview.title", descriptionKey: "new-file-preview.description", setting: "new-file-preview" }));
        row("settings.general.group.data.item", "session-log-deepseek", 90, "session-log.title",
          makeToggleRow({ ns: "session-log-deepseek", field: "enabled", rowId: "session-log-deepseek", titleKey: "session-log.title", descriptionKey: "session-log.description", setting: "session-log-deepseek" }));
        row("settings.general.group.data.item", "deepseek-chat-import", 92, "import.title", ImportSessionsRow);
      });
      void registered;
    }

    return {
      install: install, translate: translate, request: request,
      PluginSettingsPage: PluginSettingsPage, servedPluginPages: servedPluginPages,
    };
  };
})();

/* Dark Harness right-side file sidebar (parity with DSH 0.3.0-rc.4).
 *
 * A native React implementation of the reference right-sidebar surfaces:
 *   ctx.sidebarRight   – tab controller (open/close/focus/presentation)
 *   ctx.sidebarRightTabs – tab type registry
 *   sidebar.right.*    – document preview renderers for every format R1 lists
 * and a file tree that opens files into the right panel. It is loaded before
 * next.js and attaches to the official React-shell runtime.
 */
(function () {
  "use strict";

  window.__DSHR_FILE_SIDEBAR__ = function createFileSidebar(env) {
    var ctx = env.ctx;
    var token = env.token;
    var environment = env.environment;
    var hostFacts = env.hostFacts || {};
    var locale = env.locale;
    var React = window.React;
    var h = React.createElement;

    function getUi() {
      var modules = window.__DSHR_MODULES__ || {};
      return modules["@deepseek-ai/dsh-client-ui-primitives"] || null;
    }
    var ui = getUi();

    // ---------------------------------------------------------------------
    // Small helpers
    // ---------------------------------------------------------------------
    function authHeaders() {
      return { Authorization: "Bearer " + token };
    }
    function encodeQuery(params) {
      return Object.keys(params)
        .filter(function (key) { return params[key] !== undefined && params[key] !== null; })
        .map(function (key) {
          return encodeURIComponent(key) + "=" + encodeURIComponent(String(params[key]));
        })
        .join("&");
    }
    function readApiError(response) {
      return response.text().then(function (text) {
        var code = "workspace-file/http-" + response.status;
        var message = text || ("HTTP " + response.status);
        var kind;
        try {
          var parsed = JSON.parse(text);
          if (parsed && parsed.error) {
            code = parsed.error.code || code;
            message = parsed.error.message || message;
            // The workspace-files routes put the refined reason in `kind`
            // (directory / symlink / other). The not-regular-file state needs
            // it to choose the notSymlink text and to skip the files handoff.
            kind = parsed.error.kind;
          }
        } catch (ignored) {}
        var error = { code: code, message: message, status: response.status };
        if (kind !== undefined && kind !== null) error.kind = kind;
        return error;
      });
    }
    function normalizeError(error) {
      if (error && error.code) return error;
      return { code: "workspace-file/unavailable", message: String((error && error.message) || error) };
    }

    // ---------------------------------------------------------------------
    // Workspace path / file address (mirrors dsh-util-workspace-path)
    // ---------------------------------------------------------------------
    var FILE_ADDRESS_PREFIX = "dsh-resource://file/";
    function isWindowsStylePath(value) {
      return /^[A-Za-z]:[/\\]/.test(value) || value.indexOf("\\\\") === 0;
    }
    function isAbsoluteWorkspacePath(value) {
      return value.charAt(0) === "/" || isWindowsStylePath(value);
    }
    function normalizeSlashes(value) {
      return String(value == null ? "" : value).replace(/\\/g, "/");
    }
    function normalizeWorkspacePath(value) {
      var path = normalizeSlashes(value);
      var drive = "";
      var prefix = "";
      if (/^[A-Za-z]:\//.test(path)) {
        drive = path.slice(0, 2);
        prefix = "/";
        path = path.slice(3);
      } else if (path.indexOf("//") === 0) {
        prefix = "//";
        path = path.slice(2);
      } else if (path.charAt(0) === "/") {
        prefix = "/";
      }
      var absolute = drive !== "" || prefix !== "";
      var parts = path.split("/");
      var out = [];
      for (var index = 0; index < parts.length; index += 1) {
        var part = parts[index];
        if (part === "" || part === ".") continue;
        if (part === "..") {
          if (out.length > 0 && out[out.length - 1] !== "..") out.pop();
          else if (!absolute) out.push("..");
          continue;
        }
        out.push(part);
      }
      return drive + prefix + out.join("/");
    }
    function resolveWorkspacePath(cwd, path) {
      var normalized = normalizeSlashes(path);
      if (isAbsoluteWorkspacePath(normalized)) return normalized;
      if (cwd === undefined || cwd === null || cwd === "") return normalized;
      var base = normalizeSlashes(cwd).replace(/\/+$/, "");
      return base + "/" + normalized.replace(/^(?:\.?\/)+/, "");
    }
    function encodeSegment(segment) {
      return encodeURIComponent(segment).replace(/%3A/gi, ":");
    }
    function encodeAddressPath(path) {
      return normalizeSlashes(path).split("/").map(encodeSegment).join("/");
    }
    function fileAddressFor(sessionId, cwd, path) {
      var resolved = normalizeWorkspacePath(resolveWorkspacePath(cwd || "", path));
      var prefix = resolved.charAt(0) === "/" ? "" : "";
      return FILE_ADDRESS_PREFIX + "session/" + encodeSegment(String(sessionId)) +
        "/" + prefix + encodeAddressPath(resolved);
    }
    function decodeAddressSegment(segment) {
      try { return decodeURIComponent(segment); } catch (ignored) { return segment; }
    }
    function parseFileAddress(address) {
      var text = String(address == null ? "" : address);
      if (text.indexOf("dsh-resource://") !== 0) return null;
      var rest = text.slice("dsh-resource://".length);
      var query = "";
      var hash = rest.indexOf("#");
      if (hash >= 0) { query = rest.slice(hash); rest = rest.slice(0, hash); }
      var slash = rest.indexOf("/");
      if (slash < 0) return { type: decodeAddressSegment(rest), scope: "root", path: "", raw: text };
      var type = decodeAddressSegment(rest.slice(0, slash));
      var segments = rest.slice(slash + 1).split("/");
      var scope = decodeAddressSegment(segments.shift() || "");
      if (scope === "session") {
        var sessionId = decodeAddressSegment(segments.shift() || "");
        var path = segments.map(decodeAddressSegment).join("/");
        return { type: type, scope: "session", sessionId: sessionId, path: path, raw: text, fragment: query };
      }
      var absolutePath = segments.map(decodeAddressSegment).join("/");
      return { type: type, scope: scope, path: absolutePath, raw: text, fragment: query };
    }

    // ---------------------------------------------------------------------
    // Renderer registry (R1 §3.5, reference documentpreview registry)
    // ---------------------------------------------------------------------
    var IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "svg"];
    var IMAGE_BINARY = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico"];
    var OFFICE_EXTENSIONS = ["doc", "docx", "ppt", "pptx", "xlsx", "xls"];
    var FALLBACK_CODE_EXTENSIONS = [
      "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "sh", "bash", "zsh", "fish",
      "json", "jsonc", "jsonl", "ndjson", "ipynb", "csv", "py", "pyw", "pyi", "rb", "rake",
      "gemspec", "go", "rs", "java", "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "hxx", "cs",
      "kt", "kts", "swift", "php", "yaml", "yml", "toml", "ini", "conf", "cfg", "properties",
      "env", "log", "diff", "patch", "http", "md", "markdown", "mdx", "rst", "tex", "sty",
      "cls", "bib", "adoc", "html", "htm", "xhtml", "css", "scss", "less", "sql", "xml",
      "xsd", "xsl", "xslt", "plist", "svg", "lua", "bat", "cmd", "ps1", "psm1", "psd1", "r",
      "jl", "dart", "scala", "clj", "cljs", "edn", "erl", "hrl", "ex", "exs", "hs", "fs",
      "fsi", "fsx", "vb", "pl", "pm", "v", "sv", "svh", "graphql", "gql", "proto", "tf",
      "tfvars", "hcl", "nix", "vue", "svelte", "makefile", "mk", "cmake", "gradle", "groovy"
    ];
    var CODE_EXTENSIONS = (ui && Array.isArray(ui.CODE_HIGHLIGHT_EXTENSIONS))
      ? Array.prototype.slice.call(ui.CODE_HIGHLIGHT_EXTENSIONS)
      : FALLBACK_CODE_EXTENSIONS;
    // The reference `document/unviewable.ts` list. Office containers are also
    // claimed by the Office renderer, so they never reach this fallback.
    var UNVIEWABLE_BINARY = [
      "mp4", "mov", "avi", "mkv", "webm", "flv", "wmv", "m4v",
      "mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus",
      "zip", "gz", "tgz", "bz2", "xz", "zst", "7z", "rar", "tar", "jar",
      "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "pages", "numbers",
      "exe", "dll", "so", "dylib", "bin", "o", "class", "pyc", "wasm",
      "ttf", "otf", "woff", "woff2", "eot",
      "dmg", "iso", "img", "sqlite", "db",
      "psd", "ai", "sketch", "tiff", "tif", "heic", "heif", "avif"
    ];

    var RENDERERS = [
      { id: "text", title: "Plain text", titleRu: "Обычный текст", exts: [], fallback: true, loading: "text-pages", wrap: true, sourceLines: true, order: 1, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/text" },
      { id: "markdown", title: "Markdown", titleRu: "Markdown", exts: ["md", "markdown"], loading: "text-pages", wrap: false, sourceLines: false, order: 2, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/markdown" },
      { id: "html", title: "HTML", titleRu: "HTML", exts: ["html", "htm"], loading: "bytes-complete", wrap: false, sourceLines: false, order: 3, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/html" },
      { id: "image", title: "Image", titleRu: "Изображение", exts: IMAGE_EXTENSIONS, binaryExtensions: IMAGE_BINARY, loading: "bytes-complete", wrap: false, sourceLines: false, order: 4, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/image" },
      { id: "pdf", title: "PDF", titleRu: "PDF", exts: ["pdf"], binaryExtensions: ["pdf"], loading: "bytes-complete", wrap: false, sourceLines: false, order: 5, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/pdf" },
      { id: "office", title: "Office", titleRu: "Office", exts: OFFICE_EXTENSIONS, binaryExtensions: OFFICE_EXTENSIONS, loading: "renderer", wrap: false, sourceLines: false, order: 6, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/office" },
      { id: "excel", title: "Excel", titleRu: "Таблица", exts: ["csv", "tsv"], loading: "bytes-complete", wrap: false, sourceLines: false, order: 7, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/excel" },
      { id: "code", title: "Code", titleRu: "Код", exts: CODE_EXTENSIONS, loading: "text-pages", wrap: true, sourceLines: true, order: 8, slot: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview/code" }
    ];

    function suffixOf(path) {
      var name = normalizeSlashes(String(path || "")).split("/").pop() || "";
      var dot = name.lastIndexOf(".");
      if (dot <= 0) return "";
      return name.slice(dot + 1).toLowerCase();
    }
    function basenameOf(path) {
      var normalized = normalizeSlashes(String(path || "")).replace(/\/+$/, "");
      return normalized.split("/").pop() || normalized || "/";
    }
    function rendererById(id) {
      for (var i = 0; i < RENDERERS.length; i += 1) if (RENDERERS[i].id === id) return RENDERERS[i];
      return null;
    }
    function matchedExtensionLength(suffix, extensions) {
      var best = 0;
      for (var i = 0; i < extensions.length; i += 1) {
        var ext = extensions[i].toLowerCase();
        if (suffix === ext) best = Math.max(best, ext.length);
      }
      return best;
    }
    function candidatesFor(path) {
      var suffix = suffixOf(path);
      var matched = RENDERERS.filter(function (renderer) {
        return !renderer.fallback && renderer.exts.indexOf(suffix) >= 0;
      }).sort(function (left, right) { return left.order - right.order; });
      var binary = false;
      for (var i = 0; i < RENDERERS.length; i += 1) {
        var renderer = RENDERERS[i];
        if (renderer.binaryExtensions && renderer.binaryExtensions.indexOf(suffix) >= 0 &&
            renderer.exts.indexOf(suffix) >= 0) {
          binary = true;
          break;
        }
      }
      if (matched.length > 0) {
        if (binary) return matched;
        return matched.concat([rendererById("text")]);
      }
      if (UNVIEWABLE_BINARY.indexOf(suffix) >= 0) return [];
      return [rendererById("text")];
    }
    function languageFor(path) {
      try {
        if (ui && typeof ui.languageForPath === "function") {
          var value = ui.languageForPath(String(path));
          if (typeof value === "string" && value) return value;
        }
      } catch (ignored) {}
      var suffix = suffixOf(path);
      var aliases = {
        ts: "typescript", tsx: "typescript", js: "javascript", jsx: "javascript", mjs: "javascript",
        cjs: "javascript", py: "python", rs: "rust", rb: "ruby", sh: "shellscript", bash: "shellscript",
        zsh: "shellscript", yml: "yaml", md: "markdown", htm: "html", h: "c", hpp: "cpp",
        cc: "cpp", cpp: "cpp", kt: "kotlin", cs: "csharp", ps1: "powershell", pl: "perl"
      };
      return aliases[suffix] || suffix || undefined;
    }
    function rendererTitle(renderer) {
      if (!renderer) return "";
      var language = currentLanguage();
      return language === "ru" && renderer.titleRu ? renderer.titleRu : renderer.title;
    }

    // ---------------------------------------------------------------------
    // Localization (the shell locale face exposes the active language)
    // ---------------------------------------------------------------------
    function currentLanguage() {
      try {
        if (locale && typeof locale.getSnapshot === "function") {
          var snapshot = locale.getSnapshot();
          if (snapshot && snapshot.active) return snapshot.active;
        }
      } catch (ignored) {}
      return "en";
    }
    var MESSAGES = {
      loading: { en: "Rendering document…", ru: "Рендеринг документа…" },
      loadingMore: { en: "Loading more…", ru: "Загрузка…" },
      loadMore: { en: "Load more", ru: "Загрузить ещё" },
      retry: { en: "Retry", ru: "Повторить" },
      reload: { en: "Reload", ru: "Перезагрузить" },
      reloadNow: { en: "Reload now", ru: "Перезагрузить сейчас" },
      changed: { en: "File changed on disk.", ru: "Файл изменён на диске." },
      wrap: { en: "Toggle word wrap", ru: "Перенос строк" },
      openWith: { en: "Open with", ru: "Открыть как" },
      navigator: { en: "Toggle file navigator", ru: "Показать дерево файлов" },
      unsupported: { en: "This file type can't be previewed.", ru: "Этот тип файла нельзя предварительно просмотреть." },
      notFound: { en: "This file no longer exists.", ru: "Файл не найден." },
      tooLarge: { en: "This file is too large to preview.", ru: "Файл слишком большой для предпросмотра." },
      notText: { en: "This file isn't readable text, so it can't be previewed as text.", ru: "Файл не является текстом и не может быть показан как текст." },
      notRegular: { en: "This path isn't a regular file. If it's a folder, open it in the file browser.", ru: "Это не обычный файл. Если это папка, откройте её в файловом браузере." },
      notSymlink: { en: "This is a symbolic link; links aren't opened as files. Browse the workspace files instead.", ru: "Это символическая ссылка; ссылки не открываются как файлы. Откройте файлы рабочей папки." },
      officeTimeout: { en: "The Office document took too long to prepare for preview.", ru: "Подготовка документа Office заняла слишком много времени." },
      outside: { en: "This file is outside the session workspace.", ru: "Файл находится вне рабочей папки сессии." },
      unavailable: { en: "This file couldn't be loaded.", ru: "Не удалось загрузить файл." },
      officeUnavailable: { en: "Preview for this legacy Office format needs a LibreOffice conversion service, which isn't available. Convert the file to .docx/.pptx or open it in a desktop office application.", ru: "Для предпросмотра этого устаревшего формата Office нужен сервис конвертации LibreOffice, который недоступен. Конвертируйте файл в .docx/.pptx или откройте его в настольном приложении Office." },
      officeFailed: { en: "The Office document couldn't be read.", ru: "Не удалось прочитать документ Office." },
      pdfTextFailed: { en: "Text couldn't be extracted from this PDF.", ru: "Не удалось извлечь текст из PDF." },
      notDirectory: { en: "This path isn't a folder.", ru: "Это не папка." },
      sessionNotFound: { en: "The session for this file no longer exists.", ru: "Сессия этого файла больше не существует." },
      rootNotFound: { en: "The workspace folder is unavailable.", ru: "Рабочая папка недоступна." },
      network: { en: "Could not reach the server.", ru: "Не удалось связаться с сервером." },
      copy: { en: "Copy", ru: "Копировать" },
      copied: { en: "Copied", ru: "Скопировано" },
      guideTitle: { en: "Files", ru: "Файлы" },
      guideBody: { en: "Browse project files and preview them here.", ru: "Просматривайте файлы проекта и открывайте их здесь." },
      browse: { en: "Browse workspace files", ru: "Открыть файлы проекта" },
      guideTip: { en: "Click any file in the tree or a file link in the chat to preview it in this panel.", ru: "Нажмите на файл в дереве или ссылку в чате, чтобы открыть его в этой панели." },
      files: { en: "Files", ru: "Файлы" },
      emptyFolder: { en: "This folder is empty.", ru: "Папка пуста." },
      openSidebar: { en: "Open right sidebar", ru: "Открыть правую панель" },
      closeSidebar: { en: "Collapse right sidebar", ru: "Свернуть правую панель" },
      fullscreen: { en: "Fullscreen", ru: "Во весь экран" },
      exitFullscreen: { en: "Exit fullscreen", ru: "Выйти из полноэкранного режима" },
      closeTab: { en: "Close tab", ru: "Закрыть вкладку" },
      addTab: { en: "Open guide", ru: "Открыть стартовую страницу" },
      treeError: { en: "Couldn't list this folder.", ru: "Не удалось прочитать папку." },
      malformedCsv: { en: "The CSV data is malformed (unterminated quoted field).", ru: "Данные CSV повреждены (незакрытая кавычка)." },
      truncatedNotice: { en: "Preview truncated for large data.", ru: "Предпросмотр сокращён из-за большого объёма данных." },
      imageFailed: { en: "The image couldn't be displayed.", ru: "Не удалось показать изображение." },
      pdfText: { en: "Extract text", ru: "Извлечь текст" },
      sheet: { en: "Sheet", ru: "Лист" },
      slide: { en: "Slide", ru: "Слайд" },
      footnotes: { en: "Footnotes", ru: "Сноски" },
      markdownFailed: { en: "The Markdown renderer couldn't render this document.", ru: "Не удалось отобразить документ Markdown." }
    };
    function t(key) {
      var entry = MESSAGES[key];
      if (!entry) return key;
      var language = currentLanguage();
      return entry[language] || entry.en || key;
    }
    var localeSnapshotCache = { key: "", value: { active: "en" } };
    function stableLocaleSnapshot() {
      if (!locale || typeof locale.getSnapshot !== "function") return localeSnapshotCache.value;
      var raw = locale.getSnapshot();
      var active = raw && raw.active ? raw.active : "en";
      var revision = raw && raw.revision ? raw.revision : 0;
      var key = active + ":" + revision;
      if (localeSnapshotCache.key !== key) {
        localeSnapshotCache = { key: key, value: { active: active, revision: revision } };
      }
      return localeSnapshotCache.value;
    }
    function useLocaleSnapshot() {
      return React.useSyncExternalStore(
        function (listener) { return locale && locale.subscribe ? locale.subscribe(listener) : function () {}; },
        stableLocaleSnapshot
      );
    }

    // ---------------------------------------------------------------------
    // Per-session right-sidebar store (persisted under dsh.sidebar-right.v1.*)
    // ---------------------------------------------------------------------
    var STORAGE_PREFIX = "dsh.sidebar-right.v1.";
    var surfaces = {};
    var listeners = new Set();
    var storeVersion = { value: 0 };
    var closeHandlers = {};
    var attachedLayout = null;

    function notify() {
      storeVersion = { value: storeVersion.value + 1 };
      listeners.forEach(function (listener) {
        try { listener(); } catch (ignored) {}
      });
    }
    function subscribeStore(listener) {
      listeners.add(listener);
      return function () { listeners.delete(listener); };
    }
    function getStoreSnapshot() { return storeVersion; }

    function storageGet(key) {
      try { return window.localStorage.getItem(key); } catch (ignored) { return null; }
    }
    function storageSet(key, value) {
      try { window.localStorage.setItem(key, value); } catch (ignored) {}
    }
    function storageRemove(key) {
      try { window.localStorage.removeItem(key); } catch (ignored) {}
    }

    function validTab(raw) {
      if (!raw || typeof raw !== "object") return null;
      if (typeof raw.id !== "string" || typeof raw.kind !== "string") return null;
      if (raw.kind === "file") {
        if (typeof raw.address !== "string" || typeof raw.path !== "string") return null;
      }
      return {
        id: raw.id,
        kind: raw.kind,
        address: typeof raw.address === "string" ? raw.address : "dsh-resource://page/" + raw.kind,
        contentId: typeof raw.contentId === "string" ? raw.contentId : String(raw.address || ("page:" + raw.kind)),
        title: typeof raw.title === "string" ? raw.title : (raw.kind === "files" ? "Files" : "Files"),
        path: typeof raw.path === "string" ? raw.path : "",
        params: raw.params && typeof raw.params === "object" ? raw.params : {},
        revision: typeof raw.revision === "number" ? raw.revision : 1,
        viewerId: typeof raw.viewerId === "string" ? raw.viewerId : null,
        wrap: raw.wrap !== false
      };
    }

    function loadSurface(sessionId) {
      var key = String(sessionId || "");
      if (!key) return null;
      if (surfaces[key]) return surfaces[key];
      var surface = {
        sessionId: key,
        expanded: false,
        presentation: "push",
        activeTabId: null,
        tabs: [],
        nextId: 1,
        navigatorOpen: false
      };
      var raw = storageGet(STORAGE_PREFIX + key);
      if (raw) {
        try {
          var saved = JSON.parse(raw);
          if (saved && typeof saved === "object") {
            if (Array.isArray(saved.tabs)) {
              saved.tabs.forEach(function (candidate) {
                var tab = validTab(candidate);
                if (tab) surface.tabs.push(tab);
              });
            }
            if (typeof saved.nextId === "number" && saved.nextId > 0) surface.nextId = Math.floor(saved.nextId);
            // Never reuse an existing id after a damaged counter.
            surface.tabs.forEach(function (tab) {
              var match = /-(\d+)$/.exec(tab.id);
              if (match) surface.nextId = Math.max(surface.nextId, Number(match[1]) + 1);
            });
            if (saved.presentation === "fullscreen" || saved.presentation === "push") surface.presentation = saved.presentation;
            surface.navigatorOpen = saved.navigatorOpen === true;
            if (typeof saved.activeTabId === "string" && surface.tabs.some(function (tab) { return tab.id === saved.activeTabId; })) {
              surface.activeTabId = saved.activeTabId;
            }
            if (surface.activeTabId === null && surface.tabs.length > 0) surface.activeTabId = surface.tabs[0].id;
            surface.expanded = saved.expanded === true && surface.tabs.length > 0;
          }
        } catch (ignored) {
          storageRemove(STORAGE_PREFIX + key);
        }
      }
      surfaces[key] = surface;
      return surface;
    }

    function persist(surface) {
      if (!surface) return;
      var tabs = surface.tabs.map(function (tab) {
        return {
          id: tab.id,
          kind: tab.kind,
          address: tab.address,
          contentId: tab.contentId,
          title: tab.title,
          path: tab.path,
          params: tab.params || {},
          revision: tab.revision || 1,
          viewerId: tab.viewerId || null,
          wrap: tab.wrap !== false
        };
      });
      storageSet(STORAGE_PREFIX + surface.sessionId, JSON.stringify({
        version: 1,
        expanded: surface.expanded,
        presentation: surface.presentation,
        activeTabId: surface.activeTabId,
        nextId: surface.nextId,
        navigatorOpen: surface.navigatorOpen,
        tabs: tabs
      }));
    }

    function currentSessionId() {
      try {
        var id = environment.main && typeof environment.main.getSnapshot === "function"
          ? environment.main.getSnapshot()
          : null;
        return id || null;
      } catch (ignored) { return null; }
    }
    function currentSurface() {
      var id = currentSessionId();
      return id ? loadSurface(id) : null;
    }
    function newTabId(surface, kind) {
      var id = kind + "-" + surface.nextId;
      surface.nextId += 1;
      return id;
    }
    function seedGuide(surface) {
      var tab = {
        id: newTabId(surface, "guide"),
        kind: "guide",
        address: "dsh-resource://page/guide",
        contentId: "page:guide",
        title: t("guideTitle"),
        path: "",
        params: {},
        revision: 1,
        viewerId: null,
        wrap: true
      };
      surface.tabs.push(tab);
      surface.activeTabId = tab.id;
      return tab;
    }
    function isNarrow(viewportWidth) {
      var width = typeof viewportWidth === "number" ? viewportWidth : (typeof window !== "undefined" ? window.innerWidth : 1200);
      return width < 768;
    }

    // ---------------------------------------------------------------------
    // Controller: ctx.sidebarRight
    // ---------------------------------------------------------------------
    var controller = {
      openResource: function (address, options) {
        var parsed = parseFileAddress(address);
        if (!parsed || parsed.type !== "file" || parsed.scope !== "session") return null;
        var sessionId = parsed.sessionId || currentSessionId();
        if (!sessionId) return null;
        var surface = loadSurface(sessionId);
        var opts = options || {};
        var contentId = String(address);
        var path = parsed.path;
        var title = basenameOf(path);
        if (opts.revealIfOpened !== false) {
          var existing = surface.tabs.find(function (tab) {
            return tab.kind === "file" && tab.contentId === contentId;
          });
          if (existing) {
            existing.params = Object.assign({}, opts.params || {});
            existing.revision = (existing.revision || 0) + 1;
            surface.activeTabId = existing.id;
            surface.expanded = true;
            persist(surface);
            notify();
            return existing.id;
          }
        }
        var next = {
          id: null,
          kind: "file",
          address: contentId,
          contentId: contentId,
          title: title,
          path: path,
          params: Object.assign({}, opts.params || {}),
          revision: 1,
          viewerId: null,
          wrap: true
        };
        if (opts.replaceTab) {
          var target = typeof opts.replaceTab === "string"
            ? surface.tabs.find(function (tab) { return tab.id === opts.replaceTab; })
            : surface.tabs.find(function (tab) { return tab.id === surface.activeTabId; });
          if (target) {
            var handler = closeHandlers[target.kind];
            if (typeof handler === "function") {
              try { handler(); } catch (ignored) {}
            }
            target.kind = "file";
            target.address = next.address;
            target.contentId = next.contentId;
            target.title = next.title;
            target.path = next.path;
            target.params = next.params;
            target.revision = (target.revision || 0) + 1;
            target.viewerId = null;
            target.wrap = true;
            surface.activeTabId = target.id;
            surface.expanded = true;
            persist(surface);
            notify();
            return target.id;
          }
        }
        next.id = newTabId(surface, "file");
        surface.tabs.push(next);
        surface.activeTabId = next.id;
        surface.expanded = true;
        persist(surface);
        notify();
        return next.id;
      },
      openTab: function (kind, options) {
        var opts = options || {};
        var sessionId = opts.sessionId || currentSessionId();
        if (!sessionId) return null;
        var surface = loadSurface(sessionId);
        var pageKind = String(kind || "files");
        if (opts.revealIfOpened !== false) {
          var existing = surface.tabs.find(function (tab) { return tab.kind === pageKind; });
          if (existing) {
            existing.params = Object.assign({}, opts.params || {});
            existing.revision = (existing.revision || 0) + 1;
            surface.activeTabId = existing.id;
            surface.expanded = true;
            persist(surface);
            notify();
            return existing.id;
          }
        }
        var next = {
          id: null,
          kind: pageKind,
          address: "dsh-resource://page/" + pageKind,
          contentId: "page:" + pageKind,
          title: pageKind === "files" ? t("files") : pageKind === "browser" ? "Browser" : t("guideTitle"),
          path: "",
          params: Object.assign({}, opts.params || {}),
          revision: 1,
          viewerId: null,
          wrap: true
        };
        if (opts.replaceTab) {
          var target = typeof opts.replaceTab === "string"
            ? surface.tabs.find(function (tab) { return tab.id === opts.replaceTab; })
            : surface.tabs.find(function (tab) { return tab.id === surface.activeTabId; });
          if (target) {
            target.kind = pageKind;
            target.address = next.address;
            target.contentId = next.contentId;
            target.title = next.title;
            target.path = "";
            target.params = next.params;
            target.revision = (target.revision || 0) + 1;
            target.viewerId = null;
            surface.activeTabId = target.id;
            surface.expanded = true;
            persist(surface);
            notify();
            return target.id;
          }
        }
        next.id = newTabId(surface, pageKind);
        surface.tabs.push(next);
        surface.activeTabId = next.id;
        surface.expanded = true;
        persist(surface);
        notify();
        return next.id;
      },
      openContent: function (kind, content, options) {
        var opts = options || {};
        var sessionId = opts.sessionId || currentSessionId();
        if (!sessionId) return null;
        var surface = loadSurface(sessionId);
        var key = opts.key;
        if (key !== undefined) {
          var tagged = surface.tabs.find(function (tab) { return tab.kind === kind && tab.contentKey === key; });
          if (tagged) {
            tagged.params = Object.assign({}, content || {});
            tagged.contentKey = key;
            tagged.revision = (tagged.revision || 0) + 1;
            surface.activeTabId = tagged.id;
            surface.expanded = true;
            persist(surface);
            notify();
            return tagged.id;
          }
        }
        var id = controller.openTab(kind, Object.assign({}, opts, { params: Object.assign({}, content || {}) }));
        if (id && key !== undefined) {
          var tab = surface.tabs.find(function (candidate) { return candidate.id === id; });
          if (tab) { tab.contentKey = key; persist(surface); }
        }
        return id;
      },
      close: function (tabId) {
        var surface = currentSurface();
        if (!surface) return false;
        var index = surface.tabs.findIndex(function (tab) { return tab.id === tabId; });
        if (index < 0) return false;
        var tab = surface.tabs[index];
        if (tab.kind === "guide" && surface.tabs.length === 1) return false;
        var handler = closeHandlers[tab.kind];
        if (typeof handler === "function") {
          try {
            if (handler() === false) return false;
          } catch (ignored) { return false; }
        }
        surface.tabs.splice(index, 1);
        if (surface.tabs.length === 0) {
          surface.expanded = false;
          surface.activeTabId = null;
        } else if (surface.activeTabId === tabId) {
          surface.activeTabId = surface.tabs[Math.min(index, surface.tabs.length - 1)].id;
        }
        persist(surface);
        notify();
        return true;
      },
      hide: function (tabId) { return controller.close(tabId); },
      active: function () {
        var surface = currentSurface();
        if (!surface) return undefined;
        return surface.tabs.find(function (tab) { return tab.id === surface.activeTabId; });
      },
      isExpanded: function () {
        var surface = currentSurface();
        return !!(surface && surface.expanded);
      },
      expand: function () {
        var surface = currentSurface();
        if (!surface) return false;
        if (surface.tabs.length === 0) seedGuide(surface);
        if (!surface.activeTabId) surface.activeTabId = surface.tabs[0].id;
        surface.expanded = true;
        persist(surface);
        notify();
        return true;
      },
      collapse: function () {
        var surface = currentSurface();
        if (!surface) return false;
        surface.expanded = false;
        persist(surface);
        notify();
        return true;
      },
      toggleExpanded: function () {
        return controller.isExpanded() ? controller.collapse() : controller.expand();
      },
      isFullscreen: function () {
        var surface = currentSurface();
        if (!surface || !surface.expanded) return false;
        return isNarrow() || surface.presentation === "fullscreen";
      },
      enterFullscreen: function () {
        var surface = currentSurface();
        if (!surface) return false;
        if (surface.tabs.length === 0) seedGuide(surface);
        if (!surface.activeTabId) surface.activeTabId = surface.tabs[0].id;
        surface.expanded = true;
        surface.presentation = "fullscreen";
        persist(surface);
        notify();
        return true;
      },
      exitFullscreen: function () {
        var surface = currentSurface();
        if (!surface) return false;
        surface.presentation = "push";
        if (isNarrow()) surface.expanded = false;
        persist(surface);
        notify();
        return true;
      },
      toggleFullscreen: function () {
        return controller.isFullscreen() ? controller.exitFullscreen() : controller.enterFullscreen();
      },
      focus: function (tabId) {
        var surface = currentSurface();
        if (!surface) return false;
        if (!surface.tabs.some(function (tab) { return tab.id === tabId; })) return false;
        surface.activeTabId = tabId;
        surface.expanded = true;
        persist(surface);
        notify();
        return true;
      },
      split: function () { return undefined; },
      float: function () { return undefined; },
      dock: function () { return undefined; },
      registerCloseHandler: function (kind, handler) {
        closeHandlers[kind] = handler;
        return function () { if (closeHandlers[kind] === handler) delete closeHandlers[kind]; };
      },
      setNavigatorOpen: function (open) {
        var surface = currentSurface();
        if (!surface) return;
        surface.navigatorOpen = open === true;
        persist(surface);
        notify();
      },
      _undo: function () { return false; },
      _redo: function () { return false; }
    };
    var mainSource = {
      getSnapshot: function () { return currentSessionId(); },
      subscribe: function (listener) {
        if (!environment || !environment.main || typeof environment.main.subscribe !== "function") return function () {};
        return environment.main.subscribe(listener);
      }
    };
    controller.mounted = mainSource;
    controller.openTabs = {
      getSnapshot: function () {
        var list = [];
        Object.keys(surfaces).forEach(function (sessionId) {
          surfaces[sessionId].tabs.forEach(function (tab) {
            list.push({ sessionId: sessionId, id: tab.id, kind: tab.kind, contentId: tab.contentId, title: tab.title, path: tab.path });
          });
        });
        return list;
      },
      subscribe: subscribeStore
    };
    controller.focusedTarget = function () { return undefined; };
    controller.commandTarget = function () { return undefined; };
    controller.isTargetCurrent = function () { return false; };

    // ---------------------------------------------------------------------
    // Tab type registry: ctx.sidebarRightTabs
    // ---------------------------------------------------------------------
    var tabTypes = [];
    var tabTypeListeners = new Set();
    var tabTypeVersion = { value: 0 };
    var PRIORITY_BAND = { extension: 2, builtin: 1, fallback: 0 };
    function patternMatches(pattern, address) {
      if (pattern.indexOf(":") >= 0) {
        if (pattern.indexOf("[") >= 0) {
          try { return new RegExp("^" + pattern + "$").test(address); } catch (ignored) { return false; }
        }
        var source = "^" + pattern.split("**").map(function (part) {
          return part.split("*").map(function (piece) {
            return piece.replace(/[.+?^${}()|[\]\\]/g, "\\$&");
          }).join("[^/]*");
        }).join("[\\s\\S]*") + "$";
        try { return new RegExp(source).test(address); } catch (ignored) { return false; }
      }
      var parsed = parseFileAddress(address);
      if (!parsed) return false;
      var name = basenameOf(parsed.path || "");
      var suffix = pattern.replace(/^\*?\.?/, "").toLowerCase();
      var lower = name.toLowerCase();
      return lower === suffix || lower.slice(-(suffix.length + 1)) === "." + suffix;
    }
    var tabsRegistry = {
      register: function (definition) {
        if (!definition || typeof definition.id !== "string" || typeof definition.kind !== "string") {
          throw new Error("sidebarRightTabs.register: id and kind are required");
        }
        if (tabTypes.some(function (entry) { return entry.id === definition.id; })) {
          throw new Error('sidebarRightTabs.register: duplicate id "' + definition.id + '"');
        }
        var sameKind = tabTypes.filter(function (entry) { return entry.kind === definition.kind; });
        var band = definition.priority || "builtin";
        if (sameKind.some(function (entry) { return (entry.priority || "builtin") === band; })) {
          throw new Error('sidebarRightTabs.register: duplicate ' + band + ' kind "' + definition.kind + '"');
        }
        tabTypes.push(definition);
        tabTypeVersion = { value: tabTypeVersion.value + 1 };
        notifyTabTypeListeners();
        var active = true;
        return function () {
          if (!active) return;
          active = false;
          var index = tabTypes.indexOf(definition);
          if (index >= 0) tabTypes.splice(index, 1);
          tabTypeVersion = { value: tabTypeVersion.value + 1 };
          notifyTabTypeListeners();
        };
      },
      entries: function () { return tabTypes.slice(); },
      subscribe: function (listener) {
        tabTypeListeners.add(listener);
        return function () { tabTypeListeners.delete(listener); };
      },
      get: function (kind) {
        for (var i = 0; i < tabTypes.length; i += 1) if (tabTypes[i].kind === kind) return tabTypes[i];
        return undefined;
      },
      candidates: function (address) {
        return tabTypes
          .map(function (definition, order) {
            var patterns = definition.patterns || [];
            var matched = 0;
            patterns.forEach(function (pattern) {
              if (patternMatches(pattern, address)) matched = Math.max(matched, pattern.length);
            });
            return { definition: definition, order: order, rank: PRIORITY_BAND[definition.priority || "builtin"] || 1, length: matched };
          })
          .filter(function (candidate) { return candidate.length > 0; })
          .filter(function (candidate) {
            if (typeof candidate.definition.canOpen !== "function") return true;
            try { return candidate.definition.canOpen(address) !== false; } catch (ignored) { return false; }
          })
          .sort(function (left, right) {
            return right.rank - left.rank || right.length - left.length || left.order - right.order;
          })
          .map(function (candidate) { return candidate.definition; });
      },
      claim: function (address, kind) {
        var list = kind === undefined
          ? tabsRegistry.candidates(address)
          : tabTypes.filter(function (definition) { return definition.kind === kind; });
        return list.length > 0 ? list[0] : undefined;
      }
    };
    function notifyTabTypeListeners() {
      tabTypeListeners.forEach(function (listener) {
        try { listener(); } catch (ignored) {}
      });
    }

    // ---------------------------------------------------------------------
    // Data hooks
    // ---------------------------------------------------------------------
    function readUrl(opts, offset) {
      return "/v1/workspace-files/read?" + encodeQuery({
        sessionId: opts.sessionId,
        path: opts.path,
        offset: offset || 0,
        limit: 5000
      });
    }
    function useTextPages(opts) {
      var initial = {
        status: "loading", content: "", eof: false, endLine: 0, totalLines: 0,
        version: null, error: null, loadingMore: false, moreError: null
      };
      var statePair = React.useState(initial);
      var state = statePair[0];
      var setState = statePair[1];
      var retryPair = React.useState(0);
      var retryToken = retryPair[0];
      var setRetryToken = retryPair[1];
      var seqRef = React.useRef(0);
      var stateRef = React.useRef(state);
      stateRef.current = state;
      var aliveRef = React.useRef(true);
      React.useEffect(function () {
        aliveRef.current = true;
        return function () { aliveRef.current = false; };
      }, []);
      React.useEffect(function () {
        var seq = seqRef.current + 1;
        seqRef.current = seq;
        setState(Object.assign({}, initial));
        fetch(readUrl(opts, 0), { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            return response.json();
          })
          .then(function (data) {
            if (seq !== seqRef.current || !aliveRef.current) return;
            setState({
              status: "ready",
              content: data.content || "",
              eof: data.eof === true,
              endLine: typeof data.endLine === "number" ? data.endLine : 0,
              totalLines: typeof data.totalLines === "number" ? data.totalLines : 0,
              version: data.version || null,
              error: null,
              loadingMore: false,
              moreError: null
            });
            if (typeof opts.onLoaded === "function") opts.onLoaded(data.version || null);
          })
          .catch(function (error) {
            if (seq !== seqRef.current || !aliveRef.current) return;
            setState(Object.assign({}, initial, { status: "error", eof: true, error: normalizeError(error) }));
          });
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [opts.sessionId, opts.path, opts.reloadToken, opts.revision, opts.viewerId, retryToken]);
      function loadMore() {
        var current = stateRef.current;
        if (current.status !== "ready" || current.eof || current.loadingMore) return;
        var seq = seqRef.current;
        setState(function (prev) { return Object.assign({}, prev, { loadingMore: true, moreError: null }); });
        fetch(readUrl(opts, current.endLine), { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            return response.json();
          })
          .then(function (data) {
            if (seq !== seqRef.current || !aliveRef.current) return;
            setState(function (prev) {
              return Object.assign({}, prev, {
                content: prev.content + (data.content || ""),
                eof: data.eof === true,
                endLine: typeof data.endLine === "number" ? data.endLine : prev.endLine,
                totalLines: typeof data.totalLines === "number" ? data.totalLines : prev.totalLines,
                version: data.version || prev.version,
                loadingMore: false,
                moreError: null
              });
            });
          })
          .catch(function (error) {
            if (seq !== seqRef.current || !aliveRef.current) return;
            setState(function (prev) {
              return Object.assign({}, prev, { loadingMore: false, moreError: normalizeError(error) });
            });
          });
      }
      return {
        state: state,
        loadMore: loadMore,
        retry: function () { setRetryToken(function (value) { return value + 1; }); }
      };
    }

    function useJsonLoader(url, deps) {
      var statePair = React.useState({ status: "loading", data: null, error: null });
      var state = statePair[0];
      var setState = statePair[1];
      var retryPair = React.useState(0);
      var retryToken = retryPair[0];
      var setRetryToken = retryPair[1];
      var seqRef = React.useRef(0);
      React.useEffect(function () {
        var seq = seqRef.current + 1;
        seqRef.current = seq;
        setState({ status: "loading", data: null, error: null });
        fetch(url, { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            return response.json();
          })
          .then(function (data) {
            if (seq !== seqRef.current) return;
            setState({ status: "ready", data: data, error: null });
          })
          .catch(function (error) {
            if (seq !== seqRef.current) return;
            setState({ status: "error", data: null, error: normalizeError(error) });
          });
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, deps.concat([retryToken]));
      return { state: state, retry: function () { setRetryToken(function (value) { return value + 1; }); } };
    }

    function useBytes(opts) {
      var statePair = React.useState({ status: "loading", bytes: null, version: null, error: null });
      var state = statePair[0];
      var setState = statePair[1];
      var retryPair = React.useState(0);
      var retryToken = retryPair[0];
      var setRetryToken = retryPair[1];
      var seqRef = React.useRef(0);
      React.useEffect(function () {
        var seq = seqRef.current + 1;
        seqRef.current = seq;
        setState({ status: "loading", bytes: null, version: null, error: null });
        var url = "/v1/workspace-files/bytes?" + encodeQuery({ sessionId: opts.sessionId, path: opts.path });
        fetch(url, { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            var version = response.headers.get("x-dshr-version");
            return response.arrayBuffer().then(function (buffer) {
              return { bytes: new Uint8Array(buffer), version: version };
            });
          })
          .then(function (result) {
            if (seq !== seqRef.current) return;
            setState({ status: "ready", bytes: result.bytes, version: result.version, error: null });
            if (typeof opts.onLoaded === "function") opts.onLoaded(result.version || null);
          })
          .catch(function (error) {
            if (seq !== seqRef.current) return;
            setState({ status: "error", bytes: null, version: null, error: normalizeError(error) });
          });
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [opts.sessionId, opts.path, opts.reloadToken, opts.revision, opts.viewerId, retryToken]);
      return { state: state, retry: function () { setRetryToken(function (value) { return value + 1; }); } };
    }

    // Diagnostic: last window resize seen by the module (used by e2e narrow checks).
    if (typeof window !== "undefined") {
      window.addEventListener("resize", function () {
        window.__dshrSidebarLastResize = { width: window.innerWidth, at: Date.now() };
      });
    }

    // ---------------------------------------------------------------------
    // Presentation helpers
    // ---------------------------------------------------------------------
    var COLORS = {
      text: "var(--dsw-alias-label-primary, #e6e6e6)",
      secondary: "var(--dsw-alias-label-secondary, #a0a0a0)",
      tertiary: "var(--dsw-alias-label-tertiary, #7c7c7c)",
      border: "var(--dsw-alias-border-l2, rgba(127,127,127,0.32))",
      borderSubtle: "var(--dsw-alias-border-l1, rgba(127,127,127,0.18))",
      hover: "var(--dsw-alias-bg-hover, rgba(127,127,127,0.14))",
      active: "var(--dsw-alias-bg-selected, rgba(127,127,127,0.2))",
      accent: "var(--dsw-alias-brand-primary, #5b7cfa)",
      error: "var(--dsw-alias-state-error-primary, #ef4444)",
      codeBg: "var(--dsw-alias-bg-code, rgba(127,127,127,0.08))"
    };
    var MONO = "var(--dsh-font-family-code, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace)";

    function icon(name, props) {
      var component = ui && ui[name];
      if (!component) return h("span", { "aria-hidden": "true" }, props && props.fallback ? props.fallback : "");
      return h(component, Object.assign({ size: 16 }, props || {}));
    }
    function buttonStyle(active) {
      return {
        display: "inline-flex", alignItems: "center", justifyContent: "center",
        width: "24px", height: "24px", padding: "0", border: "none", borderRadius: "6px",
        background: active ? COLORS.active : "transparent", color: COLORS.text,
        cursor: "pointer", flexShrink: 0, fontSize: "12px"
      };
    }
    function Centered(props) {
      return h("div", {
        "data-document-state": props.state || "loading",
        role: props.role || "status",
        style: {
          display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center",
          gap: "10px", padding: "28px 20px", textAlign: "center", color: COLORS.secondary,
          flex: 1, minHeight: 0, fontSize: "13px"
        }
      }, props.children);
    }
    function Spinner() {
      return h("span", {
        "aria-hidden": "true",
        style: {
          display: "inline-block", width: "28px", height: "28px", borderRadius: "50%",
          border: "2.5px solid " + COLORS.border, borderTopColor: COLORS.accent,
          animation: "dshr-sidebar-spin 0.9s linear infinite"
        }
      });
    }
    function LoadingState(props) {
      return h(Centered, { state: "loading", role: "status" },
        h(Spinner, null),
        h("span", { "data-document-loading": "1", "aria-label": props.label || t("loading") }, props.label || t("loading"))
      );
    }

    function failureText(error) {
      var code = error && error.code ? error.code : "";
      switch (code) {
        case "workspace-file/not-found": return t("notFound");
        case "workspace-file/too-large": return t("tooLarge");
        case "workspace-file/not-text": return t("notText");
        case "workspace-file/not-regular-file":
          return (error && error.kind === "symlink") ? t("notSymlink") : t("notRegular");
        case "workspace-file/outside-workspace": return t("outside");
        case "workspace-file/office-provider-unavailable": return t("officeUnavailable");
        case "workspace-file/office-conversion-failed": return t("officeFailed") + " " + (error.message || "");
        case "workspace-file/office-timeout": return t("officeTimeout");
        case "workspace-file/pdf-text-failed": return t("pdfTextFailed");
        case "workspace-file/not-directory": return t("notDirectory");
        case "workspace-file/session-not-found": return t("sessionNotFound");
        case "workspace-file/root-not-found": return t("rootNotFound");
        case "workspace-file/unavailable":
        case "workspace-file/http-0": return t("network") + (error && error.message ? " (" + error.message + ")" : "");
        default:
          return t("unavailable") + (error && error.message ? " " + error.message : "");
      }
    }
    function ErrorState(props) {
      var error = props.error || {};
      var code = error.code || "";
      // R1 A-14 / §3.13 recourse:
      //  - not-regular-file kind=directory (a directory inside this session's
      //    workspace) hands off to the files page rooted at that directory;
      //    Retry is pointless;
      //  - not-regular-file kind=symlink is a final symlink, which file-reading
      //    operations refuse: explanation only, no Retry, no handoff;
      //  - outside-workspace is an explanation only (no Retry, no handoff).
      var notRegular = code === "workspace-file/not-regular-file";
      var notSymlink = notRegular && error.kind === "symlink";
      // Older/leaner servers omitted `kind` for a directory; keep the handoff there.
      var directoryKind = notRegular && !notSymlink && (error.kind === undefined || error.kind === null || error.kind === "directory");
      var noRetry = notRegular || code === "workspace-file/outside-workspace";
      var showRetry = !!props.onRetry && !noRetry;
      var showOpenFiles = !!props.onOpenFiles && directoryKind;
      return h(Centered, { state: "error", role: "alert" },
        h("span", { "data-document-error": "1", "data-error-code": code, style: { color: COLORS.text } }, failureText(error)),
        props.path ? h("span", { style: { color: COLORS.tertiary, fontSize: "12px", wordBreak: "break-word" } }, props.path) : null,
        showRetry || showOpenFiles ? h("div", { style: { display: "flex", gap: "8px", flexWrap: "wrap", justifyContent: "center" } },
          showRetry ? h("button", {
            type: "button", "data-document-retry": "1", onClick: props.onRetry,
            style: { padding: "4px 12px", borderRadius: "6px", border: "0.5px solid " + COLORS.border, background: COLORS.hover, color: COLORS.text, cursor: "pointer" }
          }, t("retry")) : null,
          showOpenFiles ? h("button", {
            type: "button", "data-document-open-files": "1", onClick: props.onOpenFiles,
            style: { padding: "4px 12px", borderRadius: "6px", border: "0.5px solid " + COLORS.border, background: COLORS.hover, color: COLORS.text, cursor: "pointer" }
          }, t("browse")) : null
        ) : null
      );
    }
    function UnsupportedState(props) {
      var iconNode = null;
      try {
        if (ui && ui.FileTypeIcon) iconNode = h(ui.FileTypeIcon, { path: props.path, size: 44 });
      } catch (ignored) {}
      return h(Centered, { state: "unsupported" },
        h("div", { "data-document-unsupported": "1", style: { display: "flex", flexDirection: "column", alignItems: "center", gap: "10px" } },
          iconNode,
          h("span", { style: { color: COLORS.text } }, t("unsupported")),
          h("span", { style: { color: COLORS.tertiary, fontSize: "12px", wordBreak: "break-word" } }, props.path)
        )
      );
    }

    // ---------------------------------------------------------------------
    // Code / plain-text view (line numbered, wrap aware, band navigation)
    // ---------------------------------------------------------------------
    function revealLineIn(el, line) {
      if (!el) return false;
      var target = el.querySelector('[data-line="' + String(line) + '"]');
      if (!target) return false;
      var top = target.getBoundingClientRect().top - el.getBoundingClientRect().top + el.scrollTop;
      el.scrollTop = Math.max(0, top - Math.floor(el.clientHeight / 3));
      return true;
    }

    function CodeLines(props) {
      var highlighter = null;
      try {
        if (ui && typeof ui.useCodeHighlighter === "function") {
          highlighter = ui.useCodeHighlighter(props.lang || undefined);
        }
      } catch (ignored) { highlighter = null; }
      var tokens = null;
      if (props.lang && typeof highlighter === "function") {
        try { tokens = highlighter(props.text); } catch (ignored) { tokens = null; }
      }
      var rawLines = String(props.text || "").split("\n");
      if (rawLines.length > 0 && rawLines[rawLines.length - 1] === "") rawLines.pop();
      var lineHeight = "19px";
      var rows = rawLines.map(function (line, index) {
        var spans = tokens && tokens[index];
        var content;
        if (spans && spans.length > 0) {
          content = spans.map(function (span, spanIndex) {
            return h("span", { key: spanIndex, style: span.style || undefined }, span.text);
          });
        } else {
          content = line;
        }
        var banded = props.band && props.band.line === index + 1;
        return h("div", {
          key: index,
          "data-line": index + 1,
          className: "dshr-code-line",
          style: {
            display: "flex", alignItems: "flex-start", minHeight: lineHeight, lineHeight: lineHeight,
            background: banded ? "rgba(91,124,250,0.3)" : undefined,
            animation: banded ? "dshr-line-band 2s ease-out forwards" : undefined
          }
        },
          h("span", {
            "aria-hidden": "true", "data-code-gutter": "1",
            style: {
              flex: "0 0 auto", minWidth: "44px", padding: "0 10px 0 12px", textAlign: "right",
              color: COLORS.tertiary, opacity: 0.7, userSelect: "none", WebkitUserSelect: "none"
            }
          }, String(index + 1)),
          h("span", {
            "data-code-text": "1",
            style: {
              flex: "1 1 auto", minWidth: 0, paddingRight: "16px",
              whiteSpace: props.wrap ? "pre-wrap" : "pre",
              overflowWrap: props.wrap ? "anywhere" : "normal",
              wordBreak: props.wrap ? "break-word" : "normal"
            }
          }, content)
        );
      });
      return h("div", {
        "data-code-view": "1", "data-wrap-on": props.wrap ? "1" : "0",
        style: {
          fontFamily: MONO, fontSize: "12px", color: COLORS.text,
          minWidth: props.wrap ? "0" : "max-content"
        }
      }, rows);
    }

    function CodeBanner(props) {
      var copyPair = React.useState(false);
      var copied = copyPair[0];
      var setCopied = copyPair[1];
      function copy() {
        var text = String(props.text || "");
        function done() {
          setCopied(true);
          setTimeout(function () { setCopied(false); }, 1400);
        }
        try {
          if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(text).then(done, function () { fallbackCopy(text); done(); });
          } else { fallbackCopy(text); done(); }
        } catch (ignored) { try { fallbackCopy(text); done(); } catch (also) {} }
      }
      return h("div", {
        "data-code-banner": "1",
        style: {
          display: "flex", alignItems: "center", justifyContent: "space-between", gap: "8px",
          padding: "4px 10px 4px 12px", borderBottom: "0.5px solid " + COLORS.borderSubtle,
          color: COLORS.secondary, fontSize: "11px"
        }
      },
        h("span", { "data-code-language": "1" }, props.lang || "text"),
        h("button", {
          type: "button", "data-code-copy": "1", onClick: copy, "aria-label": t("copy"),
          title: copied ? t("copied") : t("copy"),
          style: { border: "none", background: "transparent", color: COLORS.secondary, cursor: "pointer", fontSize: "11px", display: "inline-flex", alignItems: "center", gap: "4px" }
        }, icon("IconCopyOutlineRegular", { size: 13 }), copied ? t("copied") : t("copy"))
      );
    }
    function fallbackCopy(text) {
      var area = document.createElement("textarea");
      area.value = text;
      area.setAttribute("readonly", "true");
      area.style.position = "fixed";
      area.style.opacity = "0";
      document.body.appendChild(area);
      area.select();
      try { document.execCommand("copy"); } catch (ignored) {}
      document.body.removeChild(area);
    }

    function TextBody(props) {
      var opts = {
        sessionId: props.sessionId,
        path: props.path,
        reloadToken: props.reloadToken,
        revision: props.tab.revision,
        viewerId: props.renderer.id,
        onLoaded: props.onLoaded
      };
      var pages = useTextPages(opts);
      var state = pages.state;
      var scrollRef = React.useRef(null);
      var bandPair = React.useState(null);
      var band = bandPair[0];
      var setBand = bandPair[1];
      var languageSnapshot = useLocaleSnapshot();
      var markdownLabels = React.useMemo(function () {
        return {
          code: { copyLabel: t("copy"), copiedLabel: t("copied") },
          footnotes: t("footnotes")
        };
      }, [languageSnapshot && languageSnapshot.active]);
      var lines = state.content ? state.content.split("\n").length : 0;

      function navigationFor(el) {
        return {
          revealLine: function (line) {
            revealLineIn(el, line);
          },
          restoreScroll: function (top) {
            if (el) el.scrollTop = top || 0;
          }
        };
      }
      React.useEffect(function () {
        var el = scrollRef.current;
        if (el && props.onScrollport) props.onScrollport(el, navigationFor(el));
      }, [state.status, props.renderer.id]);
      // Clear the line band when wrap/viewer changes (reference: wrap drops band).
      React.useEffect(function () { setBand(null); }, [props.wrap, props.renderer.id]);
      // Source line navigation: load pages until the requested line, then reveal.
      var revealedRef = React.useRef("");
      // A reload (revision / viewer / reloadToken) unmounts the scrollport while
      // loading; forget the previous reveal so the fresh DOM scrolls again.
      React.useEffect(function () {
        if (state.status !== "ready") {
          revealedRef.current = "";
          autoLoadsRef.current = 0;
        }
      }, [state.status]);
      var autoLoadsRef = React.useRef(0);
      var navKey = props.tab.id + ":" + (props.tab.revision || 0) + ":" + ((props.tab.params && props.tab.params.line) || 0) + ":" + props.renderer.id;
      React.useEffect(function () {
        var line = props.tab.params && props.tab.params.line;
        line = typeof line === "number" ? line : Number(line || 0);
        if (!line || !props.renderer.sourceLines) return;
        if (state.status !== "ready") return;
        if (state.endLine < line && !state.eof) {
          if (autoLoadsRef.current < 60) { autoLoadsRef.current += 1; pages.loadMore(); }
          return;
        }
        if (revealedRef.current === navKey) return;
        revealedRef.current = navKey;
        autoLoadsRef.current = 0;
        setBand({ line: line, token: Date.now() });
        revealLineIn(scrollRef.current, line);
        window.requestAnimationFrame(function () {
          revealLineIn(scrollRef.current, line);
        });
        window.setTimeout(function () { revealLineIn(scrollRef.current, line); }, 80);
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [state.status, state.endLine, state.eof, navKey, props.renderer.id]);

      if (state.status === "loading") {
        return h("div", { "data-document-preview": props.renderer.id, style: { display: "flex", flex: 1, minHeight: 0 } }, h(LoadingState, null));
      }
      if (state.status === "error") {
        return h("div", { "data-document-preview": props.renderer.id, style: { display: "flex", flex: 1, minHeight: 0 } },
          h(ErrorState, { error: state.error, path: props.path, onRetry: pages.retry, onOpenFiles: props.onOpenFiles }));
      }
      var isCode = props.renderer.id === "code";
      var isMarkdown = props.renderer.id === "markdown";
      var lang = isCode ? languageFor(props.path) : undefined;
      function onScroll(event) {
        var el = event.currentTarget;
        if (state.eof || state.loadingMore) return;
        if (el.scrollTop + el.clientHeight >= el.scrollHeight - 240) pages.loadMore();
      }
      var footer = null;
      if (!state.eof || state.loadingMore || state.moreError) {
        footer = h("div", { style: { display: "flex", justifyContent: "center", alignItems: "center", gap: "8px", padding: "10px", color: COLORS.secondary, fontSize: "12px" } },
          state.moreError
            ? h("span", { "data-load-more-error": "1", role: "alert" }, failureText(state.moreError) + " ", h("button", { type: "button", onClick: pages.loadMore, style: { cursor: "pointer" } }, t("retry")))
            : null,
          state.loadingMore ? h("span", { "data-loading-more": "1" }, t("loadingMore")) : null,
          !state.eof && !state.loadingMore ? h("button", {
            type: "button", "data-load-more": "1", onClick: pages.loadMore,
            style: { padding: "4px 12px", borderRadius: "6px", border: "0.5px solid " + COLORS.border, background: "transparent", color: COLORS.text, cursor: "pointer" }
          }, t("loadMore")) : null
        );
      }
      var header = isCode ? h(CodeBanner, { text: state.content, lang: lang || "text" }) : null;
      var body;
      if (isMarkdown) {
        body = h("div", { "data-markdown-body": "1", className: "dshr-markdown", style: { padding: "20px 24px 32px", color: COLORS.text, fontSize: "14px", lineHeight: "1.6" } },
          ui && ui.MarkdownText
            ? h(ui.MarkdownText, { text: state.content, labels: markdownLabels, variant: "body" })
            : h("pre", { style: { whiteSpace: "pre-wrap", fontFamily: "inherit", margin: 0 } }, state.content)
        );
      } else {
        body = h("div", { style: { padding: isCode ? "6px 0 12px" : "8px 0 12px" } },
          h(CodeLines, { text: state.content, lang: lang, wrap: props.wrap, band: band })
        );
      }
      return h("div", {
        "data-document-preview": props.renderer.id,
        "data-document-path": props.path,
        style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0, minWidth: 0 }
      },
        header,
        h("div", {
          ref: scrollRef,
          "data-document-scrollport": "1",
          onScroll: onScroll,
          tabIndex: 0,
          style: {
            position: "relative", flex: 1, minHeight: 0, overflow: "auto",
            background: isCode ? COLORS.codeBg : "transparent"
          }
        }, body),
        footer
      );
    }

    // ---------------------------------------------------------------------
    // Image / PDF / HTML byte renderers
    // ---------------------------------------------------------------------
    var IMAGE_MIME = {
      png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif",
      webp: "image/webp", bmp: "image/bmp", ico: "image/x-icon", svg: "image/svg+xml"
    };
    function useObjectUrl(bytes, mime) {
      var statePair = React.useState(null);
      var url = statePair[0];
      var setUrl = statePair[1];
      React.useEffect(function () {
        if (!bytes) { setUrl(null); return undefined; }
        var blob = new Blob([bytes], { type: mime });
        var next = URL.createObjectURL(blob);
        setUrl(next);
        return function () { URL.revokeObjectURL(next); };
      }, [bytes, mime]);
      return url;
    }

    function ImageBody(props) {
      var loaded = useBytes({
        sessionId: props.sessionId, path: props.path, reloadToken: props.reloadToken,
        revision: props.tab.revision, viewerId: props.renderer.id, onLoaded: props.onLoaded
      });
      var state = loaded.state;
      var imageFailedPair = React.useState(false);
      var imageFailed = imageFailedPair[0];
      var setImageFailed = imageFailedPair[1];
      var mime = IMAGE_MIME[suffixOf(props.path)] || "application/octet-stream";
      var url = useObjectUrl(state.bytes, mime);
      React.useEffect(function () { setImageFailed(false); }, [state.bytes]);
      if (state.status === "loading") return h("div", { "data-document-preview": "image", style: { display: "flex", flex: 1 } }, h(LoadingState, null));
      if (state.status === "error") return h("div", { "data-document-preview": "image", style: { display: "flex", flex: 1 } }, h(ErrorState, { error: state.error, path: props.path, onRetry: loaded.retry, onOpenFiles: props.onOpenFiles }));
      return h("div", {
        "data-document-preview": "image", "data-document-scrollport": "1",
        ref: function (el) { if (el && props.onScrollport) props.onScrollport(el, null); },
        style: { flex: 1, minHeight: 0, overflow: "auto", padding: "16px", display: "flex", alignItems: "flex-start", justifyContent: "center" }
      },
        imageFailed
          ? h(ErrorState, { error: { code: "workspace-file/image-failed", message: "" }, path: props.path, onRetry: loaded.retry, onOpenFiles: props.onOpenFiles })
          : (url ? h("img", {
            "data-image-preview": "1", src: url, alt: basenameOf(props.path),
            onError: function () { setImageFailed(true); },
            style: { display: "block", maxWidth: "100%", height: "auto", margin: "0 auto", borderRadius: "4px" }
          }) : null)
      );
    }

    function PdfBody(props) {
      var loaded = useBytes({
        sessionId: props.sessionId, path: props.path, reloadToken: props.reloadToken,
        revision: props.tab.revision, viewerId: props.renderer.id, onLoaded: props.onLoaded
      });
      var state = loaded.state;
      var url = useObjectUrl(state.bytes, "application/pdf");
      var textState = React.useState({ status: "idle", text: "", error: null });
      var textInfo = textState[0];
      var setTextInfo = textState[1];
      function extractText() {
        setTextInfo({ status: "loading", text: "", error: null });
        fetch("/v1/workspace-files/pdf-text?" + encodeQuery({ sessionId: props.sessionId, path: props.path }), { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            return response.json();
          })
          .then(function (data) { setTextInfo({ status: "ready", text: data.text || "", error: null }); })
          .catch(function (error) { setTextInfo({ status: "error", text: "", error: normalizeError(error) }); });
      }
      // Accessible text projection: fetched once the PDF bytes are available so
      // the page list stays inspectable even where the native PDF plugin does
      // not paint (the reference PDF body offers selectable text).
      React.useEffect(function () {
        if (state.status === "ready" && textInfo.status === "idle") extractText();
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [state.status]);
      if (state.status === "loading") return h("div", { "data-document-preview": "pdf", style: { display: "flex", flex: 1 } }, h(LoadingState, null));
      if (state.status === "error") return h("div", { "data-document-preview": "pdf", style: { display: "flex", flex: 1 } }, h(ErrorState, { error: state.error, path: props.path, onRetry: loaded.retry, onOpenFiles: props.onOpenFiles }));
      return h("div", {
        "data-document-preview": "pdf", "data-document-scrollport": "1",
        style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0 }
      },
        h("div", { style: { display: "flex", alignItems: "center", gap: "8px", padding: "4px 10px", borderBottom: "0.5px solid " + COLORS.borderSubtle, fontSize: "12px", color: COLORS.secondary } },
          h("span", { "data-pdf-pages-available": "1" }, props.path ? basenameOf(props.path) : ""),
          h("button", {
            type: "button", "data-pdf-extract-toggle": "1", onClick: extractText,
            style: { marginLeft: "auto", border: "0.5px solid " + COLORS.border, background: "transparent", color: COLORS.text, borderRadius: "6px", padding: "2px 8px", cursor: "pointer", fontSize: "11px" }
          }, t("pdfText"))
        ),
        h("iframe", {
          "data-pdf-frame": "1", title: basenameOf(props.path), src: url ? url + "#toolbar=1&navpanes=0&view=FitH" : "about:blank",
          style: { flex: 1, minHeight: "240px", width: "100%", border: "0", background: "#fff" }
        }),
        textInfo.status !== "idle" ? h("div", { "data-pdf-text-panel": "1", style: { maxHeight: "38%", overflow: "auto", borderTop: "0.5px solid " + COLORS.border, padding: "8px 12px", fontSize: "12px" } },
          textInfo.status === "loading" ? h("span", null, t("loading")) : null,
          textInfo.status === "error" ? h("span", { role: "alert" }, failureText(textInfo.error)) : null,
          textInfo.status === "ready" ? h("pre", { "data-pdf-text": "1", style: { margin: 0, whiteSpace: "pre-wrap", fontFamily: "inherit" } }, textInfo.text || "") : null
        ) : null
      );
    }

    function sanitizeHtml(html) {
      var doc = new DOMParser().parseFromString(String(html || ""), "text/html");
      var forbidden = {
        SCRIPT: 1, IFRAME: 1, FRAME: 1, FRAMESET: 1, OBJECT: 1, EMBED: 1, APPLET: 1, FORM: 1,
        INPUT: 1, BUTTON: 1, TEXTAREA: 1, SELECT: 1, OPTION: 1, LINK: 1, BASE: 1, META: 1,
        AUDIO: 1, VIDEO: 1, SOURCE: 1, TRACK: 1, PORTAL: 1, TEMPLATE: 1
      };
      function clean(parent) {
        if (!parent) return;
        var children = Array.prototype.slice.call(parent.children || []);
        children.forEach(function (child) {
          if (forbidden[String(child.tagName || "").toUpperCase()]) {
            if (child.parentNode) child.parentNode.removeChild(child);
            return;
          }
          Array.prototype.slice.call(child.attributes || []).forEach(function (attribute) {
            var name = attribute.name.toLowerCase();
            var value = String(attribute.value || "").trim().toLowerCase();
            if (name.indexOf("on") === 0 || name === "srcdoc" || name === "href" || name === "xlink:href" ||
                name === "formaction" || name === "action" || name === "ping" || name === "srcset" ||
                name === "http-equiv" || name === "autofocus" || name === "contenteditable") {
              child.removeAttribute(attribute.name);
              return;
            }
            if (name === "src" || name === "poster" || name === "background") {
              if (!(value.indexOf("data:") === 0 || value.indexOf("blob:") === 0 || value.indexOf("#") === 0)) {
                child.removeAttribute(attribute.name);
              }
            }
          });
          clean(child);
        });
      }
      clean(doc.head);
      clean(doc.body);
      var styles = doc.head
        ? Array.prototype.slice.call(doc.head.querySelectorAll("style")).map(function (node) { return node.outerHTML; }).join("")
        : "";
      var body = doc.body ? doc.body.innerHTML : "";
      return styles + body;
    }
    function htmlDocumentFor(src) {
      var csp = "default-src 'none'; img-src data: blob:; style-src 'unsafe-inline'; font-src data:; connect-src 'none'; script-src 'none'; frame-src 'none'; object-src 'none'; form-action 'none'; base-uri 'none'";
      return "<!doctype html><html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"" + csp + "\"></head><body>" + sanitizeHtml(src) + "</body></html>";
    }
    function HtmlBody(props) {
      var loaded = useBytes({
        sessionId: props.sessionId, path: props.path, reloadToken: props.reloadToken,
        revision: props.tab.revision, viewerId: props.renderer.id, onLoaded: props.onLoaded
      });
      var state = loaded.state;
      var doc = React.useMemo(function () {
        if (!state.bytes) return "";
        try {
          var decoded = new TextDecoder("utf-8").decode(state.bytes);
          return htmlDocumentFor(decoded);
        } catch (error) {
          return htmlDocumentFor("<pre>" + String(error && error.message || error) + "</pre>");
        }
      }, [state.bytes]);
      if (state.status === "loading") return h("div", { "data-document-preview": "html", style: { display: "flex", flex: 1 } }, h(LoadingState, null));
      if (state.status === "error") return h("div", { "data-document-preview": "html", style: { display: "flex", flex: 1 } }, h(ErrorState, { error: state.error, path: props.path, onRetry: loaded.retry, onOpenFiles: props.onOpenFiles }));
      return h("div", { "data-document-preview": "html", style: { display: "flex", flex: 1, minHeight: 0 } },
        h("iframe", {
          "data-html-preview": "1", title: "HTML preview — " + basenameOf(props.path),
          sandbox: "", srcDoc: doc,
          style: { flex: 1, width: "100%", minHeight: 0, border: "0", background: "#fff" }
        })
      );
    }

    // ---------------------------------------------------------------------
    // Delimited text (CSV / TSV) table
    // ---------------------------------------------------------------------
    function parseDelimited(text, delimiter) {
      var rows = [];
      var row = [];
      var field = "";
      var inQuotes = false;
      var index = 0;
      var length = text.length;
      while (index < length) {
        var ch = text.charAt(index);
        if (inQuotes) {
          if (ch === '"') {
            if (text.charAt(index + 1) === '"') { field += '"'; index += 2; continue; }
            inQuotes = false; index += 1; continue;
          }
          field += ch; index += 1; continue;
        }
        if (ch === '"') {
          if (field === "") { inQuotes = true; index += 1; continue; }
          throw new Error("malformed csv: quote inside unquoted field");
        }
        if (ch === delimiter) { row.push(field); field = ""; index += 1; continue; }
        if (ch === "\r") {
          if (text.charAt(index + 1) === "\n") index += 1;
          row.push(field); field = ""; rows.push(row); row = []; index += 1; continue;
        }
        if (ch === "\n") { row.push(field); field = ""; rows.push(row); row = []; index += 1; continue; }
        field += ch; index += 1;
      }
      if (inQuotes) throw new Error("malformed csv: unterminated quoted field");
      if (field !== "" || row.length > 0) { row.push(field); rows.push(row); }
      return rows;
    }
    function ExcelBody(props) {
      var pages = useTextPages({
        sessionId: props.sessionId, path: props.path, reloadToken: props.reloadToken,
        revision: props.tab.revision, viewerId: props.renderer.id, onLoaded: props.onLoaded
      });
      var state = pages.state;
      var scrollRef = React.useRef(null);
      var delimiter = suffixOf(props.path) === "tsv" ? "\t" : ",";
      var parsed = React.useMemo(function () {
        if (state.status !== "ready") return { rows: [], error: null, truncated: false };
        try {
          var rows = parseDelimited(state.content, delimiter);
          var truncated = rows.length > 5000;
          if (truncated) rows = rows.slice(0, 5000);
          rows = rows.map(function (row) { return row.length > 200 ? row.slice(0, 200) : row; });
          return { rows: rows, error: null, truncated: truncated || !state.eof };
        } catch (error) {
          return { rows: [], error: String(error && error.message || error), truncated: false };
        }
      }, [state.content, state.status, delimiter, state.eof]);
      React.useEffect(function () {
        var el = scrollRef.current;
        if (el && props.onScrollport) props.onScrollport(el, null);
      }, [state.status, props.renderer.id]);
      if (state.status === "loading") return h("div", { "data-document-preview": "excel", style: { display: "flex", flex: 1 } }, h(LoadingState, null));
      if (state.status === "error") return h("div", { "data-document-preview": "excel", style: { display: "flex", flex: 1 } }, h(ErrorState, { error: state.error, path: props.path, onRetry: pages.retry, onOpenFiles: props.onOpenFiles }));
      if (parsed.error) {
        return h("div", { "data-document-preview": "excel", style: { display: "flex", flex: 1 } },
          h(ErrorState, { error: { code: "workspace-file/malformed-table", message: parsed.error }, path: props.path, onRetry: pages.retry, onOpenFiles: props.onOpenFiles }));
      }
      var rows = parsed.rows;
      return h("div", { "data-document-preview": "excel", style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0 } },
        parsed.truncated ? h("div", { "data-excel-truncated": "1", style: { padding: "4px 10px", fontSize: "11px", color: COLORS.secondary, borderBottom: "0.5px solid " + COLORS.borderSubtle } }, t("truncatedNotice")) : null,
        h("div", { ref: scrollRef, "data-document-scrollport": "1", style: { flex: 1, minHeight: 0, overflow: "auto" } },
          h("table", {
            "data-excel-table": "1", "data-delimiter": delimiter === "\t" ? "tsv" : "csv",
            style: { borderCollapse: "collapse", fontFamily: MONO, fontSize: "12px", color: COLORS.text }
          },
            h("tbody", null, rows.map(function (row, rowIndex) {
              return h("tr", { key: rowIndex, "data-row": rowIndex + 1 },
                row.map(function (cell, cellIndex) {
                  return h("td", {
                    key: cellIndex,
                    style: { border: "0.5px solid " + COLORS.borderSubtle, padding: "3px 8px", whiteSpace: "pre-wrap", verticalAlign: "top" }
                  }, cell);
                }));
            }))
          )
        ),
        !state.eof ? h("div", { style: { display: "flex", justifyContent: "center", padding: "8px" } },
          h("button", { type: "button", "data-load-more": "1", onClick: pages.loadMore, style: { padding: "4px 12px", borderRadius: "6px", border: "0.5px solid " + COLORS.border, background: "transparent", color: COLORS.text, cursor: "pointer" } },
            state.loadingMore ? t("loadingMore") : t("loadMore"))) : null
      );
    }

    // ---------------------------------------------------------------------
    // Office preview (docx/pptx/xlsx/xls via the server's structured model)
    // ---------------------------------------------------------------------
    function OfficeBody(props) {
      var url = "/v1/workspace-files/office?" + encodeQuery({ sessionId: props.sessionId, path: props.path });
      var loader = useJsonLoader(url, [props.sessionId, props.path, props.reloadToken, props.tab.revision]);
      var state = loader.state;
      var sheetPair = React.useState(0);
      var sheetIndex = sheetPair[0];
      var setSheetIndex = sheetPair[1];
      var scrollRef = React.useRef(null);
      React.useEffect(function () {
        var el = scrollRef.current;
        if (el && props.onScrollport) props.onScrollport(el, null);
      }, [state.status]);
      React.useEffect(function () {
        if (state.status === "ready" && typeof props.onLoaded === "function") props.onLoaded(state.data && state.data.version);
      }, [state.status, state.data]);
      if (state.status === "loading") return h("div", { "data-document-preview": "office", style: { display: "flex", flex: 1 } }, h(LoadingState, null));
      if (state.status === "error") return h("div", { "data-document-preview": "office", style: { display: "flex", flex: 1 } }, h(ErrorState, { error: state.error, path: props.path, onRetry: loader.retry, onOpenFiles: props.onOpenFiles }));
      var data = state.data || {};
      if (data.kind === "spreadsheet") {
        var sheets = Array.isArray(data.sheets) ? data.sheets : [];
        var selected = sheets[Math.min(sheetIndex, Math.max(0, sheets.length - 1))] || { name: "", rows: [] };
        return h("div", { "data-document-preview": "office", "data-office-kind": "spreadsheet", style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0 } },
          h("div", { role: "tablist", "aria-label": t("sheet"), style: { display: "flex", gap: "2px", padding: "4px 8px", borderBottom: "0.5px solid " + COLORS.borderSubtle, overflowX: "auto" } },
            sheets.map(function (sheet, index) {
              return h("button", {
                key: index, type: "button", role: "tab", "data-sheet-tab": sheet.name,
                "aria-selected": index === sheetIndex ? "true" : "false",
                onClick: function () { setSheetIndex(index); },
                style: {
                  padding: "3px 10px", borderRadius: "6px", border: "none", cursor: "pointer", fontSize: "12px",
                  background: index === sheetIndex ? COLORS.active : "transparent", color: COLORS.text
                }
              }, sheet.name || (t("sheet") + " " + (index + 1)));
            })
          ),
          data.truncated ? h("div", { style: { padding: "4px 10px", fontSize: "11px", color: COLORS.secondary } }, t("truncatedNotice")) : null,
          h("div", { ref: scrollRef, "data-document-scrollport": "1", style: { flex: 1, minHeight: 0, overflow: "auto" } },
            h("table", {
              "data-excel-table": "1", "data-office-sheet": selected.name || "",
              style: { borderCollapse: "collapse", fontFamily: MONO, fontSize: "12px", color: COLORS.text }
            }, h("tbody", null, (selected.rows || []).map(function (row, rowIndex) {
              return h("tr", { key: rowIndex, "data-row": rowIndex + 1 },
                row.map(function (cell, cellIndex) {
                  return h("td", {
                    key: cellIndex,
                    style: { border: "0.5px solid " + COLORS.borderSubtle, padding: "3px 8px", whiteSpace: "pre-wrap", verticalAlign: "top" }
                  }, cell);
                }));
            })))
          )
        );
      }
      if (data.kind === "slides") {
        var slides = Array.isArray(data.slides) ? data.slides : [];
        return h("div", { "data-document-preview": "office", "data-office-kind": "slides", ref: scrollRef, "data-document-scrollport": "1", style: { flex: 1, minHeight: 0, overflow: "auto", padding: "20px 24px" } },
          slides.map(function (slide, index) {
            return h("section", {
              key: index, "data-office-slide": slide.number || index + 1,
              style: { maxWidth: "760px", margin: "0 auto 20px", padding: "20px 24px", border: "0.5px solid " + COLORS.border, borderRadius: "8px", background: COLORS.codeBg }
            },
              h("div", { style: { fontSize: "11px", textTransform: "uppercase", letterSpacing: "0.08em", color: COLORS.tertiary, marginBottom: "8px" } }, t("slide") + " " + (slide.number || index + 1)),
              (slide.paragraphs || []).map(function (paragraph, pIndex) {
                return h(pIndex === 0 ? "h2" : "p", { key: pIndex, style: { margin: pIndex === 0 ? "0 0 8px" : "4px 0", color: COLORS.text } }, paragraph);
              })
            );
          })
        );
      }
      var blocks = Array.isArray(data.blocks) ? data.blocks : [];
      return h("div", {
        "data-document-preview": "office", "data-office-kind": "document", ref: scrollRef, "data-document-scrollport": "1",
        style: { flex: 1, minHeight: 0, overflow: "auto", padding: "24px 28px" }
      },
        h("div", { style: { maxWidth: "760px", margin: "0 auto", color: COLORS.text, fontSize: "14px", lineHeight: "1.6" } },
          blocks.map(function (block, index) {
            if (block.type === "heading") {
              var level = Math.min(6, Math.max(1, Number(block.level) || 1));
              return h("h" + level, { key: index, style: { margin: "1.1em 0 0.4em", fontSize: level === 1 ? "1.7em" : "1.3em" } }, block.text);
            }
            return h("p", { key: index, style: { margin: "0 0 0.8em", whiteSpace: "pre-wrap" } }, block.text);
          })
        )
      );
    }

    // ---------------------------------------------------------------------
    // File tree + files page + guide
    // ---------------------------------------------------------------------
    function joinRoot(root, relative) {
      if (!relative) return root;
      return normalizeWorkspacePath(String(root).replace(/\/+$/, "") + "/" + relative);
    }
    function relativeToRoot(root, path) {
      var normalizedRoot = normalizeWorkspacePath(root);
      var normalizedPath = normalizeWorkspacePath(path);
      if (normalizedPath === normalizedRoot) return "";
      if (normalizedPath.indexOf(normalizedRoot + "/") === 0) return normalizedPath.slice(normalizedRoot.length + 1);
      return null;
    }
    function FileTree(props) {
      var root = props.root;
      var sessionId = props.sessionId;
      var statePair = React.useState({});
      var listings = statePair[0];
      var setListings = statePair[1];
      var expandedPair = React.useState({});
      var expanded = expandedPair[0];
      var setExpanded = expandedPair[1];
      var aliveRef = React.useRef(true);
      React.useEffect(function () {
        aliveRef.current = true;
        return function () { aliveRef.current = false; };
      }, []);

      function load(dir, force) {
        setListings(function (prev) {
          var current = prev[dir];
          if (!force && current && (current.status === "ready" || current.status === "loading")) return prev;
          var next = Object.assign({}, prev);
          next[dir] = { status: "loading", entries: [], error: null };
          return next;
        });
        fetch("/v1/workspace-files/list?" + encodeQuery({ sessionId: sessionId, path: dir }), { headers: authHeaders() })
          .then(function (response) {
            if (!response.ok) return readApiError(response).then(function (error) { throw error; });
            return response.json();
          })
          .then(function (data) {
            if (!aliveRef.current) return;
            var entries = (data.entries || []).filter(function (entry) {
              return String(entry.name || "").charAt(0) !== ".";
            });
            setListings(function (prev) {
              var next = Object.assign({}, prev);
              next[dir] = { status: "ready", entries: entries, error: null, truncated: data.truncated === true };
              return next;
            });
          })
          .catch(function (error) {
            if (!aliveRef.current) return;
            setListings(function (prev) {
              var next = Object.assign({}, prev);
              next[dir] = { status: "error", entries: [], error: normalizeError(error) };
              return next;
            });
          });
      }

      React.useEffect(function () {
        load(root, true);
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [root, sessionId, props.reloadToken]);

      // Expand ancestors of the current file and scroll it into view.
      React.useEffect(function () {
        if (!props.currentPath) return;
        var relative = relativeToRoot(root, props.currentPath);
        if (relative === null || relative === "") return;
        var parts = relative.split("/");
        var ancestors = [];
        for (var i = 1; i < parts.length; i += 1) {
          ancestors.push(joinRoot(root, parts.slice(0, i).join("/")));
        }
        if (ancestors.length === 0) return;
        setExpanded(function (prev) {
          var changed = false;
          var next = Object.assign({}, prev);
          ancestors.forEach(function (dir) { if (!next[dir]) { next[dir] = true; changed = true; } });
          return changed ? next : prev;
        });
        ancestors.forEach(function (dir) { load(dir, false); });
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [props.currentPath, root]);

      React.useEffect(function () {
        if (!props.currentPath) return;
        var timer = setTimeout(function () {
          var nodes = document.querySelectorAll('[data-file-tree] [aria-current="true"]');
          var target = null;
          for (var i = 0; i < nodes.length; i += 1) {
            if (nodes[i].getAttribute("data-tree-entry") === props.currentPath) target = nodes[i];
          }
          if (target && typeof target.scrollIntoView === "function") {
            try { target.scrollIntoView({ block: "nearest" }); } catch (ignored) {}
          }
        }, 50);
        return function () { clearTimeout(timer); };
      }, [props.currentPath, listings]);

      function renderDirectory(dir, depth) {
        var listing = listings[dir];
        var rows = [];
        if (!listing || listing.status === "loading") {
          rows.push(h("div", { key: "loading", style: { padding: "4px 10px", color: COLORS.tertiary, fontSize: "12px", paddingLeft: (10 + depth * 14) + "px" } }, t("loadingMore")));
          return rows;
        }
        if (listing.status === "error") {
          rows.push(h("div", { key: "error", role: "alert", style: { padding: "4px 10px", color: COLORS.error, fontSize: "12px", paddingLeft: (10 + depth * 14) + "px" } },
            t("treeError"),
            h("button", { type: "button", onClick: function () { load(dir, true); }, style: { marginLeft: "6px", cursor: "pointer" } }, t("retry"))
          ));
          return rows;
        }
        if (listing.entries.length === 0) {
          rows.push(h("div", { key: "empty", style: { padding: "4px 10px", color: COLORS.tertiary, fontSize: "12px", paddingLeft: (10 + depth * 14) + "px" } }, t("emptyFolder")));
          return rows;
        }
        listing.entries.forEach(function (entry) {
          var isDir = entry.kind === "directory";
          var open = !!expanded[entry.path];
          var current = !isDir && props.currentPath && normalizeWorkspacePath(props.currentPath) === normalizeWorkspacePath(entry.path);
          var interactive = isDir || entry.kind === "file";
          var row = h("button", {
            key: entry.path,
            type: "button",
            role: "treeitem",
            "data-tree-entry": entry.path,
            "data-kind": entry.kind,
            "aria-level": depth + 1,
            "aria-expanded": isDir ? (open ? "true" : "false") : undefined,
            "aria-current": current ? "true" : undefined,
            disabled: !interactive,
            title: entry.relativePath || entry.path,
            onClick: function () {
              if (isDir) {
                setExpanded(function (prev) {
                  var next = Object.assign({}, prev);
                  if (next[entry.path]) delete next[entry.path];
                  else { next[entry.path] = true; load(entry.path, false); }
                  return next;
                });
              } else if (entry.kind === "file") {
                props.onOpen(entry.path, entry);
              }
            },
            style: {
              display: "flex", alignItems: "center", gap: "5px", width: "100%", textAlign: "left",
              padding: "3px 8px 3px " + (8 + depth * 14) + "px", border: "none", borderRadius: "5px",
              background: current ? COLORS.active : "transparent", color: entry.kind === "other" ? COLORS.tertiary : COLORS.text,
              cursor: interactive ? "pointer" : "default", fontSize: "12.5px", opacity: entry.kind === "other" ? 0.6 : 1
            }
          },
            h("span", { "aria-hidden": "true", style: { width: "12px", flexShrink: 0, color: COLORS.tertiary, fontSize: "10px" } }, isDir ? (open ? "▾" : "▸") : ""),
            entry.kind === "file" && ui && ui.FileTypeIcon ? h(ui.FileTypeIcon, { path: entry.name, size: 14 }) : null,
            isDir && !(ui && ui.FileTypeIcon) ? null : null,
            h("span", { style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } }, entry.name)
          );
          rows.push(row);
          if (isDir && open) rows = rows.concat(renderDirectory(entry.path, depth + 1));
        });
        return rows;
      }

      return h("div", {
        "data-file-tree": "1", role: "tree", "aria-label": t("files"),
        style: { flex: 1, minHeight: 0, overflow: "auto", padding: "6px 6px 12px", display: "flex", flexDirection: "column", gap: "1px", fontSize: "12.5px" }
      }, renderDirectory(root, 0));
    }

    function workspaceRootFor(sessionId) {
      try {
        var snapshot = environment.sessions.list.getSnapshot();
        var session = snapshot && snapshot.byId ? snapshot.byId[sessionId] : null;
        if (session && session.cwd) return session.cwd;
        if (snapshot && snapshot.projectionsBySession && snapshot.projectionsBySession[sessionId]) {
          var values = snapshot.projectionsBySession[sessionId].values;
          if (values && typeof values.workingDirectory === "string") return values.workingDirectory;
        }
      } catch (ignored) {}
      return hostFacts.workspace || "";
    }

    function FilesGuide(props) {
      return h("div", {
        "data-files-guide": "1",
        style: { flex: 1, minHeight: 0, overflow: "auto", display: "flex", alignItems: "center", justifyContent: "center", padding: "24px" }
      },
        h("div", { style: { maxWidth: "360px", textAlign: "center", color: COLORS.secondary, display: "flex", flexDirection: "column", alignItems: "center", gap: "12px" } },
          icon("IconFolderOpenOutlineRegular", { size: 40 }),
          h("div", { style: { fontSize: "15px", color: COLORS.text, fontWeight: 600 } }, t("guideTitle")),
          h("div", null, t("guideBody")),
          h("button", {
            type: "button", "data-open-files": "1",
            onClick: function () { controller.openTab("files", { sessionId: props.sessionId }); },
            style: { padding: "6px 14px", borderRadius: "8px", border: "0.5px solid " + COLORS.border, background: COLORS.hover, color: COLORS.text, cursor: "pointer", fontSize: "13px" }
          }, t("browse")),
          h("div", { style: { fontSize: "12px", color: COLORS.tertiary, lineHeight: 1.5 } }, t("guideTip"))
        )
      );
    }

    function FilesPage(props) {
      var reloadPair = React.useState(0);
      var reloadToken = reloadPair[0];
      var setReloadToken = reloadPair[1];
      var workspaceRoot = workspaceRootFor(props.sessionId);
      var requestedRoot = props.tab.params && typeof props.tab.params.path === "string" ? props.tab.params.path : "";
      var root = workspaceRoot;
      if (requestedRoot) {
        var normalizedRoot = normalizeWorkspacePath(requestedRoot);
        root = isAbsoluteWorkspacePath(normalizedRoot)
          ? normalizedRoot
          : normalizeWorkspacePath(joinRoot(workspaceRoot, normalizedRoot));
      }
      var currentPath = props.surface && props.surface.activeTabId
        ? (props.surface.tabs.find(function (tab) { return tab.id === props.surface.activeTabId; }) || {}).path || ""
        : "";
      // The active tab is the files page itself, so currentPath is empty here;
      // remember the last opened file for the aria-current highlight.
      var lastFile = props.tab.params && props.tab.params.lastFile ? props.tab.params.lastFile : "";
      return h("div", { "data-files-page": "1", style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0 } },
        h("div", { style: { display: "flex", alignItems: "center", gap: "8px", padding: "4px 10px", borderBottom: "0.5px solid " + COLORS.borderSubtle, fontSize: "12px", color: COLORS.secondary, minHeight: "30px" } },
          h("span", { "data-files-root": "1", title: root, style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", flex: 1, direction: "rtl", textAlign: "left" } }, root || t("files")),
          h("button", { type: "button", "aria-label": t("reload"), title: t("reload"), onClick: function () { setReloadToken(function (value) { return value + 1; }); }, style: buttonStyle(false) }, icon("IconRefreshOutlineRegular", { size: 15 }))
        ),
        h(FileTree, {
          sessionId: props.sessionId,
          root: root,
          currentPath: lastFile,
          reloadToken: reloadToken,
          onOpen: props.onOpenFile
        })
      );
    }

    // ---------------------------------------------------------------------
    // Document preview shell (toolbar, loading/error/unsupported, changed)
    // ---------------------------------------------------------------------
    function PathLabel(props) {
      var path = String(props.path || "");
      var normalized = normalizeSlashes(path);
      var slash = normalized.lastIndexOf("/");
      var directory = slash >= 0 ? normalized.slice(0, slash + 1) : "";
      var base = slash >= 0 ? normalized.slice(slash + 1) : normalized;
      return h("span", {
        "data-path-label": "1", title: path,
        style: { flex: 1, minWidth: 0, overflow: "hidden", display: "flex", alignItems: "baseline", whiteSpace: "nowrap" }
      },
        h("span", { style: { color: COLORS.tertiary, overflow: "hidden", textOverflow: "ellipsis", direction: "rtl", textAlign: "left", flex: "0 1 auto", minWidth: 0 } }, directory),
        h("span", { style: { color: COLORS.text, flexShrink: 0, maxWidth: "60%", overflow: "hidden", textOverflow: "ellipsis" } }, base)
      );
    }

    function BrowserPage(props) {
      var url = String((props.tab && props.tab.params && props.tab.params.url) || "");
      var safe = /^https?:\/\//i.test(url) ? url : "about:blank";
      return h("div", { "data-browser-tab": "true", style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0, minWidth: 0 } },
        h("div", { style: { display: "flex", alignItems: "center", gap: "8px", padding: "6px 10px", borderBottom: "0.5px solid " + (COLORS.border || "transparent"), fontSize: "12px" } },
          h("span", { style: { flex: 1, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }, title: safe }, safe),
          h("button", { type: "button", "data-browser-open-external": "true", onClick: function () { if (/^https?:\/\//i.test(url)) window.open(url, "_blank", "noopener,noreferrer"); } }, "Open externally")
        ),
        h("iframe", { src: safe, title: "Browser", "data-browser-frame": "true", referrerPolicy: "no-referrer", sandbox: "allow-scripts allow-same-origin allow-forms allow-popups", style: { flex: 1, width: "100%", border: 0, background: "#fff" } })
      );
    }

    function DocumentPreview(props) {
      var tab = props.tab;
      var sessionId = props.sessionId;
      var candidates = React.useMemo(function () { return candidatesFor(tab.path); }, [tab.path]);
      var selected = null;
      if (candidates.length > 0) {
        selected = candidates.find(function (candidate) { return candidate.id === tab.viewerId; }) || candidates[0];
      }
      var reloadPair = React.useState(0);
      var reloadToken = reloadPair[0];
      var setReloadToken = reloadPair[1];
      var versionPair = React.useState(null);
      var version = versionPair[0];
      var setVersion = versionPair[1];
      var changedPair = React.useState(false);
      var changed = changedPair[0];
      var setChanged = changedPair[1];
      var scrollportRef = React.useRef(null);
      var navigationRef = React.useRef(null);
      var pendingScrollRef = React.useRef(null);
      var unmountedRef = React.useRef(false);
      React.useEffect(function () {
        unmountedRef.current = false;
        return function () { unmountedRef.current = true; };
      }, []);

      function onLoaded(nextVersion) {
        if (unmountedRef.current) return;
        setVersion(nextVersion || null);
        setChanged(false);
        if (pendingScrollRef.current !== null) {
          var top = pendingScrollRef.current;
          pendingScrollRef.current = null;
          window.requestAnimationFrame(function () {
            var el = scrollportRef.current;
            if (el) el.scrollTop = top;
          });
        }
      }
      function onScrollport(el, navigation) {
        scrollportRef.current = el;
        navigationRef.current = navigation;
        if (el && !el.__dshrNavigation) el.__dshrNavigation = navigation || null;
      }
      function reload() {
        if (scrollportRef.current) pendingScrollRef.current = scrollportRef.current.scrollTop;
        setChanged(false);
        setReloadToken(function (value) { return value + 1; });
      }
      function selectViewer(event) {
        var id = event.target.value;
        tab.viewerId = id;
        setChanged(false);
        persist(loadSurface(sessionId));
        notify();
      }
      function toggleWrap() {
        tab.wrap = tab.wrap === false;
        persist(loadSurface(sessionId));
        notify();
      }
      function toggleNavigator() {
        controller.setNavigatorOpen(!props.surface.navigatorOpen);
      }
      // Directory handoff (R1 A-14): open the files page rooted at the folder
      // the not-regular-file error named. `replaceTab` follows the reference
      // `tab.actions.openTab('files', { params: { path }, replaceTab: true })`;
      // an existing files page is reused and re-rooted by controller.openTab.
      function openFolderHandoff() {
        controller.openTab("files", {
          sessionId: sessionId,
          params: Object.assign({}, tab.params || {}, { path: tab.path, lastFile: "" }),
          replaceTab: tab.id
        });
      }

      // Auto refresh signal: a cheap version poll drives the changed banner.
      // It also checks when the window regains focus or the tab becomes
      // visible, so a background-throttled timer never hides a disk change.
      React.useEffect(function () {
        if (!selected) return undefined;
        var disposed = false;
        function probe() {
          fetch("/v1/workspace-files/changes?" + encodeQuery({ sessionId: sessionId, path: tab.path }), { headers: authHeaders() })
            .then(function (response) { return response.ok ? response.json() : null; })
            .then(function (data) {
              if (!data || disposed || unmountedRef.current) return;
              if (version !== null && data.version && data.version !== version) setChanged(true);
            })
            .catch(function () {});
        }
        var timer = setInterval(probe, 2500);
        window.addEventListener("focus", probe);
        if (typeof document !== "undefined") document.addEventListener("visibilitychange", probe);
        return function () {
          disposed = true;
          clearInterval(timer);
          window.removeEventListener("focus", probe);
          if (typeof document !== "undefined") document.removeEventListener("visibilitychange", probe);
        };
      }, [sessionId, tab.path, version, selected]);

      if (!selected) {
        return h("div", { "data-document-preview": "unsupported", "data-document-path": tab.path, style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0 } },
          h(UnsupportedState, { path: tab.path })
        );
      }

      var wrap = tab.wrap !== false;
      var renderer = selected;
      var body;
      var commonProps = {
        sessionId: sessionId, path: tab.path, tab: tab, renderer: renderer, wrap: wrap,
        reloadToken: reloadToken, onLoaded: onLoaded, onScrollport: onScrollport,
        onOpenFiles: openFolderHandoff
      };
      if (renderer.id === "image") body = h(ImageBody, commonProps);
      else if (renderer.id === "pdf") body = h(PdfBody, commonProps);
      else if (renderer.id === "html") body = h(HtmlBody, commonProps);
      else if (renderer.id === "excel") body = h(ExcelBody, commonProps);
      else if (renderer.id === "office") body = h(OfficeBody, commonProps);
      else body = h(TextBody, commonProps);

      return h("div", {
        "data-document-preview-root": "1", "data-document-renderer": renderer.id, "data-document-path": tab.path,
        style: { display: "flex", flexDirection: "column", flex: 1, minHeight: 0, minWidth: 0 }
      },
        h("div", {
          "data-document-toolbar": "1",
          style: {
            display: "flex", alignItems: "center", gap: "4px", padding: "3px 8px",
            borderBottom: "0.5px solid " + COLORS.borderSubtle, minHeight: "32px", fontSize: "12px"
          }
        },
          h(PathLabel, { path: tab.path }),
          candidates.length > 1 ? h("select", {
            "aria-label": t("openWith"), "data-viewer-select": "1", value: renderer.id,
            title: rendererTitle(renderer),
            onChange: selectViewer,
            style: {
              maxWidth: "110px", fontSize: "11px", color: COLORS.text, background: "transparent",
              border: "0.5px solid " + COLORS.border, borderRadius: "6px", padding: "2px 4px", flexShrink: 0
            }
          }, candidates.map(function (candidate) {
            return h("option", { key: candidate.id, value: candidate.id }, rendererTitle(candidate));
          })) : null,
          renderer.wrap ? h("button", {
            type: "button", "aria-label": t("wrap"), "aria-pressed": wrap ? "true" : "false",
            title: t("wrap"), "data-wrap-toggle": "1", onClick: toggleWrap, style: buttonStyle(wrap)
          }, icon("IconWrapLinesOutlineRegular", { size: 15 })) : null,
          h("button", {
            type: "button", "aria-label": t("navigator"), "aria-pressed": props.surface.navigatorOpen ? "true" : "false",
            title: t("navigator"), "data-navigator-toggle": "1", onClick: toggleNavigator, style: buttonStyle(props.surface.navigatorOpen)
          }, icon("IconFolderOpenOutlineRegular", { size: 15 })),
          h("button", {
            type: "button", "aria-label": t("reload"), title: t("reload"), "data-reload": "1",
            onClick: reload, style: buttonStyle(false)
          }, icon("IconRefreshOutlineRegular", { size: 15 }))
        ),
        changed ? h("div", {
          "data-document-changed": "1", role: "status",
          style: { display: "flex", alignItems: "center", gap: "8px", padding: "4px 10px", fontSize: "12px", background: COLORS.hover, color: COLORS.text }
        },
          h("span", null, t("changed")),
          h("button", { type: "button", "data-reload-now": "1", onClick: reload, style: { marginLeft: "auto", padding: "2px 8px", borderRadius: "6px", border: "0.5px solid " + COLORS.border, background: "transparent", color: COLORS.text, cursor: "pointer", fontSize: "11px" } }, t("reloadNow"))
        ) : null,
        body
      );
    }

    // ---------------------------------------------------------------------
    // Right sidebar shell: tab strip + navigator + body
    // ---------------------------------------------------------------------
    function TabStrip(props) {
      var surface = props.surface;
      var fullscreen = props.fullscreen;
      var tabs = surface.tabs;
      function onKeyDown(event) {
        if (event.key !== "ArrowLeft" && event.key !== "ArrowRight" && event.key !== "Home" && event.key !== "End") return;
        var index = tabs.findIndex(function (tab) { return tab.id === surface.activeTabId; });
        if (index < 0) return;
        var next = index;
        if (event.key === "ArrowLeft") next = (index - 1 + tabs.length) % tabs.length;
        if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
        if (event.key === "Home") next = 0;
        if (event.key === "End") next = tabs.length - 1;
        event.preventDefault();
        controller.focus(tabs[next].id);
        window.requestAnimationFrame(function () {
          var el = document.getElementById("dshr-rightbar-tab-" + tabs[next].id);
          if (el) el.focus();
        });
      }
      return h("div", {
        role: "tablist", "aria-label": "Right sidebar tabs", "data-sidebar-right-tabstrip": "1",
        onKeyDown: onKeyDown,
        style: {
          display: "flex", alignItems: "center", gap: "3px", padding: "4px 6px",
          borderBottom: "0.5px solid " + COLORS.border, minHeight: "36px", overflow: "hidden"
        }
      },
        tabs.map(function (tab) {
          var active = tab.id === surface.activeTabId;
          var closable = !(tab.kind === "guide" && tabs.length === 1);
          return h("div", {
            key: tab.id, "data-tab-chip": tab.id, "data-tab-kind": tab.kind,
            style: {
              display: "flex", alignItems: "center", gap: "2px", minWidth: 0, maxWidth: "190px", flex: "0 1 auto",
              borderRadius: "7px", background: active ? COLORS.active : "transparent", padding: "0 2px 0 0"
            }
          },
            h("button", {
              type: "button", role: "tab", id: "dshr-rightbar-tab-" + tab.id,
              "aria-selected": active ? "true" : "false",
              "aria-controls": "dshr-rightbar-tabpanel",
              "data-tab-id": tab.id, "data-tab-title": tab.title, "data-tab-kind": tab.kind, title: tab.kind === "file" ? tab.path : tab.title,
              onClick: function () { controller.focus(tab.id); },
              onAuxClick: function (event) { if (event.button === 1 && closable) controller.close(tab.id); },
              style: {
                display: "flex", alignItems: "center", gap: "5px", minWidth: 0, padding: "5px 6px",
                border: "none", background: "transparent", color: active ? COLORS.text : COLORS.secondary,
                cursor: "pointer", fontSize: "12px", borderRadius: "7px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"
              }
            }, h("span", { style: { overflow: "hidden", textOverflow: "ellipsis" } }, tab.title || basenameOf(tab.path) || tab.kind)),
            closable ? h("button", {
              type: "button", "aria-label": t("closeTab"), title: t("closeTab"), "data-tab-close": tab.id,
              onClick: function (event) { event.stopPropagation(); controller.close(tab.id); },
              style: { display: "inline-flex", alignItems: "center", justifyContent: "center", width: "18px", height: "18px", border: "none", borderRadius: "4px", background: "transparent", color: COLORS.secondary, cursor: "pointer", flexShrink: 0, padding: 0 }
            }, icon("IconCloseOutlineRegular", { size: 12 })) : null
          );
        }),
        h("button", {
          type: "button", "aria-label": t("addTab"), title: t("addTab"), "data-add-tab": "1",
          onClick: function () { controller.openTab("guide"); },
          style: buttonStyle(false)
        }, h("span", { "aria-hidden": "true", style: { fontSize: "16px", lineHeight: 1 } }, "+")),
        h("span", { style: { flex: 1 } }),
        h("button", {
          type: "button", "aria-label": fullscreen ? t("exitFullscreen") : t("fullscreen"),
          title: fullscreen ? t("exitFullscreen") : t("fullscreen"),
          "aria-pressed": (surface.presentation === "fullscreen") ? "true" : "false",
          "data-fullscreen-toggle": "1",
          onClick: function () {
            if (surface.presentation === "fullscreen") controller.exitFullscreen();
            else controller.enterFullscreen();
          },
          style: buttonStyle(surface.presentation === "fullscreen")
        }, icon("IconFullscreenOutlineRegular", { size: 15 })),
        h("button", {
          type: "button", "aria-label": t("closeSidebar"), title: t("closeSidebar"), "data-collapse-sidebar": "1",
          onClick: function () { controller.collapse(); }, style: buttonStyle(false)
        }, h("span", { "aria-hidden": "true", style: { display: "inline-flex", transform: "scaleX(-1)" } }, icon("IconPanelLeftOutlineRegular", { size: 15 })))
      );
    }

    function isMacPlatform() {
      try { return /mac/i.test(String((typeof navigator !== "undefined" && navigator.platform) || "")); } catch (ignored) { return false; }
    }
    function isWindowsPlatform() {
      try { return /win/i.test(String((typeof navigator !== "undefined" && navigator.platform) || "")); } catch (ignored) { return false; }
    }
    function isEditableTarget(target) {
      if (!target || !target.closest) return false;
      try { return !!target.closest("input, textarea, select, [contenteditable=true]"); } catch (ignored) { return false; }
    }

    function RightSidebar(props) {
      useReactStoreSnapshot();
      useLocaleSnapshot();
      var sessionId = useMainSessionId();
      var widthPair = React.useState(typeof window !== "undefined" ? window.innerWidth : 1280);
      // The frame prop can lag a viewport resize in a busy shell; the live
      // window width is authoritative for the <768px auto-fullscreen rule.
      var liveWindowWidth = typeof window !== "undefined" ? window.innerWidth : 1280;
      var viewportWidth = Math.min(
        typeof props.viewportWidth === "number" ? props.viewportWidth : liveWindowWidth,
        liveWindowWidth
      );
      var lastViewportRef = React.useRef(liveWindowWidth);
      lastViewportRef.current = liveWindowWidth;
      React.useEffect(function () {
        function sync() {
          if (typeof window === "undefined") return;
          if (window.innerWidth !== lastViewportRef.current) {
            lastViewportRef.current = window.innerWidth;
            widthPair[1](window.innerWidth);
          }
        }
        window.addEventListener("resize", sync);
        // Some embedded/emulated webviews change innerWidth without dispatching
        // a resize event; a light poll keeps the auto-fullscreen rule honest.
        var timer = setInterval(sync, 400);
        return function () {
          window.removeEventListener("resize", sync);
          clearInterval(timer);
        };
      }, []);
      var surface = sessionId ? loadSurface(sessionId) : null;
      var expanded = !!(surface && surface.expanded);
      var autoFullscreen = viewportWidth < 768;
      var fullscreen = expanded && (autoFullscreen || surface.presentation === "fullscreen");
      var track = expanded && !autoFullscreen;
      if (typeof window !== "undefined") {
        window.__dshrSidebarDebug = {
          propViewport: props.viewportWidth,
          liveWindowWidth: liveWindowWidth,
          viewportWidth: viewportWidth,
          expanded: expanded,
          fullscreen: fullscreen,
          at: Date.now()
        };
      }

      var currentLayoutEpoch = layoutEpoch;
      React.useEffect(function () {
        var layout = attachedLayout || (ctx && typeof ctx.get === "function" ? ctx.get("layout") : null);
        if (!layout) {
          var retry = setTimeout(function () {
            try {
              var candidate = ctx && typeof ctx.get === "function" ? ctx.get("layout") : null;
              if (candidate) attachLayout(candidate);
            } catch (ignored) {}
          }, 150);
          return function () { clearTimeout(retry); };
        }
        try {
          if (expanded) layout.openRightbar(track, fullscreen);
          else layout.closeRightbar();
        } catch (ignored) {}
      }, [expanded, track, fullscreen, viewportWidth, currentLayoutEpoch]);

      // Escape closes the file navigator unless a renderer (or an open native
      // control) already consumed the key. R1 A-21.
      var navigatorOpen = !!(surface && surface.expanded && surface.navigatorOpen);
      React.useEffect(function () {
        if (!navigatorOpen) return undefined;
        function onEscape(event) {
          if (event.key !== "Escape" || event.defaultPrevented || event.isComposing) return;
          if (isEditableTarget(event.target)) return;
          controller.setNavigatorOpen(false);
        }
        window.addEventListener("keydown", onEscape);
        return function () { window.removeEventListener("keydown", onEscape); };
      }, [navigatorOpen]);

      // Basic reference shortcuts for the web presentation (reference web
      // defaults are macOS/Windows; dshr also enables them on Linux web):
      //   primary+shift+B  toggle right sidebar
      //   primary+alt+P    workspace files page
      //   primary+alt+Enter fullscreen presentation
      //   primary+alt+W    close the focused right-sidebar tab
      //   primary+alt+R    reload the active preview
      React.useEffect(function () {
        if (!sessionId) return undefined;
        function onShortcut(event) {
          if (event.defaultPrevented || event.isComposing || event.repeat) return;
          var primary = isMacPlatform() ? event.metaKey : event.ctrlKey;
          if (!primary) return;
          var key = String(event.key || "").toLowerCase();
          var alt = event.altKey === true;
          var shift = event.shiftKey === true;
          var sidebar = loadSurface(sessionId);
          if (!sidebar) return;
          var inSidebar = !!(event.target && event.target.closest && event.target.closest("[data-sidebar-right]"));
          function claim() { event.preventDefault(); event.stopPropagation(); }
          if (key === "b" && shift && !alt) {
            if (isEditableTarget(event.target)) return;
            claim();
            controller.toggleExpanded();
            return;
          }
          if (key === "p" && alt && !shift) {
            claim();
            controller.openTab("files", { sessionId: sessionId });
            return;
          }
          if (key === "enter" && alt && !shift) {
            claim();
            if (controller.isFullscreen()) controller.exitFullscreen();
            else controller.enterFullscreen();
            return;
          }
          if (!sidebar.expanded || !inSidebar) return;
          if (key === "w" && alt && !shift) {
            claim();
            if (sidebar.activeTabId) controller.close(sidebar.activeTabId);
            return;
          }
          if (key === "r" && alt && !shift) {
            claim();
            var reloadButton = document.querySelector("[data-sidebar-right] [data-reload]");
            if (reloadButton && typeof reloadButton.click === "function") reloadButton.click();
          }
        }
        window.addEventListener("keydown", onShortcut);
        return function () { window.removeEventListener("keydown", onShortcut); };
      }, [sessionId]);

      if (!sessionId || !surface || !expanded) return null;
      var activeTab = surface.tabs.find(function (tab) { return tab.id === surface.activeTabId; }) || surface.tabs[0];
      if (!activeTab) return null;
      var root = workspaceRootFor(sessionId);
      function openFromTree(filePath) {
        // Navigator beside a preview replaces the preview tab (reference
        // `replaceTab: true`); the files page opens a new tab instead.
        var address = fileAddressFor(sessionId, root, filePath);
        if (activeTab.kind === "file") controller.openResource(address, { replaceTab: activeTab.id });
        else controller.openResource(address);
      }
      function openFromFilesPage(filePath) {
        var address = fileAddressFor(sessionId, root, filePath);
        controller.openResource(address);
        // Remember the last opened file for the aria-current highlight.
        var updated = loadSurface(sessionId);
        var filesTab = updated.tabs.find(function (tab) { return tab.kind === "files"; });
        if (filesTab) { filesTab.params = Object.assign({}, filesTab.params || {}, { lastFile: normalizeWorkspacePath(filePath) }); persist(updated); notify(); }
      }
      var body;
      if (activeTab.kind === "guide") body = h(FilesGuide, { key: activeTab.id, sessionId: sessionId, surface: surface });
      else if (activeTab.kind === "files") body = h(FilesPage, { key: activeTab.id, sessionId: sessionId, tab: activeTab, surface: surface, onOpenFile: openFromFilesPage });
      else if (activeTab.kind === "browser") body = h(BrowserPage, { key: activeTab.id, tab: activeTab });
      else body = h(DocumentPreview, { key: activeTab.id, sessionId: sessionId, tab: activeTab, surface: surface });

      return h("div", {
        "data-sidebar-right": "1",
        "data-session-id": sessionId,
        "data-presentation": fullscreen ? "fullscreen" : "push",
        "data-sidebar-expanded": "true",
        "data-viewport-width": String(viewportWidth),
        "data-window-width": String(liveWindowWidth),
        style: {
          display: "flex", flexDirection: "column", height: "100%", width: "100%",
          minWidth: 0, minHeight: 0, overflow: "hidden", background: COLORS.bg || "var(--dsw-alias-bg-base, transparent)",
          color: COLORS.text, fontSize: "13px"
        }
      },
        h(TabStrip, { surface: surface, fullscreen: fullscreen }),
        h("div", { id: "dshr-rightbar-tabpanel", role: "tabpanel", "aria-label": activeTab.title, style: { display: "flex", flex: 1, minHeight: 0, minWidth: 0 } },
          surface.navigatorOpen && activeTab.kind !== "files" ? h("div", {
            "data-sidebar-navigator": "1",
            style: { width: "260px", maxWidth: "55%", flexShrink: 0, borderRight: "0.5px solid " + COLORS.border, display: "flex", flexDirection: "column", minHeight: 0 }
          },
            h("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between", padding: "4px 8px", fontSize: "11px", color: COLORS.secondary, borderBottom: "0.5px solid " + COLORS.borderSubtle } },
              h("span", { style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }, title: root }, basenameOf(root) || t("files")),
              h("button", {
                type: "button", "aria-label": t("navigator"), title: t("navigator"),
                onClick: function () { controller.setNavigatorOpen(false); },
                style: buttonStyle(false)
              }, icon("IconCloseOutlineRegular", { size: 12 }))
            ),
            h(FileTree, { sessionId: sessionId, root: root, currentPath: activeTab.path, onOpen: openFromTree })
          ) : null,
          h("div", { style: { display: "flex", flexDirection: "column", flex: 1, minWidth: 0, minHeight: 0 } }, body)
        )
      );
    }

    function useMainSessionId() {
      return React.useSyncExternalStore(
        function (listener) {
          if (environment && environment.main && typeof environment.main.subscribe === "function") return environment.main.subscribe(listener);
          return function () {};
        },
        function () { return currentSessionId(); }
      );
    }
    function useReactStoreSnapshot() {
      return React.useSyncExternalStore(subscribeStore, getStoreSnapshot);
    }

    function ExpandButton() {
      useReactStoreSnapshot();
      var sessionId = useMainSessionId();
      if (!sessionId) return null;
      var surface = loadSurface(sessionId);
      if (surface.expanded) return null;
      return h("button", {
        type: "button", "aria-label": t("openSidebar"), title: t("openSidebar"), "data-rightbar-expand": "1",
        onClick: function () { controller.expand(); },
        style: {
          display: "inline-flex", alignItems: "center", justifyContent: "center", width: "28px", height: "28px",
          borderRadius: "8px", border: "none", background: "transparent", color: "inherit", cursor: "pointer"
        }
      }, h("span", { "aria-hidden": "true", style: { display: "inline-flex", transform: "scaleX(-1)" } }, icon("IconPanelLeftOutlineRegular", { size: 16 })));
    }

    // ---------------------------------------------------------------------
    // Static styles (spinner, line band, markdown safety)
    // ---------------------------------------------------------------------
    if (typeof document !== "undefined" && !document.getElementById("dshr-file-sidebar-style")) {
      var style = document.createElement("style");
      style.id = "dshr-file-sidebar-style";
      style.textContent = [
        "@keyframes dshr-sidebar-spin{to{transform:rotate(360deg)}}",
        "@keyframes dshr-line-band{0%{background-color:rgba(91,124,250,0.32)}30%{background-color:rgba(91,124,250,0.28)}100%{background-color:transparent}}",
        "@media (prefers-reduced-motion: reduce){[data-sidebar-right] *{animation-duration:0.001ms !important;animation-iteration-count:1 !important}}",
        "[data-sidebar-right] button:focus-visible,[data-sidebar-right] select:focus-visible,[data-sidebar-right] [tabindex]:focus-visible{outline:1.5px solid var(--dsw-alias-brand-primary,#5b7cfa);outline-offset:1px}",
        "[data-sidebar-right] [data-tree-entry]:hover:not(:disabled){background:var(--dsw-alias-bg-hover,rgba(127,127,127,0.14))}",
        "[data-sidebar-right] iframe{background:#fff}",
        "[data-files-guide],[data-document-preview-root]{min-width:0}"
      ].join("\\n");
      (document.head || document.documentElement).appendChild(style);
    }

    // Register the built-in tab types through the public registry (same shape
    // as the reference packages: guide, files page and the text fallback).
    tabsRegistry.register({
      id: "@deepseek-ai/dsh-client-ui-sidebar-right/guide", kind: "guide",
      title: function () { return t("guideTitle"); }, priority: "builtin", canOpen: function () { return false; }
    });
    // Official ui-chat LinkOpening row checks that the `browser` tab type
    // exists; its In-App Sidebar option opens an http(s) link here.
    tabsRegistry.register({
      id: "@deepseek-ai/dsh-client-ui-sidebar-browser/browser", kind: "browser",
      title: function () { return "Browser"; }, priority: "builtin",
      patterns: ["https?://[\\s\\S]+"],
      canOpen: function (address) { return /^https?:\/\//.test(String(address || "")); },
      guide: [{ id: "browser", label: function () { return "Open in browser tab"; }, open: function (params) { return controller.openTab("browser", { params: params || {} }); } }]
    });
    tabsRegistry.register({
      id: "@deepseek-ai/dsh-client-ui-sidebar-files/files", kind: "files",
      title: function () { return t("files"); }, priority: "builtin",
      guide: [{ id: "files", label: function () { return t("browse"); }, open: function () { return controller.openTab("files"); } }]
    });
    tabsRegistry.register({
      id: "@deepseek-ai/dsh-client-ui-sidebar-documentpreview", kind: "text",
      patterns: ["dsh-resource://file/[\\s\\S]+"], priority: "fallback",
      canOpen: function (address) {
        var parsed = parseFileAddress(address);
        return !!(parsed && parsed.type === "file" && parsed.scope === "session");
      },
      title: function (address) {
        var parsed = parseFileAddress(address);
        return parsed ? basenameOf(parsed.path) : "File";
      }
    });

    var layoutEpoch = 0;
    function attachLayout(layout) {
      attachedLayout = layout || null;
      layoutEpoch += 1;
      notify();
      // The layout service can arrive after the first render (and after the
      // restored surface already expanded). Apply the presentation now so a
      // reload always reopens the rightbar track.
      if (attachedLayout) {
        try {
          var surface = currentSurface();
          if (surface && surface.expanded) {
            var auto = isNarrow();
            attachedLayout.openRightbar(!auto, auto || surface.presentation === "fullscreen");
          } else {
            attachedLayout.closeRightbar();
          }
        } catch (ignored) {}
      }
    }
    // The layout service arrives after this module is constructed.
    try {
      if (ctx && typeof ctx.get === "function") {
        var existing = ctx.get("layout");
        if (existing) attachedLayout = existing;
      }
    } catch (ignored) {}

    return {
      service: controller,
      tabs: tabsRegistry,
      RightSidebar: RightSidebar,
      ExpandButton: ExpandButton,
      attachLayout: attachLayout,
      api: {
        parseFileAddress: parseFileAddress,
        fileAddressFor: fileAddressFor,
        candidatesFor: candidatesFor,
        sanitizeHtml: sanitizeHtml,
        htmlDocumentFor: htmlDocumentFor,
        parseDelimited: parseDelimited,
        rendererIds: RENDERERS.map(function (renderer) { return renderer.id; }),
        unviewable: UNVIEWABLE_BINARY.slice(),
        fileClosedHandler: controller.registerCloseHandler
      }
    };
  };
})();

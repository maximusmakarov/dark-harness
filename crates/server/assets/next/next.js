(function () {
  var token = new URLSearchParams(location.search).get("token") || "";
  var modules = window.__DSHR_MODULES__ || {};
  var React = window.React;
  var ReactDOM = modules["react-dom/client"];
  var ui = modules["@deepseek-ai/dsh-client-ui-primitives"];
  if (!React || !ReactDOM || !ui) {
    document.body.textContent = "next shell: official runtime unavailable";
    return;
  }
  var h = React.createElement;
  window.__nextErrors = [];
  window.addEventListener("error", function (event) {
    window.__nextErrors.push("error: " + String(event.message));
  });
  window.addEventListener("unhandledrejection", function (event) {
    window.__nextErrors.push("rejection: " + String(event.reason));
  });
  (function () {
    var original = console.error;
    console.error = function () {
      try {
        var text = Array.prototype.map.call(arguments, function (value) {
          if (value instanceof Error) return String(value.stack || value);
          return String(value);
        }).join(" ");
        window.__nextErrors.push("console: " + text);
      } catch (ignored) {}
      original.apply(console, arguments);
    };
  })();
  function startWorkspaceProbe(host) {
    var cordis = modules["@deepseek-ai/cordis"];
    var vendor = window.__DSHR_VENDOR_UI__ || {};
    if (!cordis || typeof vendor.materialize !== "function") {
      host.dataset.nextWorkspace = "failed";
      return;
    }
    function materialize(id) {
      var value = vendor.materialize(id);
      modules[id] = value;
      modules[id + "/client"] = value;
      return value;
    }
    var slotsModule = materialize("@deepseek-ai/dsh-client-ui-slots");
    var rendererModule = materialize("@deepseek-ai/dsh-client-ui-renderer");
    var themeModule = materialize("@deepseek-ai/dsh-client-ui-theme");
    var shortcutsModule = materialize("@deepseek-ai/dsh-client-ui-shortcuts");
    var responsiveModule = materialize("@deepseek-ai/dsh-client-ui-responsive");
    var sessionModule = materialize("@deepseek-ai/dsh-client-ui-session");
    var layoutModule = materialize("@deepseek-ai/dsh-client-ui-layout");
    var contextMenuModule = materialize("@deepseek-ai/dsh-client-ui-context-menu");
    var workspaceModule = materialize("@deepseek-ai/dsh-client-ui-workspace");
    if (!slotsModule || !rendererModule || !themeModule || !shortcutsModule
        || !responsiveModule || !sessionModule || !layoutModule || !contextMenuModule
        || !workspaceModule) {
      host.dataset.nextWorkspace = "failed";
      host.textContent = "workspace probe: module materialization failed";
      return;
    }
    if (typeof vendor.installStyles === "function") {
      ["@deepseek-ai/dsh-client-ui-renderer", "@deepseek-ai/dsh-client-ui-session",
       "@deepseek-ai/dsh-client-ui-theme", "@deepseek-ai/dsh-client-ui-shortcuts",
       "@deepseek-ai/dsh-client-ui-responsive", "@deepseek-ai/dsh-client-ui-layout",
       "@deepseek-ai/dsh-client-ui-context-menu", "@deepseek-ai/dsh-client-ui-workspace"].forEach(function (id) {
        vendor.installStyles(vendor.definition(id));
      });
    }
    function observable(value) {
      return { getSnapshot: function () { return value; }, subscribe: function () { return function () {}; } };
    }
    var sessionsById = {
      demo: { id: "demo", title: "Demo session", model: "deepseek-flash", status: "idle", retainedBy: { mainView: 1 } },
    };
    var sessionBindings = {};
    var ctx = new cordis.Context();
    ctx.provide("sessions", {
      list: observable({ byId: sessionsById }),
      retainInfo: function () { return observable({ retainedBy: { mainView: 1 } }); },
      binding: function (id) {
        if (!sessionsById[id]) return undefined;
        if (!sessionBindings[id]) {
          sessionBindings[id] = { sessionId: id, session: observable(sessionsById[id]), ctx: ctx };
        }
        return sessionBindings[id];
      },
    });
    ctx.provide("remoteAccess", {
      source: function () { return observable({ allowed: true }); },
      whenResourceAccess: function () { return function () {}; },
    });
    ctx.provide("modules", {
      subscribeModules: function () { return function () {}; },
      activeRecords: function () { return []; },
      resolveAsset: function (reference) { return reference; },
    });
    ctx.provide("configForms", {
      get: function () {
        return {
          getSnapshot: function () { return { values: {} }; },
          subscribe: function () { return function () {}; },
          mutate: function () { return Promise.resolve(true); },
          set: function () { return Promise.resolve(true); },
          unset: function () { return Promise.resolve(true); },
        };
      },
      developerTools: { enabled: observable(true) },
    });
    ctx.provide("remote", { directoryPicker: {} });
    ctx.provide("remote.directoryPicker", {});
    ctx.provide("workspaces", {
      list: observable({ byId: {}, archivedSessionIds: [], pinnedSessionIds: [] }),
    });
    ctx.provide("locale", {
      register: function () { return function () {}; },
      subscribe: function () { return function () {}; },
      bind: function () { return function (key) { return key; }; },
    });
    ctx.provide("shortcuts", {
      catalog: observable([]),
      fixedCatalog: observable([]),
      config: observable({}),
      platform: "web",
      recording: observable(null),
      register: function () { return function () {}; },
      registerFixed: function () { return function () {}; },
      describeBinding: function () { return { keys: [] }; },
      edit: function () {},
      open: function () {},
      runtime: {},
    });
    window.__nextWorkspaceContext = ctx;
    ctx.plugin(rendererModule);
    ctx.inject(["slots"], function (scope) {
      scope.plugin(themeModule);
      scope.plugin(shortcutsModule);
      scope.plugin(responsiveModule);
      scope.plugin(sessionModule);
      scope.plugin(layoutModule);
      scope.plugin(contextMenuModule);
      scope.inject(["uiSession"], function (inner) {
        inner.provide("uiSession.sessionStatus", {});
        var workspaceFiber = null;
        try {
          workspaceModule.apply(inner, { recentViewLimit: 10 });
        } catch (error) {
          host.dataset.workspaceError = String(error && error.message || error).split("\n")[0];
        }
        var attempts = 0;
        var timer = setInterval(function () {
          attempts += 1;
          if (ctx.get("uiWorkspace")) {
            clearInterval(timer);
            host.dataset.nextWorkspace = "ready";
            host.textContent = "workspace probe: ready";
          } else if (attempts >= 120) {
            clearInterval(timer);
            host.dataset.nextWorkspace = "failed";
            host.dataset.workspaceEnd = JSON.stringify({
              uiSession: !!ctx.get("uiSession"),
              layout: !!ctx.get("layout"),
              contextMenus: !!ctx.get("contextMenus"),
              sessionStatus: !!ctx.get("uiSession.sessionStatus"),
              directoryPicker: !!ctx.get("remote.directoryPicker"),
              fiberState: workspaceFiber && workspaceFiber.state,
              error: host.dataset.workspaceError || null,
              errors: (window.__nextErrors || []).slice(-4).join(" | ").slice(0, 800),
            });
            host.textContent = "workspace probe: uiWorkspace not provided";
          }
        }, 100);
      });
    });
  }
  function startConversationProbe(host) {
    var cordis = modules["@deepseek-ai/cordis"];
    var vendor = window.__DSHR_VENDOR_UI__ || {};
    if (!cordis || typeof vendor.materialize !== "function") {
      host.dataset.nextConversation = "failed";
      return;
    }
    function materialize(id) {
      var value = vendor.materialize(id);
      modules[id] = value;
      modules[id + "/client"] = value;
      return value;
    }
    var slotsModule = materialize("@deepseek-ai/dsh-client-ui-slots");
    var rendererModule = materialize("@deepseek-ai/dsh-client-ui-renderer");
    var themeModule = materialize("@deepseek-ai/dsh-client-ui-theme");
    var shortcutsModule = materialize("@deepseek-ai/dsh-client-ui-shortcuts");
    var responsiveModule = materialize("@deepseek-ai/dsh-client-ui-responsive");
    var sessionModule = materialize("@deepseek-ai/dsh-client-ui-session");
    var conversationModule = materialize("@deepseek-ai/dsh-client-ui-conversation");
    var chatModule = materialize("@deepseek-ai/dsh-client-ui-chat");
    if (!slotsModule || !rendererModule || !themeModule || !shortcutsModule
        || !responsiveModule || !sessionModule || !conversationModule || !chatModule) {
      host.dataset.nextConversation = "failed";
      return;
    }
    if (typeof vendor.installStyles === "function") {
      ["@deepseek-ai/dsh-client-ui-renderer", "@deepseek-ai/dsh-client-ui-session",
       "@deepseek-ai/dsh-client-ui-theme", "@deepseek-ai/dsh-client-ui-shortcuts",
       "@deepseek-ai/dsh-client-ui-responsive", "@deepseek-ai/dsh-client-ui-conversation", "@deepseek-ai/dsh-client-ui-chat"].forEach(function (id) {
        vendor.installStyles(vendor.definition(id));
      });
    }
    function observable(value) {
      return { getSnapshot: function () { return value; }, subscribe: function () { return function () {}; } };
    }
    var sessionsById = {
      demo: { id: "demo", title: "Demo session", model: "deepseek-flash", status: "idle", retainedBy: { mainView: 1 } },
    };
    var sessionBindings = {};
    var ctx = new cordis.Context();
    ctx.provide("sessions", {
      list: observable({ byId: sessionsById }),
      retainInfo: function () { return observable({ retainedBy: { mainView: 1 } }); },
      binding: function (id) {
        if (!sessionsById[id]) return undefined;
        if (!sessionBindings[id]) {
          sessionBindings[id] = { sessionId: id, session: observable(sessionsById[id]), ctx: ctx };
        }
        return sessionBindings[id];
      },
    });
    ctx.provide("remoteAccess", {
      source: function () { return observable({ allowed: true }); },
      whenResourceAccess: function () { return function () {}; },
    });
    ctx.provide("modules", {
      subscribeModules: function () { return function () {}; },
      activeRecords: function () { return []; },
      resolveAsset: function (reference) { return reference; },
    });
    var chatConfig = {
      busyEnter: "queue",
      linkOpening: "sidebar",
      transcriptView: "standard",
      performanceUsage: "off",
      collapseTiming: "default",
      foldedReplies: "default",
    };
    ctx.provide("configForms", {
      get: function () {
        return {
          getSnapshot: function () { return { value: chatConfig, values: chatConfig }; },
          subscribe: function () { return function () {}; },
          mutate: function () { return Promise.resolve(true); },
          set: function () { return Promise.resolve(true); },
          unset: function () { return Promise.resolve(true); },
        };
      },
      developerTools: { enabled: observable(true) },
    });
    ctx.provide("remote", { session: {} });
    ctx.provide("remote.session", {});
    ctx.provide("fileUpload", {});
    ctx.provide("connection", { profiles: [], state: observable({ status: "ready" }) });
    ctx.provide("sidebarRight", {
      openContent: function () {},
      openResource: function () {},
      openTab: function () {},
    });
    ctx.provide("fileDrag", { actions: createFileDragActions() });
    ctx.provide("uiWorkspace", {
      openSession: function () { return true; },
      openWorkspace: function () { return true; },
      startSession: function () { return true; },
    });
    ctx.provide("locale", {
      register: function () { return function () {}; },
      subscribe: function () { return function () {}; },
      bind: function () { return function (key) { return key; }; },
    });
    ctx.provide("shortcuts", {
      catalog: observable([]),
      fixedCatalog: observable([]),
      config: observable({}),
      platform: "web",
      recording: observable(null),
      register: function () { return function () {}; },
      registerFixed: function () { return function () {}; },
      describeBinding: function () { return { keys: [] }; },
      edit: function () {},
      open: function () {},
      runtime: {},
    });
    window.__nextConversationContext = ctx;
    ctx.plugin(rendererModule);
    ctx.inject(["slots"], function (scope) {
      scope.plugin(themeModule);
      scope.plugin(shortcutsModule);
      scope.plugin(responsiveModule);
      scope.plugin(sessionModule);
      scope.inject(["uiSession"], function (inner) {
        inner.provide("uiSession.sessionStatus", {});
        try {
          conversationModule.apply(inner, { busyEnter: "queue", maxConcurrentFileUploads: 2 });
          host.dataset.conversationApplied = "1";
        } catch (error) {
          host.dataset.conversationError = String(error && error.message || error).split("\n")[0];
        }
        var chatFiber = inner.plugin(chatModule);
        window.__nextConversationChatFiber = chatFiber;
        var attempts = 0;
        var timer = setInterval(function () {
          attempts += 1;
          if (ctx.get("uiConversation")) {
            clearInterval(timer);
            host.dataset.nextConversation = "ready";
            host.textContent = "conversation probe: ready";
          } else if (attempts >= 120) {
            clearInterval(timer);
            host.dataset.nextConversation = "failed";
            host.dataset.conversationEnd = JSON.stringify({
              error: host.dataset.conversationError || null,
              errors: (window.__nextErrors || []).slice(-4).join(" | ").slice(0, 800),
            });
            host.textContent = "conversation probe: uiConversation not provided";
          }
        }, 100);
      });
    });
  }
  // Official-stack shell probe: ui-layout + ui-conversation + ui-chat render
  // the real conversation surface on top of the shared runtime.
  /// Official-shell dshr panels (Settings / Plugins / Market, FP-2 t4).
  /// The official React shell owns layout, sidebar, sessions and chat; these
  /// dshr-specific workflows are layered on top with the same server APIs the
  /// Leptos fallback uses.
  // Server error bodies keep the legacy English `error` and add the localized
  // text in `message`. Prefer the string `message`, then the legacy string
  // `error` (or a nested `error.message`), and never stringify a structured
  // object such as the provider-check result's `error`.
  function recordErrorText(record) {
    if (!record || typeof record !== "object") return null;
    if (typeof record.message === "string" && record.message.trim() !== "") {
      return record.message;
    }
    if (typeof record.error === "string" && record.error.trim() !== "") {
      return record.error;
    }
    if (
      record.error &&
      typeof record.error === "object" &&
      typeof record.error.message === "string" &&
      record.error.message.trim() !== ""
    ) {
      return record.error.message;
    }
    return null;
  }

  function responseErrorMessage(data, status) {
    var message = recordErrorText(data);
    return message === null ? "HTTP " + status : message;
  }

  function dshrPanelApi(method, path, body) {
    var headers = { Authorization: "Bearer " + token };
    if (body !== undefined) headers["Content-Type"] = "application/json";
    return fetch(path, {
      method: method,
      headers: headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    }).then(function (response) {
      return response.text().then(function (text) {
        var data = null;
        try {
          data = text ? JSON.parse(text) : null;
        } catch (ignored) {
          data = { text: text };
        }
        if (!response.ok) {
          var message = responseErrorMessage(data, response.status);
          var failure = new Error(message);
          failure.status = response.status;
          failure.data = data;
          throw failure;
        }
        return data;
      });
    });
  }

  function OfficialPanels(props) {
    React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
    // The fixed Settings/Plugins/Market toolbar sits over the top-right end of
    // the right sidebar's tab strip. Without a reserved inset it covers
    // [data-fullscreen-toggle] and [data-collapse-sidebar] (the real click
    // lands on the toolbar button and the panel never closes). Measure the
    // toolbar against the strip and inject a padding-right rule reserving the
    // overlap plus an 8px gap; the rule is empty when no strip is expanded.
    React.useEffect(function () {
      if (typeof document === "undefined") return undefined;
      var styleEl = document.getElementById("dshr-official-toolbar-inset");
      if (!styleEl) {
        styleEl = document.createElement("style");
        styleEl.id = "dshr-official-toolbar-inset";
        document.head.appendChild(styleEl);
      }
      function measure() {
        var strip = document.querySelector("[data-sidebar-right-tabstrip]");
        var toolbar = document.getElementById("dshr-official-toolbar");
        var inset = 0;
        if (strip && toolbar) {
          var stripRect = strip.getBoundingClientRect();
          var toolbarRect = toolbar.getBoundingClientRect();
          if (stripRect.width > 0 && toolbarRect.width > 0 && toolbarRect.height > 0
              && toolbarRect.top < stripRect.bottom && toolbarRect.bottom > stripRect.top) {
            var overlap = stripRect.right - toolbarRect.left;
            if (overlap > 0) inset = Math.ceil(overlap) + 8;
          }
        }
        var next = inset > 0
          ? "[data-sidebar-right-tabstrip]{padding-right:" + inset + "px !important;}"
          : "";
        if (styleEl.textContent !== next) styleEl.textContent = next;
      }
      measure();
      window.addEventListener("resize", measure);
      var observer = null;
      if (typeof ResizeObserver !== "undefined") {
        observer = new ResizeObserver(measure);
        var toolbar = document.getElementById("dshr-official-toolbar");
        if (toolbar) observer.observe(toolbar);
      }
      var mutations = null;
      if (typeof MutationObserver !== "undefined") {
        mutations = new MutationObserver(measure);
        // The strip is mounted/unmounted by the right sidebar and the toolbar
        // width changes with the locale; a light observer keeps the inset in
        // sync without a store subscription into the sidebar module.
        mutations.observe(document.body, { childList: true, subtree: true });
      }
      var timer = setInterval(measure, 400);
      return function () {
        window.removeEventListener("resize", measure);
        if (observer) observer.disconnect();
        if (mutations) mutations.disconnect();
        clearInterval(timer);
      };
    }, []);
    var panelState = React.useState(null);
    var panel = panelState[0];
    var setPanel = panelState[1];
    var pluginsState = React.useState({
      phase: "idle",
      error: null,
      notice: "",
      plugins: [],
      clients: [],
    });
    var plugins = pluginsState[0];
    var setPlugins = pluginsState[1];
    var marketState = React.useState({
      phase: "idle",
      error: null,
      notice: "",
      indexes: [],
      url: "",
      plugins: [],
      total: 0,
      query: "",
      preview: null,
      installOutput: "",
      installing: false,
    });
    var market = marketState[0];
    var setMarket = marketState[1];
    var pluginsViewState = React.useState({ tab: "installed", page: null });
    var pluginsView = pluginsViewState[0];
    var setPluginsView = pluginsViewState[1];
    // Shared Host settings mirror for the Plugins page: Built-in plugin
    // settings only appear for namespaces the Host actually serves.
    var hostSettingsSnapshot = React.useSyncExternalStore(
      function (listener) {
        return window.__dshrHostSettings ? window.__dshrHostSettings.subscribe(listener) : function () {};
      },
      function () { return window.__dshrHostSettings ? window.__dshrHostSettings.state() : null; },
      function () { return null; }
    );

    function loadPlugins() {
      setPlugins(function (prev) {
        return Object.assign({}, prev, { phase: "loading", error: null, notice: "" });
      });
      Promise.all([
        dshrPanelApi("GET", "/v1/plugins/installed"),
        dshrPanelApi("GET", "/v1/plugins/status"),
        dshrPanelApi("GET", "/v1/plugins/clients"),
      ])
        .then(function (results) {
          var installed = (results[0] && results[0].plugins) || [];
          var status = (results[1] && results[1].plugins) || [];
          var clients = (results[2] && results[2].clients) || [];
          var merged = installed.map(function (item) {
            var live =
              status.find(function (candidate) {
                return candidate && candidate.name === item.name;
              }) || {};
            return {
              name: item.name,
              enabled: item.enabled === true,
              package: item.package || null,
              version: item.version || null,
              running: live.running === true,
              tools: live.tools || [],
              error: live.error || null,
            };
          });
          setPlugins({ phase: "ready", error: null, notice: "", plugins: merged, clients: clients });
        })
        .catch(function (error) {
          setPlugins(function (prev) {
            return Object.assign({}, prev, {
              phase: "error",
              error: String((error && error.message) || error),
            });
          });
        });
    }

    function togglePlugin(name, enabled) {
      setPlugins(function (prev) {
        return Object.assign({}, prev, {
          notice: enabled
            ? panelT("notice.enabling", { name: name })
            : panelT("notice.disabling", { name: name }),
          error: null,
        });
      });
      dshrPanelApi("POST", "/v1/plugins/toggle", { name: name, enabled: enabled })
        .then(function () {
          loadPlugins();
        })
        .catch(function (error) {
          setPlugins(function (prev) {
            return Object.assign({}, prev, {
              error: String((error && error.message) || error),
              notice: "",
            });
          });
        });
    }

    function marketErrorText(record, fallback) {
      if (record && typeof record === "object") {
        if (typeof record.message === "string" && record.message.trim() !== "") {
          return record.message;
        }
        if (typeof record.error === "string" && record.error.trim() !== "") {
          return record.error;
        }
      }
      return fallback;
    }

    function loadMarket(query, url, refresh, notice) {
      setMarket(function (prev) {
        return Object.assign({}, prev, {
          phase: "loading",
          error: null,
          notice: notice || "",
          installOutput: "",
        });
      });
      var indexesPath = "/v1/plugins/market/indexes" + (refresh ? "?refresh=true" : "");
      dshrPanelApi("GET", indexesPath)
        .then(function (indexResponse) {
          var indexes = (indexResponse && indexResponse.indexes) || [];
          var chosen = url || market.url || "";
          var chosenEntry = null;
          indexes.forEach(function (index) {
            if (index && index.url === chosen) chosenEntry = index;
          });
          if (!chosenEntry) {
            chosen = "";
          }
          if (!chosen) {
            indexes.forEach(function (index) {
              if (!chosen && index && index.url && !index.error) {
                chosen = index.url;
                chosenEntry = index;
              }
            });
          }
          if (!chosen && indexes.length) {
            chosenEntry = indexes[0];
            chosen = (indexes[0] && indexes[0].url) || "";
          }
          if (!chosen) {
            setMarket({
              phase: "ready",
              error: null,
              notice: panelT("market.noIndexConfigured"),
              indexes: indexes,
              url: "",
              plugins: [],
              total: 0,
              query: query || "",
              preview: null,
              installOutput: "",
            });
            return null;
          }
          if (chosenEntry && chosenEntry.error) {
            setMarket(function (prev) {
              return Object.assign({}, prev, {
                phase: "error",
                error: panelT("market.indexError", {
                  url: chosen,
                  message: marketErrorText(chosenEntry, String(chosenEntry.error)),
                }),
                notice: "",
                indexes: indexes,
                url: chosen,
                plugins: [],
                total: 0,
                query: query || "",
                preview: null,
                installOutput: "",
              });
            });
            return null;
          }
          var path =
            "/v1/plugins/market/index?url=" +
            encodeURIComponent(chosen) +
            (query ? "&q=" + encodeURIComponent(query) : "") +
            (refresh ? "&refresh=true" : "");
          return dshrPanelApi("GET", path).then(function (result) {
            if (result && result.error) {
              throw new Error(marketErrorText(result, String(result.error)));
            }
            setMarket({
              phase: "ready",
              error: null,
              notice: notice || "",
              indexes: indexes,
              url: chosen,
              plugins: (result && result.plugins) || [],
              total: (result && result.total) || 0,
              query: query || "",
              preview: null,
              installOutput: "",
            });
          });
        })
        .catch(function (error) {
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              phase: "error",
              error: String((error && error.message) || error),
              notice: "",
              plugins: [],
              total: 0,
              preview: null,
              installOutput: "",
            });
          });
        });
    }

    function previewMarket(item) {
      var versionRow = item.defaultVersion || (item.versions && item.versions[0]) || {};
      var version = versionRow.version || versionRow;
      if (!version) return;
      setMarket(function (prev) {
        return Object.assign({}, prev, { notice: panelT("market.preparing"), error: null });
      });
      dshrPanelApi("POST", "/v1/plugins/market/preview", {
        url: market.url,
        name: item.name,
        version: version,
      })
        .then(function (result) {
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              preview: { item: item, version: version, result: result },
              notice: "",
            });
          });
        })
        .catch(function (error) {
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              error: String((error && error.message) || error),
              notice: "",
            });
          });
        });
    }

    function compatibilityIsBlocked(compatibility) {
      return !!(
        compatibility
        && (compatibility.blocking === true || compatibility.status === "capability-blocked")
      );
    }

    function confirmInstall() {
      if (!market.preview || market.installing) return;
      var preview = market.preview;
      setMarket(function (prev) {
        return Object.assign({}, prev, {
          installing: true,
          notice: panelT("market.installing", { name: preview.item.name }),
          error: null,
          installOutput: "",
        });
      });
      dshrPanelApi("POST", "/v1/plugins/market/install", {
        url: market.url,
        name: preview.item.name,
        version: preview.version,
        confirm: true,
        force: compatibilityIsBlocked(preview.result && preview.result.compatibility),
      })
        .then(function (result) {
          if (!result || result.ok !== true) {
            var detail = marketErrorText(result, panelT("market.installFailedUnknown"));
            setMarket(function (prev) {
              return Object.assign({}, prev, {
                installing: false,
                error: panelT("market.installFailed", { message: detail }),
                notice: "",
                installOutput: (result && result.output) || "",
              });
            });
            return;
          }
          var installedNotice = panelT("market.installed", { name: preview.item.name });
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              installing: false,
              preview: null,
              error: null,
              notice: installedNotice,
              installOutput: "",
            });
          });
          loadMarket(market.query, market.url, false, installedNotice);
        })
        .catch(function (error) {
          var data = (error && error.data) || {};
          var detail = String((error && error.message) || error);
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              installing: false,
              error: panelT("market.installFailed", { message: detail }),
              notice: "",
              installOutput: (data && typeof data.output === "string" && data.output) || "",
            });
          });
        });
    }

    function openPanel(name) {
      if (name === "settings") {
        // Settings is the official ui-settings-general modal (824x800, 212px
        // navigation, official General rows). The toolbar button opens the
        // same dialog as the sidebar trigger; no second Dark Harness panel.
        setPanel(null);
        var attempts = 0;
        function tryOpen() {
          attempts += 1;
          if (window.__dshrOpenSettings && window.__dshrOpenSettings()) return;
          if (attempts < 120) setTimeout(tryOpen, 100);
        }
        tryOpen();
        return;
      }
      setPanel(name);
      if (name === "plugins") loadPlugins();
      else if (name === "market") loadMarket(market.query || "", market.url || "");
    }

    function closePanel() {
      setPanel(null);
    }

    React.useEffect(function () {
      window.__dshrOfficialOpenPanel = openPanel;
      function onHash() {
        if (location.hash === "#settings") openPanel("settings");
      }
      if (location.hash === "#settings") openPanel("settings");
      window.addEventListener("hashchange", onHash);
      return function () {
        window.removeEventListener("hashchange", onHash);
      };
    }, []);

    function errorBanner(error) {
      if (!error) return null;
      return h(
        "div",
        {
          role: "alert",
          className: "dshr-official-panel-error",
          style: { color: "var(--dsw-alias-state-error-primary, #ef4444)", marginBottom: "8px" },
        },
        String(error),
      );
    }

    function noticeBanner(notice) {
      if (!notice) return null;
      return h(
        "div",
        {
          role: "status",
          className: "dshr-official-panel-notice",
          style: { color: "var(--dsw-alias-label-secondary, #aaa)", marginBottom: "8px" },
        },
        String(notice),
      );
    }

    var toolbar = [
      ["settings", "panel.settings"],
      ["plugins", "panel.plugins"],
      ["market", "panel.market"],
    ].map(function (pair) {
      return h(
        "button",
        {
          key: pair[0],
          id: "dshr-open-" + pair[0],
          type: "button",
          "data-panel-open": pair[0],
          onClick: function () {
            openPanel(pair[0]);
          },
          style: {
            padding: "4px 10px",
            fontSize: "12px",
            borderRadius: "999px",
            border: "1px solid var(--dsw-alias-border-l2, #333)",
            background: "var(--dsw-alias-bg-l2, #1b1d22)",
            color: "var(--dsw-alias-label-primary, #eee)",
            cursor: "pointer",
          },
        },
        panelT(pair[1]),
      );
    });

    var content = null;
    if (panel === "plugins") {
      var settingsPanelsApi = window.__dshrSettingsPanels;
      if (pluginsView.page && settingsPanelsApi && typeof settingsPanelsApi.PluginSettingsPage === "function") {
        return h(
          "div",
          { id: "dshr-plugins-panel" },
          h(settingsPanelsApi.PluginSettingsPage, {
            pageId: pluginsView.page,
            onBack: function () { setPluginsView({ tab: "installed", page: null }); },
          }),
        );
      }
      var builtinPages = settingsPanelsApi && typeof settingsPanelsApi.servedPluginPages === "function"
        ? settingsPanelsApi.servedPluginPages(hostSettingsSnapshot)
        : [];
      var builtinTitles = {
        subagent: panelT("panel.plugins") && "Subagent",
        "web-search": "Web search and fetch",
        "agent-loop": "Agent loop",
        shell: "Shell",
      };
      content = h(
        "div",
        { id: "dshr-plugins-panel" },
        h(
          "div",
          { id: "dshr-plugins-tabs", role: "tablist", style: { display: "flex", gap: "4px", marginBottom: "10px", borderBottom: "1px solid var(--dsw-alias-border-l2, #333)" } },
          h(
            "button",
            {
              type: "button", role: "tab", id: "dshr-plugins-tab-installed",
              "data-plugins-tab": "installed",
              "aria-selected": pluginsView.tab === "installed" ? "true" : "false",
              onClick: function () { setPluginsView({ tab: "installed", page: null }); },
              style: { padding: "6px 12px", background: "transparent", border: "none", borderBottom: pluginsView.tab === "installed" ? "2px solid var(--dsw-alias-brand-primary, #4d8dff)" : "2px solid transparent", color: "inherit", cursor: "pointer", fontWeight: 500 },
            },
            "Installed",
          ),
          h(
            "button",
            {
              type: "button", role: "tab", id: "dshr-plugins-tab-discover",
              "data-plugins-tab": "discover",
              "aria-selected": "false",
              onClick: function () {
                setPluginsView({ tab: "installed", page: null });
                openPanel("market");
              },
              style: { padding: "6px 12px", background: "transparent", border: "none", borderBottom: "2px solid transparent", color: "inherit", cursor: "pointer", fontWeight: 500 },
            },
            "Discover",
          ),
        ),
        errorBanner(plugins.error),
        noticeBanner(plugins.notice),
        plugins.phase === "loading" && plugins.plugins.length === 0
          ? h("div", { id: "dshr-plugins-loading" }, panelT("loading.plugins"))
          : null,
        h(
          "div",
          { id: "dshr-plugins-list", "data-count": String(plugins.plugins.length) },
          plugins.plugins.length === 0 && plugins.phase === "ready"
            ? h("div", { id: "dshr-plugins-empty" }, panelT("plugins.empty"))
            : null,
          plugins.plugins.map(function (plugin) {
            return h(
              "div",
              {
                key: plugin.name,
                "data-plugin-name": plugin.name,
                "data-plugin-enabled": String(plugin.enabled === true),
                style: {
                  display: "flex",
                  alignItems: "center",
                  gap: "8px",
                  padding: "6px 0",
                  borderBottom: "1px solid var(--dsw-alias-border-l2, #333)",
                },
              },
              h(
                "div",
                { style: { flex: 1 } },
                h(
                  "div",
                  { className: "dshr-plugin-name" },
                  plugin.name + (plugin.version ? " · " + plugin.version : ""),
                ),
                h(
                  "div",
                  {
                    className: "dshr-plugin-meta",
                    style: { fontSize: "11px", opacity: 0.7 },
                  },
                  [
                    plugin.package || panelT("plugin.meta.file"),
                    plugin.enabled ? panelT("plugin.meta.enabled") : panelT("plugin.meta.disabled"),
                    plugin.running ? panelT("plugin.meta.running") : null,
                    plugin.error || null,
                  ]
                    .filter(Boolean)
                    .join(" · "),
                ),
              ),
              h(
                "button",
                {
                  type: "button",
                  "data-plugin-toggle": plugin.name,
                  "data-plugin-target": plugin.enabled ? "disabled" : "enabled",
                  onClick: function () {
                    togglePlugin(plugin.name, !plugin.enabled);
                  },
                },
                plugin.enabled ? panelT("plugin.disable") : panelT("plugin.enable"),
              ),
            );
          }),
        ),
        builtinPages.length
          ? h(
              "div",
              { id: "dshr-plugins-builtin", style: { marginTop: "14px" } },
              h("h3", { style: { fontSize: "13px", margin: "0 0 6px" } }, "Built-in plugin settings"),
              builtinPages.map(function (page) {
                return h(
                  "button",
                  {
                    key: page.id,
                    type: "button",
                    "data-plugin-page": page.id,
                    onClick: function () { setPluginsView({ tab: "installed", page: page.id }); },
                    style: {
                      display: "flex", width: "100%", alignItems: "center", gap: "8px",
                      padding: "8px 10px", marginBottom: "4px", borderRadius: "8px",
                      border: "1px solid var(--dsw-alias-border-l2, #333)",
                      background: "var(--dsw-alias-bg-l2, transparent)", color: "inherit",
                      cursor: "pointer", textAlign: "left", fontSize: "13px",
                    },
                  },
                  h("span", { style: { flex: 1 } }, builtinTitles[page.id] || page.id),
                  h("span", { style: { opacity: 0.6 } }, "›"),
                );
              }),
            )
          : null,
        h(
          "div",
          { id: "dshr-plugins-clients", style: { marginTop: "8px", fontSize: "11px", opacity: 0.75 } },
          panelT("plugins.clientsPrefix") +
            String((plugins.clients || []).length) +
            ((plugins.clients || []).length
              ? " (" +
                plugins.clients
                  .map(function (half) {
                    return half.name;
                  })
                  .join(", ") +
                ")"
              : ""),
        ),
      );
    } else if (panel === "market") {
      var preview = market.preview;
      var previewCompatibility =
        preview && preview.result && preview.result.compatibility
          ? preview.result.compatibility
          : null;
      var previewBlocked = compatibilityIsBlocked(previewCompatibility);
      var previewAdvisory = !!(
        previewCompatibility && previewCompatibility.status === "advisory-mismatch"
      );
      var previewUnknown = !!(previewCompatibility && previewCompatibility.status === "unknown");
      content = h(
        "div",
        { id: "dshr-market-panel" },
        errorBanner(market.error),
        noticeBanner(market.notice),
        market.installOutput
          ? h(
              "pre",
              {
                id: "dshr-market-install-output",
                style: {
                  whiteSpace: "pre-wrap",
                  fontSize: "11px",
                  maxHeight: "140px",
                  overflow: "auto",
                },
              },
              String(market.installOutput),
            )
          : null,
        h(
          "div",
          { style: { display: "flex", gap: "6px", marginBottom: "8px" } },
          h("input", {
            id: "dshr-market-search",
            type: "search",
            placeholder: panelT("market.searchPlaceholder"),
            defaultValue: market.query || "",
            onKeyDown: function (event) {
              if (event.key === "Enter") {
                loadMarket(event.currentTarget.value, market.url);
              }
            },
            style: { flex: 1 },
          }),
          h(
            "button",
            {
              id: "dshr-market-search-button",
              type: "button",
              onClick: function () {
                var input = document.getElementById("dshr-market-search");
                loadMarket(input ? input.value : "", market.url);
              },
            },
            panelT("market.search"),
          ),
        ),
        (market.indexes || []).length > 1
          ? h(
              "select",
              {
                id: "dshr-market-index",
                "aria-label": panelT("market.indexSelect"),
                value: market.url || "",
                onChange: function (event) {
                  var chosen = event.currentTarget.value;
                  setMarket(function (prev) {
                    return Object.assign({}, prev, { url: chosen });
                  });
                  loadMarket(market.query || "", chosen, false);
                },
                style: { marginBottom: "6px", maxWidth: "100%" },
              },
              (market.indexes || []).map(function (index) {
                return h(
                  "option",
                  { key: index.url, value: index.url },
                  (index.title || index.url) + (index.error ? " (error)" : ""),
                );
              }),
            )
          : null,
        h(
          "div",
          { id: "dshr-market-status", style: { fontSize: "11px", opacity: 0.75, marginBottom: "6px" } },
          market.phase === "loading"
            ? panelT("loading.market")
            : market.url
              ? panelT("market.indexStatus", { url: market.url, total: market.total })
              : panelT("market.noIndex"),
        ),
        market.phase === "error"
          ? h(
              "button",
              {
                id: "dshr-market-retry",
                type: "button",
                onClick: function () {
                  loadMarket(market.query || "", market.url || "", true);
                },
                style: { marginBottom: "6px" },
              },
              panelT("market.retry"),
            )
          : null,
        preview
          ? h(
              "div",
              {
                id: "dshr-market-preview",
                style: {
                  border: "1px solid var(--dsw-alias-border-l2, #333)",
                  borderRadius: "8px",
                  padding: "8px",
                  marginBottom: "8px",
                },
              },
              h(
                "div",
                { style: { fontWeight: 600 } },
                panelT("market.previewPrefix") +
                  preview.item.name +
                  "@" +
                  String(preview.version),
              ),
              h(
                "pre",
                { style: { whiteSpace: "pre-wrap", fontSize: "11px", maxHeight: "160px", overflow: "auto" } },
                JSON.stringify(preview.result, null, 2),
              ),
              previewBlocked
                ? h(
                    "div",
                    { id: "dshr-market-incompatible", role: "alert" },
                    panelT("market.incompatible", {
                      reason: previewCompatibility.reason || "requires an unavailable host service",
                    }),
                  )
                : null,
              previewBlocked
                ? h(
                    "div",
                    { id: "dshr-market-missing", role: "note" },
                    panelT("market.missing", {
                      missing: (previewCompatibility.missing || []).join(", "),
                    }),
                  )
                : null,
              previewBlocked
                ? h(
                    "div",
                    { id: "dshr-market-force-hint", style: { fontSize: "11px", opacity: 0.8 } },
                    panelT("market.forceHint"),
                  )
                : null,
              previewAdvisory
                ? h(
                    "div",
                    { id: "dshr-market-advisory", role: "note" },
                    panelT("market.advisory", {
                      requirement:
                        (previewCompatibility.requirements
                          && previewCompatibility.requirements["engines.dsh"])
                        || "",
                      profiles: (
                        Array.isArray(previewCompatibility.apiProfiles) && previewCompatibility.apiProfiles.length
                          ? previewCompatibility.apiProfiles
                          : [previewCompatibility.runtimeVersion]
                      ).join(", "),
                    }),
                  )
                : null,
              previewUnknown
                ? h(
                    "div",
                    { id: "dshr-market-unknown", role: "note" },
                    panelT("market.unknown"),
                  )
                : null,
              h(
                "div",
                { style: { display: "flex", gap: "6px", marginTop: "6px" } },
                h(
                  "button",
                  {
                    id: "dshr-market-confirm",
                    type: "button",
                    onClick: confirmInstall,
                    disabled: market.installing === true,
                    "aria-busy": market.installing ? "true" : "false",
                  },
                  market.installing
                    ? panelT("market.installingButton")
                    : previewBlocked
                      ? panelT("market.forceInstall")
                      : panelT("market.confirmInstall"),
                ),
                h(
                  "button",
                  {
                    id: "dshr-market-cancel",
                    type: "button",
                    disabled: market.installing === true,
                    onClick: function () {
                      setMarket(function (prev) {
                        return Object.assign({}, prev, { preview: null });
                      });
                    },
                  },
                  panelT("market.cancel"),
                ),
              ),
            )
          : null,
        h(
          "div",
          { id: "dshr-market-list" },
          (market.plugins || []).map(function (item) {
            var versionRow = item.defaultVersion || (item.versions && item.versions[0]) || {};
            var version = typeof versionRow === "string" ? versionRow : versionRow.version || "";
            return h(
              "div",
              {
                key: item.name,
                "data-market-name": item.name,
                style: {
                  padding: "6px 0",
                  borderBottom: "1px solid var(--dsw-alias-border-l2, #333)",
                },
              },
              h(
                "div",
                { style: { display: "flex", alignItems: "center", gap: "8px" } },
                h(
                  "div",
                  { style: { flex: 1 } },
                  h(
                    "div",
                    { style: { fontWeight: 600 } },
                    (item.title || item.name) + (version ? " · " + version : ""),
                  ),
                  h(
                    "div",
                    { style: { fontSize: "11px", opacity: 0.75 } },
                    (item.description || "") +
                      (item.installed ? " · " + panelT("market.installedSuffix") : ""),
                  ),
                ),
                h(
                  "button",
                  {
                    type: "button",
                    "data-market-preview": item.name,
                    onClick: function () {
                      previewMarket(item);
                    },
                  },
                  panelT("market.preview"),
                ),
              ),
            );
          }),
          market.phase === "ready" && (market.plugins || []).length === 0
            ? h("div", { id: "dshr-market-empty" }, panelT("market.noPlugins"))
            : null,
        ),
      );
    }

    return h(
      "div",
      {
        id: "dshr-official-panels-root",
        style: { position: "fixed", inset: 0, pointerEvents: "none", zIndex: 2147483640 },
      },
      h(
        "div",
        {
          id: "dshr-official-toolbar",
          style: {
            position: "fixed",
            top: "10px",
            right: "12px",
            display: "flex",
            gap: "6px",
            pointerEvents: "auto",
          },
        },
        toolbar,
      ),
      panel
        ? h(
            "div",
            {
              id: "dshr-official-panel-backdrop",
              style: {
                position: "fixed",
                inset: 0,
                background: "rgba(0,0,0,0.45)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                pointerEvents: "auto",
              },
              onClick: function (event) {
                if (event.target === event.currentTarget) closePanel();
              },
            },
            h(
              "div",
              {
                id: "dshr-official-panel",
                "data-panel": panel,
                role: "dialog",
                "aria-label": panelT("panel." + panel),
                style: {
                  width: "min(860px, 92vw)",
                  maxHeight: "84vh",
                  overflow: "auto",
                  background: "var(--dsw-alias-bg-l1, #16181d)",
                  color: "var(--dsw-alias-label-primary, #eee)",
                  border: "1px solid var(--dsw-alias-border-l2, #333)",
                  borderRadius: "12px",
                  padding: "14px 16px",
                  font: "13px/1.5 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
                  boxShadow: "0 18px 48px rgba(0,0,0,0.45)",
                },
              },
              h(
                "div",
                { style: { display: "flex", alignItems: "center", marginBottom: "10px" } },
                h(
                  "strong",
                  { style: { flex: 1, fontSize: "15px" } },
                  panelT("panel." + panel),
                ),
                h(
                  "button",
                  {
                    id: "dshr-panel-close",
                    type: "button",
                    "aria-label": panelT("panel.close"),
                    onClick: closePanel,
                    style: { fontSize: "18px", lineHeight: 1, padding: "2px 8px", cursor: "pointer" },
                  },
                  "×",
                ),
              ),
              content,
            ),
          )
        : null,
    );
  }

  function mountOfficialPanels() {
    var host = document.getElementById("dshr-official-panels");
    if (!host) {
      host = document.createElement("div");
      host.id = "dshr-official-panels";
      document.body.appendChild(host);
    }
    var root = ReactDOM.createRoot(host);
    root.render(h(OfficialPanels, {}));
    window.__dshrOfficialPanels = root;
    window.__dshrPanelT = panelT;
  }

  // ---------------------------------------------------------------------------
  // Active official-shell UI language (`ui.language`). English is the
  // fallback for every missing key and for an unknown language value; Russian
  // is the second supported locale. The onboarding overlay and the official
  // locale face below share this state, so switching the language in Settings
  // re-renders both without a reload or a reset of the onboarding store.
  // ---------------------------------------------------------------------------
  var officialLanguageState = { language: "en", revision: 0, listeners: new Set() };

  // DSH 0.3.0-rc.4 ships eight locales. A missing/unknown value falls back to
  // English; a regional tag (pt-PT, zh-CN, es-419, ...) maps to its language.
  var UI_LANGUAGES = ["en", "zh", "ja", "es", "fr", "de", "ru", "pt"];
  function normalizeUiLanguage(value) {
    var text = String(value == null ? "" : value).trim().toLowerCase().replace(/_/g, "-");
    var base = text.split("-")[0];
    return UI_LANGUAGES.indexOf(base) >= 0 ? base : "en";
  }

  function currentUiLanguage() {
    return officialLanguageState.language;
  }

  function applyDocumentLanguage(language) {
    try {
      if (typeof document !== "undefined" && document.documentElement) {
        document.documentElement.lang = language;
      }
    } catch (ignored) {}
  }
  function setUiLanguage(value) {
    var next = normalizeUiLanguage(value);
    applyDocumentLanguage(next);
    if (next === officialLanguageState.language) return next;
    officialLanguageState.language = next;
    officialLanguageState.revision += 1;
    officialLanguageState.listeners.forEach(function (listener) {
      try {
        listener();
      } catch (ignored) {}
    });
    return next;
  }

  function subscribeUiLanguage(listener) {
    officialLanguageState.listeners.add(listener);
    return function () {
      officialLanguageState.listeners.delete(listener);
    };
  }

  function uiLanguageRevision() {
    return officialLanguageState.revision;
  }

  // One flat dictionary per language, registered with the official locale
  // face under the `onboarding` namespace. Missing Russian keys fall back to
  // the English table, then to the key itself.
  var ONBOARDING_MESSAGES = {
    en: {
      title: "Welcome to Dark Harness",
      subtitle:
        "Set up a model provider to start chatting. Your API key is stored on this machine and is never shown in full again.",
      later: "Set up later",
      "setup.none": "No provider is configured yet — add a key and choose a model.",
      "setup.ready":
        "Provider ready. You can test the connection and choose a model, then start chatting.",
      "failure.auth_rejected": "Authentication error: ",
      "failure.network_error": "Network error: ",
      "failure.protocol_error": "Model request error: ",
      "failure.http_error": "Model request error: ",
      "failure.credential_missing": "API key required: ",
      "failure.apply_failed": "Configuration error: ",
      "failure.default": "provider is not ready",
      "providers.step": "1. Choose a provider",
      "providers.empty": "No providers are available.",
      "providers.aria": "Provider",
      "providers.keySaved": "key saved",
      "providers.noKey": "no key",
      "providers.account": "account",
      "providers.keyVariable": "Key variable: {reference}.",
      "key.step": "2. API key",
      "key.sourceEnv": "from an environment variable",
      "key.sourceConfig": "saved on this machine",
      "key.sourceConfigured": "configured",
      "key.replace": "Replace key",
      "key.removing": "Removing…",
      "key.remove": "Remove key",
      "key.envHint":
        "This key comes from an environment variable. Remove it there to change it.",
      "key.aria": "API key",
      "key.placeholderFor": "Paste the key for {reference}",
      "key.placeholder": "Paste your API key",
      "key.saving": "Saving…",
      "key.saveNew": "Save new key",
      "key.save": "Save key",
      "key.cancel": "Cancel",
      "key.hintStored": "Stored write-only in credentials.json under {reference}. ",
      "key.hintMasked":
        "The value is masked after saving and is never displayed again.",
      "check.step": "3. Test connection",
      "check.testing": "Testing…",
      "check.button": "Test connection",
      "check.hint": "Sends one authenticated model-listing request to the provider.",
      "check.testingConnection": "Testing connection…",
      "check.requestFailed": "Connection check failed: {message}",
      "check.failed": "Connection check failed",
      "check.ok.title": "Connection OK",
      "check.ok.detail":
        "The provider accepted the credential and returned {count} model(s).",
      "check.listing_unsupported.title": "Connection reachable",
      "check.listing_unsupported.detail":
        "The provider does not expose a model list; the key was not rejected.",
      "check.credential_missing.title": "API key missing",
      "check.credential_missing.detail":
        "Save an API key for this provider before testing the connection.",
      "check.auth_rejected.title": "Authentication failed",
      "check.auth_rejected.detail":
        "The provider rejected this key (HTTP {status}). Check or replace the key.",
      "check.network_error.title": "Network error",
      "check.network_error.detail":
        "Could not reach the provider. Check the base URL and your network connection.",
      "check.http_error.title": "Provider error",
      "check.http_error.detail": "The provider returned HTTP {status}.",
      "check.http_error.retryable": " This error is retryable.",
      "check.protocol_error.title": "Unexpected model response",
      "check.protocol_error.detail":
        "The provider answered, but not with a JSON model listing. Check the protocol and base URL for this model provider.",
      "check.unknown.detail": "Status: {status}",
      "check.unknownStatus": "unknown",
      "check.modelCount": "{count} model(s)",
      "model.step": "4. Choose a model",
      "model.aria": "Model",
      "model.selectEmpty": "Select a model…",
      "model.customAria": "Model id",
      "model.customPlaceholder": "Model id",
      "model.customHint":
        "This provider has no model catalog entry; type the model id served by the endpoint.",
      "footer.hint":
        "Keys are stored locally. The chat starts immediately after saving, no restart needed.",
      "footer.starting": "Starting…",
      "footer.start": "Start chatting",
      "banner.text": "No API key configured. Add a provider key to start chatting.",
      "banner.open": "Open setup",
      "error.enterKey": "Enter an API key.",
      "error.noReference": "This provider has no API key reference to store.",
      "error.keySave": "Could not save the key: {message}",
      "error.envRemove":
        "This key comes from an environment variable; remove it there instead.",
      "error.keyRemove": "Could not remove the key: {message}",
      "error.chooseProvider": "Choose a provider to continue.",
      "error.needKey": "Save an API key for {provider} before starting a chat.",
      "error.needModel": "Choose a model for {provider} before starting a chat.",
      "error.notReady":
        "The provider is not ready yet. Check the API key and model, then try again.",
      "error.modelSave": "Could not save the model: {message}",
      "notice.keySaved": "Key saved ({mask})",
      "notice.keySavedPlain": "Key saved",
      "notice.keyRemoved": "Key removed",
      "notice.providerReady": "Provider ready",
      "meta.http": "HTTP {status}",
    },
    ru: {
      title: "Добро пожаловать в Dark Harness",
      subtitle:
        "Настройте провайдера модели, чтобы начать диалог. Ваш API-ключ хранится на этом компьютере и больше никогда не показывается целиком.",
      later: "Настроить позже",
      "setup.none": "Провайдер ещё не настроен — добавьте ключ и выберите модель.",
      "setup.ready":
        "Провайдер готов. Можно проверить подключение, выбрать модель и начать диалог.",
      "failure.auth_rejected": "Ошибка аутентификации: ",
      "failure.network_error": "Сетевая ошибка: ",
      "failure.protocol_error": "Ошибка запроса модели: ",
      "failure.http_error": "Ошибка запроса модели: ",
      "failure.credential_missing": "Требуется API-ключ: ",
      "failure.apply_failed": "Ошибка конфигурации: ",
      "failure.default": "провайдер ещё не готов",
      "providers.step": "1. Выберите провайдера",
      "providers.empty": "Нет доступных провайдеров.",
      "providers.aria": "Провайдер",
      "providers.keySaved": "ключ сохранён",
      "providers.noKey": "ключа нет",
      "providers.account": "аккаунт",
      "providers.keyVariable": "Переменная ключа: {reference}.",
      "key.step": "2. API-ключ",
      "key.sourceEnv": "из переменной окружения",
      "key.sourceConfig": "сохранён на этом компьютере",
      "key.sourceConfigured": "настроен",
      "key.replace": "Заменить ключ",
      "key.removing": "Удаление…",
      "key.remove": "Удалить ключ",
      "key.envHint":
        "Этот ключ задан переменной окружения. Чтобы изменить его, удалите его там.",
      "key.aria": "API-ключ",
      "key.placeholderFor": "Вставьте ключ для {reference}",
      "key.placeholder": "Вставьте ваш API-ключ",
      "key.saving": "Сохранение…",
      "key.saveNew": "Сохранить новый ключ",
      "key.save": "Сохранить ключ",
      "key.cancel": "Отмена",
      "key.hintStored":
        "Хранится в режиме записи без чтения в credentials.json под именем {reference}. ",
      "key.hintMasked":
        "После сохранения значение маскируется и больше не отображается.",
      "check.step": "3. Проверка подключения",
      "check.testing": "Проверка…",
      "check.button": "Проверить подключение",
      "check.hint":
        "Отправляет один аутентифицированный запрос списка моделей провайдеру.",
      "check.testingConnection": "Проверяем подключение…",
      "check.requestFailed": "Проверка подключения не удалась: {message}",
      "check.failed": "Проверка подключения не удалась",
      "check.ok.title": "Подключение работает",
      "check.ok.detail": "Провайдер принял учётные данные и вернул моделей: {count}.",
      "check.listing_unsupported.title": "Соединение доступно",
      "check.listing_unsupported.detail":
        "Провайдер не предоставляет список моделей; ключ не был отклонён.",
      "check.credential_missing.title": "API-ключ отсутствует",
      "check.credential_missing.detail":
        "Сохраните API-ключ для этого провайдера перед проверкой подключения.",
      "check.auth_rejected.title": "Ошибка аутентификации",
      "check.auth_rejected.detail":
        "Провайдер отклонил этот ключ (HTTP {status}). Проверьте или замените ключ.",
      "check.network_error.title": "Сетевая ошибка",
      "check.network_error.detail":
        "Не удалось связаться с провайдером. Проверьте базовый URL и сетевое подключение.",
      "check.http_error.title": "Ошибка провайдера",
      "check.http_error.detail": "Провайдер вернул HTTP {status}.",
      "check.http_error.retryable": " Эту ошибку можно повторить.",
      "check.protocol_error.title": "Неожиданный ответ модели",
      "check.protocol_error.detail":
        "Провайдер ответил, но это не JSON-список моделей. Проверьте протокол и базовый URL для этого провайдера.",
      "check.unknown.detail": "Статус: {status}",
      "check.unknownStatus": "неизвестно",
      "check.modelCount": "моделей: {count}",
      "model.step": "4. Выберите модель",
      "model.aria": "Модель",
      "model.selectEmpty": "Выберите модель…",
      "model.customAria": "Идентификатор модели",
      "model.customPlaceholder": "Идентификатор модели",
      "model.customHint":
        "У этого провайдера нет записи в каталоге моделей; введите идентификатор модели, которую обслуживает endpoint.",
      "footer.hint":
        "Ключи хранятся локально. Диалог начнётся сразу после сохранения, перезапуск не нужен.",
      "footer.starting": "Запуск…",
      "footer.start": "Начать диалог",
      "banner.text":
        "API-ключ не настроен. Добавьте ключ провайдера, чтобы начать диалог.",
      "banner.open": "Открыть настройку",
      "error.enterKey": "Введите API-ключ.",
      "error.noReference":
        "У этого провайдера нет ссылки на API-ключ для сохранения.",
      "error.keySave": "Не удалось сохранить ключ: {message}",
      "error.envRemove":
        "Этот ключ задан переменной окружения; удалите его там.",
      "error.keyRemove": "Не удалось удалить ключ: {message}",
      "error.chooseProvider": "Выберите провайдера, чтобы продолжить.",
      "error.needKey": "Сохраните API-ключ для {provider} перед началом диалога.",
      "error.needModel": "Выберите модель для {provider} перед началом диалога.",
      "error.notReady":
        "Провайдер ещё не готов. Проверьте API-ключ и модель и попробуйте снова.",
      "error.modelSave": "Не удалось сохранить модель: {message}",
      "notice.keySaved": "Ключ сохранён ({mask})",
      "notice.keySavedPlain": "Ключ сохранён",
      "notice.keyRemoved": "Ключ удалён",
      "notice.providerReady": "Провайдер готов",
      "meta.http": "HTTP {status}",
    },
  };

  // Set when the official locale face is installed; onboarding strings are
  // translated through the same face (namespace `onboarding`) as the vendor
  // UI packages instead of a second parallel i18n implementation.
  var officialLocaleFace = null;

  function onboardingT(key, params) {
    if (officialLocaleFace) return officialLocaleFace.bind("onboarding")(key, params);
    var table = ONBOARDING_MESSAGES[currentUiLanguage()] || {};
    var fallback = ONBOARDING_MESSAGES.en || {};
    var template = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : fallback[key];
    if (typeof template !== "string") return key;
    if (params && typeof params === "object") {
      template = template.replace(/\{(\w+)\}/g, function (match, name) {
        return Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match;
      });
    }
    return template;
  }

  // Store text as a key + params (not a rendered string) so a live language
  // switch re-translates notices and validation errors that are already open.
  function onboardingMessage(key, params) {
    return { key: key, params: params || null };
  }

  function renderOnboardingMessage(message) {
    if (!message) return "";
    if (typeof message === "string") return message;
    if (Object.prototype.hasOwnProperty.call(message, "failure")) {
      return describeSetupFailure(message.failure) || onboardingT("error.notReady");
    }
    return onboardingT(message.key, message.params || {});
  }

  // Access/preset controls and the D-4 full-access gate on `/`. The
  // dictionary lives in the same official locale face under the `access`
  // namespace; English is the fallback for every missing key.
  var ACCESS_MESSAGES = {
    en: {
      "preset.aria": "Agent preset",
      "preset.label": "Preset",
      "preset.plan": "Plan",
      "preset.coding": "Coding",
      "preset.question": "Question",
      "preset.orchestration": "Orchestration",
      "preset.role.plan": "Planner",
      "preset.role.coding": "Engineer",
      "preset.role.question": "Researcher",
      "preset.role.orchestration": "Orchestrator",
      "preset.desc.plan": "Read-only analysis; no edits, patches or shell commands.",
      "preset.desc.coding": "Edit the workspace and run commands with approvals.",
      "preset.desc.question": "Answer questions from read-only inspection.",
      "preset.desc.orchestration": "Decompose work and delegate; no direct edits or shell.",
      "preset.desc.plan.full":
        "Planner role with Full access active: the full-access override lifts the read-only planner limits, so edits, patches and shell commands are allowed.",
      "preset.desc.question.full":
        "Researcher role with Full access active: the full-access override lifts the read-only research limits, so edits, patches and shell commands are allowed.",
      "preset.desc.orchestration.full":
        "Orchestrator role with Full access active: the full-access override lifts the read-only orchestration limits, so edits, patches and shell commands are allowed.",
      "access.aria": "Access level, current: {name}",
      "access.label": "Access",
      "access.read_only": "Read only",
      "access.workspace_write": "Workspace write",
      "access.danger_full": "Full access",
      "access.auto_review": "Auto review",
      "access.desc.read_only": "Inspect files; edits and shell are denied.",
      "access.desc.workspace_write": "Edit inside the workspace; shell asks for approval.",
      "access.desc.danger_full":
        "All tools and shell without approval; overrides read-only presets.",
      "access.desc.auto_review": "Experimental automatic approval review.",
      "access.unavailable": "Not available with this server permission mode",
      "access.experimental": "Experimental: a reviewer decides approvals automatically",
      "access.badge": "EXP",
      "dialog.title": "Enable full access?",
      "dialog.desc":
        "Full access shortens the approval loop and lets the agent perform more actions directly, including sensitive operations, file changes and external commands. Use it only when you trust the current task.",
      "dialog.ack": "I understand the risks and want to continue",
      "dialog.cancel": "Cancel",
      "dialog.enable": "Enable full access",
      "dialog.enabling": "Enabling…",
      "banner.server.full_access":
        "Server is running in Full access mode: tools run outside the sandbox and shell approvals are auto-approved.",
      "banner.server.unsafe_eval":
        "Unsafe eval is enabled for plugin frames: the frame CSP allows 'unsafe-eval'.",
      "banner.server.unrestricted_reads":
        "Unrestricted reads are enabled: the sandbox read scope is not protected.",
      "banner.session.full_access":
        "Full access is active for this session: commands run without the sandbox and approvals are skipped.",
      "banner.session.auto_review":
        "Auto review is active for this session: every tool call is reviewed by the model (experimental).",
      "error.noSession": "Open or create a session to change access.",
      "error.forbidden": "The server is read-only and refuses this access level.",
      "error.badRequest": "The server rejected the access request (HTTP 400).",
      "error.request": "Could not update access: {message}",
      "error.load": "Could not load the session permission: {message}",
      "notice.saved": "Access updated",
      "notice.presetSaved": "Preset updated",
      "notice.fullAccessEnabled": "Full access enabled for this session",
    },
    ru: {
      "preset.aria": "Пресет агента",
      "preset.label": "Пресет",
      "preset.plan": "План",
      "preset.coding": "Кодинг",
      "preset.question": "Вопрос",
      "preset.orchestration": "Оркестрация",
      "preset.role.plan": "Планировщик",
      "preset.role.coding": "Инженер",
      "preset.role.question": "Исследователь",
      "preset.role.orchestration": "Оркестратор",
      "preset.desc.plan": "Анализ только для чтения; без правок, патчей и shell-команд.",
      "preset.desc.coding":
        "Редактирует рабочую папку и запускает команды с подтверждениями.",
      "preset.desc.question": "Отвечает на вопросы, читая данные только на чтение.",
      "preset.desc.orchestration":
        "Разбивает работу и делегирует; без прямых правок и shell.",
      "preset.desc.plan.full":
        "Роль планировщика при активном полном доступе: полный доступ снимает ограничения планировщика только для чтения, поэтому правки, патчи и shell-команды разрешены.",
      "preset.desc.question.full":
        "Роль исследователя при активном полном доступе: полный доступ снимает ограничения только для чтения, поэтому правки, патчи и shell-команды разрешены.",
      "preset.desc.orchestration.full":
        "Роль оркестратора при активном полном доступе: полный доступ снимает ограничения только для чтения, поэтому правки, патчи и shell-команды разрешены.",
      "access.aria": "Уровень доступа, текущий: {name}",
      "access.label": "Доступ",
      "access.read_only": "Только чтение",
      "access.workspace_write": "Запись в рабочей папке",
      "access.danger_full": "Полный доступ",
      "access.auto_review": "Автопроверка",
      "access.desc.read_only": "Смотрит файлы; правки и shell запрещены.",
      "access.desc.workspace_write":
        "Правит внутри рабочей папки; shell спрашивает подтверждение.",
      "access.desc.danger_full":
        "Все инструменты и shell без подтверждений; отменяет ограничения пресетов только для чтения.",
      "access.desc.auto_review":
        "Экспериментальная автоматическая проверка подтверждений.",
      "access.unavailable": "Недоступно в этом режиме разрешений сервера",
      "access.experimental":
        "Экспериментально: подтверждения автоматически решает ревьюер",
      "access.badge": "EXP",
      "dialog.title": "Включить полный доступ?",
      "dialog.desc":
        "Полный доступ сокращает цикл подтверждений и позволяет агенту напрямую выполнять больше действий, включая чувствительные операции, изменение файлов и внешние команды. Используйте его только если доверяете текущей задаче.",
      "dialog.ack": "Я понимаю риски и хочу продолжить",
      "dialog.cancel": "Отмена",
      "dialog.enable": "Включить полный доступ",
      "dialog.enabling": "Включение…",
      "banner.server.full_access":
        "Сервер работает в режиме полного доступа: инструменты выполняются вне песочницы, подтверждения shell отключены.",
      "banner.server.unsafe_eval":
        "Для plugin-фреймов включён unsafe-eval: CSP фреймов разрешает 'unsafe-eval'.",
      "banner.server.unrestricted_reads":
        "Включено неограниченное чтение: область чтения песочницы не защищена.",
      "banner.session.full_access":
        "Для этого сеанса включён полный доступ: команды выполняются без песочницы, подтверждения пропускаются.",
      "banner.session.auto_review":
        "Для этого сеанса включена автопроверка: каждый вызов инструмента проверяет модель (экспериментально).",
      "error.noSession": "Откройте или создайте сеанс, чтобы изменить доступ.",
      "error.forbidden": "Сервер работает только на чтение и отклоняет этот уровень доступа.",
      "error.badRequest": "Сервер отклонил запрос доступа (HTTP 400).",
      "error.request": "Не удалось изменить доступ: {message}",
      "error.load": "Не удалось загрузить разрешения сеанса: {message}",
      "notice.saved": "Доступ обновлён",
      "notice.presetSaved": "Пресет обновлён",
      "notice.fullAccessEnabled": "Полный доступ включён для этого сеанса",
    },
  };

  function accessT(key, params) {
    if (officialLocaleFace) return officialLocaleFace.bind("access")(key, params);
    var table = ACCESS_MESSAGES[currentUiLanguage()] || {};
    var fallback = ACCESS_MESSAGES.en || {};
    var template = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : fallback[key];
    if (typeof template !== "string") return key;
    if (params && typeof params === "object") {
      template = template.replace(/\{(\w+)\}/g, function (match, name) {
        return Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match;
      });
    }
    return template;
  }

  function accessMessage(key, params) {
    return { key: key, params: params || null };
  }

  function renderAccessMessage(message) {
    if (!message) return "";
    if (typeof message === "string") return message;
    return accessT(message.key, message.params || {});
  }

  // Custom dshr panels (Settings / Plugins / Market) on the official shell.
  // These are local UI strings; plugin titles, descriptions and server error
  // bodies remain content returned by the server.
  var PANEL_MESSAGES = {
    en: {
      "panel.settings": "Settings",
      "panel.plugins": "Plugins",
      "panel.market": "Market",
      "panel.close": "Close",
      "loading.settings": "Loading settings…",
      "section.general": "General",
      "label.language": "Language",
      "section.models": "Models",
      "label.active": "Active: ",
      "label.provider": "Provider",
      "label.model": "Model",
      "button.saveModel": "Save model",
      "section.quality": "Quality",
      "section.webSearch": "Web search",
      "notice.languageSaved": "Language saved",
      "notice.modelSaved": "Model saved",
      "notice.enabling": "Enabling {name}…",
      "notice.disabling": "Disabling {name}…",
      "loading.plugins": "Loading plugins…",
      "plugins.empty": "No installed plugins",
      "plugin.meta.file": "file plugin",
      "plugin.meta.enabled": "enabled",
      "plugin.meta.disabled": "disabled",
      "plugin.meta.running": "running",
      "plugin.disable": "Disable",
      "plugin.enable": "Enable",
      "plugins.clientsPrefix": "Client halves: ",
      "loading.market": "Loading market…",
      "market.indexStatus": "Index: {url} · {total} plugin(s)",
      "market.noIndex": "No index loaded",
      "market.noIndexConfigured": "No market index configured",
      "market.searchPlaceholder": "Search plugins…",
      "market.search": "Search",
      "market.preparing": "Preparing preview…",
      "market.preview": "Preview",
      "market.previewPrefix": "Preview: ",
      "market.confirmInstall": "Confirm install",
      "market.cancel": "Cancel",
      "market.installingButton": "Installing…",
      "market.installing": "Installing {name}…",
      "market.installed": "Installed {name}",
      "market.installedSuffix": "installed",
      "market.noPlugins": "No plugins found",
      "market.retry": "Retry",
      "market.indexSelect": "Market index",
      "market.indexError": "Could not load the market index {url}: {message}",
      "market.installFailed": "Install failed: {message}",
      "market.installFailedUnknown": "the installer failed without a message",
      "market.incompatible": "Not compatible with this harness: {reason}",
      "market.forceInstall": "Install anyway",
      "market.forceHint": "Required host services are missing; installation may succeed but the plugin may fail to load.",
      "market.missing": "Missing host capabilities: {missing}.",
      "market.advisory": "DSH API advisory: declares {requirement}; supported DSH API profiles: {profiles}. Installation is not blocked.",
      "market.unknown": "The plugin does not declare engines.dsh: DSH API compatibility is unverified. Installation is not blocked.",
      // English-only probe key: a missing Russian entry must fall back to
      // this value (pinned by scripts/web-e2e.py through window.__dshrPanelT).
      "fallback.probe": "English fallback",
    },
    ru: {
      "panel.settings": "Настройки",
      "panel.plugins": "Плагины",
      "panel.market": "Маркет",
      "panel.close": "Закрыть",
      "loading.settings": "Загрузка настроек…",
      "section.general": "Общие",
      "label.language": "Язык",
      "section.models": "Модели",
      "label.active": "Активно: ",
      "label.provider": "Провайдер",
      "label.model": "Модель",
      "button.saveModel": "Сохранить модель",
      "section.quality": "Качество",
      "section.webSearch": "Веб-поиск",
      "notice.languageSaved": "Язык сохранён",
      "notice.modelSaved": "Модель сохранена",
      "notice.enabling": "Включение {name}…",
      "notice.disabling": "Отключение {name}…",
      "loading.plugins": "Загрузка плагинов…",
      "plugins.empty": "Нет установленных плагинов",
      "plugin.meta.file": "файловый плагин",
      "plugin.meta.enabled": "включён",
      "plugin.meta.disabled": "отключён",
      "plugin.meta.running": "работает",
      "plugin.disable": "Отключить",
      "plugin.enable": "Включить",
      "plugins.clientsPrefix": "Клиентские половины: ",
      "loading.market": "Загрузка маркета…",
      "market.indexStatus": "Индекс: {url} · {total} плагин(ов)",
      "market.noIndex": "Индекс не загружен",
      "market.noIndexConfigured": "Индекс маркета не настроен",
      "market.searchPlaceholder": "Поиск плагинов…",
      "market.search": "Поиск",
      "market.preparing": "Подготовка предпросмотра…",
      "market.preview": "Предпросмотр",
      "market.previewPrefix": "Предпросмотр: ",
      "market.confirmInstall": "Установить",
      "market.cancel": "Отмена",
      "market.installingButton": "Установка…",
      "market.installing": "Установка {name}…",
      "market.installed": "{name} установлен",
      "market.installedSuffix": "установлен",
      "market.noPlugins": "Плагины не найдены",
      "market.retry": "Повторить",
      "market.indexSelect": "Индекс маркета",
      "market.indexError": "Не удалось загрузить индекс маркета {url}: {message}",
      "market.installFailed": "Установка не удалась: {message}",
      "market.installFailedUnknown": "установщик завершился с ошибкой без сообщения",
      "market.incompatible": "Несовместим с этим харнессом: {reason}",
      "market.forceInstall": "Установить всё равно",
      "market.forceHint": "Нужных host-сервисов всё равно нет: плагин может установиться, но не загрузиться.",
      "market.missing": "Отсутствуют возможности хоста: {missing}.",
      "market.advisory": "Предупреждение DSH API: заявлено требование {requirement}; поддерживаемые DSH API-профили: {profiles}. Установка не заблокирована.",
      "market.unknown": "Плагин не заявляет engines.dsh: совместимость с DSH API не проверена. Установка не заблокирована.",
    },
  };

  function panelT(key, params) {
    if (officialLocaleFace) return officialLocaleFace.bind("panels")(key, params);
    var table = PANEL_MESSAGES[currentUiLanguage()] || {};
    var fallback = PANEL_MESSAGES.en || {};
    var template = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : fallback[key];
    if (typeof template !== "string") return key;
    if (params && typeof params === "object") {
      template = template.replace(/\{(\w+)\}/g, function (match, name) {
        return Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match;
      });
    }
    return template;
  }

  // ---------------------------------------------------------------------------
  // First-run onboarding on `/`: welcome, provider choice, write-only key,
  // connection check and model selection. Everything below talks to the same
  // setup/config/credential endpoints as the Models panel and never renders a
  // key value (only the mask returned by the server).
  // ---------------------------------------------------------------------------
  var onboardingStore = null;

  function onboardingRequest(method, path, body) {
    var headers = { Authorization: "Bearer " + token };
    if (body !== undefined) headers["Content-Type"] = "application/json";
    return fetch(path, {
      method: method,
      headers: headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    }).then(function (response) {
      return response.text().then(function (text) {
        var data = null;
        try {
          data = text ? JSON.parse(text) : null;
        } catch (ignored) {
          data = { text: text };
        }
        if (!response.ok) {
          var message = responseErrorMessage(data, response.status);
          var failure = new Error(message);
          failure.status = response.status;
          failure.data = data;
          throw failure;
        }
        return data;
      });
    });
  }

  function onboardingOption(list, id) {
    var items = Array.isArray(list) ? list : [];
    for (var index = 0; index < items.length; index += 1) {
      if (items[index] && items[index].id === id) return items[index];
    }
    return null;
  }

  function describeSetupFailure(error) {
    if (!error) return "";
    var code = String(error.code || "");
    var prefixKey = "";
    if (code === "auth_rejected") prefixKey = "failure.auth_rejected";
    else if (code === "network_error") prefixKey = "failure.network_error";
    else if (code === "protocol_error" || code === "http_error") prefixKey = "failure.protocol_error";
    else if (code === "credential_missing") prefixKey = "failure.credential_missing";
    else if (code === "apply_failed") prefixKey = "failure.apply_failed";
    var message = String(error.message || code || onboardingT("failure.default"));
    return (prefixKey ? onboardingT(prefixKey) : "") + message;
  }

  function onboardingInputStyle() {
    return {
      boxSizing: "border-box",
      padding: "8px 10px",
      borderRadius: "8px",
      border: "1px solid var(--dsw-alias-border-l3, #3a3d46)",
      background: "var(--dsw-alias-bg-l2, #20232b)",
      color: "inherit",
      font: "inherit",
      minWidth: "0",
    };
  }

  function onboardingButtonStyle(primary, danger) {
    var style = {
      boxSizing: "border-box",
      padding: "7px 12px",
      borderRadius: "8px",
      border: "1px solid var(--dsw-alias-border-l3, #3a3d46)",
      background: "transparent",
      color: "inherit",
      cursor: "pointer",
      font: "inherit",
      fontWeight: primary ? 600 : 500,
      whiteSpace: "nowrap",
    };
    if (primary) {
      style.background = "var(--dsw-alias-button-info-fill, #4c8dff)";
      style.borderColor = "transparent";
      style.color = "var(--dsw-alias-label-on-color, #fff)";
    }
    if (danger) style.color = "var(--dsw-alias-state-error-primary, #ef4444)";
    return style;
  }

  function createOnboardingStore() {
    var state = {
      phase: "idle",
      error: "",
      setup: null,
      snapshot: null,
      options: [],
      open: false,
      dismissed: false,
      providerId: "",
      modelId: "",
      keyInput: "",
      keyEditing: false,
      savingKey: false,
      removingKey: false,
      checkPhase: "idle",
      checkResult: null,
      checkError: "",
      savingModel: false,
      formError: "",
      formErrorKind: "",
      notice: "",
    };
    var listeners = new Set();
    var started = false;

    function getSnapshot() {
      return state;
    }

    function subscribe(listener) {
      listeners.add(listener);
      return function () {
        listeners.delete(listener);
      };
    }

    function update(patch) {
      state = Object.assign({}, state, patch);
      listeners.forEach(function (listener) {
        try {
          listener();
        } catch (ignored) {}
      });
    }

    function optionFromRow(row) {
      return {
        id: row.id,
        display_name: row.display_name || row.id,
        protocol: row.protocol || "",
        summary: row.summary || "",
        account: row.account === true,
        key_reference: row.key_reference || row.api_key_env || "",
        credential_configured:
          row.credential_configured === true ? true : row.credential_configured === false ? false : null,
        credential_masked: row.credential_masked || null,
        credential_source: row.credential_source || null,
        models: (Array.isArray(row.models) ? row.models : [])
          .filter(function (model) {
            return model && typeof model.id === "string" && model.id;
          })
          .map(function (model) {
            return { id: model.id, name: model.name || model.id };
          }),
        error: recordErrorText(row),
        declared: row.declared === true,
      };
    }

    function mergeOptions(snapshot, described) {
      var rows = snapshot && Array.isArray(snapshot.providers) ? snapshot.providers : [];
      var catalog = snapshot && Array.isArray(snapshot.catalog) ? snapshot.catalog : [];
      var result = [];
      rows.forEach(function (row) {
        if (row && row.id) result.push(optionFromRow(row));
      });
      catalog.forEach(function (entry) {
        if (!entry || !entry.id) return;
        if (onboardingOption(result, entry.id)) return;
        var reference = entry.api_key_env || "";
        var info =
          described && described.credentials && reference
            ? described.credentials[reference]
            : null;
        result.push({
          id: entry.id,
          display_name: entry.display_name || entry.id,
          protocol: entry.protocol || "",
          summary: entry.summary || "",
          account: entry.account === true,
          key_reference: reference,
          credential_configured:
            info && typeof info.configured === "boolean" ? info.configured : null,
          credential_masked: info && info.masked ? info.masked : null,
          credential_source: info && info.source ? info.source : null,
          models: (Array.isArray(entry.models) ? entry.models : [])
            .filter(function (model) {
              return model && typeof model.id === "string" && model.id;
            })
            .map(function (model) {
              return { id: model.id, name: model.name || model.id };
            }),
          error: null,
          declared: false,
        });
      });
      return result;
    }

    function defaultModelFor(option, setup, providerId, current) {
      if (!option) return "";
      var ids = (option.models || []).map(function (model) {
        return model.id;
      });
      if (current && (ids.length === 0 || ids.indexOf(current) >= 0)) return current;
      var activeModel =
        setup && setup.active && setup.active.provider === providerId
          ? String(setup.active.model || "")
          : "";
      if (activeModel && (ids.length === 0 || ids.indexOf(activeModel) >= 0)) return activeModel;
      return ids.length > 0 ? ids[0] : "";
    }

    function describeMissingCatalogCredentials(snapshot) {
      var rows = snapshot && Array.isArray(snapshot.providers) ? snapshot.providers : [];
      var catalog = snapshot && Array.isArray(snapshot.catalog) ? snapshot.catalog : [];
      var references = [];
      catalog.forEach(function (entry) {
        if (!entry || !entry.id || !entry.api_key_env) return;
        if (rows.some(function (row) { return row && row.id === entry.id; })) return;
        if (references.indexOf(entry.api_key_env) < 0) references.push(entry.api_key_env);
      });
      if (references.length === 0) return Promise.resolve(null);
      return onboardingRequest("POST", "/v1/credentials/describe", {
        references: references.slice(0, 64),
      }).catch(function () {
        return null;
      });
    }

    function refresh(options) {
      options = options || {};
      return Promise.all([
        onboardingRequest("GET", "/v1/setup"),
        onboardingRequest("GET", "/v1/config/providers"),
      ])
        .then(function (results) {
          return describeMissingCatalogCredentials(results[1]).then(function (described) {
            var setup = results[0] || {};
            var snapshot = results[1] || {};
            var optionList = mergeOptions(snapshot, described);
            var needs = setup.needs_provider === true;
            var previousNeeds = state.setup ? state.setup.needs_provider === true : null;
            var open = state.open;
            var dismissed = state.dismissed;
            if (previousNeeds === null) {
              open = needs && !dismissed;
            } else if (needs && previousNeeds === false) {
              open = true;
              dismissed = false;
            } else if (!needs && options.closeOnReady) {
              open = false;
            } else if (!needs && !options.preserveOpen) {
              open = false;
            }
            var providerId = state.providerId;
            if (!onboardingOption(optionList, providerId)) {
              var activeProvider =
                setup.active && setup.active.provider ? String(setup.active.provider) : "";
              providerId = onboardingOption(optionList, activeProvider)
                ? activeProvider
                : optionList.length > 0
                  ? optionList[0].id
                  : "";
            }
            var option = onboardingOption(optionList, providerId);
            var modelIds = option
              ? option.models.map(function (model) {
                  return model.id;
                })
              : [];
            var modelId = state.modelId;
            if (!option || providerId !== state.providerId) {
              modelId = defaultModelFor(option, setup, providerId, "");
            } else if (!modelId) {
              modelId = defaultModelFor(option, setup, providerId, "");
            } else if (modelIds.length > 0 && modelIds.indexOf(modelId) < 0) {
              modelId = defaultModelFor(option, setup, providerId, "");
            }
            update({
              phase: "ready",
              error: "",
              setup: setup,
              snapshot: snapshot,
              options: optionList,
              providerId: providerId,
              modelId: modelId,
              open: open,
              dismissed: dismissed,
            });
            return state;
          });
        })
        .catch(function (error) {
          update({
            phase: state.snapshot ? "ready" : "error",
            error: String((error && error.message) || error),
          });
          return state;
        });
    }

    function start() {
      if (started) return;
      started = true;
      if (state.phase === "idle") update({ phase: "loading" });
      refresh({});
      try {
        var source = new EventSource(
          "/v1/config/providers/events?token=" + encodeURIComponent(token),
        );
        ["providers", "apply_error", "resync"].forEach(function (name) {
          source.addEventListener(name, function () {
            // External changes hydrate the form but never dismiss an open
            // onboarding: only an explicit "Start chatting" closes it.
            refresh({ preserveOpen: true });
          });
        });
      } catch (ignored) {}
    }

    function selectProvider(id) {
      var option = onboardingOption(state.options, id);
      if (!option) return;
      update({
        providerId: id,
        modelId: defaultModelFor(option, state.setup, id, ""),
        keyInput: "",
        keyEditing: false,
        savingKey: false,
        removingKey: false,
        checkPhase: "idle",
        checkResult: null,
        checkError: "",
        formError: "",
        formErrorKind: "",
        notice: "",
      });
    }

    function setModel(modelId) {
      update({ modelId: String(modelId), formError: "", formErrorKind: "" });
    }

    function setKeyInput(value) {
      update({ keyInput: String(value) });
    }

    function startKeyEdit() {
      update({ keyEditing: true, keyInput: "", formError: "", formErrorKind: "", notice: "" });
    }

    function cancelKeyEdit() {
      update({ keyEditing: false, keyInput: "", formError: "", formErrorKind: "" });
    }

    function setOpen(open, dismissed) {
      update({ open: open, dismissed: dismissed === undefined ? !open : dismissed });
    }

    function saveKey() {
      var option = onboardingOption(state.options, state.providerId);
      if (!option) return Promise.resolve();
      var value = state.keyInput;
      if (!value || !value.trim()) {
        update({
          formError: onboardingMessage("error.enterKey"),
          formErrorKind: "credential",
          notice: "",
        });
        return Promise.resolve();
      }
      if (!option.key_reference) {
        update({
          formError: onboardingMessage("error.noReference"),
          formErrorKind: "credential",
          notice: "",
        });
        return Promise.resolve();
      }
      var body = { value: value };
      var revision = state.snapshot && state.snapshot.credentials_revision;
      if (typeof revision === "number") body.expected_revision = revision;
      update({
        savingKey: true,
        formError: "",
        formErrorKind: "",
        notice: "",
        checkPhase: "idle",
        checkResult: null,
        checkError: "",
      });
      return onboardingRequest(
        "PUT",
        "/v1/credentials/" + encodeURIComponent(option.key_reference),
        body,
      )
        .then(function (result) {
          update({
            savingKey: false,
            keyInput: "",
            keyEditing: false,
            notice:
              result && result.masked
                ? onboardingMessage("notice.keySaved", { mask: result.masked })
                : onboardingMessage("notice.keySavedPlain"),
          });
          return refresh({ preserveOpen: true });
        })
        .catch(function (error) {
          update({
            savingKey: false,
            formError: onboardingMessage("error.keySave", {
              message: String((error && error.message) || error),
            }),
            formErrorKind: "credential",
            notice: "",
          });
          if (error && error.status === 409) return refresh({ preserveOpen: true });
        });
    }

    function removeKey() {
      var option = onboardingOption(state.options, state.providerId);
      if (!option || !option.key_reference) return Promise.resolve();
      if (option.credential_source === "env") {
        update({
          formError: onboardingMessage("error.envRemove"),
          formErrorKind: "credential",
          notice: "",
        });
        return Promise.resolve();
      }
      var path = "/v1/credentials/" + encodeURIComponent(option.key_reference);
      var revision = state.snapshot && state.snapshot.credentials_revision;
      if (typeof revision === "number") {
        path += "?expected_revision=" + encodeURIComponent(String(revision));
      }
      update({ removingKey: true, formError: "", formErrorKind: "", notice: "" });
      return onboardingRequest("DELETE", path)
        .then(function () {
          update({
            removingKey: false,
            keyEditing: false,
            keyInput: "",
            notice: onboardingMessage("notice.keyRemoved"),
            checkPhase: "idle",
            checkResult: null,
            checkError: "",
          });
          return refresh({ preserveOpen: true });
        })
        .catch(function (error) {
          update({
            removingKey: false,
            formError: onboardingMessage("error.keyRemove", {
              message: String((error && error.message) || error),
            }),
            formErrorKind: "credential",
          });
          if (error && error.status === 409) return refresh({ preserveOpen: true });
        });
    }

    function checkConnection() {
      var option = onboardingOption(state.options, state.providerId);
      if (!option) return Promise.resolve();
      update({
        checkPhase: "checking",
        checkResult: null,
        checkError: "",
        formError: "",
        formErrorKind: "",
        notice: "",
      });
      return onboardingRequest(
        "POST",
        "/v1/config/providers/" + encodeURIComponent(option.id) + "/check",
        {},
      )
        .then(function (result) {
          update({ checkPhase: "done", checkResult: result || null });
          return refresh({ preserveOpen: true });
        })
        .catch(function (error) {
          update({
            checkPhase: "error",
            checkResult: null,
            checkError: String((error && error.message) || error),
          });
        });
    }

    function continueToChat() {
      var option = onboardingOption(state.options, state.providerId);
      if (state.savingModel) return Promise.resolve();
      if (!option) {
        update({
          formError: onboardingMessage("error.chooseProvider"),
          formErrorKind: "provider",
        });
        return Promise.resolve();
      }
      if (option.credential_configured !== true) {
        update({
          formError: onboardingMessage("error.needKey", {
            provider: option.display_name || option.id,
          }),
          formErrorKind: "credential",
        });
        return Promise.resolve();
      }
      if (!state.modelId) {
        update({
          formError: onboardingMessage("error.needModel", {
            provider: option.display_name || option.id,
          }),
          formErrorKind: "model",
        });
        return Promise.resolve();
      }
      var providerId = option.id;
      var modelId = state.modelId;
      update({ savingModel: true, formError: "", formErrorKind: "", notice: "" });
      return onboardingRequest("POST", "/v1/config/model", {
        provider: providerId,
        model: modelId,
      })
        .then(function () {
          return refresh({ closeOnReady: true });
        })
        .then(function (next) {
          var setup = next && next.setup ? next.setup : {};
          update({ savingModel: false });
          if (setup.needs_provider === true) {
            var failure = setup.last_error;
            update({
              formError: { failure: failure || null },
              formErrorKind:
                failure && (failure.code === "auth_rejected" || failure.code === "network_error")
                  ? "credential"
                  : "model",
            });
          } else {
            update({
              notice: onboardingMessage("notice.providerReady"),
              formError: "",
              formErrorKind: "",
            });
          }
        })
        .catch(function (error) {
          update({
            savingModel: false,
            formError: onboardingMessage("error.modelSave", {
              message: String((error && error.message) || error),
            }),
            formErrorKind: "model",
          });
        });
    }

    return {
      getSnapshot: getSnapshot,
      subscribe: subscribe,
      start: start,
      refresh: refresh,
      selectProvider: selectProvider,
      setModel: setModel,
      setKeyInput: setKeyInput,
      startKeyEdit: startKeyEdit,
      cancelKeyEdit: cancelKeyEdit,
      setOpen: setOpen,
      saveKey: saveKey,
      removeKey: removeKey,
      checkConnection: checkConnection,
      continueToChat: continueToChat,
    };
  }

  function getOnboardingStore() {
    if (!onboardingStore) onboardingStore = createOnboardingStore();
    return onboardingStore;
  }

  function onboardingCheckSummary(result) {
    var status = String((result && result.status) || "");
    var info = { tone: "error", title: onboardingT("check.failed"), detail: "" };
    var httpStatus = result && result.http_status ? String(result.http_status) : "";
    if (status === "ok") {
      info = {
        tone: "ok",
        title: onboardingT("check.ok.title"),
        detail: onboardingT("check.ok.detail", {
          count: String((result && result.model_count) || 0),
        }),
      };
    } else if (status === "listing_unsupported") {
      info = {
        tone: "ok",
        title: onboardingT("check.listing_unsupported.title"),
        detail: onboardingT("check.listing_unsupported.detail"),
      };
    } else if (status === "credential_missing") {
      info = {
        tone: "warn",
        title: onboardingT("check.credential_missing.title"),
        detail: onboardingT("check.credential_missing.detail"),
      };
    } else if (status === "auth_rejected") {
      info = {
        tone: "error",
        title: onboardingT("check.auth_rejected.title"),
        detail: onboardingT("check.auth_rejected.detail", {
          status: httpStatus || "401/403",
        }),
      };
    } else if (status === "network_error") {
      info = {
        tone: "error",
        title: onboardingT("check.network_error.title"),
        detail: onboardingT("check.network_error.detail"),
      };
    } else if (status === "http_error") {
      info = {
        tone: "error",
        title: onboardingT("check.http_error.title"),
        detail:
          onboardingT("check.http_error.detail", { status: httpStatus || "?" }) +
          (result && result.error && result.error.retryable
            ? onboardingT("check.http_error.retryable")
            : ""),
      };
    } else if (status === "protocol_error") {
      info = {
        tone: "error",
        title: onboardingT("check.protocol_error.title"),
        detail: onboardingT("check.protocol_error.detail"),
      };
    } else {
      info.detail =
        (result && result.error && result.error.message) ||
        onboardingT("check.unknown.detail", {
          status: status || onboardingT("check.unknownStatus"),
        });
    }
    if (
      result &&
      result.error &&
      result.error.message &&
      status !== "ok" &&
      status !== "listing_unsupported" &&
      status !== "http_error" &&
      status !== "protocol_error" &&
      status !== "credential_missing" &&
      info.detail.indexOf(String(result.error.message)) < 0
    ) {
      info.detail += " " + String(result.error.message);
    }
    return info;
  }

  function onboardingCheckResult(state) {
    if (state.checkPhase === "checking") {
      return h(
        "div",
        {
          id: "dshr-onboarding-check-result",
          role: "status",
          "data-status": "checking",
          "data-tone": "pending",
          style: { fontSize: "12px", marginTop: "8px", opacity: 0.8 },
        },
        onboardingT("check.testingConnection"),
      );
    }
    if (state.checkPhase === "error") {
      return h(
        "div",
        {
          id: "dshr-onboarding-check-result",
          role: "status",
          "data-status": "request_failed",
          "data-tone": "error",
          style: {
            fontSize: "12px",
            marginTop: "8px",
            padding: "8px 10px",
            borderRadius: "8px",
            border: "1px solid var(--dsw-alias-state-error-primary, #ef4444)",
          },
        },
        onboardingT("check.requestFailed", { message: state.checkError }),
      );
    }
    if (state.checkPhase !== "done" || !state.checkResult) return null;
    var result = state.checkResult;
    var summary = onboardingCheckSummary(result);
    var toneColor =
      summary.tone === "ok"
        ? "var(--dsw-alias-state-success-primary, #3fb950)"
        : summary.tone === "warn"
          ? "var(--dsw-alias-state-warning-primary, #d29922)"
          : "var(--dsw-alias-state-error-primary, #ef4444)";
    var meta = [
      result.http_status
        ? onboardingT("meta.http", { status: String(result.http_status) })
        : "",
      typeof result.elapsed_ms === "number" ? result.elapsed_ms + " ms" : "",
      typeof result.model_count === "number"
        ? onboardingT("check.modelCount", { count: String(result.model_count) })
        : "",
    ]
      .filter(Boolean)
      .join(" · ");
    return h(
      "div",
      {
        id: "dshr-onboarding-check-result",
        role: "status",
        "data-status": String(result.status || ""),
        "data-tone": summary.tone,
        style: {
          marginTop: "8px",
          padding: "8px 10px",
          borderRadius: "8px",
          border: "1px solid " + toneColor,
          color: "var(--dsw-alias-label-primary, inherit)",
        },
      },
      h("div", { style: { fontWeight: 600, fontSize: "13px" } }, summary.title),
      h("div", { style: { fontSize: "12px", opacity: 0.85, marginTop: "2px" } }, summary.detail),
      meta
        ? h("div", { style: { fontSize: "11px", opacity: 0.65, marginTop: "4px" } }, meta)
        : null,
    );
  }

  function OnboardingDialog() {
    var store = getOnboardingStore();
    var state = React.useSyncExternalStore(store.subscribe, store.getSnapshot);
    React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
    if (!state.open || !state.setup) return null;
    var setup = state.setup;
    var option = onboardingOption(state.options, state.providerId);
    var configured = option && option.credential_configured === true;
    var editingKey = !configured || state.keyEditing;
    var sectionStyle = {
      marginTop: "14px",
      paddingTop: "12px",
      borderTop: "1px solid var(--dsw-alias-border-l2, #30323b)",
    };
    var labelStyle = { fontWeight: 600, fontSize: "13px", marginBottom: "6px" };
    var hintStyle = { fontSize: "11px", opacity: 0.7, marginTop: "6px" };
    var failure = setup.last_error;
    var setupText = setup.needs_provider
      ? failure
        ? describeSetupFailure(failure)
        : onboardingT("setup.none")
      : onboardingT("setup.ready");

    return h(
      "div",
      {
        id: "dshr-onboarding-overlay",
        style: {
          position: "fixed",
          inset: 0,
          zIndex: 2147483500,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          padding: "20px",
          background: "rgba(0, 0, 0, 0.55)",
        },
      },
      h(
        "div",
        {
          id: "dshr-onboarding",
          role: "dialog",
          "aria-modal": "true",
          "aria-labelledby": "dshr-onboarding-title",
          "data-needs-provider": String(setup.needs_provider === true),
          "data-ready": String(setup.ready === true),
          style: {
            width: "min(760px, 96vw)",
            maxHeight: "90vh",
            overflow: "auto",
            boxSizing: "border-box",
            padding: "20px 22px",
            borderRadius: "14px",
            background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
            color: "var(--dsw-alias-label-primary, #e8e8ec)",
            border: "1px solid var(--dsw-alias-border-l2, #30323b)",
            boxShadow: "0 24px 64px rgba(0, 0, 0, 0.5)",
            font: "13px/1.5 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
          },
        },
        h(
          "div",
          { style: { display: "flex", alignItems: "flex-start", gap: "12px" } },
          h(
            "div",
            { style: { flex: 1 } },
            h(
              "h2",
              { id: "dshr-onboarding-title", style: { margin: 0, fontSize: "20px", fontWeight: 600 } },
              onboardingT("title"),
            ),
            h(
              "p",
              { style: { margin: "6px 0 0", fontSize: "13px", opacity: 0.8 } },
              onboardingT("subtitle"),
            ),
          ),
          h(
            "button",
            {
              id: "dshr-onboarding-later",
              type: "button",
              onClick: function () {
                store.setOpen(false, true);
              },
              style: onboardingButtonStyle(false, false),
            },
            onboardingT("later"),
          ),
        ),
        h(
          "div",
          {
            id: "dshr-onboarding-setup-state",
            role: "status",
            "data-code": String((failure && failure.code) || ""),
            "data-needs-provider": String(setup.needs_provider === true),
            style: {
              marginTop: "12px",
              padding: "8px 10px",
              borderRadius: "8px",
              background: "var(--dsw-alias-interactive-bg-hover, #242833)",
              fontSize: "12px",
              opacity: 0.9,
            },
          },
          setupText,
        ),
        h(
          "div",
          { style: sectionStyle },
          h("div", { style: labelStyle }, onboardingT("providers.step")),
          state.options.length === 0
            ? h(
                "div",
                { id: "dshr-onboarding-no-providers", style: { fontSize: "12px", opacity: 0.75 } },
                onboardingT("providers.empty"),
              )
            : h(
                "div",
                {
                  id: "dshr-onboarding-providers",
                  role: "radiogroup",
                  "aria-label": onboardingT("providers.aria"),
                  style: {
                    display: "grid",
                    gridTemplateColumns: "repeat(auto-fill, minmax(190px, 1fr))",
                    gap: "8px",
                  },
                },
                state.options.map(function (item) {
                  var selected = item.id === state.providerId;
                  var statusText =
                    item.credential_configured === true
                      ? onboardingT("providers.keySaved")
                      : item.credential_configured === false
                        ? onboardingT("providers.noKey")
                        : "";
                  return h(
                    "button",
                    {
                      key: item.id,
                      id: "dshr-onboarding-provider-" + item.id,
                      type: "button",
                      role: "radio",
                      "aria-checked": selected ? "true" : "false",
                      "data-provider-id": item.id,
                      "data-selected": selected ? "true" : "false",
                      onClick: function () {
                        store.selectProvider(item.id);
                      },
                      style: {
                        textAlign: "left",
                        padding: "8px 10px",
                        borderRadius: "8px",
                        border: selected
                          ? "1px solid var(--dsw-alias-state-business-primary, #6ea8fe)"
                          : "1px solid var(--dsw-alias-border-l3, #3a3d46)",
                        background: selected
                          ? "var(--dsw-alias-interactive-bg-hover, #242833)"
                          : "transparent",
                        color: "inherit",
                        cursor: "pointer",
                        font: "inherit",
                      },
                    },
                    h("div", { style: { fontWeight: 600, fontSize: "13px" } }, item.display_name || item.id),
                    h(
                      "div",
                      { style: { fontSize: "11px", opacity: 0.7, marginTop: "2px" } },
                      [item.protocol, item.account ? onboardingT("providers.account") : "", statusText]
                        .filter(Boolean)
                        .join(" · "),
                    ),
                    item.error
                      ? h(
                          "div",
                          {
                            style: {
                              fontSize: "11px",
                              color: "var(--dsw-alias-state-error-primary, #ef4444)",
                              marginTop: "2px",
                            },
                          },
                          item.error,
                        )
                      : null,
                  );
                }),
              ),
          option
            ? h(
                "div",
                { id: "dshr-onboarding-provider-details", style: { ...hintStyle, marginTop: "8px" } },
                (option.summary || "") +
                  (option.key_reference
                    ? " " + onboardingT("providers.keyVariable", { reference: option.key_reference })
                    : ""),
              )
            : null,
        ),
        option
          ? h(
              "div",
              { style: sectionStyle },
              h("div", { style: labelStyle }, onboardingT("key.step")),
              configured && !state.keyEditing
                ? h(
                    "div",
                    null,
                    h(
                      "div",
                      { style: { display: "flex", alignItems: "center", gap: "10px", flexWrap: "wrap" } },
                      h(
                        "code",
                        {
                          id: "dshr-onboarding-credential-masked",
                          "data-masked": "true",
                          style: {
                            padding: "3px 8px",
                            borderRadius: "6px",
                            background: "var(--dsw-alias-bg-l2, #20232b)",
                            fontSize: "13px",
                          },
                        },
                        option.credential_masked || "••••••••",
                      ),
                      h(
                        "span",
                        { id: "dshr-onboarding-credential-source", style: { fontSize: "12px", opacity: 0.75 } },
                        option.credential_source === "env"
                          ? onboardingT("key.sourceEnv")
                          : option.credential_source === "config"
                            ? onboardingT("key.sourceConfig")
                            : onboardingT("key.sourceConfigured"),
                      ),
                    ),
                    h(
                      "div",
                      { style: { display: "flex", gap: "8px", marginTop: "8px", flexWrap: "wrap" } },
                      h(
                        "button",
                        {
                          id: "dshr-onboarding-replace-key",
                          type: "button",
                          onClick: function () {
                            store.startKeyEdit();
                          },
                          style: onboardingButtonStyle(false, false),
                        },
                        onboardingT("key.replace"),
                      ),
                      h(
                        "button",
                        {
                          id: "dshr-onboarding-remove-key",
                          type: "button",
                          onClick: function () {
                            store.removeKey();
                          },
                          disabled: state.removingKey || option.credential_source === "env",
                          style: onboardingButtonStyle(false, true),
                        },
                        state.removingKey ? onboardingT("key.removing") : onboardingT("key.remove"),
                      ),
                    ),
                    option.credential_source === "env"
                      ? h(
                          "div",
                          { style: hintStyle },
                          onboardingT("key.envHint"),
                        )
                      : null,
                  )
                : h(
                    "div",
                    null,
                    h(
                      "div",
                      { style: { display: "flex", gap: "8px", flexWrap: "wrap" } },
                      h("input", {
                        id: "dshr-onboarding-key",
                        type: "password",
                        autoComplete: "new-password",
                        spellCheck: false,
                        "aria-label": onboardingT("key.aria"),
                        placeholder: option.key_reference
                          ? onboardingT("key.placeholderFor", { reference: option.key_reference })
                          : onboardingT("key.placeholder"),
                        value: state.keyInput,
                        onChange: function (event) {
                          store.setKeyInput(event.target.value);
                        },
                        onKeyDown: function (event) {
                          if (event.key === "Enter") {
                            event.preventDefault();
                            store.saveKey();
                          }
                        },
                        style: Object.assign(onboardingInputStyle(), { flex: "1 1 260px" }),
                      }),
                      h(
                        "button",
                        {
                          id: "dshr-onboarding-save-key",
                          type: "button",
                          disabled: state.savingKey,
                          onClick: function () {
                            store.saveKey();
                          },
                          style: onboardingButtonStyle(true, false),
                        },
                        state.savingKey
                          ? onboardingT("key.saving")
                          : configured
                            ? onboardingT("key.saveNew")
                            : onboardingT("key.save"),
                      ),
                      configured
                        ? h(
                            "button",
                            {
                              id: "dshr-onboarding-cancel-key",
                              type: "button",
                              onClick: function () {
                                store.cancelKeyEdit();
                              },
                              style: onboardingButtonStyle(false, false),
                            },
                            onboardingT("key.cancel"),
                          )
                        : null,
                    ),
                    h(
                      "div",
                      { style: hintStyle },
                      (option.key_reference
                        ? onboardingT("key.hintStored", { reference: option.key_reference })
                        : "") + onboardingT("key.hintMasked"),
                    ),
                  ),
              state.notice
                ? h(
                    "div",
                    {
                      id: "dshr-onboarding-notice",
                      role: "status",
                      style: {
                        fontSize: "12px",
                        marginTop: "8px",
                        color: "var(--dsw-alias-state-success-primary, #3fb950)",
                      },
                    },
                    renderOnboardingMessage(state.notice),
                  )
                : null,
            )
          : null,
        option
          ? h(
              "div",
              { style: sectionStyle },
              h("div", { style: labelStyle }, onboardingT("check.step")),
              h(
                "div",
                { style: { display: "flex", gap: "8px", alignItems: "center", flexWrap: "wrap" } },
                h(
                  "button",
                  {
                    id: "dshr-onboarding-check",
                    type: "button",
                    disabled: state.checkPhase === "checking",
                    onClick: function () {
                      store.checkConnection();
                    },
                    style: onboardingButtonStyle(false, false),
                  },
                  state.checkPhase === "checking"
                    ? onboardingT("check.testing")
                    : onboardingT("check.button"),
                ),
                h(
                  "span",
                  { style: { fontSize: "12px", opacity: 0.7 } },
                  onboardingT("check.hint"),
                ),
              ),
              onboardingCheckResult(state),
            )
          : null,
        option
          ? h(
              "div",
              { style: sectionStyle },
              h("div", { style: labelStyle }, onboardingT("model.step")),
              option.models.length > 0
                ? h(
                    "select",
                    {
                      id: "dshr-onboarding-model",
                      "aria-label": onboardingT("model.aria"),
                      value: state.modelId,
                      onChange: function (event) {
                        store.setModel(event.target.value);
                      },
                      style: onboardingInputStyle(),
                    },
                    h("option", { value: "" }, onboardingT("model.selectEmpty")),
                    option.models.map(function (model) {
                      return h(
                        "option",
                        { key: model.id, value: model.id },
                        model.name && model.name !== model.id
                          ? model.name + " (" + model.id + ")"
                          : model.id,
                      );
                    }),
                  )
                : h("input", {
                    id: "dshr-onboarding-model-custom",
                    type: "text",
                    "aria-label": onboardingT("model.customAria"),
                    placeholder: onboardingT("model.customPlaceholder"),
                    spellCheck: false,
                    value: state.modelId,
                    onChange: function (event) {
                      store.setModel(event.target.value);
                    },
                    style: Object.assign(onboardingInputStyle(), { width: "min(320px, 100%)" }),
                  }),
              option.models.length === 0
                ? h(
                    "div",
                    { style: hintStyle },
                    onboardingT("model.customHint"),
                  )
                : null,
            )
          : null,
        state.formError
          ? h(
              "div",
              {
                id: "dshr-onboarding-error",
                role: "alert",
                "data-kind": state.formErrorKind || "error",
                style: {
                  marginTop: "12px",
                  padding: "8px 10px",
                  borderRadius: "8px",
                  border: "1px solid var(--dsw-alias-state-error-primary, #ef4444)",
                  color: "var(--dsw-alias-state-error-primary, #ef4444)",
                  fontSize: "12px",
                },
              },
              renderOnboardingMessage(state.formError),
            )
          : null,
        h(
          "div",
          { style: { display: "flex", alignItems: "center", gap: "10px", marginTop: "18px" } },
          h(
            "span",
            { style: { flex: 1, fontSize: "11px", opacity: 0.65 } },
            onboardingT("footer.hint"),
          ),
          h(
            "button",
            {
              id: "dshr-onboarding-continue",
              type: "button",
              disabled: state.savingModel,
              onClick: function () {
                store.continueToChat();
              },
              style: onboardingButtonStyle(true, false),
            },
            state.savingModel ? onboardingT("footer.starting") : onboardingT("footer.start"),
          ),
        ),
      ),
    );
  }

  function OnboardingBanner() {
    var store = getOnboardingStore();
    var state = React.useSyncExternalStore(store.subscribe, store.getSnapshot);
    React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
    var rectState = React.useState(null);
    var rect = rectState[0];
    var setRect = rectState[1];
    var visible =
      state.phase === "ready" && state.setup && state.setup.needs_provider === true;
    React.useEffect(
      function () {
        if (!visible) {
          setRect(null);
          return undefined;
        }
        var cancelled = false;
        function measure() {
          if (cancelled) return;
          var card = document.querySelector("[data-composer-card]");
          if (!card) {
            setRect(function (prev) {
              return prev === null ? prev : null;
            });
            return;
          }
          var box = card.getBoundingClientRect();
          if (box.width <= 0) return;
          var next = {
            left: Math.round(box.left),
            top: Math.round(box.top),
            width: Math.round(box.width),
          };
          setRect(function (prev) {
            if (prev && prev.left === next.left && prev.top === next.top && prev.width === next.width) {
              return prev;
            }
            return next;
          });
        }
        measure();
        var timer = setInterval(measure, 250);
        window.addEventListener("resize", measure);
        return function () {
          cancelled = true;
          clearInterval(timer);
          window.removeEventListener("resize", measure);
        };
      },
      [visible],
    );
    if (!visible || !rect) return null;
    return h(
      "div",
      {
        id: "dshr-composer-banner",
        role: "status",
        "data-dshr-composer-banner": "true",
        style: {
          position: "fixed",
          left: rect.left + "px",
          width: rect.width + "px",
          top: Math.max(8, rect.top - 52) + "px",
          zIndex: 2147480000,
          boxSizing: "border-box",
          display: "flex",
          alignItems: "center",
          gap: "10px",
          padding: "8px 12px",
          borderRadius: "10px",
          border: "1px solid var(--dsw-alias-state-warning-primary, #d29922)",
          background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
          color: "var(--dsw-alias-label-primary, #e8e8ec)",
          boxShadow: "0 8px 24px rgba(0, 0, 0, 0.35)",
          font: "12px/1.4 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
        },
      },
      h(
        "span",
        { style: { flex: 1 } },
        onboardingT("banner.text"),
      ),
      h(
        "button",
        {
          id: "dshr-composer-banner-open",
          type: "button",
          onClick: function () {
            store.setOpen(true, false);
          },
          style: onboardingButtonStyle(true, false),
        },
        onboardingT("banner.open"),
      ),
    );
  }

  function OnboardingRoot() {
    return h(React.Fragment, null, h(OnboardingDialog, {}), h(OnboardingBanner, {}));
  }

  function mountOnboarding() {
    var store = getOnboardingStore();
    var host = document.getElementById("dshr-onboarding-root");
    if (!host) {
      host = document.createElement("div");
      host.id = "dshr-onboarding-root";
      document.body.appendChild(host);
      var root = ReactDOM.createRoot(host);
      root.render(h(OnboardingRoot, {}));
      window.__dshrOnboarding = root;
    }
    store.start();
  }

  // ---------------------------------------------------------------------------
  // Task 3 access/preset controls on `/` (official React shell):
  // - access chip (read_only / workspace_write / danger_full / auto_review)
  //   and preset chip rendered through the official composer slot
  //   `conversation.input.permission`;
  // - the D-4 full-access gate: consequences dialog + explicit checkbox, no
  //   request until confirmed, `acknowledge: "full-access"` in the PUT body;
  // - persistent server banners from `/v1/health` access.banners and a
  //   session-level indicator for an effective dangerous access level.
  // ---------------------------------------------------------------------------
  var officialAccessStore = null;
  var ACCESS_PRESETS = ["plan", "coding", "question", "orchestration"];
  var ACCESS_LEVELS = ["read_only", "workspace_write", "danger_full", "auto_review"];

  function accessRequest(method, path, body) {
    var headers = { Authorization: "Bearer " + token };
    if (body !== undefined) headers["Content-Type"] = "application/json";
    return fetch(path, {
      method: method,
      headers: headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    }).then(function (response) {
      return response.text().then(function (text) {
        var data = null;
        try {
          data = text ? JSON.parse(text) : null;
        } catch (ignored) {
          data = { text: text };
        }
        if (!response.ok) {
          var message = responseErrorMessage(data, response.status);
          var failure = new Error(message);
          failure.status = response.status;
          failure.data = data;
          throw failure;
        }
        return data;
      });
    });
  }

  function accessServerMode(health) {
    if (health && health.access && typeof health.access.mode === "string" && health.access.mode) {
      return health.access.mode;
    }
    if (health && typeof health.permission_mode === "string" && health.permission_mode) {
      return health.permission_mode;
    }
    return "workspace_write";
  }

  function accessEffective(state) {
    var permission = (state && state.permission) || {};
    var health = (state && state.health) || null;
    var presetValue = permission.preset || (health && health.default_preset) || "coding";
    if (ACCESS_PRESETS.indexOf(presetValue) < 0) presetValue = "coding";
    var accessValue = permission.access;
    if (!accessValue) {
      // The server applies role presets on top of its configured mode: Plan,
      // Question and Orchestration stay read-only unless the session has an
      // explicit access level. Do not inherit `serve --danger` into such a
      // preset and show a misleading session Full-access banner.
      accessValue = presetValue === "coding" ? accessServerMode(health) : "read_only";
    }
    if (ACCESS_LEVELS.indexOf(accessValue) < 0) accessValue = "workspace_write";
    return { access: accessValue, preset: presetValue };
  }

  /// A read-only role preset is not actually read-only while the session has
  /// effective Full access: the server ApprovalPolicy lets `danger_full`
  /// override Plan/Question/Orchestration. Describe that explicitly instead of
  /// promising read-only behavior next to the Full access banner.
  function presetDescriptionKey(presetValue, accessValue) {
    if (accessValue === "danger_full" && presetValue !== "coding") {
      return "preset.desc." + presetValue + ".full";
    }
    return "preset.desc." + presetValue;
  }

  function accessAckToken(health) {
    var acknowledge = health && health.access && health.access.acknowledge;
    if (acknowledge && typeof acknowledge.danger_full === "string" && acknowledge.danger_full) {
      return acknowledge.danger_full;
    }
    return "full-access";
  }

  function accessRequestError(error) {
    if (error && error.status === 403) return accessMessage("error.forbidden");
    if (error && error.status === 400) return accessMessage("error.badRequest");
    return accessMessage("error.request", {
      message: String((error && error.message) || error || "unknown error"),
    });
  }

  function createAccessStore(environment) {
    var state = {
      healthPhase: "idle",
      health: null,
      healthError: "",
      sessionId: null,
      permission: null,
      permissionError: "",
      menu: "",
      menuAnchor: null,
      dialogOpen: false,
      dialogChecked: false,
      saving: false,
      error: "",
      notice: "",
    };
    var listeners = new Set();
    var started = false;
    var healthTimer = null;

    function getSnapshot() {
      return state;
    }

    function subscribe(listener) {
      listeners.add(listener);
      return function () {
        listeners.delete(listener);
      };
    }

    function update(patch) {
      state = Object.assign({}, state, patch);
      listeners.forEach(function (listener) {
        try {
          listener();
        } catch (ignored) {}
      });
    }

    function refreshHealth() {
      return accessRequest("GET", "/v1/health")
        .then(function (info) {
          var next = info || null;
          if (JSON.stringify(next) === JSON.stringify(state.health) && state.healthPhase === "ready") {
            return next;
          }
          update({ healthPhase: "ready", health: next, healthError: "" });
          return next;
        })
        .catch(function (error) {
          if (state.health) return;
          update({
            healthPhase: "error",
            healthError: String((error && error.message) || error),
          });
        });
    }

    function loadPermission(id) {
      if (!id) {
        update({ permission: null, permissionError: "" });
        return Promise.resolve();
      }
      return accessRequest(
        "GET",
        "/v1/sessions/" + encodeURIComponent(id) + "/permission",
      )
        .then(function (result) {
          if (state.sessionId !== id) return;
          update({
            permission:
              result && typeof result === "object"
                ? { preset: result.preset || null, access: result.access || null }
                : { preset: null, access: null },
            permissionError: "",
          });
        })
        .catch(function (error) {
          if (state.sessionId !== id) return;
          update({
            permission: null,
            permissionError: accessMessage("error.load", {
              message: String((error && error.message) || error),
            }),
          });
        });
    }

    function syncSession() {
      var id = environment && environment.main ? environment.main.getSnapshot() : null;
      id = typeof id === "string" && id ? id : null;
      if (id === state.sessionId) return;
      update({
        sessionId: id,
        permission: null,
        permissionError: "",
        menu: "",
        menuAnchor: null,
        dialogOpen: false,
        dialogChecked: false,
        saving: false,
        error: "",
        notice: "",
      });
      if (id) loadPermission(id);
    }

    function savePermission(body, noticeKey, fromDialog) {
      if (state.saving) return Promise.resolve();
      var id = state.sessionId;
      if (!id) {
        update({ error: accessMessage("error.noSession") });
        return Promise.resolve();
      }
      update({ saving: true, error: "", notice: "" });
      return accessRequest(
        "PUT",
        "/v1/sessions/" + encodeURIComponent(id) + "/permission",
        body,
      )
        .then(function (result) {
          if (state.sessionId !== id) return;
          var previous = state.permission || {};
          var nextPermission = {
            preset:
              result && Object.prototype.hasOwnProperty.call(result, "preset")
                ? result.preset
                : previous.preset || null,
            access:
              result && Object.prototype.hasOwnProperty.call(result, "access")
                ? result.access
                : previous.access || null,
          };
          var patch = {
            saving: false,
            permission: nextPermission,
            permissionError: "",
            error: "",
            // The access chip itself is the confirmation. A floating success
            // notice over the composer hides the text the user is typing.
            notice: "",
          };
          if (fromDialog) {
            patch.dialogOpen = false;
            patch.dialogChecked = false;
          }
          update(patch);
        })
        .catch(function (error) {
          if (state.sessionId !== id) return;
          var patch = { saving: false, error: accessRequestError(error) };
          if (fromDialog) patch.dialogChecked = false;
          update(patch);
        });
    }

    function toggleMenu(name, anchor) {
      if (state.menu === name) {
        update({ menu: "", menuAnchor: null });
        return;
      }
      update({ menu: name, menuAnchor: anchor || null });
    }

    function closeMenus() {
      if (state.menu !== "" || state.menuAnchor !== null) {
        update({ menu: "", menuAnchor: null });
      }
    }

    function choosePreset(key) {
      if (ACCESS_PRESETS.indexOf(key) < 0) return;
      update({ menu: "", menuAnchor: null, error: "", notice: "" });
      if (!state.sessionId) {
        update({ error: accessMessage("error.noSession") });
        return;
      }
      savePermission({ preset: key }, "notice.presetSaved");
    }

    function chooseAccess(key) {
      if (ACCESS_LEVELS.indexOf(key) < 0) return;
      update({ menu: "", menuAnchor: null, error: "", notice: "" });
      if (!state.sessionId) {
        update({ error: accessMessage("error.noSession") });
        return;
      }
      if (accessServerMode(state.health) === "read_only" && key !== "read_only") {
        update({ error: accessMessage("error.forbidden") });
        return;
      }
      // Full access is never sent before the explicit checkbox confirmation.
      if (key === "danger_full") {
        update({ dialogOpen: true, dialogChecked: false });
        return;
      }
      savePermission({ access: key }, "notice.saved");
    }

    function setDialogChecked(checked) {
      update({ dialogChecked: checked === true });
    }

    function cancelFullAccess() {
      if (state.saving) return;
      update({ dialogOpen: false, dialogChecked: false, error: "" });
    }

    function confirmFullAccess() {
      if (!state.dialogOpen || !state.dialogChecked || state.saving) return Promise.resolve();
      return savePermission(
        { access: "danger_full", acknowledge: accessAckToken(state.health) },
        "notice.fullAccessEnabled",
        true,
      );
    }

    function start() {
      if (started) return healthTimer;
      started = true;
      if (environment && environment.main && typeof environment.main.subscribe === "function") {
        environment.main.subscribe(syncSession);
      }
      syncSession();
      refreshHealth();
      try {
        healthTimer = setInterval(refreshHealth, 10000);
      } catch (ignored) {}
      return healthTimer;
    }

    return {
      getSnapshot: getSnapshot,
      subscribe: subscribe,
      start: start,
      refreshHealth: refreshHealth,
      refreshPermission: function () {
        return loadPermission(state.sessionId);
      },
      toggleMenu: toggleMenu,
      closeMenus: closeMenus,
      choosePreset: choosePreset,
      chooseAccess: chooseAccess,
      setDialogChecked: setDialogChecked,
      cancelFullAccess: cancelFullAccess,
      confirmFullAccess: confirmFullAccess,
    };
  }

  function accessControlButtonStyle(active, danger) {
    return {
      boxSizing: "border-box",
      display: "inline-flex",
      alignItems: "center",
      gap: "6px",
      padding: "4px 10px",
      height: "28px",
      borderRadius: "999px",
      border:
        "1px solid " +
        (danger
          ? "var(--dsw-alias-state-error-primary, #ef4444)"
          : active
            ? "var(--dsw-alias-state-business-primary, #6ea8fe)"
            : "var(--dsw-alias-border-l2, #3a3d46)"),
      background: danger
        ? "rgba(239, 68, 68, 0.12)"
        : "var(--dsw-alias-bg-l2, #20232b)",
      color: danger ? "var(--dsw-alias-state-error-primary, #ef4444)" : "inherit",
      cursor: "pointer",
      font: "12px/1.2 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
      whiteSpace: "nowrap",
    };
  }

  function accessMenuOptionStyle(selected, disabled, danger) {
    return {
      display: "block",
      width: "100%",
      boxSizing: "border-box",
      textAlign: "left",
      padding: "8px 8px",
      marginBottom: "4px",
      borderRadius: "8px",
      border: selected
        ? "1px solid var(--dsw-alias-state-business-primary, #6ea8fe)"
        : "1px solid transparent",
      background: selected
        ? "var(--dsw-alias-interactive-bg-hover, #242833)"
        : "transparent",
      color: danger && !disabled ? "var(--dsw-alias-state-error-primary, #ef4444)" : "inherit",
      cursor: disabled ? "not-allowed" : "pointer",
      opacity: disabled ? 0.5 : 1,
      font: "inherit",
    };
  }

  function accessDialogButtonStyle(primary, danger) {
    var style = {
      boxSizing: "border-box",
      padding: "7px 12px",
      borderRadius: "8px",
      border: "1px solid var(--dsw-alias-border-l3, #3a3d46)",
      background: "transparent",
      color: "inherit",
      cursor: "pointer",
      font: "inherit",
      fontWeight: primary ? 600 : 500,
      whiteSpace: "nowrap",
    };
    if (primary) {
      style.background = danger
        ? "var(--dsw-alias-state-error-primary, #ef4444)"
        : "var(--dsw-alias-button-info-fill, #4c8dff)";
      style.borderColor = "transparent";
      style.color = "#fff";
    }
    return style;
  }

  function accessExperimentalBadge() {
    return {
      fontSize: "10px",
      fontWeight: 600,
      letterSpacing: "0.04em",
      padding: "1px 5px",
      borderRadius: "4px",
      border: "1px solid var(--dsw-alias-state-warning-primary, #d29922)",
      color: "var(--dsw-alias-state-warning-primary, #d29922)",
    };
  }

  function AccessControls() {
    var store = officialAccessStore;
    React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
    if (!store) return null;
    var state = React.useSyncExternalStore(store.subscribe, store.getSnapshot);
    React.useEffect(function () {
      function onPointerDown(event) {
        var target = event && event.target;
        if (
          target &&
          typeof target.closest === "function" &&
          (target.closest("#dshr-access-controls") || target.closest("#dshr-access-popovers"))
        ) {
          return;
        }
        store.closeMenus();
      }
      document.addEventListener("mousedown", onPointerDown);
      return function () {
        document.removeEventListener("mousedown", onPointerDown);
      };
    }, []);
    var effective = accessEffective(state);
    var mode = accessServerMode(state.health);
    var ready = !!state.health && !!state.sessionId;
    var accessName = accessT("access." + effective.access);
    var presetName = accessT("preset." + effective.preset);
    function anchorFor(event) {
      var rect = event.currentTarget.getBoundingClientRect();
      return {
        left: rect.left,
        top: rect.top,
        bottom: rect.bottom,
        right: rect.right,
        width: rect.width,
      };
    }
    return h(
      "div",
      {
        id: "dshr-access-controls",
        "data-access-controls": "true",
        style: {
          display: "inline-flex",
          alignItems: "center",
          gap: "6px",
          position: "relative",
          zIndex: 30,
        },
      },
      h(
        "button",
        {
          id: "dshr-preset-chip",
          type: "button",
          "data-preset": effective.preset,
          "aria-haspopup": "listbox",
          "aria-expanded": state.menu === "preset" ? "true" : "false",
          "aria-label": accessT("preset.aria") + ": " + presetName,
          title:
            accessT("preset.aria") +
            ": " +
            presetName +
            " — " +
            accessT(presetDescriptionKey(effective.preset, effective.access)),
          disabled: !ready || state.saving,
          onClick: function (event) {
            store.toggleMenu("preset", anchorFor(event));
          },
          style: accessControlButtonStyle(state.menu === "preset", false),
        },
        h("span", { style: { opacity: 0.65, fontSize: "11px" } }, accessT("preset.label")),
        h("span", { style: { fontWeight: 600 } }, presetName),
      ),
      h(
        "button",
        {
          id: "dshr-access-chip",
          type: "button",
          "data-access": effective.access,
          "data-server-mode": mode,
          "aria-haspopup": "listbox",
          "aria-expanded": state.menu === "access" ? "true" : "false",
          "aria-label": accessT("access.aria", { name: accessName }),
          title:
            accessT("access.aria", { name: accessName }) +
            " — " +
            accessT("access.desc." + effective.access),
          disabled: !ready || state.saving,
          onClick: function (event) {
            store.toggleMenu("access", anchorFor(event));
          },
          style: accessControlButtonStyle(
            state.menu === "access",
            effective.access === "danger_full",
          ),
        },
        h("span", { style: { opacity: 0.65, fontSize: "11px" } }, accessT("access.label")),
        h("span", { style: { fontWeight: 600 } }, accessName),
        effective.access === "auto_review"
          ? h("span", { style: accessExperimentalBadge() }, accessT("access.badge"))
          : null,
      ),
    );
  }

  function accessBannerStyle(severity) {
    var color =
      severity === "danger"
        ? "var(--dsw-alias-state-error-primary, #ef4444)"
        : severity === "warning"
          ? "var(--dsw-alias-state-warning-primary, #d29922)"
          : "var(--dsw-alias-border-l2, #3a3d46)";
    return {
      boxSizing: "border-box",
      padding: "8px 12px",
      borderRadius: "10px",
      border: "1px solid " + color,
      background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
      color: "var(--dsw-alias-label-primary, #e8e8ec)",
      boxShadow: "0 8px 24px rgba(0, 0, 0, 0.35)",
      font: "12px/1.4 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    };
  }

  function AccessOverlay() {
    var store = officialAccessStore;
    React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
    if (!store) return null;
    var state = React.useSyncExternalStore(store.subscribe, store.getSnapshot);
    var health = state.health || {};
    var accessHealth =
      health.access && typeof health.access === "object" ? health.access : {};
    var banners = Array.isArray(accessHealth.banners) ? accessHealth.banners : [];
    var effective = accessEffective(state);
    var sessionBanner = null;
    // Full access is the user's explicit choice after the confirmation dialog;
    // do not keep a warning banner over the transcript for it. Auto review
    // keeps its Coding-only warning.
    if (
      state.sessionId &&
      state.health &&
      effective.preset === "coding" &&
      effective.access === "auto_review"
    ) {
      sessionBanner = { code: "auto_review", severity: "warning", key: "banner.session.auto_review" };
    }
    var bannersNode =
      banners.length > 0 || sessionBanner
        ? h(
            "div",
            {
              id: "dshr-access-banners",
              style: {
                position: "fixed",
                top: "8px",
                left: "50%",
                transform: "translateX(-50%)",
                zIndex: 2147483000,
                display: "flex",
                flexDirection: "column",
                gap: "6px",
                width: "min(780px, calc(100vw - 24px))",
                pointerEvents: "none",
              },
            },
            banners.map(function (banner) {
              var code = String((banner && banner.code) || "unknown");
              var severity = String((banner && banner.severity) || "warning");
              return h(
                "div",
                {
                  key: "server-" + code,
                  id: "dshr-access-banner-" + code,
                  "data-access-banner": code,
                  "data-severity": severity,
                  role: "status",
                  style: Object.assign(accessBannerStyle(severity), { pointerEvents: "auto" }),
                },
                accessT("banner.server." + code),
              );
            }),
            sessionBanner
              ? h(
                  "div",
                  {
                    key: "session-" + sessionBanner.code,
                    id: "dshr-session-access-banner",
                    "data-session-access-banner": sessionBanner.code,
                    "data-severity": sessionBanner.severity,
                    role: "status",
                    style: Object.assign(accessBannerStyle(sessionBanner.severity), {
                      pointerEvents: "auto",
                    }),
                  },
                  accessT(sessionBanner.key),
                )
              : null,
          )
        : null;

    var status = null;
    if (state.error && !state.dialogOpen) {
      status = h(
        "div",
        {
          id: "dshr-access-error",
          role: "alert",
          style: {
            position: "fixed",
            bottom: "110px",
            left: "50%",
            transform: "translateX(-50%)",
            zIndex: 2147483540,
            padding: "6px 10px",
            borderRadius: "8px",
            border: "1px solid var(--dsw-alias-state-error-primary, #ef4444)",
            background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
            color: "var(--dsw-alias-state-error-primary, #ef4444)",
            font: "12px/1.4 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
          },
        },
        renderAccessMessage(state.error),
      );
    } else if (state.notice) {
      status = h(
        "div",
        {
          id: "dshr-access-notice",
          role: "status",
          style: {
            position: "fixed",
            bottom: "110px",
            left: "50%",
            transform: "translateX(-50%)",
            zIndex: 2147483540,
            padding: "6px 10px",
            borderRadius: "8px",
            border: "1px solid var(--dsw-alias-state-success-primary, #3fb950)",
            background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
            color: "var(--dsw-alias-label-primary, #e8e8ec)",
            font: "12px/1.4 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
          },
        },
        renderAccessMessage(state.notice),
      );
    }

    var menuNode = null;
    if (state.menu === "access" || state.menu === "preset") {
      var anchor = state.menuAnchor || { left: 24, top: 720 };
      var menuWidth = 300;
      var viewportWidth = (typeof window !== "undefined" && window.innerWidth) || 1200;
      var viewportHeight = (typeof window !== "undefined" && window.innerHeight) || 800;
      var left = Math.max(8, Math.min(anchor.left || 8, viewportWidth - menuWidth - 8));
      var bottom = Math.max(8, viewportHeight - (anchor.top || viewportHeight - 90) + 8);
      var menuStyle = {
        position: "fixed",
        left: left + "px",
        bottom: bottom + "px",
        zIndex: 2147483550,
        width: menuWidth + "px",
        maxHeight: "min(60vh, 430px)",
        overflowY: "auto",
        boxSizing: "border-box",
        padding: "8px",
        borderRadius: "12px",
        background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
        color: "var(--dsw-alias-label-primary, #e8e8ec)",
        border: "1px solid var(--dsw-alias-border-l2, #30323b)",
        boxShadow: "0 16px 40px rgba(0, 0, 0, 0.45)",
        font: "12px/1.35 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
        pointerEvents: "auto",
      };
      var menu = null;
      if (state.menu === "preset") {
        menu = h(
          "div",
          {
            id: "dshr-preset-menu",
            role: "listbox",
            "aria-label": accessT("preset.aria"),
            style: menuStyle,
          },
          h(
            "div",
            { style: { fontWeight: 600, fontSize: "11px", opacity: 0.65, padding: "2px 6px 6px" } },
            accessT("preset.label"),
          ),
          ACCESS_PRESETS.map(function (key) {
            var selected = effective.preset === key;
            return h(
              "button",
              {
                key: key,
                id: "dshr-preset-option-" + key,
                type: "button",
                role: "option",
                "data-preset-option": key,
                "aria-selected": selected ? "true" : "false",
                onClick: function () {
                  store.choosePreset(key);
                },
                style: accessMenuOptionStyle(selected, false, false),
              },
              h(
                "div",
                { style: { display: "flex", alignItems: "center", gap: "6px" } },
                h("strong", { style: { fontWeight: 600 } }, accessT("preset." + key)),
                h(
                  "span",
                  { style: { opacity: 0.6, fontSize: "11px" } },
                  accessT("preset.role." + key),
                ),
              ),
              h(
                "div",
                { style: { fontSize: "11px", opacity: 0.7, marginTop: "2px" } },
                accessT(presetDescriptionKey(key, effective.access)),
              ),
            );
          }),
        );
      } else {
        var readOnlyServer = accessServerMode(state.health) === "read_only";
        menu = h(
          "div",
          {
            id: "dshr-access-menu",
            role: "listbox",
            "aria-label": accessT("access.label"),
            style: menuStyle,
          },
          h(
            "div",
            { style: { fontWeight: 600, fontSize: "11px", opacity: 0.65, padding: "2px 6px 6px" } },
            accessT("access.label"),
          ),
          ACCESS_LEVELS.map(function (key) {
            var selected = effective.access === key;
            var available = key === "read_only" || !readOnlyServer;
            var experimental = key === "auto_review";
            var description = available
              ? experimental
                ? accessT("access.experimental")
                : accessT("access.desc." + key)
              : accessT("access.unavailable");
            return h(
              "button",
              {
                key: key,
                id: "dshr-access-option-" + key,
                type: "button",
                role: "option",
                "data-access-option": key,
                "data-available": available ? "true" : "false",
                "aria-selected": selected ? "true" : "false",
                disabled: !available || state.saving || !state.sessionId,
                title: available ? description : accessT("access.unavailable"),
                onClick: function () {
                  store.chooseAccess(key);
                },
                style: accessMenuOptionStyle(selected, !available, key === "danger_full"),
              },
              h(
                "div",
                { style: { display: "flex", alignItems: "center", gap: "6px" } },
                h("strong", { style: { fontWeight: 600 } }, accessT("access." + key)),
                experimental
                  ? h("span", { style: accessExperimentalBadge() }, accessT("access.badge"))
                  : null,
              ),
              h(
                "div",
                { style: { fontSize: "11px", opacity: 0.7, marginTop: "2px" } },
                description,
              ),
            );
          }),
        );
      }
      menuNode = h(
        "div",
        {
          id: "dshr-access-popovers",
          style: { position: "fixed", inset: 0, zIndex: 2147483550, pointerEvents: "none" },
        },
        menu,
      );
    }

    var dialog = state.dialogOpen
      ? h(
          "div",
          {
            id: "dshr-full-access-overlay",
            style: {
              position: "fixed",
              inset: 0,
              zIndex: 2147483600,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              padding: "20px",
              background: "rgba(0, 0, 0, 0.55)",
            },
            onClick: function (event) {
              if (event.target === event.currentTarget && !state.saving) store.cancelFullAccess();
            },
          },
          h(
            "div",
            {
              id: "dshr-full-access-dialog",
              role: "dialog",
              "aria-modal": "true",
              "aria-labelledby": "dshr-full-access-title",
              style: {
                width: "min(520px, 96vw)",
                boxSizing: "border-box",
                padding: "20px 22px",
                borderRadius: "14px",
                background: "var(--dsw-specific-menu, var(--dsw-alias-bg-l1, #17191f))",
                color: "var(--dsw-alias-label-primary, #e8e8ec)",
                border: "1px solid var(--dsw-alias-state-error-primary, #ef4444)",
                boxShadow: "0 24px 64px rgba(0, 0, 0, 0.5)",
                font: "13px/1.5 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
              },
            },
            h(
              "h2",
              { id: "dshr-full-access-title", style: { margin: 0, fontSize: "18px", fontWeight: 600 } },
              accessT("dialog.title"),
            ),
            h("p", { style: { margin: "8px 0 12px", opacity: 0.85 } }, accessT("dialog.desc")),
            h(
              "label",
              {
                style: {
                  display: "flex",
                  alignItems: "flex-start",
                  gap: "8px",
                  cursor: "pointer",
                  marginBottom: "12px",
                },
              },
              h("input", {
                id: "dshr-full-access-ack",
                type: "checkbox",
                checked: state.dialogChecked === true,
                disabled: state.saving,
                onChange: function (event) {
                  store.setDialogChecked(event.target.checked);
                },
                style: { marginTop: "3px" },
              }),
              h("span", null, accessT("dialog.ack")),
            ),
            state.error
              ? h(
                  "div",
                  {
                    id: "dshr-full-access-error",
                    role: "alert",
                    style: {
                      color: "var(--dsw-alias-state-error-primary, #ef4444)",
                      fontSize: "12px",
                      marginBottom: "10px",
                    },
                  },
                  renderAccessMessage(state.error),
                )
              : null,
            h(
              "div",
              { style: { display: "flex", justifyContent: "flex-end", gap: "8px" } },
              h(
                "button",
                {
                  id: "dshr-full-access-cancel",
                  type: "button",
                  disabled: state.saving,
                  onClick: function () {
                    store.cancelFullAccess();
                  },
                  style: accessDialogButtonStyle(false, false),
                },
                accessT("dialog.cancel"),
              ),
              h(
                "button",
                {
                  id: "dshr-full-access-confirm",
                  type: "button",
                  disabled: state.dialogChecked !== true || state.saving,
                  onClick: function () {
                    store.confirmFullAccess();
                  },
                  style: accessDialogButtonStyle(true, true),
                },
                state.saving ? accessT("dialog.enabling") : accessT("dialog.enable"),
              ),
            ),
          ),
        )
      : null;

    return h(React.Fragment, null, bannersNode, menuNode, status, dialog);
  }

  function mountAccessUi() {
    var host = document.getElementById("dshr-access-overlay-root");
    if (!host) {
      host = document.createElement("div");
      host.id = "dshr-access-overlay-root";
      document.body.appendChild(host);
      var root = ReactDOM.createRoot(host);
      root.render(h(AccessOverlay, {}));
      window.__dshrAccessOverlay = root;
    }
  }

  function startOfficialShellProbe(host) {
    var cordis = modules["@deepseek-ai/cordis"];
    var vendor = window.__DSHR_VENDOR_UI__ || {};
    if (!cordis || typeof vendor.materialize !== "function") {
      host.dataset.nextShell = "failed";
      return;
    }
    function materialize(id) {
      var value = vendor.materialize(id);
      modules[id] = value;
      modules[id + "/client"] = value;
      return value;
    }
    var modulesToLoad = [
      "@deepseek-ai/dsh-client-ui-slots",
      "@deepseek-ai/dsh-client-ui-renderer",
      "@deepseek-ai/dsh-client-ui-theme",
      "@deepseek-ai/dsh-client-ui-shortcuts",
      "@deepseek-ai/dsh-client-ui-responsive",
      "@deepseek-ai/dsh-client-ui-session",
      "@deepseek-ai/dsh-client-ui-layout",
      "@deepseek-ai/dsh-client-ui-context-menu",
      "@deepseek-ai/dsh-client-ui-sidebar",
      "@deepseek-ai/dsh-client-ui-workspace",
      "@deepseek-ai/dsh-client-ui-conversation",
      "@deepseek-ai/dsh-client-ui-chat",
      "@deepseek-ai/dsh-client-ui-tool",
      "@deepseek-ai/dsh-client-ui-input-trigger",
      "@deepseek-ai/dsh-client-ui-commands",
      "@deepseek-ai/dsh-client-ui-settings-general",
    ];
    var loaded = {};
    for (var index = 0; index < modulesToLoad.length; index += 1) {
      loaded[modulesToLoad[index]] = materialize(modulesToLoad[index]);
      if (!loaded[modulesToLoad[index]]) {
        host.dataset.nextShell = "failed";
        return;
      }
    }
    if (typeof vendor.installStyles === "function") {
      modulesToLoad.forEach(function (id) {
        vendor.installStyles(vendor.definition(id));
      });
    }

    var locale = createLocaleFace();
    officialLocaleFace = locale.face;
    window.__dshrOfficialLocale = officialLocaleFace;
    officialLocaleFace.register("onboarding", ONBOARDING_MESSAGES);
    officialLocaleFace.register("access", ACCESS_MESSAGES);
    officialLocaleFace.register("panels", PANEL_MESSAGES);
    // The server-side `ui.language` decides the first render's language; an
    // unknown or missing value keeps the English fallback.
    fetch("/v1/config/ui", { headers: { Authorization: "Bearer " + token } })
      .then(function (response) { return response.ok ? response.json() : null; })
      .then(function (config) {
        if (config && typeof config.language === "string") setUiLanguage(config.language);
      })
      .catch(function () {});
    var environment = createSessionEnvironment();
    window.__nextShellEnvironment = environment;
    officialAccessStore = createAccessStore(environment);
    officialAccessStore.start();
    window.__dshrAccessStore = officialAccessStore;
    var ctx = new cordis.Context();
    ctx.provide("sessions", environment.sessions);
    environment.attach(ctx);
    ctx.provide("remoteAccess", {
      source: function () { return nextObservable({ allowed: true }); },
      whenAccess: function (_resource, callback) {
        try { callback(); } catch (error) { if (window.console) console.error("[dshr access]", error); }
        return function () {};
      },
      whenResourceAccess: function () { return function () {}; },
    });
    ctx.provide("modules", {
      subscribeModules: function () { return function () {}; },
      activeRecords: function () { return []; },
      resolveAsset: function (reference) { return reference; },
      entries: {
        releaseChange: nextObservable(undefined),
      },
    });
    // ---------------------------------------------------------------------
    // Host-backed `configForms` (I1, DSH 0.3.0-rc.4 Settings).
    //
    // One shared `settings.describe` mirror over `/v1/settings/describe`
    // feeds every official feature row (Appearance/fonts, Work details,
    // Permission, recommendations, new-file preview, ...) as well as the
    // custom Models / Agent presets / Account pages. Writes go through the
    // Host document with the per-namespace revision fence; a stale write
    // answers 409 settings/conflict and the mirror re-reads so the editor
    // keeps its draft. `settings/document-updated` arrives on the provider
    // event feed and refreshes the mirror from another tab.
    // ---------------------------------------------------------------------
    var hostSettingsListeners = new Set();
    var hostSettingsState = { status: "idle", view: null, error: null, epoch: 0 };
    var hostSettingsInflight = null;
    var hostSettingsRerun = false;
    var hostSettingsFormCache = Object.create(null);
    function hostSettingsNotify() {
      Array.from(hostSettingsListeners).forEach(function (listener) {
        try { listener(); } catch (error) { if (window.console) console.error("[dshr settings]", error); }
      });
    }
    function hostSettingsPublish(patch) {
      hostSettingsState = Object.assign({}, hostSettingsState, patch, { epoch: hostSettingsState.epoch + 1 });
      hostSettingsFormCache = Object.create(null);
      hostSettingsNotify();
    }
    function hostSettingsLoad() {
      if (hostSettingsInflight !== null) { hostSettingsRerun = true; return hostSettingsInflight; }
      var run = Promise.resolve().then(function () {
        return dshrPanelApi("GET", "/v1/settings/describe").then(function (view) {
          hostSettingsPublish({ status: "ready", view: view, error: null });
        }).catch(function (error) {
          var text = String((error && error.message) || error);
          hostSettingsPublish({ status: hostSettingsState.view ? "ready" : "idle", error: text });
        });
      });
      hostSettingsInflight = run.then(function () {
        hostSettingsInflight = null;
        if (hostSettingsRerun) { hostSettingsRerun = false; return hostSettingsLoad(); }
      });
      return hostSettingsInflight;
    }
    function hostSettingsAcceptView(view) {
      if (!view || typeof view.ns !== "string") return;
      var held = hostSettingsState.view;
      if (!held || !Array.isArray(held.namespaces)) return;
      var namespaces = held.namespaces.slice();
      var at = -1;
      for (var i = 0; i < namespaces.length; i += 1) if (namespaces[i].ns === view.ns) { at = i; break; }
      if (at >= 0) namespaces[at] = view; else namespaces.push(view);
      hostSettingsPublish({ status: "ready", view: Object.assign({}, held, { namespaces: namespaces }), error: null });
    }
    function hostSettingsRow(ns) {
      var view = hostSettingsState.view;
      if (!view || !Array.isArray(view.namespaces)) return null;
      for (var i = 0; i < view.namespaces.length; i += 1) if (view.namespaces[i].ns === ns) return view.namespaces[i];
      return null;
    }
    function hostSettingsEnvelopeError(error, fallback) {
      var message = String((error && error.message) || error || fallback);
      var code = "gateway/invocation-failed";
      if (/HTTP 409|conflict/i.test(message)) code = "settings/conflict";
      else if (/HTTP 403|read-only/i.test(message)) code = "settings/read-only";
      else if (/HTTP 400|invalid|must be/i.test(message)) code = "settings/bad-request";
      return { ok: false, error: { code: code, message: message } };
    }
    function hostSettingsRequest(method, path, body) {
      return dshrPanelApi(method, path, body).then(function (value) {
        hostSettingsAcceptView(value);
        return { ok: true, value: value };
      }).catch(function (error) {
        hostSettingsLoad();
        return hostSettingsEnvelopeError(error, "settings request failed");
      });
    }
    var hostRemoteSettings = {
      describe: function () {
        return dshrPanelApi("GET", "/v1/settings/describe").then(function (view) {
          hostSettingsPublish({ status: "ready", view: view, error: null });
          return { ok: true, value: view };
        }).catch(function (error) { return hostSettingsEnvelopeError(error, "settings.describe failed"); });
      },
      update: function (ns, value, expectedRevision) {
        var body = { ns: ns, value: value };
        if (typeof expectedRevision === "number") body.expectedRevision = expectedRevision;
        return hostSettingsRequest("POST", "/v1/settings/update", body);
      },
      replace: function (ns, value, expectedRevision) {
        var body = { ns: ns, value: value };
        if (typeof expectedRevision === "number") body.expectedRevision = expectedRevision;
        return hostSettingsRequest("POST", "/v1/settings/replace", body);
      },
      mutate: function (ns, ops, expectedRevision) {
        var body = { ns: ns, ops: ops };
        if (typeof expectedRevision === "number") body.expectedRevision = expectedRevision;
        return hostSettingsRequest("POST", "/v1/settings/mutate", body);
      },
      openSettingsDocument: function () {
        return dshrPanelApi("POST", "/v1/settings/open-document", {}).then(function (value) {
          return { ok: true, value: value || { opened: true } };
        }).catch(function (error) { return hostSettingsEnvelopeError(error, "settings.openSettingsDocument failed"); });
      },
    };
    // Browser-side direct helpers for the Dark Harness Settings pages (they
    // need typed errors and conflict revisions, which the boolean ConfigForm
    // contract intentionally hides).
    window.__dshrHostSettings = {
      state: function () { return hostSettingsState; },
      load: hostSettingsLoad,
      subscribe: function (listener) {
        hostSettingsListeners.add(listener);
        return function () { hostSettingsListeners.delete(listener); };
      },
      row: hostSettingsRow,
      mutate: function (ns, ops, expectedRevision) {
        var body = { ns: ns, ops: ops };
        if (typeof expectedRevision === "number") body.expectedRevision = expectedRevision;
        return dshrPanelApi("POST", "/v1/settings/mutate", body);
      },
      update: function (ns, value, expectedRevision) {
        var body = { ns: ns, value: value };
        if (typeof expectedRevision === "number") body.expectedRevision = expectedRevision;
        return dshrPanelApi("POST", "/v1/settings/update", body);
      },
      accept: hostSettingsAcceptView,
      remote: hostRemoteSettings,
    };
    function hostFormSnapshot(ns) {
      var state = hostSettingsState;
      var cached = hostSettingsFormCache[ns];
      if (cached && cached.epoch === state.epoch) return cached.snapshot;
      var view = state.view;
      var row = null;
      if (view && Array.isArray(view.namespaces)) {
        for (var i = 0; i < view.namespaces.length; i += 1) {
          if (view.namespaces[i] && view.namespaces[i].ns === ns) { row = view.namespaces[i]; break; }
        }
      }
      var snapshot;
      if (!view) {
        snapshot = { status: "loading", value: undefined, base: undefined, user: undefined, revision: undefined, writable: false };
      } else if (!row) {
        snapshot = { status: "unavailable", value: undefined, base: undefined, user: undefined, revision: undefined, writable: view.writable === true };
      } else {
        snapshot = { status: "ready", value: row.value, base: row.base, user: row.user, revision: row.revision, writable: view.writable === true };
      }
      hostSettingsFormCache[ns] = { epoch: state.epoch, snapshot: snapshot };
      return snapshot;
    }
    function hostConfigForm(ns) {
      var instance = {
        getSnapshot: function () { return hostFormSnapshot(ns); },
        subscribe: function (listener) {
          var previous = hostFormSnapshot(ns);
          function onChange() {
            var next = hostFormSnapshot(ns);
            if (next === previous) return;
            previous = next;
            listener();
          }
          hostSettingsListeners.add(onChange);
          return function () { hostSettingsListeners.delete(onChange); };
        },
        set: function (field, value) {
          return instance.mutate([{ op: "set", path: [field], value: value }]);
        },
        unset: function (field) {
          return instance.mutate([{ op: "unset", path: [field] }]);
        },
        mutate: function (ops, expectedRevision) {
          var snapshot = hostFormSnapshot(ns);
          var revision = typeof expectedRevision === "number" ? expectedRevision : snapshot.revision;
          return hostRemoteSettings.mutate(ns, ops, revision).then(function (response) {
            if (response && response.ok === true) return true;
            void hostSettingsLoad();
            return false;
          }, function () { void hostSettingsLoad(); return false; });
        },
      };
      return instance;
    }
    var hostForms = Object.create(null);
    function hostSettingsForm(ns) {
      if (!hostForms[ns]) {
        hostForms[ns] = hostConfigForm(ns);
        void hostSettingsLoad();
      }
      return hostForms[ns];
    }
    function hostDeveloperToolsValue() {
      var snap = hostFormSnapshot("ui-settings");
      return snap.status === "ready" && snap.value && snap.value.enabled === true;
    }
    var hostDeveloperTools = {
      enabled: {
        getSnapshot: hostDeveloperToolsValue,
        subscribe: function (listener) {
          var previous = hostDeveloperToolsValue();
          function onChange() {
            var next = hostDeveloperToolsValue();
            if (next === previous) return;
            previous = next;
            listener();
          }
          hostSettingsListeners.add(onChange);
          return function () { hostSettingsListeners.delete(onChange); };
        },
      },
      setEnabled: function (enabled) {
        return hostSettingsForm("ui-settings").set("enabled", enabled === true).then(function (ok) {
          if (!ok) throw new Error("Developer tools preference was not saved");
        });
      },
    };
    var hostConfigForms = {
      get: hostSettingsForm,
      describe: function () {
        return {
          getSnapshot: function () {
            return {
              status: hostSettingsState.view ? "ready" : (hostSettingsState.status === "loading" ? "loading" : "idle"),
              view: hostSettingsState.view
                ? { namespaces: hostSettingsState.view.namespaces, writable: hostSettingsState.view.writable === true, hasDocument: hostSettingsState.view.hasDocument === true }
                : undefined,
              error: hostSettingsState.error,
            };
          },
          subscribe: function (listener) {
            hostSettingsListeners.add(listener);
            return function () { hostSettingsListeners.delete(listener); };
          },
          ensure: function () { return hostSettingsLoad().then(function () {}); },
          acceptView: hostSettingsAcceptView,
        };
      },
      developerTools: hostDeveloperTools,
      whileServed: function (namespaces, register) {
        var watched = Array.isArray(namespaces) ? namespaces.slice() : [String(namespaces)];
        var dispose = null;
        var disposed = false;
        function sync() {
          if (disposed) return;
          var view = hostSettingsState.view;
          var served = new Set((view && Array.isArray(view.namespaces) ? view.namespaces : []).map(function (row) { return row.ns; }));
          var available = watched.some(function (ns) { return served.has(ns); });
          if (available && !dispose) dispose = register(served);
          else if (!available && dispose) { var off = dispose; dispose = null; off(); }
        }
        hostSettingsListeners.add(sync);
        void hostSettingsLoad();
        sync();
        return function () {
          disposed = true;
          hostSettingsListeners.delete(sync);
          if (dispose) { var off = dispose; dispose = null; off(); }
        };
      },
    };
    ctx.provide("configForms", hostConfigForms);
    void hostSettingsLoad();
    try {
      var settingsEvents = new EventSource(
        "/v1/config/providers/events?token=" + encodeURIComponent(token),
      );
      settingsEvents.addEventListener("settings", function () { void hostSettingsLoad(); });
      settingsEvents.addEventListener("resync", function () { void hostSettingsLoad(); });
      window.addEventListener("focus", function () { void hostSettingsLoad(); });
    } catch (ignored) {}
    // Host facts are filled from the authenticated /v1/health handshake; the
    // defaults keep the first render stable while the request is in flight.
    var hostFacts = {
      home: "",
      workspace: "",
      platform: detectPlatform(),
      cwd: "",
      isLoopback: (function () {
        var host = String((location && location.hostname) || "").toLowerCase();
        return host === "localhost" || host === "127.0.0.1" || host === "::1" || host === "[::1]";
      })(),
    };
    var lastSessions = [];
    var connectionState = nextLive("connecting");
    var WORKSPACE_STORE = "dshr.workspaces.v1";
    function loadWorkspacePrefs() {
      try {
        var stored = JSON.parse(localStorage.getItem(WORKSPACE_STORE) || "{}");
        return {
          titles: stored.titles && typeof stored.titles === "object" ? stored.titles : {},
          paths: Array.isArray(stored.paths) ? stored.paths : [],
          pinnedSessionIds: Array.isArray(stored.pinnedSessionIds) ? stored.pinnedSessionIds : [],
          archivedSessionIds: Array.isArray(stored.archivedSessionIds) ? stored.archivedSessionIds : [],
        };
      } catch (ignored) {
        return { titles: {}, paths: [], pinnedSessionIds: [], archivedSessionIds: [] };
      }
    }
    function saveWorkspacePrefs() {
      try {
        localStorage.setItem(WORKSPACE_STORE, JSON.stringify(workspacePrefs));
      } catch (ignored) {}
      if (typeof scheduleWorkspaceUpload === "function") scheduleWorkspaceUpload();
    }
    var workspacePrefs = loadWorkspacePrefs();
    var workspacesState = nextLive({
      byId: {},
      items: [],
      phase: "ready",
      archivedSessionIds: [],
      pinnedSessionIds: [],
    });
    var workspaceUploadTimer = null;
    function uploadWorkspaces() {
      var snapshot = workspacesState.getSnapshot();
      if (!snapshot.items || snapshot.items.length === 0) return;
      var body = {
        workspaces: (snapshot.items || []).map(function (item) {
          return { path: item.path, title: item.title };
        }),
        pinnedSessionIds: workspacePrefs.pinnedSessionIds.slice(),
        archivedSessionIds: workspacePrefs.archivedSessionIds.slice(),
      };
      fetch("/v1/workspaces", {
        method: "PUT",
        headers: {
          Authorization: "Bearer " + token,
          "Content-Type": "application/json",
        },
        body: JSON.stringify(body),
      }).catch(function () {});
    }
    function scheduleWorkspaceUpload() {
      if (workspaceUploadTimer !== null) clearTimeout(workspaceUploadTimer);
      workspaceUploadTimer = setTimeout(uploadWorkspaces, 300);
    }
    function loadServerWorkspaces() {
      return fetch("/v1/workspaces", {
        headers: { Authorization: "Bearer " + token },
      })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (state) {
          if (!state) return false;
          var workspaces = Array.isArray(state.workspaces) ? state.workspaces : [];
          var serverPaths = workspaces
            .map(function (item) { return String(item.path || ""); })
            .filter(Boolean);
          if (serverPaths.length > 0) workspacePrefs.paths = serverPaths;
          workspaces.forEach(function (item) {
            if (item && item.path && item.title) {
              workspacePrefs.titles[item.path] = String(item.title);
            }
          });
          if (Array.isArray(state.pinnedSessionIds) && state.pinnedSessionIds.length > 0) {
            workspacePrefs.pinnedSessionIds = state.pinnedSessionIds.slice();
          }
          if (Array.isArray(state.archivedSessionIds) && state.archivedSessionIds.length > 0) {
            workspacePrefs.archivedSessionIds = state.archivedSessionIds.slice();
          }
          try {
            localStorage.setItem(WORKSPACE_STORE, JSON.stringify(workspacePrefs));
          } catch (ignored) {}
          syncWorkspaces();
          return workspaces.length > 0;
        })
        .catch(function () { return false; });
    }
    function syncWorkspaces() {
      if (!hostFacts.workspace) return;
      var paths = [hostFacts.workspace];
      (workspacePrefs.paths || []).forEach(function (path) {
        if (paths.indexOf(path) < 0) paths.push(path);
      });
      var previous = workspacesState.getSnapshot().items || [];
      previous.forEach(function (item) {
        if (item.path && paths.indexOf(item.path) < 0) paths.push(item.path);
      });
      var items = paths.map(function (path) {
        var known = previous.find(function (item) { return item.path === path; });
        return {
          workspaceId: path,
          path: path,
          title: workspacePrefs.titles[path] ||
            path.split(/[\\/]/).filter(Boolean).pop() || path,
          createdAt: known && known.createdAt ? known.createdAt : new Date().toISOString(),
          sessionIds: lastSessions
            .filter(function (session) { return session && session.cwd === path; })
            .map(function (session) { return session.id; }),
        };
      });
      workspacesState.set({
        byId: {},
        items: items,
        phase: "ready",
        archivedSessionIds: workspacePrefs.archivedSessionIds.slice(),
        pinnedSessionIds: workspacePrefs.pinnedSessionIds.slice(),
      });
    }
    fetch("/v1/health", { headers: { Authorization: "Bearer " + token } })
      .then(function (response) {
        if (!response.ok) throw new Error("HTTP " + response.status);
        return response.json();
      })
      .then(function (info) {
        if (!info || info.status !== "ok") {
          connectionState.set("disconnected");
          return;
        }
        connectionState.set("connected");
        hostFacts.home = typeof info.home === "string" ? info.home : hostFacts.home;
        hostFacts.workspace = typeof info.workspace === "string" ? info.workspace : hostFacts.workspace;
        hostFacts.cwd = hostFacts.workspace || hostFacts.cwd;
        ctx.emit("connection/reset");
        syncWorkspaces();
      })
      .catch(function () { connectionState.set("disconnected"); });
    fetch("/v1/sessions", { headers: { Authorization: "Bearer " + token } })
      .then(function (response) {
        if (!response.ok) throw new Error("HTTP " + response.status);
        return response.json();
      })
      .then(function (data) {
        var list = (data && data.sessions) || [];
        lastSessions = list;
        environment.setSessions(list);
        syncWorkspaces();
        return loadTranscript(list.length > 0 ? list[0].id : undefined);
      })
      .catch(function () {});

    // The journal's terminal turn count when the last non-live transcript was
    // applied. A live window is rebuilt from the detail only once this count
    // grows: the reply can finish before the EventSource subscription is
    // registered, so its terminal broadcast may never reach the shell.
    var terminalTurnCounts = {};
    function loadTranscript(sessionId) {
      if (!sessionId) return Promise.resolve();
      return fetch("/v1/sessions/" + encodeURIComponent(sessionId), {
        headers: { Authorization: "Bearer " + token },
      })
        .then(function (detail) {
          if (!detail.ok) throw new Error("HTTP " + detail.status);
          return detail.json();
        })
        .then(function (detail) {
          var turnResults = Array.isArray(detail && detail.turn_results)
            ? detail.turn_results
            : [];
          if (environment.isLive && environment.isLive(sessionId)) {
            var known = terminalTurnCounts[sessionId];
            var lastResult = turnResults.length > 0
              ? turnResults[turnResults.length - 1]
              : null;
            var liveTurn = environment.liveTurn ? environment.liveTurn(sessionId) : 0;
            var settled;
            if (typeof known === "number") {
              // turn_results only gains an entry when the journal writes the
              // terminal turn_end; a new entry therefore closes our live turn.
              settled = turnResults.length > known;
            } else {
              // No prior detail was applied for this session yet (e.g. the
              // first send from an empty shell). Fall back to the journal's
              // turn ordinal for the live window.
              settled = lastResult !== null &&
                Number(lastResult.turn) >= liveTurn &&
                (turnResults.length === liveTurn || !environment.isRunning(sessionId));
            }
            if (!settled) {
              if (typeof known !== "number" && !environment.isRunning(sessionId)) {
                terminalTurnCounts[sessionId] = turnResults.length;
              }
              return;
            }
            // A fast turn can complete before the EventSource subscription is
            // registered, dropping its terminal broadcast. The journal now has
            // a terminal result beyond the baseline, so end the live window
            // and apply the authoritative transcript below.
            environment.retainPartial(sessionId);
            stopLiveStream(sessionId);
            environment.setRunning(sessionId, false);
            interaction.set(null);
            environment.clearPending(sessionId);
            if (liveStatus.sessionId === sessionId) {
              liveStatus = { sessionId: null, phase: "", attempt: 0, max: 0, deadline: 0, retry: 0, max_retries: 0, failure: "" };
              refreshLiveStatusPill();
            }
          }
          terminalTurnCounts[sessionId] = turnResults.length;
          var usage = (detail && detail.usage) || {};
          var turns = turnResults.length;
          var steps = Number(usage.steps) || 0;
          var llmMs = Number(usage.llm_ms) || 0;
          var outputTokens = Number(usage.output_tokens) || 0;
          if (typeof environment.setProjectionValues === "function") {
            environment.setProjectionValues(sessionId, {
              tokenUsage: {
                uncachedInputTokens: Number(usage.input_tokens) || 0,
                outputTokens: outputTokens,
                cacheReadTokens: Number(usage.cache_read_input_tokens) || 0,
                cacheWriteTokens: Number(usage.cache_creation_input_tokens) || 0,
              },
              sessionStats: {
                turns: turns,
                steps: steps,
                llmMs: llmMs,
                toolMs: 0,
                ttftMs: 0,
                ttftSteps: 0,
                decodeMs: llmMs,
                decodeTokens: outputTokens,
              },
            });
          }
          environment.setTranscript(
            sessionId,
            buildTranscriptWindow(detail, environment.partialFor(sessionId)),
          );
        })
        .catch(function () {});
    }
    environment.onSelect(loadTranscript);
    environment.setSessionsChanged(function (list) {
      lastSessions = list;
      syncWorkspaces();
    });
    loadServerWorkspaces().then(function (hadServerState) {
      if (!hadServerState) setTimeout(scheduleWorkspaceUpload, 1000);
    });
    window.__nextReloadTranscript = loadTranscript;
    var liveSources = {};
    function stopLiveStream(sessionId) {
      var source = liveSources[sessionId];
      if (source) {
        try {
          source.close();
        } catch (ignored) {}
        delete liveSources[sessionId];
      }
      environment.endLive(sessionId);
    }
    // A compact status pill above the composer: the official ui-chat already
    // renders `message.retry.*` from `llm/retry` / `llm/retry-started`, this
    // adds the attempt/deadline state during the first response wait (I3-01).
    var liveStatus = { sessionId: null, phase: "", attempt: 0, max: 0, deadline: 0, retry: 0, max_retries: 0, failure: "" };
    function ensureLiveStatusPill() {
      var pill = document.getElementById("next-live-status");
      if (!pill) {
        pill = document.createElement("div");
        pill.id = "next-live-status";
        pill.setAttribute("role", "status");
        pill.style.cssText =
          "position:fixed;left:50%;transform:translateX(-50%);bottom:86px;z-index:2147482000;" +
          "padding:4px 10px;border-radius:999px;font-size:12px;line-height:1.4;" +
          "background:var(--dsw-specific-menu,#1b1b1b);color:var(--dsw-alias-label-secondary,#bbb);" +
          "border:0.5px solid var(--dsw-alias-border-l2,#333);pointer-events:none;display:none;" +
          "white-space:nowrap;max-width:calc(100vw - 32px);overflow:hidden;text-overflow:ellipsis";
        document.body.appendChild(pill);
      }
      return pill;
    }
    function refreshLiveStatusPill() {
      var pill = document.getElementById("next-live-status");
      if (!liveStatus.sessionId) {
        if (pill) {
          pill.style.display = "none";
          pill.textContent = "";
          pill.removeAttribute("data-phase");
        }
        return;
      }
      pill = ensureLiveStatusPill();
      var remaining = liveStatus.deadline > Date.now()
        ? Math.max(0, Math.ceil((liveStatus.deadline - Date.now()) / 1000))
        : 0;
      var text;
      if (liveStatus.phase === "retry_wait") {
        var maximum = liveStatus.max_retries > 0 ? String(liveStatus.max_retries) : "\u221e";
        text = "Waiting to retry model request (" + liveStatus.retry + "/" + maximum + ") \u00b7 " + remaining + "s";
        if (liveStatus.failure) text += " \u00b7 " + liveStatus.failure;
      } else if (liveStatus.phase === "streaming") {
        text = "Receiving model response \u00b7 attempt " + (liveStatus.attempt || 1) + "/" +
          (liveStatus.max > 0 ? liveStatus.max : "\u221e");
      } else {
        text = "Waiting for model response \u00b7 attempt " + (liveStatus.attempt || 1) + "/" +
          (liveStatus.max > 0 ? liveStatus.max : "\u221e") + (remaining > 0 ? " \u00b7 " + remaining + "s" : "");
      }
      pill.style.display = "block";
      pill.dataset.phase = liveStatus.phase || "";
      pill.dataset.attempt = String(liveStatus.attempt || 0);
      pill.dataset.max = String(liveStatus.max || 0);
      pill.dataset.retry = String(liveStatus.retry || 0);
      pill.dataset.session = liveStatus.sessionId;
      pill.textContent = text;
    }
    setInterval(refreshLiveStatusPill, 250);
    var reloadTimers = {};
    function startLiveStream(sessionId, text) {
      stopLiveStream(sessionId);
      if (reloadTimers[sessionId]) {
        clearTimeout(reloadTimers[sessionId]);
        delete reloadTimers[sessionId];
      }
      environment.beginLive(sessionId, text);
      var source = new EventSource(
        "/v1/sessions/" + encodeURIComponent(sessionId) +
          "/events?token=" + encodeURIComponent(token),
      );
      liveSources[sessionId] = source;
      function finish() {
        stopLiveStream(sessionId);
        interaction.set(null);
        environment.clearPending(sessionId);
        if (liveStatus.sessionId === sessionId) {
          liveStatus = { sessionId: null, phase: "", attempt: 0, max: 0, deadline: 0, retry: 0, max_retries: 0, failure: "" };
          refreshLiveStatusPill();
        }
        loadTranscript(sessionId);
        if (reloadTimers[sessionId]) clearTimeout(reloadTimers[sessionId]);
        reloadTimers[sessionId] = setTimeout(function () {
          delete reloadTimers[sessionId];
          loadTranscript(sessionId);
        }, 500);
      }
      source.onmessage = function (event) {
        var data;
        try {
          data = JSON.parse(event.data);
        } catch (ignored) {
          return;
        }
        if (!data || !data.type) return;
        if (data.type === "text") {
          environment.liveText(sessionId, data.text);
          return;
        }
        if (data.type === "tool_start") {
          environment.liveToolStart(
            sessionId,
            data.name,
            data.input || data.summary,
          );
          return;
        }
        if (data.type === "tool_end") {
          environment.liveToolEnd(sessionId, data.name, data.content, data.ok !== false);
          return;
        }
        if (data.type === "attempt") {
          liveStatus = {
            sessionId: sessionId, phase: "waiting", attempt: data.attempt,
            max: data.max_attempts, deadline: data.deadline_ms,
            retry: 0, max_retries: 0, failure: "",
          };
          refreshLiveStatusPill();
          return;
        }
        if (data.type === "retry") {
          environment.liveRetry(sessionId, data);
          liveStatus = {
            sessionId: sessionId, phase: "retry_wait",
            attempt: Number(data.retry || 0) + 1,
            max: data.mode === "normal" ? Number(data.max_retries || 0) + 1 : 0,
            deadline: data.deadline_ms,
            retry: data.retry, max_retries: data.max_retries,
            failure: data.failure_message || "",
          };
          refreshLiveStatusPill();
          return;
        }
        if (data.type === "retry_started") {
          environment.liveRetryStarted(sessionId, data);
          if (liveStatus.sessionId === sessionId) liveStatus.phase = "waiting";
          refreshLiveStatusPill();
          return;
        }
        if (data.type === "heartbeat") {
          if (!liveStatus.sessionId) liveStatus.sessionId = sessionId;
          if (data.phase) liveStatus.phase = data.phase;
          if (liveStatus.phase !== "retry_wait") {
            liveStatus.retry = 0;
            liveStatus.max_retries = 0;
            liveStatus.failure = "";
          }
          if (data.attempt) liveStatus.attempt = data.attempt;
          if (data.max_attempts) liveStatus.max = data.max_attempts;
          if (data.deadline_ms) liveStatus.deadline = data.deadline_ms;
          refreshLiveStatusPill();
          return;
        }
        if (data.type === "approval") {
          interaction.set({
            kind: "approval",
            sessionId: sessionId,
            id: data.id,
            tool: data.tool,
            summary: data.summary,
            reason: data.reason,
          });
          environment.setPending(sessionId, "approval");
          return;
        }
        if (data.type === "question") {
          interaction.set({
            kind: "question",
            sessionId: sessionId,
            id: data.id,
            question: data.question,
            options: Array.isArray(data.options) ? data.options : [],
          });
          environment.setPending(sessionId, "question");
          return;
        }
        if (
          data.type === "done" ||
          data.type === "cancelled" ||
          data.type === "error" ||
          data.type === "resync"
        ) {
          if (data.type !== "resync") environment.setRunning(sessionId, false);
          if (data.type === "cancelled") environment.retainPartial(sessionId);
          finish();
        }
      };
      return function () { stopLiveStream(sessionId); };
    }
    environment.setStreamStarter(startLiveStream);
    setInterval(function () {
      fetch("/v1/sessions", { headers: { Authorization: "Bearer " + token } })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (data) {
          environment.setStatuses((data && data.sessions) || []);
          connectionState.set("connected");
        })
        .catch(function () { connectionState.set("disconnected"); });
    }, 5000);
    var directoryPicker = {
      pick: function () {
        var path = window.prompt("Workspace folder");
        if (path === null || path.trim() === "") {
          return Promise.resolve({
            ok: false,
            error: { code: "CANCELLED", message: "directory pick cancelled" },
          });
        }
        return Promise.resolve({ ok: true, value: { path: path.trim() } });
      },
      list: function (path, signal) {
        return browseDirectory(path)
          .then(function (data) {
            return {
              ok: true,
              value: {
                path: data.path,
                parent: data.parent,
                entries: (data.entries || []).map(function (entry) {
                  return {
                    name: entry.name,
                    path: entry.path,
                    isDirectory: true,
                  };
                }),
              },
            };
          })
          .catch(function (reason) {
            return {
              ok: false,
              error: { code: "BROWSE_FAILED", message: String(reason) },
            };
          });
      },
      createDirectory: function () {
        return Promise.resolve({
          ok: false,
          error: { code: "UNSUPPORTED", message: "createDirectory is not supported" },
        });
      },
    };
    function triggerSessionExport(sessionId) {
      try {
        var link = document.createElement("a");
        link.href = "/v1/sessions/" + encodeURIComponent(sessionId) + "/export?token=" + encodeURIComponent(token) + "&format=zip";
        link.download = sessionId + ".zip";
        link.style.display = "none";
        document.body.appendChild(link);
        link.click();
        setTimeout(function () {
          if (link.parentNode) link.parentNode.removeChild(link);
        }, 0);
        window.__dshrLastExport = sessionId;
      } catch (error) {
        window.__dshrExportError = String(error && error.message || error);
      }
    }
    function sessionCommandFetch(sessionId, suffix, method, body) {
      var headers = { Authorization: "Bearer " + token };
      if (body !== undefined) headers["Content-Type"] = "application/json";
      return fetch(
        "/v1/sessions/" + encodeURIComponent(sessionId) + suffix,
        {
          method: method,
          headers: headers,
          body: body === undefined ? undefined : JSON.stringify(body),
        },
      )
        .then(function (response) {
          return response.text().then(function (text) {
            var data = null;
            try { data = text ? JSON.parse(text) : null; } catch (ignored) { data = null; }
            if (!response.ok) {
              return {
                ok: false,
                error: {
                  code: "HTTP_" + response.status,
                  message: String((data && (data.error || data.message)) || ("HTTP " + response.status)),
                },
              };
            }
            return { ok: true, value: data };
          });
        })
        .catch(function (error) {
          return {
            ok: false,
            error: { code: "COMMAND_FAILED", message: String(error && error.message || error) },
          };
        });
    }
    var sessionCommandsRemote = {
      list: function (sessionId) {
        return sessionCommandFetch(sessionId, "/commands", "GET").then(function (result) {
          if (!result.ok) return result;
          var data = result.value;
          var list = data && Array.isArray(data.commands)
            ? data.commands
            : (Array.isArray(data) ? data : []);
          return { ok: true, value: list };
        });
      },
      execute: function (sessionId, line, attachments) {
        var payload = {
          line: String(line || ""),
          attachments: Array.isArray(attachments) ? attachments : [],
        };
        return sessionCommandFetch(sessionId, "/commands/execute", "POST", payload).then(function (result) {
          if (!result.ok) return result;
          var data = result.value || {};
          if (data.matched === false) return { ok: true, value: undefined };
          var name = String(line || "").trim().replace(/^\//, "").split(/\s/)[0];
          if (name === "export" && data.result && data.result.kind === "success") {
            triggerSessionExport(sessionId);
          }
          return {
            ok: true,
            value: {
              commandId: "command-" + Date.now() + "-" + Math.random().toString(16).slice(2),
              result: data.result || { kind: "success" },
            },
          };
        });
      },
    };
    var remoteListeners = Object.create(null);
    function remoteOn(event, listener) {
      var name = String(event);
      if (typeof listener !== "function") return function () {};
      var bucket = remoteListeners[name] || (remoteListeners[name] = []);
      bucket.push(listener);
      return function () {
        var list = remoteListeners[name];
        if (!list) return;
        var at = list.indexOf(listener);
        if (at >= 0) list.splice(at, 1);
      };
    }
    ctx.provide("remote", {
      $host: hostFacts,
      $on: remoteOn,
      directoryPicker: directoryPicker,
      session: {},
      commands: sessionCommandsRemote,
      settings: hostRemoteSettings,
    });
    ctx.provide("remote.directoryPicker", directoryPicker);
    ctx.provide("remote.session", {});
    ctx.provide("remote.commands", sessionCommandsRemote);
    ctx.provide("remote.settings", hostRemoteSettings);
    void hostSettingsLoad();
    ctx.provide("fileUpload", {
      upload: function (sessionId, file, name, signal, onProgress) {
        return readUpload(file, file.type, name, onProgress);
      },
      uploadImage: function (sessionId, file, mediaType, name, signal, onProgress) {
        return readUpload(file, mediaType, name, onProgress);
      },
    });
    ctx.provide("connection", {
      profiles: [],
      state: connectionState,
      reconnect: function () { void hostSettingsLoad(); },
    });
    // Right-side file sidebar (I1): the native equivalent of the reference
    // ui-sidebar-right / ui-sidebar-files / ui-sidebar-documentpreview packages.
    // `file-sidebar.js` is loaded before this script and defines the factory.
    var fileSidebar = typeof window.__DSHR_FILE_SIDEBAR__ === "function"
      ? window.__DSHR_FILE_SIDEBAR__({
          ctx: ctx,
          token: token,
          environment: environment,
          hostFacts: hostFacts,
          locale: locale.face,
        })
      : null;
    window.__dshrFileSidebar = fileSidebar ? fileSidebar.api : null;
    function UserImages(props) {
      var images = props.images || [];
      var loadImage = props.loadImage;
      var paired = React.useState([]);
      var urls = paired[0];
      var setUrls = paired[1];
      React.useEffect(function () {
        var cancelled = false;
        Promise.all(
          images.map(function (image) {
            return Promise.resolve(loadImage(image.attachment)).catch(function () {
              return "";
            });
          }),
        ).then(function (list) {
          if (!cancelled) setUrls(list);
        });
        return function () { cancelled = true; };
      }, [images, loadImage]);
      return h(
        "div",
        {
          "data-user-images": "1",
          style: {
            display: "flex",
            gap: "6px",
            flexWrap: "wrap",
            justifyContent: props.align === "end" ? "flex-end" : "flex-start",
          },
        },
        urls.map(function (url, index) {
          if (!url) return null;
          return h("img", {
            key: index,
            src: url,
            alt: "",
            "data-user-image": "1",
            style: {
              maxWidth: props.compact ? "120px" : "240px",
              maxHeight: "240px",
              borderRadius: "8px",
            },
          });
        }),
      );
    }
    var interaction = nextLive(null);
    window.__nextInteraction = interaction;
    function answerInteraction(approved, answer) {
      var pending = interaction.getSnapshot();
      if (!pending) return;
      var path = pending.kind === "approval"
        ? "/v1/sessions/" + encodeURIComponent(pending.sessionId) +
          "/approvals/" + encodeURIComponent(pending.id)
        : "/v1/sessions/" + encodeURIComponent(pending.sessionId) +
          "/questions/" + encodeURIComponent(pending.id);
      fetch(path, {
        method: "POST",
        headers: {
          Authorization: "Bearer " + token,
          "Content-Type": "application/json",
        },
        body: JSON.stringify(
          pending.kind === "approval"
            ? { approved: approved === true }
            : { answer: String(answer || "") },
        ),
      })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          interaction.set(null);
          environment.clearPending(pending.sessionId);
        })
        .catch(function (error) {
          interaction.set(Object.assign({}, pending, {
            error: String(error && error.message || error),
          }));
        });
    }
    function InteractionCard() {
      var pending = React.useSyncExternalStore(
        interaction.subscribe,
        interaction.getSnapshot,
      );
      if (pending === null) return null;
      var approval = pending.kind === "approval";
      return h(
        "div",
        {
          id: "next-approval-card",
          style: {
            position: "fixed",
            zIndex: 2147483000,
            right: "16px",
            bottom: "16px",
            width: "min(420px, calc(100vw - 32px))",
            padding: "14px 16px",
            borderRadius: "12px",
            background: "var(--dsw-specific-menu, #1b1b1b)",
            color: "var(--dsw-alias-label-primary, #eee)",
            border: "0.5px solid var(--dsw-alias-border-l2, #333)",
            boxShadow: "0 12px 32px rgba(0,0,0,0.45)",
            fontSize: "13px",
          },
        },
        h("div", { style: { fontWeight: 600, marginBottom: "6px" } },
          approval ? "Approval required" : "Question"),
        h("div", { style: { whiteSpace: "pre-wrap", marginBottom: "6px" } },
          approval
            ? (pending.summary || pending.tool || "")
            : (pending.question || "")),
        pending.reason
          ? h("div", { style: { opacity: 0.7, marginBottom: "8px" } }, pending.reason)
          : null,
        pending.error
          ? h("div", { style: { color: "var(--dsw-alias-state-error-primary, #ef4444)", marginBottom: "8px" } }, pending.error)
          : null,
        h("div", { style: { display: "flex", gap: "8px", flexWrap: "wrap" } },
          approval
            ? [
                h("button", { key: "allow", type: "button", onClick: function () { answerInteraction(true, ""); } }, "Allow"),
                h("button", { key: "deny", type: "button", onClick: function () { answerInteraction(false, ""); } }, "Deny"),
              ]
            : (pending.options && pending.options.length > 0
                ? pending.options.map(function (option, index) {
                    return h("button", {
                      key: index,
                      type: "button",
                      onClick: function () { answerInteraction(false, option); },
                    }, option);
                  })
                : h("button", {
                    key: "ok",
                    type: "button",
                    onClick: function () { answerInteraction(false, ""); },
                  }, "Answer empty"))),
      );
    }
    function browseDirectory(path) {
      return fetch(
        "/v1/workspaces/browse?path=" + encodeURIComponent(path || ""),
        { headers: { Authorization: "Bearer " + token } },
      ).then(function (response) {
        if (!response.ok) throw new Error("HTTP " + response.status);
        return response.json();
      });
    }
    window.__nextBrowseDirectory = browseDirectory;
    function DirectoryFlowCard(props) {
      var pathState = React.useState("");
      var listingState = React.useState(null);
      var errorState = React.useState("");
      var path = pathState[0];
      var setPath = pathState[1];
      var listing = listingState[0];
      var setListing = listingState[1];
      var error = errorState[0];
      var setError = errorState[1];
      function load(target) {
        setError("");
        browseDirectory(target)
          .then(function (data) {
            setPath(data.path || "");
            setListing(data);
          })
          .catch(function (reason) {
            setError(String((reason && reason.message) || reason));
          });
      }
      React.useEffect(function () {
        if (props.open) load(path === "" ? hostFacts.workspace : path);
        // eslint-disable-next-line react-hooks/exhaustive-deps
      }, [props.open]);
      if (!props.open) return null;
      var entries = listing && Array.isArray(listing.entries) ? listing.entries : [];
      return h(
        "div",
        {
          id: "next-directory-flow",
          style: {
            position: "fixed",
            zIndex: 2147483000,
            left: "50%",
            top: "30%",
            transform: "translate(-50%, -30%)",
            width: "min(520px, calc(100vw - 32px))",
            padding: "16px",
            borderRadius: "12px",
            background: "var(--dsw-specific-menu, #1b1b1b)",
            color: "var(--dsw-alias-label-primary, #eee)",
            border: "0.5px solid var(--dsw-alias-border-l2, #333)",
            boxShadow: "0 12px 32px rgba(0,0,0,0.45)",
            fontSize: "13px",
          },
        },
        h("div", { style: { fontWeight: 600, marginBottom: "10px" } },
          "Add workspace"),
        h("div", { style: { display: "flex", gap: "8px", marginBottom: "8px" } },
          h("input", {
            value: path,
            onChange: function (event) { setPath(event.target.value); },
            placeholder: "/absolute/path/to/folder",
            style: {
              flex: 1,
              boxSizing: "border-box",
              padding: "8px 10px",
              borderRadius: "8px",
              border: "0.5px solid var(--dsw-alias-border-l2, #444)",
              background: "transparent",
              color: "inherit",
            },
          }),
          h("button", {
            type: "button",
            onClick: function () { load(path); },
          }, "Go"),
          h("button", {
            type: "button",
            disabled: !listing || !listing.parent,
            onClick: function () { if (listing && listing.parent) load(listing.parent); },
          }, "Up"),
        ),
        error
          ? h("div", { style: { color: "var(--dsw-alias-state-error-primary, #ef4444)", marginBottom: "8px" } }, error)
          : null,
        h("div", {
          style: {
            maxHeight: "240px",
            overflow: "auto",
            border: "0.5px solid var(--dsw-alias-border-l2, #333)",
            borderRadius: "8px",
            marginBottom: "10px",
          },
        },
          entries.length === 0
            ? h("div", { style: { padding: "8px 10px", opacity: 0.6 } }, "No subdirectories")
            : entries.map(function (entry, index) {
                return h("button", {
                  key: index,
                  type: "button",
                  onClick: function () { load(entry.path); },
                  style: {
                    display: "block",
                    width: "100%",
                    textAlign: "left",
                    padding: "6px 10px",
                    background: "transparent",
                    border: "none",
                    color: "inherit",
                    cursor: "pointer",
                  },
                }, entry.name);
              })),
        h("div", { style: { display: "flex", gap: "8px" } },
          h("button", {
            type: "button",
            disabled: props.busy || path.trim() === "",
            onClick: function () { props.onPicked(path.trim()); },
          }, "Add"),
          h("button", {
            type: "button",
            onClick: function () { props.onCancel(); },
          }, "Cancel"),
        ),
      );
    }
    ctx.provide("sidebarRight", fileSidebar.service);
    ctx.provide("sidebarRightTabs", fileSidebar.tabs);
    ctx.provide("fileDrag", { actions: createFileDragActions() });
    function updateWorkspaces(mutate) {
      var current = workspacesState.getSnapshot();
      var next = {
        byId: current.byId || {},
        items: (current.items || []).slice(),
        phase: current.phase || "ready",
        state: current.state,
        archivedSessionIds: (current.archivedSessionIds || []).slice(),
        pinnedSessionIds: (current.pinnedSessionIds || []).slice(),
      };
      mutate(next);
      workspacesState.set(next);
    }
    var workspacesService = {
      list: workspacesState,
      create: function (input) {
        var path = String((input && input.path) || "").trim();
        if (path === "") return Promise.reject(new Error("workspace path is required"));
        var existing = workspacesState.getSnapshot().items.find(function (item) {
          return item.path === path || item.workspaceId === path;
        });
        if (existing) return Promise.resolve(existing);
        var title = path.split(/[\\/]/).filter(Boolean).pop() || path;
        var item = {
          workspaceId: path,
          path: path,
          title: workspacePrefs.titles[path] || title,
          createdAt: new Date().toISOString(),
          sessionIds: lastSessions
            .filter(function (session) { return session && session.cwd === path; })
            .map(function (session) { return session.id; }),
        };
        if (!workspacePrefs.paths.includes(path)) {
          workspacePrefs.paths.push(path);
          saveWorkspacePrefs();
        }
        updateWorkspaces(function (next) {
          next.items.push(item);
        });
        return Promise.resolve(item);
      },
      rename: function (workspaceId, title) {
        workspacePrefs.titles[workspaceId] = String(title);
        saveWorkspacePrefs();
        updateWorkspaces(function (next) {
          next.items = next.items.map(function (item) {
            return item.workspaceId === workspaceId
              ? Object.assign({}, item, { title: String(title) })
              : item;
          });
        });
      },
      delete: function (workspaceId) {
        delete workspacePrefs.titles[workspaceId];
        workspacePrefs.paths = workspacePrefs.paths.filter(function (path) {
          return path !== workspaceId;
        });
        saveWorkspacePrefs();
        updateWorkspaces(function (next) {
          next.items = next.items.filter(function (item) {
            return item.workspaceId !== workspaceId;
          });
        });
      },
      insertBefore: function (workspaceId, beforeWorkspaceId) {
        updateWorkspaces(function (next) {
          var index = next.items.findIndex(function (item) {
            return item.workspaceId === workspaceId;
          });
          if (index < 0) return;
          var item = next.items.splice(index, 1)[0];
          var before = next.items.findIndex(function (candidate) {
            return candidate.workspaceId === beforeWorkspaceId;
          });
          if (before < 0) before = next.items.length;
          next.items.splice(before, 0, item);
        });
      },
      pinSession: function (sessionId) {
        if (!workspacePrefs.pinnedSessionIds.includes(sessionId)) {
          workspacePrefs.pinnedSessionIds.unshift(sessionId);
          saveWorkspacePrefs();
        }
        updateWorkspaces(function (next) {
          if (!next.pinnedSessionIds.includes(sessionId)) {
            next.pinnedSessionIds.unshift(sessionId);
          }
        });
      },
      unpinSession: function (sessionId) {
        workspacePrefs.pinnedSessionIds = workspacePrefs.pinnedSessionIds.filter(function (id) {
          return id !== sessionId;
        });
        saveWorkspacePrefs();
        updateWorkspaces(function (next) {
          next.pinnedSessionIds = next.pinnedSessionIds.filter(function (id) {
            return id !== sessionId;
          });
        });
      },
      archiveSession: function (sessionId) {
        if (!workspacePrefs.archivedSessionIds.includes(sessionId)) {
          workspacePrefs.archivedSessionIds.push(sessionId);
        }
        workspacePrefs.pinnedSessionIds = workspacePrefs.pinnedSessionIds.filter(function (id) {
          return id !== sessionId;
        });
        saveWorkspacePrefs();
        updateWorkspaces(function (next) {
          if (!next.archivedSessionIds.includes(sessionId)) {
            next.archivedSessionIds.push(sessionId);
          }
          next.pinnedSessionIds = next.pinnedSessionIds.filter(function (id) {
            return id !== sessionId;
          });
        });
      },
      unarchiveSession: function (sessionId) {
        workspacePrefs.archivedSessionIds = workspacePrefs.archivedSessionIds.filter(function (id) {
          return id !== sessionId;
        });
        saveWorkspacePrefs();
        updateWorkspaces(function (next) {
          next.archivedSessionIds = next.archivedSessionIds.filter(function (id) {
            return id !== sessionId;
          });
        });
      },
      archiveAllSessions: function (workspaceId) {
        var archived = [];
        updateWorkspaces(function (next) {
          var item = next.items.find(function (candidate) {
            return candidate.workspaceId === workspaceId;
          });
          var ids = item ? item.sessionIds : next.items.flatMap(function (candidate) {
            return candidate.sessionIds;
          });
          ids.forEach(function (id) {
            if (!next.archivedSessionIds.includes(id)) {
              next.archivedSessionIds.push(id);
              archived.push(id);
            }
          });
          next.pinnedSessionIds = next.pinnedSessionIds.filter(function (id) {
            return !archived.includes(id);
          });
          workspacePrefs.archivedSessionIds = next.archivedSessionIds.slice();
          workspacePrefs.pinnedSessionIds = next.pinnedSessionIds.slice();
        });
        saveWorkspacePrefs();
        return archived;
      },
      // The official ui-workspace plugin calls this on a clean profile (no
      // workspace and no session yet) to open the default workspace. Use the
      // server's own workspace from the authenticated health handshake instead
      // of failing and showing "Unable to create default workspace".
      initializeDefault: function (signal) {
        function aborted() {
          return !!(signal && signal.aborted);
        }
        if (aborted()) return Promise.reject(new Error("navigation aborted"));
        function sessionsAlreadyExist() {
          return (
            (Array.isArray(lastSessions) && lastSessions.length > 0) ||
            workspacesState.getSnapshot().items.some(function (item) {
              return item && Array.isArray(item.sessionIds) && item.sessionIds.length > 0;
            })
          );
        }
        function withHostWorkspace() {
          if (aborted()) return Promise.reject(new Error("navigation aborted"));
          var path = hostFacts.workspace || "";
          if (!path) return Promise.reject(new Error("no default workspace"));
          return workspacesService.create({ path: path });
        }
        function createDefault() {
          var existing = workspacesState.getSnapshot().items[0];
          if (existing) return Promise.resolve(existing);
          if (hostFacts.workspace) return withHostWorkspace();
          return fetch("/v1/health", { headers: { Authorization: "Bearer " + token } })
            .then(function (response) {
              return response.ok ? response.json() : null;
            })
            .then(function (info) {
              if (info && typeof info.workspace === "string" && info.workspace) {
                hostFacts.workspace = info.workspace;
                hostFacts.cwd = info.workspace;
                syncWorkspaces();
              }
              return withHostWorkspace();
            });
        }
        // Existing sessions on the server are restored by the shell itself; a
        // fresh blank session on top of them would steal the main view (and
        // break the plugin chain frames attached to the open transcript).
        if (sessionsAlreadyExist()) return Promise.reject(new Error("sessions already exist"));
        return fetch("/v1/sessions", { headers: { Authorization: "Bearer " + token } })
          .then(function (response) {
            return response.ok ? response.json() : { sessions: [] };
          })
          .then(function (data) {
            var list = (data && data.sessions) || [];
            if (list.length > 0) throw new Error("sessions already exist");
            return createDefault();
          });
      },
    };
    ctx.provide("workspaces", workspacesService);
    ctx.provide("locale", locale.face);
    // Fixed-input arbitration used by the vendored stop shortcut (double
    // Escape) and theme font-size keys. The references pass every eligible
    // key gesture with its focus context; the conversation package decides
    // whether it is a stop and consumes the keystroke through this callback.
    var fixedInputListeners = new Set();
    function deliverFixedInput(input) {
      Array.from(fixedInputListeners).forEach(function (listener) {
        try {
          listener(input);
        } catch (error) {
          if (window.console) console.error("[dshr shortcuts]", error);
        }
      });
    }
    if (typeof document !== "undefined" && !window.__dshrFixedInputKeys) {
      window.__dshrFixedInputKeys = true;
      document.addEventListener(
        "keydown",
        function (event) {
          if (!fixedInputListeners.size) return;
          if (event.key !== "Escape") {
            deliverFixedInput({ type: "reset" });
            return;
          }
          var target = event.target instanceof Element ? event.target : null;
          var modal =
            document.querySelector(
              '[data-shortcut-modal], dialog[open], [role="dialog"][aria-modal="true"]',
            ) || null;
          var region = target ? target.closest("[data-conversation-region]") : null;
          var regionName = "root";
          if (region) {
            regionName = region.getAttribute("data-conversation-region") || "chat";
          }
          if (target && target.closest(".xterm, [data-terminal], iframe")) {
            regionName = "terminal";
          }
          deliverFixedInput({
            type: "input",
            gesture: {
              code: event.code || (event.key === "Escape" ? "Escape" : event.key),
              repeat: event.repeat,
              composing: event.isComposing === true,
              defaultPrevented: event.defaultPrevented,
              control: event.ctrlKey,
              alt: event.altKey,
              shift: event.shiftKey,
              meta: event.metaKey,
            },
            context: {
              modal: modal,
              region: regionName,
              target: target,
            },
            consume: function () {
              event.preventDefault();
              event.stopPropagation();
            },
          });
        },
        false,
      );
      document.addEventListener(
        "pointerdown",
        function () {
          if (fixedInputListeners.size) deliverFixedInput({ type: "reset" });
        },
        true,
      );
    }
    ctx.provide("shortcuts", {
      catalog: nextObservable([]),
      fixedCatalog: nextObservable([]),
      config: nextObservable({ document: { profiles: {} } }),
      platform: "web",
      stopSequenceMs: 500,
      recording: nextObservable(null),
      register: function () {
        // The shell keeps a minimal shortcuts catalog; the official settings
        // shell only needs a disposer for its `settings.open` command.
        return function () {};
      },
      registerFixed: function () { return function () {}; },
      observeFixedInput: function (listener) {
        if (typeof listener !== "function") return function () {};
        fixedInputListeners.add(listener);
        return function () { fixedInputListeners.delete(listener); };
      },
      describeBinding: function () { return { keys: [] }; },
      edit: function () {},
      open: function () {},
      runtime: {},
    });
    window.__nextShellContext = ctx;

    // -----------------------------------------------------------------------
    // I2 (t4): the official `/` trigger pipeline and command UI (DSH
    // 0.3.0-rc.4). The vendored packages provide detection, filtering,
    // grouping, keyboard/ARIA, popupSelect and dispatch; this block supplies
    // the session-scope/remote.commands adapters and the three client
    // contributions the reference business packages own for this build
    // (/model popup, /permission popup decoration, /feedback dialog).
    // -----------------------------------------------------------------------
    var slashErrors = [];
    window.__nextSlashErrors = slashErrors;
    function slashError(error) {
      var text = String((error && error.stack) || error);
      slashErrors.push(text);
      if (window.console) console.error("[dshr slash]", error);
    }
    function slashText(en, ru) {
      return currentUiLanguage() === "ru" ? ru : en;
    }
    function focusComposerFor(sessionId) {
      try {
        var actx = environment.sessions.scope(sessionId);
        var conversation = actx ? actx.get("conversation") : ctx.get("conversation");
        if (actx && conversation && conversation.input && typeof conversation.input.for === "function") {
          conversation.input.for(actx).focus();
          return;
        }
      } catch (ignored) {}
      try {
        var input = document.querySelector("[data-composer-input]");
        if (input && typeof input.focus === "function") input.focus();
      } catch (ignored) {}
    }
    function selectModel(optionId, sessionId) {
      var cut = optionId.indexOf("/");
      if (cut <= 0) return Promise.reject(new Error("malformed model option"));
      var provider = optionId.slice(0, cut);
      var model = optionId.slice(cut + 1);
      return fetch("/v1/config/model", {
        method: "POST",
        headers: { Authorization: "Bearer " + token, "Content-Type": "application/json" },
        body: JSON.stringify({ provider: provider, model: model }),
      }).then(function (response) {
        if (!response.ok) throw new Error("Could not save the model (HTTP " + response.status + ")");
        return response.json().catch(function () { return {}; });
      }).then(function () {
        return fetch("/v1/sessions", { headers: { Authorization: "Bearer " + token } });
      }).then(function (response) { return response.ok ? response.json() : null; }).then(function (data) {
        if (data && Array.isArray(data.sessions) && typeof environment.setSessions === "function") {
          data.sessions.forEach(function (session) {
            if (session && session.id === sessionId) session.model = model;
          });
          environment.setSessions(data.sessions);
        }
        window.__dshrLastModel = { provider: provider, model: model };
      });
    }
    function loadModelOptions() {
      return fetch("/v1/config/providers", {
        headers: { Authorization: "Bearer " + token },
      }).then(function (response) {
        if (!response.ok) throw new Error("Could not load the model catalog (HTTP " + response.status + ")");
        return response.json();
      }).then(function (data) {
        var rows = [];
        var active = (data && data.active) || {};
        var providers = Array.isArray(data && data.providers) ? data.providers : [];
        providers.forEach(function (provider) {
          if (!provider) return;
          var models = Array.isArray(provider.models) ? provider.models : [];
          models.forEach(function (model) {
            if (!model || !model.id) return;
            var option = {
              id: String(provider.id) + "/" + String(model.id),
              label: String(model.name || model.id),
              group: { name: String(provider.id), label: String(provider.display_name || provider.id) },
            };
            if (active.provider === provider.id && active.model === model.id) option.active = true;
            rows.push(option);
          });
        });
        return rows;
      });
    }
    function readSessionAccess(sessionId) {
      var headers = { Authorization: "Bearer " + token };
      return Promise.all([
        fetch("/v1/health", { headers: headers }).then(function (r) { return r.ok ? r.json() : {}; }).catch(function () { return {}; }),
        fetch("/v1/sessions/" + encodeURIComponent(sessionId) + "/permission", { headers: headers })
          .then(function (r) { return r.ok ? r.json() : {}; })
          .catch(function () { return {}; }),
      ]).then(function (pair) {
        var health = pair[0] || {};
        var permission = pair[1] || {};
        var preset = permission.preset || health.default_preset || "coding";
        var access = permission.access;
        if (!access) {
          if (preset === "coding") {
            access = (health.access && health.access.mode) || health.permission_mode || "workspace_write";
          } else {
            access = "read_only";
          }
        }
        return access;
      });
    }
    var PERMISSION_ROWS = [
      { id: "read-only", access: "read_only", en: "Read Only", ru: "Только чтение" },
      { id: "workspace-write", access: "workspace_write", en: "Workspace Write", ru: "Запись в рабочей области" },
      { id: "danger-full-access", access: "danger_full", en: "Full access", ru: "Полный доступ", confirm: true },
      { id: "auto", access: "auto_review", en: "Auto review", ru: "Автопроверка", confirm: "auto" },
    ];
    function permissionConfirmation(kind) {
      if (kind === "auto") {
        return {
          title: slashText("Enable Auto review (experimental)?", "Включить автопроверку (экспериментально)?"),
          description: slashText(
            "Auto review runs without a sandbox. Before every native tool call and PTC inner call, the same model as the current agent reviews whether to allow it; you approve or reject each call it denies. This feature is experimental, can falsely allow or deny actions, and uses additional tokens.",
            "Автопроверка выполняется без песочницы. Перед каждым вызовом встроенного инструмента и внутренним вызовом PTC та же модель, что у текущего агента, решает, разрешить ли его; отклонённые вызовы подтверждаете или отклоняете вы. Функция экспериментальная: возможны ошибочные разрешения или отказы, а также дополнительные затраты токенов.",
          ),
          acknowledgeLabel: slashText("I understand these risks and want to continue", "Я понимаю эти риски и хочу продолжить"),
          cancelLabel: slashText("Cancel", "Отмена"),
          confirmLabel: slashText("Enable Auto review", "Включить автопроверку"),
        };
      }
      return {
        title: slashText("Enable Full access?", "Включить полный доступ?"),
        description: slashText(
          "Full access lets new sessions reduce confirmation steps and perform more actions directly, including sensitive operations, file changes, or external commands. Only use it when you trust subsequent tasks.",
          "Полный доступ позволяет новым сеансам сократить количество шагов подтверждения и напрямую выполнять больше действий, включая конфиденциальные операции, изменение файлов или внешние команды. Используйте его только в том случае, если вы доверяете последующим задачам.",
        ),
        acknowledgeLabel: slashText("I understand the risks and want to continue", "Я понимаю риски и хочу продолжить"),
        cancelLabel: slashText("Cancel", "Отмена"),
        confirmLabel: slashText("Enable Full access", "Включить полный доступ"),
      };
    }
    function loadPermissionOptions(sessionId) {
      return readSessionAccess(sessionId).then(function (currentAccess) {
        return PERMISSION_ROWS.map(function (row) {
          var option = {
            id: row.id,
            label: slashText(row.en, row.ru),
            detail: accessT("access.desc." + row.access),
          };
          if (row.access === currentAccess) option.active = true;
          if (row.access === "auto_review") option.badge = slashText("EXP", "ЭКСП");
          if (row.confirm) option.confirmation = permissionConfirmation(row.confirm);
          return option;
        });
      });
    }
    function switchPermission(optionId, sessionId) {
      return sessionCommandsRemote.execute(sessionId, "/permission " + optionId, []).then(function (result) {
        if (!result.ok) throw new Error((result.error && result.error.message) || "permission switch failed");
        if (!result.value || !result.value.result || result.value.result.kind === "error") {
          throw new Error((result.value && result.value.result && result.value.result.text) || "permission switch failed");
        }
      });
    }
    // A compact feedback dialog mirrors the official bare `/feedback` action.
    var feedbackStore = (function () {
      var snapshot = { open: false, sessionId: null, draft: "", error: "", busy: false };
      var listeners = new Set();
      function publish(next) {
        snapshot = next;
        listeners.forEach(function (listener) { try { listener(); } catch (ignored) {} });
      }
      return {
        getSnapshot: function () { return snapshot; },
        subscribe: function (listener) {
          listeners.add(listener);
          return function () { listeners.delete(listener); };
        },
        open: function (sessionId) {
          publish({ open: true, sessionId: sessionId, draft: "", error: "", busy: false });
        },
        close: function () {
          publish({ open: false, sessionId: snapshot.sessionId, draft: "", error: "", busy: false });
        },
        edit: function (draft) {
          publish(Object.assign({}, snapshot, { draft: draft, error: "" }));
        },
        busy: function (busy) {
          publish(Object.assign({}, snapshot, { busy: busy, error: busy ? "" : snapshot.error }));
        },
        fail: function (error) {
          publish(Object.assign({}, snapshot, { busy: false, error: error }));
        },
      };
    })();
    var feedbackRoot = null;
    function FeedbackDialog() {
      var state = React.useSyncExternalStore(
        feedbackStore.subscribe,
        feedbackStore.getSnapshot,
        feedbackStore.getSnapshot,
      );
      if (!state.open) return null;
      function close() {
        var sessionId = state.sessionId;
        feedbackStore.close();
        if (sessionId) focusComposerFor(sessionId);
      }
      function submit() {
        var text = state.draft.trim();
        if (!text) {
          feedbackStore.fail(slashText("Feedback text is required.", "Введите текст отзыва."));
          return;
        }
        if (state.busy) return;
        feedbackStore.busy(true);
        sessionCommandsRemote.execute(state.sessionId, "/feedback " + text, []).then(function (result) {
          if (!result.ok) throw new Error((result.error && result.error.message) || "feedback failed");
          if (!result.value || !result.value.result || result.value.result.kind === "error") {
            throw new Error((result.value && result.value.result && result.value.result.text) || "feedback failed");
          }
          var sessionId = state.sessionId;
          feedbackStore.close();
          if (sessionId) focusComposerFor(sessionId);
        }).catch(function (error) {
          feedbackStore.fail(String(error && error.message || error));
        });
      }
      return h("div", {
        style: { position: "fixed", inset: 0, zIndex: 1000, display: "flex", alignItems: "center", justifyContent: "center", background: "rgba(0,0,0,.45)" },
        onMouseDown: function (event) { if (event.target === event.currentTarget) close(); },
      }, h("div", {
        role: "dialog",
        "aria-modal": "true",
        "aria-label": slashText("Feedback", "Обратная связь"),
        "data-dshr-feedback-dialog": "true",
        style: {
          width: "min(440px, calc(100vw - 32px))",
          boxSizing: "border-box",
          padding: "16px",
          borderRadius: "12px",
          border: "1px solid var(--dsw-alias-border-l2, #333)",
          background: "var(--dsw-alias-bg-l1, #1c1c1e)",
          color: "var(--dsw-alias-label-primary, #eee)",
          boxShadow: "0 16px 48px rgba(0,0,0,.4)",
        },
        onKeyDown: function (event) {
          if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); close(); }
        },
      },
        h("div", { style: { fontSize: "15px", fontWeight: 600, marginBottom: "10px" } }, slashText("Feedback about this session", "Отзыв об этом сеансе")),
        h("textarea", {
          "data-feedback-input": "true",
          autoFocus: true,
          value: state.draft,
          placeholder: slashText("Tell us what worked or what should change…", "Расскажите, что получилось или что стоит изменить…"),
          onChange: function (event) { feedbackStore.edit(event.target.value); },
          style: { width: "100%", boxSizing: "border-box", minHeight: "110px", resize: "vertical", padding: "8px", borderRadius: "8px", border: "1px solid var(--dsw-alias-border-l2, #444)", background: "transparent", color: "inherit", font: "inherit" },
        }),
        state.error ? h("div", { "data-feedback-error": "true", role: "alert", style: { color: "var(--dsw-alias-state-error-primary, #ef4444)", marginTop: "8px", fontSize: "12px" } }, state.error) : null,
        h("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px", marginTop: "12px" } },
          h("button", { type: "button", "data-feedback-cancel": "true", onClick: close, disabled: state.busy, style: { padding: "6px 12px", borderRadius: "8px", border: "1px solid var(--dsw-alias-border-l2, #444)", background: "transparent", color: "inherit", cursor: "pointer" } }, slashText("Cancel", "Отмена")),
          h("button", { type: "button", "data-feedback-submit": "true", onClick: submit, disabled: state.busy || state.draft.trim() === "", style: { padding: "6px 12px", borderRadius: "8px", border: "none", background: "var(--dsw-alias-brand-primary, #4d8dff)", color: "#fff", cursor: "pointer" } }, state.busy ? slashText("Sending…", "Отправка…") : slashText("Send feedback", "Отправить")),
        ),
      ));
    }
    function openFeedbackDialog(sessionId) {
      if (!feedbackRoot) {
        var host = document.createElement("div");
        host.id = "dshr-feedback-dialog-root";
        document.body.appendChild(host);
        feedbackRoot = ReactDOM.createRoot(host);
        feedbackRoot.render(h(FeedbackDialog, {}));
      }
      feedbackStore.open(sessionId);
    }
    try {
      ctx.plugin(loaded["@deepseek-ai/dsh-client-ui-input-trigger"]);
      ctx.plugin(loaded["@deepseek-ai/dsh-client-ui-commands"]);
    } catch (error) {
      slashError(error);
    }
    try {
      // The official detached/claim paths surface handler errors themselves;
      // successful host outcomes (compact, plan, export, permission) are
      // otherwise silent because the host flow-node renderer is not part of
      // this shell. Publish their text as the composer's info notice
      // (`role=status`), resolved through the session-scope conversation.
      ctx.on("command/executed", function (sessionId, name, result) {
        if (!result || typeof result.text !== "string" || result.text === "") return;
        var level = result.kind === "error" ? "error" : "info";
        try {
          var actx = environment.sessions.scope(sessionId);
          if (actx) {
            var conversation = actx.get("conversation") || ctx.get("conversation");
            if (conversation && conversation.input && typeof conversation.input.for === "function") {
              conversation.input.for(actx).notify(level, result.text);
            }
          }
        } catch (error) {
          slashError(error);
        }
        try {
          if (officialAccessStore && typeof officialAccessStore.refreshPermission === "function") {
            officialAccessStore.refreshPermission();
          }
        } catch (ignored) {}
      });
    } catch (error) {
      slashError(error);
    }
    ctx.inject(["commandUi"], function (commandScope) {
      var commandUi = commandScope.commandUi || commandScope.get("commandUi");
      if (!commandUi) return;
      try {
        // Menu picks (mouse/keyboard selection of a row) bypass the composer's
        // submit adjudication in the official command service. Enforce the
        // same attachment contract here: a command whose descriptor does not
        // declare input.attachments (or a non-action contribution/decoration)
        // refuses with the localized notice while the draft, token and
        // attachments stay in place; the host is never called.
        var originalDispatch = commandUi.dispatch;
        commandUi.dispatch = function (pick) {
          try {
            var session = pick && pick.session;
            var candidate = pick && pick.candidate;
            var name = candidate && candidate.name;
            if (session && name) {
              var actx = environment.sessions.scope(session.sessionId);
              var conversation = actx ? (actx.get("conversation") || ctx.get("conversation")) : null;
              if (actx && conversation && conversation.input && typeof conversation.input.for === "function") {
                var shell = conversation.input.for(actx);
                var attachmentIds = (shell && shell.snapshot && shell.snapshot.attachmentIds) || [];
                if (attachmentIds.length > 0) {
                  var allows = false;
                  var live = commandUi.live;
                  var contribution = live && live.contributions && live.contributions.get(name);
                  var decoration = live && live.decorations && live.decorations.get(name);
                  if (contribution) {
                    allows = !!(contribution.ui && contribution.ui.kind === "action");
                  } else if (decoration) {
                    allows = !!(decoration.ui && decoration.ui.kind === "action");
                  } else {
                    var desc = commandUi.directory && typeof commandUi.directory.resolve === "function"
                      ? commandUi.directory.resolve(session.sessionId, name)
                      : undefined;
                    allows = !!(desc && desc.input && desc.input.attachments === true);
                  }
                  if (!allows) {
                    shell.notify("error", slashText(
                      "/" + name + " does not accept attachments; remove them first",
                      "/" + name + " не принимает вложения; сначала удали их"));
                    return "handled";
                  }
                }
              }
            }
          } catch (error) {
            slashError(error);
          }
          return originalDispatch.call(commandUi, pick);
        };
      } catch (error) {
        slashError(error);
      }
      try {
        commandUi.register({
          name: "model",
          label: function () { return slashText("Model", "Модель"); },
          description: function () { return slashText("Select the model for this conversation", "Выберите модель для этого разговора"); },
          icon: ui.IconDataOutlineRegular,
          available: function (session) { return !!(session && session.sessionId); },
          ui: {
            kind: "popupSelect",
            searchLabels: function () {
              return {
                placeholder: slashText("Search models…", "Поиск моделей…"),
                empty: slashText("No models available.", "Нет доступных моделей."),
                noResults: slashText("No matching models.", "Нет подходящих моделей."),
              };
            },
            options: function () { return loadModelOptions(); },
            onSelect: function (option, session) { return selectModel(option.id, session.sessionId); },
          },
        });
      } catch (error) { slashError(error); }
      try {
        commandUi.decorate({
          name: "permission",
          available: function () { return true; },
          ui: {
            kind: "popupSelect",
            options: function (session) { return loadPermissionOptions(session.sessionId); },
            onSelect: function (option, session) { return switchPermission(option.id, session.sessionId); },
          },
        });
      } catch (error) { slashError(error); }
      try {
        commandUi.decorate({
          name: "feedback",
          available: function () { return true; },
          ui: {
            kind: "action",
            run: function (session) { openFeedbackDialog(session.sessionId); },
          },
        });
      } catch (error) { slashError(error); }
    });

    // -----------------------------------------------------------------------
    // t16: external Cordis client halves and plugin slots in the official shell.
    // Registry frames report their registrations over the dshr-client bridge;
    // each slot is registered in the official SlotCore as an iframe wrapper,
    // with ownerProps, store seats and callbacks relayed through the bridge.
    // -----------------------------------------------------------------------
    var pluginHostStarted = false;
    var pluginSlotCatalog = null;
    var pluginHostLanguage = "en";
    var pluginFrameSeq = 0;
    var pluginCallbackSeq = 0;
    var pluginCallbacks = Object.create(null);
    var pluginFrames = Object.create(null);
    var pluginSlotDisposers = Object.create(null);
    var pluginEntriesByPlugin = Object.create(null);
    var pluginChainSlots = Object.create(null);
    var pluginHostVersion = 0;
    var pluginHostListeners = new Set();

    function pluginHostNotify() {
      pluginHostVersion += 1;
      pluginHostListeners.forEach(function (listener) {
        try { listener(); } catch (ignored) {}
      });
    }
    function pluginHostSubscribe(listener) {
      pluginHostListeners.add(listener);
      return function () { pluginHostListeners.delete(listener); };
    }
    function pluginSortEntries(left, right) {
      return (left.priority || 0) - (right.priority || 0)
        || (left.order || 0) - (right.order || 0)
        || String(left.plugin || "").localeCompare(String(right.plugin || ""))
        || String(left.id || "").localeCompare(String(right.id || ""));
    }
    function pluginEntriesForSlot(slotName, includeChain) {
      var entries = [];
      Object.keys(pluginEntriesByPlugin).forEach(function (plugin) {
        (pluginEntriesByPlugin[plugin] || []).forEach(function (entry) {
          if (!entry || entry.name !== slotName) return;
          if (!includeChain && entry.kind === "chain") return;
          entries.push(entry);
        });
      });
      entries.sort(pluginSortEntries);
      return entries;
    }
    function pluginChainCandidates(slotName) {
      var entries = [];
      Object.keys(pluginEntriesByPlugin).forEach(function (plugin) {
        (pluginEntriesByPlugin[plugin] || []).forEach(function (entry) {
          if (!entry || entry.kind !== "chain" || entry.name !== slotName) return;
          entries.push(entry);
        });
      });
      entries.sort(pluginSortEntries);
      return entries;
    }

    function pluginTheme() {
      return document.body && document.body.hasAttribute("data-ds-dark-theme") ? "dark" : "light";
    }
    function pluginPostToFrame(frameToken, message) {
      var meta = pluginFrames[frameToken];
      if (!meta || !meta.window) return;
      try {
        meta.window.postMessage(message, "*");
      } catch (ignored) {}
    }
    function pluginHostState() {
      var snapshot = environment.sessions && environment.sessions.list
        ? environment.sessions.list.getSnapshot()
        : { byId: {}, ids: [] };
      var sessions = [];
      (snapshot.ids || []).forEach(function (id) {
        var session = snapshot.byId && snapshot.byId[id];
        if (!session) return;
        sessions.push({
          id: session.id,
          title: session.title || session.displayTitle || "",
          cwd: session.cwd || "",
          model: session.model || "",
          status: session.status === "running" ? "busy" : "idle",
        });
      });
      return {
        version: 1,
        source: "shell",
        theme: pluginTheme(),
        wide: true,
        language: pluginHostLanguage,
        session: sessions.length > 0 ? sessions[0] : null,
        sessions: sessions,
      };
    }
    function broadcastPluginHostState() {
      var state = pluginHostState();
      Object.keys(pluginFrames).forEach(function (frameToken) {
        pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "shell-context", context: state });
      });
    }
    function pluginPostAction(frameToken, id, ok, result, error) {
      pluginPostToFrame(frameToken, {
        v: 1,
        ns: "dshr-shell",
        type: "action-result",
        id: id,
        ok: !!ok,
        result: result,
        error: error || "",
      });
    }
    function pluginPostStore(frameToken, id, value, error) {
      pluginPostToFrame(frameToken, {
        v: 1,
        ns: "dshr-shell",
        type: "store-result",
        id: id,
        value: value,
        error: error || "",
      });
    }
    function pluginPostConfig(frameToken, id, snapshot, error) {
      pluginPostToFrame(frameToken, {
        v: 1,
        ns: "dshr-shell",
        type: "config-form-snapshot",
        id: id,
        snapshot: snapshot,
        error: error || "",
      });
    }
    function pluginStoreName(plugin, key) {
      plugin = String(plugin || "");
      key = String(key || "");
      if (!plugin || !key) return null;
      if (plugin.length > 128 || key.length > 256) return null;
      if (/[\u0000-\u001f]/.test(plugin) || /[\u0000-\u001f]/.test(key)) return null;
      return "dshr.store." + plugin + "." + key;
    }
    function pluginStoreHandle(plugin, data) {
      var id = data.id;
      var key = data.store_key;
      var op = data.op;
      try {
        var name = pluginStoreName(plugin, key);
        if (!name) return pluginPostStore(data.frame, id, null, "invalid store key");
        if (op === "read") return pluginPostStore(data.frame, id, localStorage.getItem(name), "");
        if (op === "write") {
          var value = String(data.value == null ? "" : data.value);
          if (value.length > 1024 * 1024) return pluginPostStore(data.frame, id, null, "store value is too large");
          localStorage.setItem(name, value);
          return pluginPostStore(data.frame, id, null, "");
        }
        if (op === "remove") {
          localStorage.removeItem(name);
          return pluginPostStore(data.frame, id, null, "");
        }
        return pluginPostStore(data.frame, id, null, "unsupported store op");
      } catch (error) {
        return pluginPostStore(data.frame, id, null, String((error && error.message) || error));
      }
    }
    function pluginConfigForm(plugin, data) {
      var frameToken = data.frame;
      var id = data.id;
      var entry = String(data.entry || "");
      var url = "/v1/config-forms/" + encodeURIComponent(entry);
      var headers = { Authorization: "Bearer " + token };
      if (data.type === "config-form-read") {
        fetch(url, { headers: headers })
          .then(function (response) {
            if (!response.ok) throw new Error("HTTP " + response.status);
            return response.json();
          })
          .then(function (snapshot) { pluginPostConfig(frameToken, id, JSON.stringify(snapshot), ""); })
          .catch(function (error) { pluginPostConfig(frameToken, id, null, String((error && error.message) || error)); });
        return;
      }
      var body = { ops: Array.isArray(data.ops) ? data.ops : [] };
      if (typeof data.expected_revision === "number") body.expected_revision = Math.trunc(data.expected_revision);
      fetch(url, { method: "POST", headers: Object.assign({ "Content-Type": "application/json" }, headers), body: JSON.stringify(body) })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (snapshot) { pluginPostConfig(frameToken, id, JSON.stringify(snapshot), ""); })
        .catch(function (error) { pluginPostConfig(frameToken, id, null, String((error && error.message) || error)); });
    }
    function pluginHandleAction(plugin, data) {
      var frameToken = data.frame;
      var id = data.id;
      var action = String(data.action || "");
      var payload = data.payload && typeof data.payload === "object" ? data.payload : {};
      if (action === "callback") {
        var callback = pluginCallbacks[payload.name];
        if (typeof callback !== "function") {
          pluginPostAction(frameToken, id, false, null, "unknown callback");
          return;
        }
        var args = Array.isArray(payload.args) ? payload.args : [];
        var result;
        try {
          result = callback.apply(null, args);
        } catch (error) {
          pluginPostAction(frameToken, id, false, null, String((error && error.message) || error));
          return;
        }
        Promise.resolve(result).then(function (value) {
          var serialized;
          try { serialized = JSON.parse(JSON.stringify(value === undefined ? null : value)); } catch (ignored) { serialized = null; }
          pluginPostAction(frameToken, id, true, serialized, "");
        }, function (error) {
          pluginPostAction(frameToken, id, false, null, String((error && error.message) || error));
        });
        return;
      }
      if (action === "close") return pluginPostAction(frameToken, id, true, null, "");
      if (action === "reply") return pluginPostAction(frameToken, id, true, null, "");
      if (action === "notify") return pluginPostAction(frameToken, id, true, null, "");
      if (action === "reload") {
        pluginPostAction(frameToken, id, true, null, "");
        var meta = pluginFrames[frameToken];
        if (meta && meta.iframe) {
          var next = meta.iframe.src;
          meta.iframe.src = "about:blank";
          setTimeout(function () { if (meta.iframe) meta.iframe.src = next; }, 0);
        }
        return;
      }
      if (action === "set-theme") {
        var theme = payload.theme === "light" ? "light" : "dark";
        if (theme === "dark") document.body.setAttribute("data-ds-dark-theme", "");
        else document.body.removeAttribute("data-ds-dark-theme");
        Object.keys(pluginFrames).forEach(function (key) {
          pluginPostToFrame(key, { v: 1, ns: "dshr-shell", type: "theme", theme: theme });
        });
        return pluginPostAction(frameToken, id, true, null, "");
      }
      pluginPostAction(frameToken, id, false, null, "action not supported in the official shell: " + action);
    }
    function pluginSerializeValue(value, seen, depth) {
      if (value === null || typeof value === "string" || typeof value === "number" || typeof value === "boolean") return value;
      if (typeof value === "function") {
        var callbackName = "official-cb-" + (++pluginCallbackSeq);
        pluginCallbacks[callbackName] = value;
        return { $callback: callbackName };
      }
      if (value === undefined) return undefined;
      if (depth > 4) return undefined;
      if (Array.isArray(value)) {
        var list = [];
        value.forEach(function (item) {
          var next = pluginSerializeValue(item, seen, depth + 1);
          if (next !== undefined) list.push(next);
        });
        return list;
      }
      if (typeof value === "object") {
        if (value.$$typeof) return undefined;
        if (seen.indexOf(value) >= 0) return undefined;
        var object = {};
        Object.keys(value).forEach(function (key) {
          var next = pluginSerializeValue(value[key], seen.concat([value]), depth + 1);
          if (next !== undefined) object[key] = next;
        });
        return object;
      }
      return undefined;
    }
    function pluginSerializeOwnerProps(props, slotName) {
      var spec = pluginSlotCatalog && pluginSlotCatalog.slots ? pluginSlotCatalog.slots[slotName] : null;
      var standard = Object.create(null);
      ((spec && spec.std) || []).forEach(function (name) { standard[name] = true; });
      var owner = {};
      Object.keys(props || {}).forEach(function (key) {
        if (key === "children" || key === "t" || key === "ctx" || key === "renderFactorySlot") return;
        if (standard[key]) return;
        if (key.indexOf("use") === 0 && typeof props[key] === "function") return;
        var value = pluginSerializeValue(props[key], [], 0);
        if (value !== undefined) owner[key] = value;
      });
      return owner;
    }
    function pluginFrameSrc(plugin, entry, frameToken, ownerJson, context) {
      var id = entry.id || (plugin + ":" + entry.name);
      var src = "/v1/plugins/" + encodeURIComponent(plugin) + "/host?token=" + encodeURIComponent(token)
        + "&theme=" + encodeURIComponent(pluginTheme())
        + "&frame=" + encodeURIComponent(frameToken)
        + "&mode=slot&slot=" + encodeURIComponent(entry.name)
        + "&id=" + encodeURIComponent(id)
        + "&shell=official&nav=1";
      if (context) src += "&context=" + encodeURIComponent(context);
      // Small owner shares travel in the URL so the first render already has
      // them; large shares (chat nodes) follow through `owner-props`.
      if (ownerJson && ownerJson.length > 2) {
        var ownerParam = encodeURIComponent(ownerJson);
        if (ownerParam.length <= 3800) src += "&ownerProps=" + ownerParam;
      }
      return src;
    }

    // One plugin frame plus the child-slot anchors it reported through
    // `renderSlot`. Child frames mount over their placeholder inside this
    // wrapper, exactly like the Leptos fallback's SlotFrame (t18).
    function pluginFrameView(props) {
      var React = modules["react"];
      if (!React || typeof React.createElement !== "function") return null;
      var plugin = props.plugin;
      var entry = props.entry;
      var frameToken = props.frameToken;
      var ownerJson = props.ownerJson || "{}";
      var id = entry.id || (plugin + ":" + entry.name);
      var iframeRef = React.useRef(null);
      var metaRef = React.useRef(null);
      var anchorState = React.useState([]);
      var anchors = anchorState[0];
      var setAnchors = anchorState[1];
      if (metaRef.current === null) {
        metaRef.current = {
          plugin: plugin,
          mode: "slot",
          slot: entry.name,
          id: id,
          iframe: null,
          window: null,
          ready: false,
          ownerProps: ownerJson,
          onChainUnselected: typeof props.onChainUnselected === "function" ? props.onChainUnselected : null,
          nestedParent: props.nestedParent || null,
        };
        pluginFrames[frameToken] = metaRef.current;
      }
      var meta = metaRef.current;
      meta.ownerProps = ownerJson;
      meta.iframe = iframeRef.current;
      meta.onChainUnselected = typeof props.onChainUnselected === "function" ? props.onChainUnselected : null;
      meta.nestedParent = props.nestedParent || null;
      meta.onAnchor = function (anchor) {
        if (!anchor || !anchor.id) return;
        setAnchors(function (list) {
          var next = list.slice();
          var index = -1;
          for (var i = 0; i < next.length; i += 1) {
            if (next[i].id === anchor.id) { index = i; break; }
          }
          if (index >= 0) next[index] = anchor;
          else next.push(anchor);
          return next;
        });
      };
      meta.onAnchorClear = function (anchorId) {
        setAnchors(function (list) {
          return list.filter(function (item) { return item.id !== anchorId; });
        });
      };
      React.useEffect(function () {
        return function () {
          if (pluginFrames[frameToken] === meta) delete pluginFrames[frameToken];
        };
      }, []);
      React.useEffect(function () {
        if (meta.ready) {
          pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "owner-props", ownerProps: ownerJson });
        }
      }, [ownerJson]);
      var src = pluginFrameSrc(plugin, entry, frameToken, ownerJson, props.context || "");
      var frame = React.createElement("iframe", {
        ref: function (element) {
          iframeRef.current = element;
          if (metaRef.current) metaRef.current.iframe = element;
        },
        src: src,
        title: "plugin " + plugin + " " + entry.name,
        sandbox: "allow-scripts",
        className: "dshr-plugin-slot-frame",
        "data-dshr-plugin-frame": plugin,
        "data-plugin": plugin,
        "data-slot": entry.name,
        "data-slot-id": id,
        style: { display: "block", width: "100%", border: "0", minHeight: "24px", background: "transparent" },
      });
      if (anchors.length === 0) return frame;
      var children = [frame];
      anchors.forEach(function (anchor) {
        children.push(React.createElement(
          "div",
          {
            key: anchor.id,
            className: "dshr-plugin-nested-slot",
            "data-dshr-nested-slot": anchor.slot,
            "data-dshr-nested-anchor": anchor.id,
            style: {
              position: "absolute",
              left: Math.max(0, anchor.x || 0) + "px",
              top: Math.max(0, anchor.y || 0) + "px",
              width: Math.max(anchor.width || 32, 32) + "px",
              zIndex: 5,
            },
          },
          React.createElement(pluginNestedSeat, {
            key: anchor.id,
            slot: anchor.slot,
            ownerProps: anchor.ownerProps || "{}",
            parentToken: frameToken,
            anchorId: anchor.id,
            context: "{}",
          }),
        ));
      });
      return React.createElement(
        "div",
        { className: "dshr-plugin-slot-host", "data-frame-token": frameToken, style: { position: "relative" } },
        children,
      );
    }

    function pluginNestedSeat(props) {
      var React = modules["react"];
      if (!React || typeof React.createElement !== "function") return null;
      React.useSyncExternalStore(pluginHostSubscribe, function () { return pluginHostVersion; });
      var entries = pluginEntriesForSlot(props.slot, false);
      var chain = pluginChainCandidates(props.slot);
      var seqRef = React.useRef(null);
      if (seqRef.current === null) seqRef.current = ++pluginFrameSeq;
      var seq = seqRef.current;
      var children = entries.map(function (entry, index) {
        var token = "nested:official:" + seq + ":" + props.slot + ":" + entry.plugin + ":" + (entry.id || "") + ":" + index;
        return React.createElement(pluginFrameView, {
          key: token,
          plugin: entry.plugin,
          entry: entry,
          frameToken: token,
          ownerJson: props.ownerProps || "{}",
          context: props.context || "{}",
          nestedParent: { parent: props.parentToken, anchor: props.anchorId },
        });
      });
      if (chain.length > 0) {
        children.push(React.createElement(pluginChainHost, {
          key: "chain:" + props.slot,
          slot: props.slot,
          ownerJson: props.ownerProps || "{}",
          context: props.context || "{}",
          nestedParent: { parent: props.parentToken, anchor: props.anchorId },
        }));
      }
      return React.createElement(React.Fragment, null, children);
    }

    // Single owner-renderer for a plugin chain slot: one candidate frame at a
    // time; a candidate whose selector declines (or that crashes) reports
    // `chain-unselected` and the election advances to the next candidate.
    function pluginChainHost(props) {
      var React = modules["react"];
      if (!React || typeof React.createElement !== "function") return null;
      React.useSyncExternalStore(pluginHostSubscribe, function () { return pluginHostVersion; });
      var slotName = props.slot;
      var candidates = pluginChainCandidates(slotName);
      var ownerJson = props.ownerJson || "{}";
      var signature = candidates.map(function (candidate) {
        return candidate.plugin + ":" + candidate.id;
      }).join("|") + "|" + ownerJson;
      var electionPair = React.useState({ signature: "", index: 0 });
      var election = electionPair[0];
      var setElection = electionPair[1];
      var index = election.signature === signature ? election.index : 0;
      var seqRef = React.useRef(null);
      if (seqRef.current === null) seqRef.current = ++pluginFrameSeq;
      var advance = function () {
        setElection(function (previous) {
          var base = previous.signature === signature ? previous.index : 0;
          return { signature: signature, index: base + 1 };
        });
      };
      if (candidates.length === 0 || index >= candidates.length) return null;
      var candidate = candidates[index];
      var token = "chain:official:" + seqRef.current + ":" + slotName + ":" + index + ":" + candidate.plugin + ":" + (candidate.id || "");
      return React.createElement(pluginFrameView, {
        key: token,
        plugin: candidate.plugin,
        entry: candidate,
        frameToken: token,
        ownerJson: ownerJson,
        context: props.context || "",
        onChainUnselected: advance,
        nestedParent: props.nestedParent || null,
      });
    }

    function pluginChainSlotComponent(slotName) {
      var React = modules["react"];
      return function OfficialPluginChainSlot(props) {
        if (!React || typeof React.createElement !== "function") return null;
        var ownerInput = {};
        Object.keys(props || {}).forEach(function (key) {
          if (key !== "matched") ownerInput[key] = props[key];
        });
        var ownerJson = JSON.stringify(pluginSerializeOwnerProps(ownerInput, slotName));
        return React.createElement(pluginChainHost, {
          slot: slotName,
          ownerJson: ownerJson,
          context: "",
          nestedParent: null,
        });
      };
    }

    function pluginMakeFrameComponent(plugin, entry) {
      var React = modules["react"];
      if (!React || typeof React.createElement !== "function") return function () { return null; };
      return function OfficialPluginSlotFrame(props) {
        var tokenRef = React.useRef(null);
        if (tokenRef.current === null) {
          tokenRef.current = "slot:official:" + (++pluginFrameSeq) + ":" + plugin + ":" + entry.name;
        }
        var frameToken = tokenRef.current;
        var ownerInput = {};
        Object.keys(props || {}).forEach(function (key) {
          if (key !== "matched") ownerInput[key] = props[key];
        });
        var ownerJson = JSON.stringify(pluginSerializeOwnerProps(ownerInput, entry.name));
        var view = React.createElement(pluginFrameView, {
          key: frameToken,
          plugin: plugin,
          entry: entry,
          frameToken: frameToken,
          ownerJson: ownerJson,
          context: "",
        });
        // A hoc layer wraps the slot children. The iframe cannot receive the
        // React subtree, so keep the children mounted after the frame instead
        // of swallowing the original UI and inner layers.
        if (entry.kind === "hoc" && props.children !== undefined) {
          return React.createElement(React.Fragment, null, view, props.children);
        }
        return view;
      };
    }

    function pluginEnsureChainSlot(scope, slotName) {
      var candidates = pluginChainCandidates(slotName);
      var record = pluginChainSlots[slotName];
      if (candidates.length === 0) {
        if (record) {
          try { if (typeof record.dispose === "function") record.dispose(); } catch (ignored) {}
          delete pluginChainSlots[slotName];
        }
        return;
      }
      var priority = candidates[0].priority || 0;
      if (record) {
        if (record.priority === priority) return;
        try { if (typeof record.dispose === "function") record.dispose(); } catch (ignored) {}
        delete pluginChainSlots[slotName];
      }
      try {
        var dispose = scope.slots.inject(slotName, function () {
          try {
            return scope.slots.register({
              name: slotName,
              id: "dshr-plugin-chain:" + slotName,
              priority: priority,
              select: function () { return {}; },
              registrant: "dshr-plugin-host",
              module: "dshr-plugin-host",
            }, pluginChainSlotComponent(slotName));
          } catch (error) {
            window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([
              "plugin chain " + slotName + ": " + String((error && error.message) || error),
            ]);
            return function () {};
          }
        });
        pluginChainSlots[slotName] = { dispose: dispose, priority: priority };
      } catch (error) {
        window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([
          "plugin chain " + slotName + ": " + String((error && error.message) || error),
        ]);
      }
    }

    function pluginRegistryOrder(clients) {
      var order = [];
      function visit(name) {
        if (order.indexOf(name) >= 0) return;
        var half = null;
        clients.forEach(function (client) { if (client && client.name === name) half = client; });
        if (half && Array.isArray(half.inject)) half.inject.forEach(visit);
        if (order.indexOf(name) < 0) order.push(name);
      }
      var roots = clients.slice().sort(function (left, right) {
        var immediate = (right && right.immediately ? 1 : 0) - (left && left.immediately ? 1 : 0);
        if (immediate !== 0) return immediate;
        return String((left && left.name) || "").localeCompare(String((right && right.name) || ""));
      });
      roots.forEach(function (half) { if (half && half.name) visit(half.name); });
      return order;
    }
    function pluginRegisterSlots(scope, plugin, entries) {
      (pluginSlotDisposers[plugin] || []).forEach(function (dispose) {
        try { dispose(); } catch (ignored) {}
      });
      pluginSlotDisposers[plugin] = [];
      pluginEntriesByPlugin[plugin] = entries || [];
      var touchedChains = {};
      (entries || []).forEach(function (entry) {
        if (!entry || typeof entry.name !== "string" || !entry.name) return;
        if (entry.kind === "chain") {
          touchedChains[entry.name] = true;
          return;
        }
        var id = entry.id || (plugin + ":" + entry.name);
        var options = {
          name: entry.name,
          id: id,
          order: typeof entry.order === "number" ? entry.order : 0,
          priority: typeof entry.priority === "number" ? entry.priority : 0,
          registrant: plugin,
          module: plugin,
        };
        if (entry.key !== undefined && entry.key !== null) options.key = entry.key;
        try {
          var dispose = scope.slots.inject(entry.name, function () {
            try {
              return scope.slots.register(options, pluginMakeFrameComponent(plugin, entry));
            } catch (error) {
              var message = plugin + " " + entry.name + ": " + String((error && error.message) || error);
              window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([message]);
              return function () {};
            }
          });
          pluginSlotDisposers[plugin].push(dispose);
        } catch (error) {
          window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([
            plugin + " " + entry.name + ": " + String((error && error.message) || error),
          ]);
        }
      });
      Object.keys(pluginChainSlots).forEach(function (slotName) {
        touchedChains[slotName] = true;
      });
      Object.keys(touchedChains).forEach(function (slotName) {
        pluginEnsureChainSlot(scope, slotName);
      });
      pluginHostNotify();
    }
    function pluginReadSlots(data, plugin) {
      var list = Array.isArray(data.slots) ? data.slots : [];
      var entries = [];
      list.forEach(function (raw) {
        if (!raw || typeof raw !== "object") return;
        var name = typeof raw.name === "string" ? raw.name : (typeof raw.slot === "string" ? raw.slot : "");
        if (!name) return;
        var entry = {
          name: name,
          slot: name,
          id: typeof raw.id === "string" ? raw.id : "",
          kind: typeof raw.kind === "string" ? raw.kind : "",
          title: typeof raw.title === "string" ? raw.title : "",
          order: typeof raw.order === "number" ? raw.order : 0,
          priority: typeof raw.priority === "number" ? raw.priority : 0,
          region: typeof raw.region === "string" ? raw.region : "",
          children: Array.isArray(raw.children) ? raw.children : [],
          plugin: plugin,
        };
        if (raw.key !== undefined && raw.key !== null && raw.key !== "") entry.key = raw.key;
        entries.push(entry);
      });
      return entries;
    }
    function pluginMessage(scope, event) {
      var data = event.data;
      if (!data || data.v !== 1 || data.ns !== "dshr-client") return;
      var frameToken = typeof data.frame === "string" ? data.frame : "";
      var meta = pluginFrames[frameToken];
      if (!meta) return;
      var plugin = typeof data.plugin === "string" && data.plugin ? data.plugin : meta.plugin;
      var mode = typeof data.mode === "string" ? data.mode : meta.mode;
      data.frame = frameToken;
      data.plugin = plugin;
      data.mode = mode;
      if (data.type === "ready") {
        meta.window = event.source;
        meta.ready = true;
        pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "theme", theme: pluginTheme() });
        var state = pluginHostState();
        pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "shell-context", context: state });
        if (meta.mode === "slot" && typeof meta.ownerProps === "string" && meta.ownerProps !== "") {
          pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "owner-props", ownerProps: meta.ownerProps });
        }
        return;
      }
      if (data.type === "slots") {
        if (mode === "slot") return;
        pluginRegisterSlots(scope, plugin, pluginReadSlots(data, plugin));
        return;
      }
      if (data.type === "anchor") {
        var rect = data.rect && typeof data.rect === "object" ? data.rect : {};
        if (typeof meta.onAnchor === "function") {
          meta.onAnchor({
            id: typeof data.anchor === "string" ? data.anchor : "",
            host: typeof data.host === "string" ? data.host : "",
            slot: typeof data.slot === "string" ? data.slot : "",
            ownerProps: typeof data.ownerProps === "string" ? data.ownerProps : JSON.stringify(data.ownerProps || {}),
            x: Number(rect.x) || 0,
            y: Number(rect.y) || 0,
            width: Number(rect.width) || 0,
            height: Number(rect.height) || 0,
          });
        }
        return;
      }
      if (data.type === "anchor-clear") {
        if (typeof meta.onAnchorClear === "function") {
          meta.onAnchorClear(typeof data.anchor === "string" ? data.anchor : "");
        }
        return;
      }
      if (data.type === "chain-unselected") {
        if (typeof meta.onChainUnselected === "function") meta.onChainUnselected();
        return;
      }
      if (data.type === "resize") {
        var height = Number(data.height);
        if (meta.iframe && Number.isFinite(height) && height > 0) {
          meta.iframe.style.height = Math.min(Math.max(Math.ceil(height), 24), 1200) + "px";
        }
        if (meta.nestedParent && Number.isFinite(height) && height > 0) {
          pluginPostToFrame(meta.nestedParent.parent, {
            v: 1,
            ns: "dshr-shell",
            type: "anchor-size",
            anchor: meta.nestedParent.anchor,
            height: Math.min(Math.max(Math.ceil(height), 24), 12000),
          });
        }
        return;
      }
      if (data.type === "theme") return;
      if (data.type === "error") {
        window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([
          plugin + ": " + String(data.message || "plugin error"),
        ]);
        if (typeof meta.onChainUnselected === "function") meta.onChainUnselected();
        return;
      }
      if (data.type === "store") {
        pluginStoreHandle(plugin, data);
        return;
      }
      if (data.type === "config-form-read" || data.type === "config-form-mutate") {
        pluginConfigForm(plugin, data);
        return;
      }
      if (data.type === "action") {
        pluginHandleAction(plugin, data);
        return;
      }
      if (data.type === "log") {
        if (window.console) window.console.info("[dshr-plugin]", plugin, data.message);
        return;
      }
    }
    function startOfficialPluginHost(scope) {
      if (pluginHostStarted) return;
      pluginHostStarted = true;
      var headers = { Authorization: "Bearer " + token };
      window.addEventListener("message", function (event) {
        pluginMessage(scope, event);
      });
      window.addEventListener("dshr-language", function (event) {
        var detail = event && event.detail;
        var language = typeof detail === "string" ? detail : (detail && detail.language);
        if (language === "ru" || language === "en") {
          setUiLanguage(language);
          pluginHostLanguage = language;
          broadcastPluginHostState();
        }
      });
      if (window.MutationObserver && document.body) {
        new MutationObserver(function () {
          var theme = pluginTheme();
          Object.keys(pluginFrames).forEach(function (frameToken) {
            pluginPostToFrame(frameToken, { v: 1, ns: "dshr-shell", type: "theme", theme: theme });
          });
        }).observe(document.body, { attributes: true, attributeFilter: ["data-ds-dark-theme"] });
      }
      var configLanguage = fetch("/v1/config/ui", { headers: headers })
        .then(function (response) { return response.ok ? response.json() : null; })
        .then(function (config) {
          var language = config && config.language;
          if (language === "ru" || language === "en") {
            setUiLanguage(language);
            pluginHostLanguage = language;
            broadcastPluginHostState();
          }
        })
        .catch(function () {});
      var catalog = fetch("/slot-catalog.json", { headers: headers })
        .then(function (response) { return response.ok ? response.json() : null; })
        .then(function (value) { pluginSlotCatalog = value; })
        .catch(function () {});
      Promise.all([configLanguage, catalog]).then(function () {
        return fetch("/v1/plugins/clients", { headers: headers });
      }).then(function (response) { return response.ok ? response.json() : { clients: [] }; })
        .then(function (payload) {
          var clients = Array.isArray(payload.clients) ? payload.clients : [];
          var order = pluginRegistryOrder(clients);
          var container = document.getElementById("dshr-plugin-registry");
          if (!container) {
            container = document.createElement("div");
            container.id = "dshr-plugin-registry";
            container.hidden = true;
            document.body.appendChild(container);
          }
          order.forEach(function (name) {
            var half = null;
            clients.forEach(function (client) { if (client && client.name === name) half = client; });
            if (!half) return;
            var frameToken = "registry:" + name.replace(/[^A-Za-z0-9_.-]/g, "_");
            var iframe = document.createElement("iframe");
            iframe.className = "registry-frame";
            iframe.hidden = true;
            iframe.setAttribute("sandbox", "allow-scripts");
            iframe.dataset.frameToken = frameToken;
            iframe.dataset.plugin = name;
            iframe.src = "/v1/plugins/" + encodeURIComponent(name) + "/host?token=" + encodeURIComponent(token)
              + "&theme=" + encodeURIComponent(pluginTheme())
              + "&frame=" + encodeURIComponent(frameToken)
              + "&mode=registry&nav=1&shell=official";
            container.appendChild(iframe);
            pluginFrames[frameToken] = {
              plugin: name,
              mode: "registry",
              slot: "",
              id: "",
              iframe: iframe,
              window: null,
              ready: false,
            };
          });
        })
        .catch(function (error) {
          window.__nextPluginErrors = (window.__nextPluginErrors || []).concat([
            "plugin host: " + String((error && error.message) || error),
          ]);
        });
    }

    mountOfficialPanels();
    // First-run setup lives beside the official shell (like the panels and
    // their toolbar) and is driven by GET /v1/setup: it appears only while the
    // running server is unconfigured.
    mountOnboarding();
    mountAccessUi();
    // The official InputBar swaps its primary button to Stop only while the
    // draft is empty (and shows its own Stop while a submission is still in
    // flight). A running turn with a non-empty draft therefore needs its own
    // Stop control beside the composer: same square glyph, localized label,
    // keyboard reachable, and the same cancellation endpoint.
    function composerStopLabel() {
      try {
        if (officialLocaleFace && typeof officialLocaleFace.bind === "function") {
          var translate = officialLocaleFace.bind("conversation");
          var translated = translate("input.stop");
          if (typeof translated === "string" && translated !== "input.stop") return translated;
        }
      } catch (ignored) {}
      return currentUiLanguage() === "ru" ? "Остановить генерацию" : "Stop generating";
    }
    function readComposerStop(id) {
      try {
        if (!id) return { visible: false };
        var binding = environment.sessions.binding(id);
        if (!binding) return { visible: false };
        var session = binding.session.getSnapshot();
        var conversation = ctx.get("conversation");
        var shell = conversation && conversation.input ? conversation.input.for(binding.ctx) : null;
        var input = shell ? shell.snapshot : null;
        var draft = input && typeof input.draft === "string" ? input.draft : "";
        var attachmentIds = input && Array.isArray(input.attachmentIds) ? input.attachmentIds : [];
        var sending = !!input && input.phase === "sending";
        var running = session && session.running === true;
        return {
          sessionId: id,
          running: running,
          draft: draft,
          attachments: attachmentIds.length,
          sending: sending,
          // While a submission is in flight the vendored InputBar renders its
          // own interruptible Stop. Only show the trailing Stop when a
          // non-empty draft/attachment needs it and that Stop is not present.
          visible: running &&
            !sending &&
            (draft.trim() !== "" || attachmentIds.length > 0),
        };
      } catch (error) {
        return { visible: false };
      }
    }
    function ComposerStopButton(props) {
      React.useSyncExternalStore(subscribeUiLanguage, uiLanguageRevision);
      var mainId = React.useSyncExternalStore(
        environment.main.subscribe,
        environment.main.getSnapshot,
      );
      var sessionId = (props && props.sessionId) || mainId;
      var statePair = React.useState({ visible: false });
      var stopState = statePair[0];
      var setStopState = statePair[1];
      React.useEffect(function () {
        var previousKey = "";
        function refresh() {
          var next = readComposerStop(sessionId);
          var key = [
            next.visible ? "1" : "0",
            next.running ? "1" : "0",
            next.draft || "",
            String(next.attachments || 0),
            next.sending ? "1" : "0",
            next.sessionId || "",
          ].join("\u0000");
          if (key === previousKey) return;
          previousKey = key;
          setStopState(next);
        }
        refresh();
        var timer = setInterval(refresh, 100);
        return function () { clearInterval(timer); };
      }, [sessionId]);
      if (!stopState.visible) return null;
      var label = composerStopLabel();
      return h(
        "button",
        {
          type: "button",
          "data-dshr-composer-stop": "true",
          "aria-label": label,
          title: label,
          onMouseDown: function (event) { event.preventDefault(); },
          onClick: function () {
            try {
              var binding = environment.sessions.binding(stopState.sessionId);
              if (binding && binding.session && typeof binding.session.cancel === "function") {
                binding.session.cancel().catch(function () {});
              }
            } catch (error) {
              if (window.console) console.error("[dshr stop]", error);
            }
          },
          style: {
            display: "inline-flex",
            alignItems: "center",
            justifyContent: "center",
            width: "30px",
            height: "30px",
            padding: "0",
            borderRadius: "8px",
            border: "0",
            background: "var(--dsw-alias-button-primary-fill, #4c8dff)",
            color: "var(--dsw-alias-label-primary-inverted, #fff)",
            cursor: "pointer",
          },
        },
        h(
          "svg",
          { viewBox: "0 0 16 16", width: "16", height: "16", "aria-hidden": "true" },
          h("rect", { x: "3", y: "3", width: "10", height: "10", rx: "3", fill: "currentColor" }),
        ),
      );
    }
    ctx.plugin(loaded["@deepseek-ai/dsh-client-ui-renderer"]);
    try {
      ctx.plugin(loaded["@deepseek-ai/dsh-client-ui-settings-general"]);
    } catch (error) {
      window.__nextSettingsShellError = String((error && error.stack) || error);
      if (window.console) console.error("[dshr] ui-settings-general did not mount:", error);
    }
    // Open the official modal (or one of its sections) from the Dark Harness
    // toolbar and hash routes: click the sidebar-owned trigger, then the
    // section cell in ledger order (labels are localized by the shell).
    function openSettingsSection(sectionId) {
      var trigger = document.querySelector(
        '[data-slot="sidebar.settings"] button[aria-haspopup="dialog"]',
      );
      if (!trigger) return false;
      if (trigger.getAttribute("aria-expanded") !== "true") trigger.click();
      if (!sectionId) return true;
      setTimeout(function () {
        var modal = document.querySelector('[data-shortcut-modal="settings"]');
        if (!modal) return;
        var buttons = Array.prototype.slice.call(modal.querySelectorAll("nav button"));
        if (!buttons.length) return;
        var slots = null;
        try { slots = ctx.get("slots"); } catch (ignored) {}
        if (!slots || typeof slots.entries !== "function") return;
        var entries = (slots.entries("settings.section") || []).slice().sort(function (a, b) {
          return ((a.options && a.options.order) || 0) - ((b.options && b.options.order) || 0);
        });
        for (var i = 0; i < entries.length; i += 1) {
          if (entries[i].options && entries[i].options.id === sectionId && buttons[i]) {
            buttons[i].click();
            return;
          }
        }
      }, 60);
      return true;
    }
    window.__dshrOpenSettings = openSettingsSection;
    // Dark Harness Settings pages and remaining General rows, contributed
    // through the same official slot ledger as the vendored feature rows.
    try {
      if (typeof window.__DSHR_SETTINGS_PANELS__ === "function") {
        window.__dshrSettingsPanels = window.__DSHR_SETTINGS_PANELS__({
          h: h,
          React: React,
          token: token,
          uiLanguage: currentUiLanguage,
          setLanguage: setUiLanguage,
          isDesktop: function () {
            try {
              if (/[?&]desktop=1(?:&|$)/.test(String(location.search || ""))) return true;
              if (window.__TAURI_INTERNALS__ || window.__TAURI__) return true;
            } catch (ignored) {}
            return false;
          },
          registerLocale: function (ns, dictionaries) {
            return (officialLocaleFace && officialLocaleFace.register(ns, dictionaries)) || function () {};
          },
          hostSettings: {
            state: function () { return hostSettingsState; },
            subscribe: function (listener) {
              hostSettingsListeners.add(listener);
              return function () { hostSettingsListeners.delete(listener); };
            },
            load: hostSettingsLoad,
            accept: hostSettingsAcceptView,
          },
          openSection: function (sectionId) {
            setTimeout(function () { openSettingsSection(sectionId); }, 20);
          },
        });
        window.__dshrSettingsPanels.install(ctx);
      }
    } catch (error) {
      window.__nextSettingsPanelsError = String((error && error.stack) || error);
      if (window.console) console.error("[dshr] settings panels did not install:", error);
    }
    ctx.inject(["slots"], function (scope) {
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-theme"]);
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-shortcuts"]);
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-responsive"]);
      scope.slots.provideRoot({
        hooks: { sessionStatus: environment.statusTable },
        keyedHooks: { remoteAccess: function () { return nextObservable(true); } },
      });
      scope.slots.installLocale(locale.face);
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-session"]);
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-layout"]);
      if (fileSidebar) fileSidebar.attachLayout(ctx.get("layout"));
      scope.slots.inject("rightbar", function () {
        return scope.slots.register(
          { name: "rightbar", id: "dshr-right-sidebar" },
          fileSidebar.RightSidebar,
        );
      });
      scope.plugin(loaded["@deepseek-ai/dsh-client-ui-context-menu"]);
      scope.slots.inject("shell.overlay", function () {
        return scope.slots.register(
          { name: "shell.overlay", id: "dshr-interaction-card" },
          InteractionCard,
        );
      });
      scope.inject(["uiSession"], function (inner) {
        try {
          inner.provide("uiSession.sessionStatus", environment.statusTable);
          inner.uiSession.provide({
            hooks: ["sessionStatus"],
            props: [],
            resolve: function () {
              return { hooks: { sessionStatus: environment.statusTable } };
            },
          });
          inner.plugin(loaded["@deepseek-ai/dsh-client-ui-workspace"], {
            recentViewLimit: nextObservable(10),
          });
          inner.plugin(loaded["@deepseek-ai/dsh-client-ui-sidebar"]);
          loaded["@deepseek-ai/dsh-client-ui-conversation"].apply(inner, {
            busyEnter: "queue",
            maxConcurrentFileUploads: nextObservable(2),
          });
          inner.slots.inject("conversation.input.permission", function () {
            return inner.slots.register(
              { name: "conversation.input.permission", id: "dshr-access-controls" },
              AccessControls,
            );
          });
          inner.slots.inject("conversation.input.right", function () {
            return inner.slots.register(
              { name: "conversation.input.right", id: "dshr-composer-stop" },
              ComposerStopButton,
            );
          });
          try {
            inner.slots.inject("conversation.session.header.corner", function () {
              return inner.slots.register(
                { name: "conversation.session.header.corner", id: "dshr-rightbar-expand" },
                fileSidebar.ExpandButton,
              );
            });
          } catch (error) {
            window.__nextSidebarExpanderError = String(error && error.message || error);
          }
          inner.slots.inject("conversation.chat.user.images", function () {
            return inner.slots.register(
              { name: "conversation.chat.user.images", id: "dshr-user-images" },
              UserImages,
            );
          });
          inner.slots.inject("conversation.chat.message.images", function () {
            return inner.slots.register(
              { name: "conversation.chat.message.images", id: "dshr-message-images" },
              UserImages,
            );
          });
          [
            "sidebar.workspaces.directoryFlow",
            "workspace.picker.directoryFlow",
            "conversation.hero.workspace.directoryFlow",
          ].forEach(function (slotName) {
            inner.slots.inject(slotName, function () {
              return inner.slots.register(
                { name: slotName, id: "dshr-directory-flow" },
                DirectoryFlowCard,
              );
            });
          });
          environment.setConversation(inner.get("conversation"));
          host.dataset.shellConversation = "applied";
        } catch (error) {
          window.__nextShellErrorStack = String(error && error.stack || error);
          host.dataset.shellError = String(error && error.message || error).split("\n")[0];
        }
        var chatFiber = null;
        try {
          chatFiber = inner.plugin(loaded["@deepseek-ai/dsh-client-ui-chat"]);
          window.__nextShellChatFiber = chatFiber;
        } catch (error) {
          window.__nextShellPluginsError = String(error && error.stack || error);
        }
        var toolFiber = null;
        try {
          // ui-chat defines the keyed `tool-call` node; ui-tool is its official
          // renderer (one-line summaries, status, expandable details per tool).
          toolFiber = inner.plugin(loaded["@deepseek-ai/dsh-client-ui-tool"]);
          window.__nextShellToolFiber = toolFiber;
        } catch (error) {
          window.__nextShellToolError = String(error && error.stack || error);
        }
        startOfficialPluginHost(inner);
        var attempts = 0;
        var timer = setInterval(function () {
          attempts += 1;
          if (ctx.get("uiConversation") && ctx.uiRenderer && typeof ctx.uiRenderer.mount === "function") {
            clearInterval(timer);
            try {
              ctx.uiRenderer.mount(host);
              host.dataset.nextShell = "ready";
            } catch (error) {
              host.dataset.nextShell = "failed";
              host.dataset.shellError = String(error && error.message || error).split("\n")[0];
            }
          } else if (attempts >= 150) {
            clearInterval(timer);
            host.dataset.nextShell = "failed";
            host.dataset.shellEnd = JSON.stringify({
              uiConversation: !!ctx.get("uiConversation"),
              error: host.dataset.shellError || null,
              errors: (window.__nextErrors || []).slice(-4).join(" | ").slice(0, 800),
            });
          }
        }, 100);
      });
    });
  }

  /// Observable with a constant snapshot and no subscribers.
  function nextObservable(value) {
    return {
      getSnapshot: function () { return value; },
      subscribe: function () { return function () {}; },
    };
  }

  /// Drag-out adapter: prepare one image source and add a File to the drag.
  function createFileDragActions() {
    return {
      prepare: function (source, signal) {
        var unavailable = {
          release: function () {},
          start: function () { return false; },
        };
        if (!source) return Promise.resolve(unavailable);
        var pending;
        if (source.kind === "blob" && source.blob) {
          pending = Promise.resolve(source.blob);
        } else if (typeof source.url === "string" && source.url.indexOf("data:") === 0) {
          try {
            var comma = source.url.indexOf(",");
            var meta = source.url.slice(5, comma);
            var payload = source.url.slice(comma + 1);
            var binary = meta.indexOf(";base64") >= 0 ? atob(payload) : decodeURIComponent(payload);
            var bytes = new Uint8Array(binary.length);
            for (var index = 0; index < binary.length; index += 1) {
              bytes[index] = binary.charCodeAt(index);
            }
            pending = Promise.resolve(
              new Blob([bytes], { type: source.mediaType || "application/octet-stream" }),
            );
          } catch (error) {
            return Promise.resolve(unavailable);
          }
        } else if (source.url) {
          pending = fetch(source.url, { signal: signal }).then(function (response) {
            if (!response.ok) throw new Error("HTTP " + response.status);
            return response.blob();
          });
        } else {
          return Promise.resolve(unavailable);
        }
        return pending
          .then(function (blob) {
            var name = source.name || "image";
            var mediaType = source.mediaType || blob.type || "application/octet-stream";
            return {
              release: function () {},
              start: function (dataTransfer) {
                try {
                  dataTransfer.items.add(new File([blob], name, { type: mediaType }));
                  return true;
                } catch (error) {
                  return false;
                }
              },
            };
          })
          .catch(function () { return unavailable; });
      },
    };
  }

  /// Settable observable for the shell's live session and transcript feeds.
  function nextLive(value) {
    var current = value;
    var listeners = new Set();
    return {
      getSnapshot: function () { return current; },
      subscribe: function (listener) {
        listeners.add(listener);
        return function () { listeners.delete(listener); };
      },
      set: function (next) {
        current = next;
        listeners.forEach(function (listener) { listener(); });
      },
    };
  }

  /// Reference platform ids used by shortcut defaults in the official packages.
  function detectPlatform() {
    var value = String((navigator && navigator.platform) || "").toLowerCase();
    if (value.indexOf("mac") >= 0) return "macos";
    if (value.indexOf("win") >= 0) return "windows";
    return "linux";
  }

  /// Locale face for the official packages: they register dictionaries and
  /// bind namespaced translators, exactly like the reference locale service.
  /// The active language follows `ui.language` (en/ru, English fallback);
  /// `revision` changes on registration and on a live language switch so the
  /// official React components re-render through their locale subscriptions.
  function createLocaleFace() {
    var tables = {};
    var listeners = new Set();
    var revision = 0;
    function notify() {
      revision += 1;
      listeners.forEach(function (listener) {
        try {
          listener();
        } catch (ignored) {}
      });
    }
    function register(namespace, dictionaries) {
      var table = tables[namespace] || (tables[namespace] = {});
      var buckets = 0;
      ["zh", "en", "ja", "es", "fr", "de", "ru", "pt"].forEach(function (language) {
        var source = dictionaries && dictionaries[language];
        if (
          language === "en" &&
          (!source || typeof source !== "object") &&
          dictionaries &&
          typeof dictionaries["en-US"] === "object"
        ) {
          source = dictionaries["en-US"];
        }
        if (source && typeof source === "object") {
          buckets += 1;
          var bucket = table[language] || (table[language] = {});
          Object.assign(bucket, source);
        }
      });
      if (buckets === 0 && dictionaries && typeof dictionaries === "object") {
        var english = table.en || (table.en = {});
        Object.assign(english, dictionaries);
      }
      notify();
      return function () {};
    }
    function lookup(table, key, language) {
      if (!table) return undefined;
      var bucket = table[language];
      if (bucket && typeof bucket[key] === "string") return bucket[key];
      var fallback = table.en;
      if (fallback && typeof fallback[key] === "string") return fallback[key];
      // Tolerate a legacy flat table stored directly on the namespace.
      if (typeof table[key] === "string") return table[key];
      return undefined;
    }
    function translate(namespace, key, params) {
      var language = currentUiLanguage();
      var template = lookup(tables[namespace], key, language);
      if (typeof template !== "string") template = lookup(tables.common, key, language);
      if (typeof template !== "string") return key;
      if (params && typeof params === "object") {
        template = template.replace(/\{(\w+)\}/g, function (match, name) {
          return Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match;
        });
      }
      return template;
    }
    function bind(namespace) {
      return function (key, params) { return translate(namespace, key, params); };
    }
    function resolveText(value) {
      if (typeof value === "string") return value;
      if (value && typeof value === "object") {
        var language = currentUiLanguage();
        if (typeof value[language] === "string") return value[language];
        if (typeof value.en === "string") return value.en;
        if (typeof value.text === "string") return value.text;
      }
      return value == null ? "" : String(value);
    }
    subscribeUiLanguage(notify);
    var face = {
      getSnapshot: function () {
        var language = currentUiLanguage();
        return { active: language, locale: language, revision: revision };
      },
      subscribe: function (listener) {
        listeners.add(listener);
        return function () { listeners.delete(listener); };
      },
      bind: bind,
      register: register,
      resolveText: resolveText,
    };
    return { face: face, translate: translate };
  }

  /// Composer uploads travel as base64 receipts until the turn is submitted.
  var nextUploadReceipts = {};

  function readUpload(file, mediaType, name, onProgress) {
    return new Promise(function (resolve) {
      var reader = new FileReader();
      reader.onload = function () {
        var result = String(reader.result || "");
        var comma = result.indexOf(",");
        var data = comma >= 0 ? result.slice(comma + 1) : "";
        var receiptId = "upload-" + Date.now() + "-" + Math.random().toString(16).slice(2);
        nextUploadReceipts[receiptId] = {
          name: name || file.name || "attachment",
          media_type: mediaType || file.type || "application/octet-stream",
          data: data,
        };
        if (onProgress) onProgress({ loaded: file.size, total: file.size });
        resolve({ ok: true, value: { receiptId: receiptId, file: file } });
      };
      reader.onerror = function () {
        resolve({
          ok: false,
          error: { code: "UPLOAD_FAILED", message: String(reader.error || "read failed") },
        });
      };
      reader.readAsDataURL(file);
    });
  }

  /// One in-memory DSH-shaped session: the snapshot, projections, live feed and
  /// the binding table the official conversation/chat packages render.
  function createSessionEnvironment(options) {
    var snapshots = {};
    var controllers = {};
    var sessionListeners = {};
    var bindings = {};
    var transcripts = {};
    var transcriptRevisions = {};
    var eventSources = {};
    var sessionsById = {};
    var ids = [];
    var projectionsBySession = {};
    // Official `useProjection` hooks resolve `binding.session.projections.faceOf(key)`.
    // These faces are independent from the list snapshot (`values`) because
    // setSessions replaces that snapshot wholesale.
    var projectionFaces = {};
    var listListeners = new Set();
    var statusListeners = new Set();
    var mainListeners = new Set();
    var retainCache = {};
    var mainId = null;
    var onSelect = null;
    var streamStarter = null;
    var afterSessionsChanged = null;
    var statusMap = new Map();
    var listValue = { byId: sessionsById, ids: ids, projectionsBySession: projectionsBySession, phase: "ready" };
    var conversation = null;
    var ctx = null;
    // Session-scoped Cordis contexts for the official input-trigger and
    // command UI packages: `sessions.scope(id)` resolves the same context
    // `sessionOf(ctx)` maps back to its session controller.
    var sessionScopes = {};
    var scopeIds = new WeakMap();
    function sessionScopeFor(id) {
      if (sessionScopes[id]) return sessionScopes[id];
      if (!ctx || typeof ctx.extend !== "function") return undefined;
      var actx = ctx.extend();
      scopeIds.set(actx, id);
      sessionScopes[id] = actx;
      return actx;
    }
    var listSource = {
      getSnapshot: function () { return listValue; },
      subscribe: function (listener) {
        listListeners.add(listener);
        return function () { listListeners.delete(listener); };
      },
    };
    var statusSource = {
      getSnapshot: function () { return statusMap; },
      subscribe: function (listener) {
        statusListeners.add(listener);
        return function () { statusListeners.delete(listener); };
      },
    };
    var mainSource = {
      getSnapshot: function () { return mainId; },
      subscribe: function (listener) {
        mainListeners.add(listener);
        return function () { mainListeners.delete(listener); };
      },
    };
    function notify(listeners) {
      listeners.forEach(function (listener) { listener(); });
    }
    function mainRetained(id) {
      return mainId !== null && mainId === id;
    }
    function setMain(id) {
      if (mainId === id) return;
      mainId = id;
      Object.keys(sessionsById).forEach(function (sessionId) {
        sessionsById[sessionId].retainedBy = { mainView: mainId === sessionId ? 1 : 0 };
      });
      retainCache = {};
      listValue = {
        byId: sessionsById,
        ids: ids,
        projectionsBySession: projectionsBySession,
        phase: "ready",
      };
      notify(listListeners);
      notify(mainListeners);
      if (id !== null && statusMap.has(id)) {
        var nextStatus = new Map(statusMap);
        var current = nextStatus.get(id);
        if (current.completionUnread === true || current.completionFailed === true) {
          nextStatus.set(id, Object.assign({}, current, {
            completionUnread: false,
            completionFailed: false,
          }));
          statusMap = nextStatus;
          notify(statusListeners);
        }
      }
      if (onSelect !== null && id !== null) onSelect(id);
    }
    function retainInfoFor(id) {
      if (retainCache[id]) return retainCache[id];
      retainCache[id] = {
        getSnapshot: function () {
          var retained = mainRetained(id) ? 1 : 0;
          return {
            retainedBy: { mainView: retained },
            retainedFacets: { conversation: retained, mainView: retained },
          };
        },
        subscribe: function (listener) {
          mainListeners.add(listener);
          return function () { mainListeners.delete(listener); };
        },
      };
      return retainCache[id];
    }
    function retainSession(id) {
      setMain(id);
      var released = false;
      return {
        sessionId: id,
        release: function () {
          released = true;
        },
        released: function () { return released; },
      };
    }
    function projectionObservable(initial) {
      var value = initial;
      var listeners = new Set();
      return {
        getSnapshot: function () { return value; },
        subscribe: function (listener) {
          listeners.add(listener);
          return function () { listeners.delete(listener); };
        },
        set: function (next) {
          if (Object.is(next, value)) return;
          value = next;
          listeners.forEach(function (listener) { listener(); });
        },
      };
    }
    function projectionFace(id, key) {
      var faces = projectionFaces[id] || (projectionFaces[id] = {});
      if (!faces[key]) faces[key] = projectionObservable(undefined);
      return faces[key];
    }
    function setProjectionValues(id, values) {
      var faces = projectionFaces[id] || (projectionFaces[id] = {});
      Object.keys(values || {}).forEach(function (key) {
        var face = faces[key] || (faces[key] = projectionObservable(undefined));
        face.set(values[key]);
      });
    }
    function runningFor(id) {
      var status = statusMap.get(id);
      if (status && typeof status.running === "boolean") return status.running;
      var meta = sessionsById[id] || {};
      return meta.status === "running";
    }
    function sessionListenersFor(id) {
      if (!sessionListeners[id]) sessionListeners[id] = new Set();
      return sessionListeners[id];
    }
    function notifySession(id) {
      var listeners = sessionListeners[id];
      if (!listeners) return;
      Array.from(listeners).forEach(function (listener) {
        try {
          listener();
        } catch (error) {
          if (window.console) console.error("[dshr session]", error);
        }
      });
    }
    /// Publish the live `running` flag to the Session controller snapshot the
    /// official InputBar reads (`useSession(s => s.running)`). Without this a
    /// running turn never turns the primary button into Stop.
    function updateSnapshotRunning(id) {
      var snapshot = snapshots[id];
      if (!snapshot) return;
      var running = runningFor(id);
      if (snapshot.running === running) return;
      snapshots[id] = Object.assign({}, snapshot, {
        running: running,
        status: running ? "running" : "idle",
      });
      notifySession(id);
    }
    function snapshotFor(id) {
      if (snapshots[id]) return snapshots[id];
      var meta = sessionsById[id] || {};
      var running = runningFor(id);
      snapshots[id] = {
        sessionId: id,
        title: meta.title || "",
        model: meta.model || "",
        status: running ? "running" : (meta.status || "idle"),
        blank: false,
        turns: [],
        running: running,
        removed: false,
        openState: "open",
        subagent: null,
        pendingSubmissions: [],
        cwd: meta.cwd || "",
      };
      return snapshots[id];
    }
    function cancelSession(id) {
      return fetch("/v1/sessions/" + encodeURIComponent(id) + "/cancel", {
        method: "POST",
        headers: { Authorization: "Bearer " + token },
      })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (data) {
          var cancelled = data && data.cancelled === true;
          if (cancelled) setRunning(id, false);
          return { ok: true, cancelled: cancelled };
        })
        .catch(function (error) {
          return {
            ok: false,
            error: { code: "CANCEL_FAILED", message: String(error) },
          };
        });
    }
    function createSession(request) {
      var path = request && request.workspaceId;
      if (!path) return Promise.reject(new Error("workspace is required"));
      return fetch("/v1/sessions", {
        method: "POST",
        headers: {
          Authorization: "Bearer " + token,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ cwd: path }),
      })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (created) {
          var id = created && created.session && created.session.id;
          if (!id) throw new Error("session create returned no id");
          return fetch("/v1/sessions", {
            headers: { Authorization: "Bearer " + token },
          })
            .then(function (response) {
              if (!response.ok) throw new Error("HTTP " + response.status);
              return response.json();
            })
            .then(function (data) {
              var list = (data && data.sessions) || [];
              setSessions(list);
              if (afterSessionsChanged !== null) afterSessionsChanged(list);
              return id;
            });
        });
    }
    function controllerFor(id) {
      if (controllers[id]) return controllers[id];
      controllers[id] = {
        sessionId: id,
        getSnapshot: function () { return snapshotFor(id); },
        subscribe: function (listener) {
          var listeners = sessionListenersFor(id);
          listeners.add(listener);
          return function () { listeners.delete(listener); };
        },
        projections: {
          faceOf: function (key) { return projectionFace(id, key); },
        },
        readAttachment: function (attachment) {
          var stored = attachment ? nextImageData[attachment.attachmentId] : undefined;
          if (!stored) {
            return Promise.resolve({
              ok: false,
              error: { code: "NOT_FOUND", message: "no attachment" },
            });
          }
          try {
            var binary = atob(stored.data);
            var bytes = new Uint8Array(binary.length);
            for (var index = 0; index < binary.length; index += 1) {
              bytes[index] = binary.charCodeAt(index);
            }
            return Promise.resolve({
              ok: true,
              value: {
                attachment: { mediaType: stored.mediaType },
                data: bytes,
              },
            });
          } catch (error) {
            return Promise.resolve({
              ok: false,
              error: { code: "DECODE_FAILED", message: String(error) },
            });
          }
        },
        loadOlder: function () { return Promise.resolve(); },
        consumeOlder: function () { return Promise.resolve(); },
        loadThrough: function () { return Promise.resolve(); },
        prompt: function (content) {
          var texts = [];
          var attachments = [];
          (Array.isArray(content) ? content : []).forEach(function (block) {
            if (!block) return;
            if (block.type === "text") {
              texts.push(String(block.text || ""));
              return;
            }
            if (block.type === "file" && block.receiptId) {
              var receipt = nextUploadReceipts[block.receiptId];
              if (receipt) {
                attachments.push({
                  name: receipt.name,
                  media_type: receipt.media_type,
                  data: receipt.data,
                });
              }
              return;
            }
            if (block.type === "image") {
              var mediaType = block.mediaType || block.media_type;
              var data = block.data || (block.value && block.value.data);
              if (mediaType && data) {
                attachments.push({
                  name: (block.value && block.value.name) || "image",
                  media_type: mediaType,
                  data: data,
                });
              }
            }
          });
          var text = texts.join("\n");
          if (text.trim() === "" && attachments.length === 0) {
            return Promise.resolve({ ok: true });
          }
          var stopStream = streamStarter === null ? null : streamStarter(id, text);
          setRunning(id, true);
          return fetch("/v1/sessions/" + encodeURIComponent(id) + "/turns", {
            method: "POST",
            headers: {
              Authorization: "Bearer " + token,
              "Content-Type": "application/json",
            },
            body: JSON.stringify({ prompt: text, attachments: attachments }),
          })
            .then(function (response) {
              if (!response.ok) throw new Error("HTTP " + response.status);
              return response.json();
            })
            .then(function () {
              if (onSelect === null) return { ok: true };
              onSelect(id);
              var attempts = 0;
              var timer = setInterval(function () {
                attempts += 1;
                onSelect(id);
                if (attempts >= 15) clearInterval(timer);
              }, 1000);
              return { ok: true };
            })
            .catch(function (error) {
              if (stopStream !== null) stopStream();
              setRunning(id, false);
              return {
                ok: false,
                error: {
                  code: "SUBMIT_FAILED",
                  message: String(error && error.message || error),
                },
              };
            });
        },
        updateQueue: function () { return Promise.resolve({ ok: true }); },
        cancel: function () { return cancelSession(id); },
        beginSubmission: function (request) {
          var abandoned = false;
          return {
            requestId: "submission-" + Date.now() + "-" + Math.random().toString(16).slice(2),
            abandon: function () { abandoned = true; },
            accept: function () {
              if (!abandoned && request && typeof request.onAccept === "function") {
                request.onAccept();
              }
            },
            retire: function (reason) {
              if (request && typeof request.onRetire === "function") {
                request.onRetire({ reason: reason });
              }
            },
          };
        },
      };
      return controllers[id];
    }
    function bindingFor(id) {
      if (!sessionsById[id]) return undefined;
      if (!bindings[id]) {
        bindings[id] = {
          sessionId: id,
          session: controllerFor(id),
          eventSource: eventSourceFor(id),
          ctx: sessionScopeFor(id) || ctx,
        };
      }
      return bindings[id];
    }
    function eventSourceFor(id) {
      if (!eventSources[id]) {
        eventSources[id] = nextLive(
          transcripts[id] || {
            entries: [],
            hasMore: false,
            revision: 0,
            change: { kind: "replace" },
          },
        );
      }
      return eventSources[id];
    }
    function setTranscript(id, window) {
      var revision = (transcriptRevisions[id] || 0) + 1;
      transcriptRevisions[id] = revision;
      var next = {
        entries: window.entries || [],
        hasMore: window.hasMore === true,
        revision: revision,
        change: { kind: "replace" },
      };
      transcripts[id] = next;
      if (eventSources[id]) eventSources[id].set(next);
    }
    function publishWindow(id, entries, change) {
      var revision = (transcriptRevisions[id] || 0) + 1;
      transcriptRevisions[id] = revision;
      var next = {
        entries: entries.slice(),
        hasMore: false,
        revision: revision,
        change: change,
      };
      transcripts[id] = next;
      if (eventSources[id]) eventSources[id].set(next);
    }
    var liveTurns = {};
    // Remember the streamed text of a cancelled turn as a fallback for older
    // journals (or a detail fetched before the cancel commit is visible).
    // buildTranscriptWindow only re-injects it when the aborted turn has no
    // journal assistant message, so the persisted partial is not duplicated.
    var partialTurns = {};
    function retainPartial(id) {
      var state = liveTurns[id];
      if (!state) return;
      var text = typeof state.text === "string" ? state.text : "";
      if (text.trim() === "") return;
      partialTurns[id] = { turn: state.turn, text: text };
    }
    function partialFor(id) {
      return partialTurns[id] || null;
    }
    function liveEntry(state, type, data, surfaceOp) {
      var event = { type: type, seq: state.seq, time: Date.now(), data: data };
      state.seq += 1;
      if (surfaceOp) event.surfaceOp = surfaceOp;
      var entry = { event: event };
      state.entries.push(entry);
      return entry;
    }
    function beginLive(id, text) {
      if (!eventSources[id]) return;
      var base = (eventSources[id].getSnapshot().entries || []).slice();
      var seq = 0;
      var turn = 0;
      base.forEach(function (entry) {
        if (!entry || !entry.event) return;
        if (typeof entry.event.seq === "number" && entry.event.seq > seq) {
          seq = entry.event.seq;
        }
        if (entry.event.type === "turn/start" && entry.event.data) {
          turn = Math.max(turn, entry.event.data.turn || 0);
        }
      });
      var state = {
        entries: base,
        seq: seq + 1,
        turn: turn + 1,
        step: 1,
        assistantStarted: false,
        text: "",
      };
      liveEntry(state, "turn/start", { turn: state.turn });
      liveEntry(state, "step/start", { turn: state.turn, step: state.step });
      liveEntry(
        state,
        "user/message",
        {
          id: "live-user-" + Date.now(),
          role: "user",
          turn: state.turn,
          step: state.step,
          content: [{ type: "text", text: String(text || "") }],
          source: { kind: "user" },
        },
        "append",
      );
      liveTurns[id] = state;
      publishWindow(id, state.entries, { kind: "replace" });
    }
    function liveText(id, delta) {
      var state = liveTurns[id];
      if (!state || typeof delta !== "string" || delta === "") return;
      state.text = (state.text || "") + delta;
      var added = [];
      if (!state.assistantStarted) {
        added.push(
          liveEntry(state, "assistant/live-chunk", {
            turn: state.turn,
            step: state.step,
            chunk: { type: "block-start", index: 0, blockType: "text" },
          }),
        );
        state.assistantStarted = true;
      }
      added.push(
        liveEntry(state, "assistant/live-chunk", {
          turn: state.turn,
          step: state.step,
          chunk: { type: "text-delta", index: 0, text: delta },
        }),
      );
      publishWindow(id, state.entries, { kind: "replace" });
    }
    function liveToolStart(id, name, input) {
      var state = liveTurns[id];
      if (!state) return;
      var callId = "live-call-" + state.seq;
      state.lastCallId = callId;
      liveEntry(state, "tool/call", {
        turn: state.turn,
        step: state.step,
        callId: callId,
        name: String(name || ""),
        arguments: String(input || "{}"),
      });
      publishWindow(id, state.entries, { kind: "replace" });
    }
    function liveToolEnd(id, name, content, ok) {
      var state = liveTurns[id];
      if (!state) return;
      var callId = state.lastCallId || "live-call-" + state.seq;
      state.lastCallId = undefined;
      liveEntry(
        state,
        "tool/result",
        {
          turn: state.turn,
          step: state.step,
          message: {
            id: "live-result-" + state.seq,
            role: "tool",
            source: { callId: callId, name: String(name || "") },
            content: [{ type: "text", text: String(content || "") }],
            isError: ok === false,
          },
        },
        "append",
      );
      publishWindow(id, state.entries, { kind: "replace" });
    }
    // Official ui-chat consumes `llm/retry` + `llm/retry-started` transcript
    // events and renders `message.retry.*` with {retry}/{maximum}, countdown
    // and failure reason. The server's `retry` SSE event mirrors the official
    // data shape, translated here into the live transcript.
    function liveRetry(id, data) {
      var state = liveTurns[id];
      if (!state) return;
      liveEntry(state, "llm/retry", {
        turn: state.turn,
        step: state.step,
        retryId: String(data.retry_id || ""),
        retry: Number(data.retry || 0),
        mode: data.mode === "always" ? "always" : "normal",
        maxRetries: Number(data.max_retries || 0),
        delayMs: Number(data.delay_ms || 0),
        failure: {
          message: String(data.failure_message || ""),
          code: String(data.failure_code || ""),
        },
      });
      publishWindow(id, state.entries, { kind: "replace" });
    }
    function liveRetryStarted(id, data) {
      var state = liveTurns[id];
      if (!state) return;
      liveEntry(state, "llm/retry-started", {
        turn: state.turn,
        step: state.step,
        retryId: String(data.retry_id || ""),
        retry: Number(data.retry || 0),
      });
      publishWindow(id, state.entries, { kind: "replace" });
    }
    function endLive(id) {
      delete liveTurns[id];
    }
    function setSessions(list) {
      var nextById = {};
      var nextIds = [];
      var nextProjections = {};
      var nextStatus = new Map();
      (list || []).forEach(function (raw, index) {
        var id = raw && raw.id;
        if (!id) return;
        nextIds.push(id);
        nextById[id] = {
          id: id,
          title: raw.title || "",
          displayTitle: raw.title || "",
          origin: "user",
          model: raw.model || "",
          status: raw.running ? "running" : "idle",
          cwd: raw.cwd || "",
          blank: false,
          createdAt: raw.created_at ? Date.parse(raw.created_at) : Date.now(),
          updatedAt: raw.updated_at ? Date.parse(raw.updated_at) : Date.now(),
          retainedBy: { mainView: 0 },
        };
        nextProjections[id] = { values: raw.projectionValues || {} };
        nextStatus.set(id, {
          running: !!raw.running,
          pendingInteraction: raw.pending ? { kind: String(raw.pending) } : undefined,
          completionUnread: false,
          completionFailed: false,
          failed: raw.failed === true,
          turns: typeof raw.turns === "number" ? raw.turns : 0,
        });
      });
      if (mainId === null || !nextById[mainId]) {
        mainId = nextIds.length > 0 ? nextIds[0] : null;
      }
      Object.keys(nextById).forEach(function (sessionId) {
        nextById[sessionId].retainedBy = { mainView: mainId === sessionId ? 1 : 0 };
      });
      retainCache = {};
      sessionsById = nextById;
      ids = nextIds;
      projectionsBySession = nextProjections;
      snapshots = {};
      Object.keys(bindings).forEach(function (id) {
        if (nextById[id]) return;
        delete bindings[id];
        delete controllers[id];
        delete sessionListeners[id];
        delete transcripts[id];
        delete transcriptRevisions[id];
        delete eventSources[id];
        delete partialTurns[id];
      });
      listValue = {
        byId: sessionsById,
        ids: ids,
        projectionsBySession: projectionsBySession,
        phase: "ready",
      };
      statusMap = nextStatus;
      notify(listListeners);
      notify(statusListeners);
      notify(mainListeners);
      // setSessions replaces the snapshot cache; tell the existing Session
      // subscribers to read the rebuilt (`running`) snapshot.
      Object.keys(controllers).forEach(function (sessionId) {
        notifySession(sessionId);
      });
    }
    function setStatuses(list) {
      var next = new Map();
      (list || []).forEach(function (raw) {
        if (!raw || !raw.id) return;
        var previous = statusMap.get(raw.id);
        var turns = typeof raw.turns === "number" ? raw.turns : previous ? previous.turns : 0;
        var completedNewTurn =
          previous !== undefined &&
          typeof previous.turns === "number" &&
          turns > previous.turns &&
          raw.id !== mainId;
        next.set(raw.id, {
          running: !!raw.running,
          pendingInteraction: raw.pending ? { kind: String(raw.pending) } : undefined,
          completionUnread:
            raw.id === mainId
              ? false
              : (previous ? previous.completionUnread === true : false) || completedNewTurn,
          completionFailed:
            raw.id === mainId
              ? false
              : (previous ? previous.completionFailed === true : false) ||
                (completedNewTurn && raw.failed === true),
          failed: raw.failed === true,
          turns: turns,
        });
      });
      statusMap = next;
      next.forEach(function (_status, sessionId) {
        updateSnapshotRunning(sessionId);
      });
      notify(statusListeners);
    }
    function setPending(id, kind) {
      var next = new Map(statusMap);
      var previous = next.get(id) || {
        running: false,
        completionUnread: false,
        completionFailed: false,
        turns: 0,
      };
      next.set(id, Object.assign({}, previous, {
        pendingInteraction: kind ? { kind: String(kind) } : undefined,
      }));
      statusMap = next;
      notify(statusListeners);
    }
    function clearPending(id) {
      var current = statusMap.get(id);
      if (!current || current.pendingInteraction === undefined) return;
      setPending(id, null);
    }
    /// Optimistic local running transition for a turn this shell submitted or
    /// cancelled; the 5 s list poll and SSE terminal events reconcile it.
    function setRunning(id, running) {
      if (!sessionsById[id]) return;
      var previous = statusMap.get(id) || {
        running: false,
        completionUnread: false,
        completionFailed: false,
        turns: 0,
      };
      if (previous.running === !!running) {
        updateSnapshotRunning(id);
        return;
      }
      var next = new Map(statusMap);
      next.set(id, Object.assign({}, previous, { running: !!running }));
      statusMap = next;
      updateSnapshotRunning(id);
      notify(statusListeners);
    }
    if (options && options.id) {
      setSessions([{ id: options.id, title: options.title, model: options.model }]);
    }
    var sessions = {
      list: listSource,
      retainInfo: retainInfoFor,
      retain: retainSession,
      binding: bindingFor,
      create: createSession,
      refreshProjections: function () { return Promise.resolve(); },
      sessionOf: function (actx) {
        var id = scopeIds.get(actx);
        if (id === undefined) id = mainId === null ? undefined : mainId;
        if (id === undefined || !sessionsById[id]) return undefined;
        return controllerFor(id);
      },
      scopeOf: function (actx) {
        var id = scopeIds.get(actx);
        if (id !== undefined) return id;
        return mainId === null ? undefined : mainId;
      },
      subagentAddress: function () { return undefined; },
      using: function (sessionId, options, callback) {
        var binding = bindingFor(sessionId);
        if (!binding) return Promise.reject(new Error('unknown session "' + sessionId + '"'));
        try {
          return Promise.resolve(callback({
            binding: binding,
            sessionId: sessionId,
            release: function () {},
          }));
        } catch (error) {
          return Promise.reject(error);
        }
      },
      scope: function (sessionId) { return sessionScopeFor(sessionId); },
    };
    return {
      sessions: sessions,
      main: mainSource,
      statusTable: statusSource,
      setSessions: setSessions,
      setStatuses: setStatuses,
      setPending: setPending,
      clearPending: clearPending,
      setRunning: setRunning,
      setTranscript: setTranscript,
      setProjectionValues: setProjectionValues,
      beginLive: beginLive,
      liveText: liveText,
      liveToolStart: liveToolStart,
      liveToolEnd: liveToolEnd,
      liveRetry: liveRetry,
      liveRetryStarted: liveRetryStarted,
      endLive: endLive,
      retainPartial: retainPartial,
      partialFor: partialFor,
      isLive: function (id) { return !!liveTurns[id]; },
      liveTurn: function (id) { return liveTurns[id] ? liveTurns[id].turn : 0; },
      isRunning: function (id) { return runningFor(id); },
      onSelect: function (callback) {
        onSelect = typeof callback === "function" ? callback : null;
      },
      setStreamStarter: function (callback) {
        streamStarter = typeof callback === "function" ? callback : null;
      },
      setSessionsChanged: function (callback) {
        afterSessionsChanged = typeof callback === "function" ? callback : null;
      },
      attach: function (value) {
        ctx = value;
        Object.keys(sessionScopes).forEach(function (id) { delete sessionScopes[id]; });
        Object.keys(bindings).forEach(function (id) {
          bindings[id].ctx = sessionScopeFor(id) || value;
        });
      },
      setConversation: function (service) {
        conversation = service || null;
      },
    };
  }

  /// Map one dshr content block onto the DSH model-surface vocabulary.
  var nextImageData = {};
  var nextImageSeq = 0;
  function dshContentBlock(block) {
    if (!block || typeof block !== "object") return null;
    if (block.type === "text") return { type: "text", text: String(block.text || "") };
    if (block.type === "thinking") return { type: "reasoning", text: String(block.text || "") };
    if (block.type === "image" && block.data) {
      var attachmentId = "image-" + (nextImageSeq += 1);
      nextImageData[attachmentId] = {
        mediaType: block.media_type || "image/png",
        data: String(block.data),
      };
      return {
        type: "image",
        attachment: {
          attachmentId: attachmentId,
          mediaType: block.media_type || "image/png",
        },
      };
    }
    if (block.type === "tool_use") {
      return {
        type: "tool-call",
        id: String(block.id || ""),
        name: String(block.name || ""),
        arguments: JSON.stringify(block.input || {}),
      };
    }
    return null;
  }

  function toolResultText(block) {
    if (typeof block.content === "string") return block.content;
    try {
      return JSON.stringify(block.content);
    } catch (ignored) {
      return String(block.content);
    }
  }

  /// Project the dshr message history into the DSH event log the official
  /// conversation assembler consumes. Text/reasoning/tool calls and results are
  /// covered; images and request/system events are not part of this probe yet.
  function buildTranscriptWindow(payload, partial) {
    var session = (payload && payload.session) || {};
    var messages = (payload && payload.messages) || [];
    var events = [];
    var seq = 0;
    var time = Date.now();
    var turn = 0;
    var step = 0;
    var openTurn = false;
    var openStep = false;
    var stepHasAssistant = false;
    var stepHasToolResults = false;
    var systemPushed = false;
    function push(type, data, surfaceOp) {
      seq += 1;
      time += 1;
      var event = { type: type, seq: seq, time: time, data: data };
      if (surfaceOp) event.surfaceOp = surfaceOp;
      events.push({ event: event });
    }
    function pushRequestContext() {
      if (!session.provider && !session.model) return;
      push("request/context", {
        provider: session.provider || "",
        model: session.model || "",
      });
    }
    function closeStep() {
      if (!openStep) return;
      push("step/end", { turn: turn, step: step });
      openStep = false;
    }
    function closeTurn() {
      closeStep();
      if (!openTurn) return;
      push("turn/end", { turn: turn, reason: { kind: "completed" } });
      openTurn = false;
    }
    messages.forEach(function (message, index) {
      var blocks = message && Array.isArray(message.content) ? message.content : [];
      var toolResults = blocks.filter(function (block) {
        return block && block.type === "tool_result";
      });
      var human = message && message.role === "user" && toolResults.length === 0;
      if (human) {
        closeTurn();
        turn += 1;
        step = 1;
        openTurn = true;
        openStep = true;
        stepHasAssistant = false;
        stepHasToolResults = false;
        push("turn/start", { turn: turn });
        push("step/start", { turn: turn, step: step });
        pushRequestContext();
        if (!systemPushed && typeof payload.system_prompt === "string" && payload.system_prompt !== "") {
          systemPushed = true;
          push("system/message", {
            turn: turn,
            step: step,
            message: {
              id: "system-0",
              role: "system",
              content: [{ type: "text", text: payload.system_prompt }],
              source: { kind: "system" },
            },
          });
        }
        var content = blocks.map(dshContentBlock).filter(Boolean);
        if (content.length === 0) content = [{ type: "text", text: "" }];
        push(
          "user/message",
          {
            id: "user-" + index,
            role: "user",
            turn: turn,
            step: step,
            content: content,
            source: { kind: "user" },
          },
          "append",
        );
        return;
      }
      if (toolResults.length > 0) {
        toolResults.forEach(function (block, resultIndex) {
          push(
            "tool/result",
            {
              turn: turn,
              step: step,
              message: {
                id: "tool-result-" + index + "-" + resultIndex,
                role: "tool",
                source: { callId: String(block.tool_use_id || "") },
                content: [{ type: "text", text: toolResultText(block) }],
                isError: block.is_error === true,
              },
            },
            "append",
          );
        });
        stepHasToolResults = true;
        return;
      }
      if (!message || message.role !== "assistant") return;
      if (stepHasAssistant && stepHasToolResults) {
        closeStep();
        step += 1;
        openStep = true;
        stepHasToolResults = false;
        push("step/start", { turn: turn, step: step });
        pushRequestContext();
      } else if (!openStep) {
        step += 1;
        openStep = true;
        push("step/start", { turn: turn, step: step });
        pushRequestContext();
      }
      stepHasAssistant = true;
      var assistantContent = [];
      var calls = [];
      blocks.forEach(function (block) {
        var mapped = dshContentBlock(block);
        if (mapped) assistantContent.push(mapped);
        if (block && block.type === "tool_use") calls.push(block);
      });
      push(
        "assistant/message",
        {
          turn: turn,
          step: step,
          message: {
            id: "assistant-" + index,
            role: "assistant",
            content: assistantContent,
            source: {
              kind: "model",
              provider: session.provider || "",
              model: session.model || "",
            },
          },
          stream: [],
        },
        "append",
      );
      calls.forEach(function (block, callIndex) {
        push("tool/call", {
          turn: turn,
          step: step,
          callId: String(block.id || "call-" + index + "-" + callIndex),
          name: String(block.name || ""),
          arguments: JSON.stringify(block.input || {}),
        });
      });
    });
    closeTurn();
    // The derived messages alone cannot say whether a turn completed, failed,
    // was cancelled or was interrupted by a process exit. `turn_results` is
    // the journal's authoritative terminal outcome per turn; map it onto the
    // official `turn/end` reason vocabulary so ui-chat renders its error /
    // cancelled / interrupted nodes (I3-04, I3-10).
    var turnResults = (payload && payload.turn_results) || [];
    if (turnResults.length > 0) {
      var turnEndEvents = events.filter(function (entry) {
        return entry && entry.event && entry.event.type === "turn/end";
      });
      // A compaction summary is prepended as a synthetic user message, which
      // can add one synthetic turn before the journal turns: align from the end.
      var offset = Math.max(0, turnEndEvents.length - turnResults.length);
      for (var ri = 0; ri < turnResults.length; ri += 1) {
        var target = turnEndEvents[offset + ri];
        if (!target) continue;
        var result = turnResults[ri] || {};
        if (result.reason === "completed") {
          target.event.data.reason = { kind: "completed" };
        } else if (result.reason === "aborted") {
          target.event.data.reason = { kind: "aborted", reason: { kind: "user" } };
        } else if (result.reason === "interrupted") {
          target.event.data.reason = { kind: "interrupted" };
        } else if (result.reason === "error") {
          var failure = result.error || {};
          target.event.data.reason = {
            kind: "error",
            error: {
              message: String(failure.message || "the model request failed"),
              code: failure.code === undefined ? "TURN_ERROR" : String(failure.code),
            },
          };
        }
      }
    }
    if (partial && typeof partial.text === "string" && partial.text.trim() !== "") {
      // Newer journals persist the streamed partial as a real
      // AssistantMessage before TurnEnd(Cancelled); that message was already
      // mapped above. Only synthesize a partial answer when the journal for
      // this aborted turn has no assistant message at all (older journals,
      // or a transcript fetched before the cancel commit became visible).
      var partialInJournal = events.some(function (entry) {
        var je = entry && entry.event;
        return (
          je &&
          je.type === "assistant/message" &&
          je.data &&
          je.data.turn === partial.turn
        );
      });
      var partialEnd = -1;
      var partialAborted = false;
      for (var pi = 0; pi < events.length; pi += 1) {
        var pe = events[pi] && events[pi].event;
        if (
          pe &&
          pe.type === "turn/end" &&
          pe.data &&
          pe.data.turn === partial.turn
        ) {
          partialEnd = pi;
          partialAborted =
            !!(pe.data.reason && pe.data.reason.kind === "aborted");
          break;
        }
      }
      if (partialEnd >= 0 && partialAborted && !partialInJournal) {
        events.splice(partialEnd, 0, {
          event: {
            type: "assistant/message",
            seq: 0,
            time: Date.now(),
            data: {
              turn: partial.turn,
              step: 1,
              message: {
                id: "assistant-partial-" + partial.turn,
                role: "assistant",
                content: [{ type: "text", text: partial.text }],
                source: {
                  kind: "model",
                  provider: session.provider || "",
                  model: session.model || "",
                },
              },
              stream: [],
            },
            surfaceOp: "append",
          },
        });
        for (var si = 0; si < events.length; si += 1) {
          if (events[si] && events[si].event) events[si].event.seq = si + 1;
        }
      }
    }
    return {
      entries: events,
      hasMore: false,
      revision: 1,
      change: { kind: "replace" },
    };
  }

  function officialLayout(host, sessions) {
    var cordis = modules["@deepseek-ai/cordis"];
    var vendor = window.__DSHR_VENDOR_UI__ || {};
    if (!cordis || typeof vendor.materialize !== "function") {
      host.textContent = "official layout: module system missing";
      return;
    }
    function materialize(id) {
      var value = vendor.materialize(id);
      modules[id] = value;
      modules[id + "/client"] = value;
      return value;
    }
    var slotsModule = materialize("@deepseek-ai/dsh-client-ui-slots");
    var rendererModule = materialize("@deepseek-ai/dsh-client-ui-renderer");
    var layoutModule = materialize("@deepseek-ai/dsh-client-ui-layout");
    var sessionModule = materialize("@deepseek-ai/dsh-client-ui-session");
    var sidebarModule = materialize("@deepseek-ai/dsh-client-ui-sidebar");
    var contextMenuModule = materialize("@deepseek-ai/dsh-client-ui-context-menu");
    var themeModule = materialize("@deepseek-ai/dsh-client-ui-theme");
    var shortcutsModule = materialize("@deepseek-ai/dsh-client-ui-shortcuts");
    var responsiveModule = materialize("@deepseek-ai/dsh-client-ui-responsive");
    if (!slotsModule || !rendererModule || !layoutModule || !sessionModule || !sidebarModule || !contextMenuModule || !themeModule || !shortcutsModule || !responsiveModule) {
      host.textContent = "official layout: module materialization failed";
      return;
    }
    if (typeof vendor.installStyles === "function") {
      ["@deepseek-ai/dsh-client-ui-renderer", "@deepseek-ai/dsh-client-ui-layout", "@deepseek-ai/dsh-client-ui-session", "@deepseek-ai/dsh-client-ui-sidebar", "@deepseek-ai/dsh-client-ui-context-menu", "@deepseek-ai/dsh-client-ui-theme", "@deepseek-ai/dsh-client-ui-shortcuts", "@deepseek-ai/dsh-client-ui-responsive"].forEach(function (id) {
        vendor.installStyles(vendor.definition(id));
      });
    }
    function observable(value) {
      return { getSnapshot: function () { return value; }, subscribe: function () { return function () {}; } };
    }
    var sessionsById = {};
    var sessionBindings = {};
    var mainId = null;
    (sessions || []).forEach(function (session, index) {
      if (!session || !session.id) return;
      sessionsById[session.id] = Object.assign({}, session, {
        retainedBy: { mainView: index === 0 ? 1 : 0 },
      });
      if (index === 0) mainId = session.id;
    });
    if (mainId === null) {
      sessionsById.demo = { id: "demo", title: "Demo session", model: "deepseek-flash", status: "idle", retainedBy: { mainView: 1 } };
      mainId = "demo";
    }
    var ctx = new cordis.Context();
    host.textContent = "layout: context";
    ctx.provide("sessions", {
      list: observable({ byId: sessionsById }),
      retainInfo: function (id) { return observable({ retainedBy: { mainView: id === mainId ? 1 : 0 } }); },
      binding: function (id) {
        if (!sessionsById[id]) return undefined;
        if (!sessionBindings[id]) {
          sessionBindings[id] = { sessionId: id, session: observable(sessionsById[id]), ctx: ctx };
        }
        return sessionBindings[id];
      },
    });
    ctx.provide("remoteAccess", {
      source: function () { return observable({ allowed: true }); },
      whenResourceAccess: function () { return function () {}; },
    });
    ctx.provide("modules", {
      subscribeModules: function () { return function () {}; },
      activeRecords: function () { return []; },
      resolveAsset: function (reference) { return reference; },
    });
    var themeConfigState = {
      getSnapshot: function () { return { values: {} }; },
      subscribe: function () { return function () {}; },
      mutate: function () { return Promise.resolve(true); },
      set: function () { return Promise.resolve(true); },
      unset: function () { return Promise.resolve(true); },
    };
    ctx.provide("configForms", {
      get: function () { return themeConfigState; },
    });
    ctx.provide("remote", {});
    ctx.provide("locale", {
      register: function () { return function () {}; },
      subscribe: function () { return function () {}; },
      bind: function () { return function (key) { return key; }; },
    });
    ctx.provide("shortcuts", {
      catalog: observable([]),
      fixedCatalog: observable([]),
      config: observable({}),
      platform: "web",
      recording: observable(null),
      register: function () { return function () {}; },
      registerFixed: function () { return function () {}; },
      describeBinding: function () { return ""; },
      edit: function () {},
      open: function () {},
      runtime: {},
    });
    ctx.provide("uiWorkspace", { startSession: function () {} });
    try {
      ctx.plugin(rendererModule);
      ctx.inject(["slots"], function (scope) {
        scope.plugin(themeModule);
        scope.plugin(shortcutsModule);
        scope.plugin(responsiveModule);
        scope.slots.provideRoot({
          keyedHooks: {
            remoteAccess: function () { return observable(true); },
          },
        });
        scope.slots.installLocale({
          getSnapshot: function () { return { revision: 0 }; },
          subscribe: function () { return function () {}; },
          bind: function () { return function (key) { return key; }; },
        });
        scope.plugin(sessionModule);
        scope.plugin(layoutModule);
        scope.inject(["layout"], function () {
          try {
            sidebarModule.apply(scope);
            host.dataset.sidebarApplied = "1";
          } catch (error) {
            host.dataset.sidebarError = String(error && error.stack || error);
          }
          function ChatPane() {
            var messagesState = React.useState([]);
            var messages = messagesState[0], setMessages = messagesState[1];
            var draftState = React.useState("");
            var draft = draftState[0], setDraft = draftState[1];
            var sendingState = React.useState(false);
            var sending = sendingState[0], setSending = sendingState[1];
            var sessionId = mainId;
            function loadMessages() {
              if (!sessionId) return Promise.resolve([]);
              return fetch("/v1/sessions/" + encodeURIComponent(sessionId), {
                headers: { Authorization: "Bearer " + token },
              }).then(function (response) {
                if (!response.ok) throw new Error("HTTP " + response.status);
                return response.json();
              }).then(function (data) {
                var list = (data && data.messages) || [];
                setMessages(list);
                return list;
              });
            }
            React.useEffect(function () {
              loadMessages().catch(function () { setMessages([]); });
            }, []);
            function containsDraft(list, text) {
              return list.some(function (message) {
                var content = message && Array.isArray(message.content) ? message.content : [];
                return content.some(function (block) {
                  return block && block.type === "text" && typeof block.text === "string"
                    && block.text.indexOf(text) >= 0;
                });
              });
            }
            function send() {
              var text = draft.trim();
              if (!text || !sessionId || sending) return;
              setDraft("");
              setSending(true);
              fetch("/v1/sessions/" + encodeURIComponent(sessionId) + "/turns", {
                method: "POST",
                headers: {
                  Authorization: "Bearer " + token,
                  "Content-Type": "application/json",
                },
                body: JSON.stringify({ prompt: text, attachments: [] }),
              })
                .then(function (response) {
                  if (!response.ok) throw new Error("HTTP " + response.status);
                  var attempts = 0;
                  var timer = setInterval(function () {
                    attempts += 1;
                    loadMessages().then(function (list) {
                      if (containsDraft(list, text) || attempts >= 20) {
                        clearInterval(timer);
                        setSending(false);
                      }
                    }).catch(function () {
                      clearInterval(timer);
                      setSending(false);
                    });
                  }, 500);
                })
                .catch(function () { setSending(false); });
            }
            return h("div", { id: "next-chat", style: { display: "flex", flexDirection: "column", height: "100%" } },
              h("div", { style: { flex: 1, padding: "16px", overflow: "auto" } },
                messages.map(function (message, index) {
                  return h("div", { key: index, "data-next-chat-message": message.role || "" },
                    h("div", { style: { fontSize: "11px", opacity: 0.7 } }, message.role || ""),
                    renderBlocks(message)
                  );
                })
              ),
              h("div", { id: "next-composer", style: { display: "flex", gap: "8px", padding: "12px", borderTop: "1px solid var(--dsw-alias-border-l3, #444)" } },
                h("textarea", {
                  id: "next-composer-input",
                  value: draft,
                  placeholder: "Ask anything…",
                  onChange: function (event) { setDraft(event.target.value); },
                  style: { flex: 1, minHeight: "56px", resize: "vertical" },
                }),
                h(ui.Button, {
                  id: "next-composer-send",
                  onClick: send,
                  disabled: sending || draft.trim().length === 0,
                }, sending ? "Sending…" : "Send")
              )
            );
          }
          ctx.plugin(contextMenuModule);
          window.__nextContext = ctx;
          setTimeout(function () {
            try {
              ctx.slots.register({ name: "main", key: "conversation" }, ChatPane);
              host.dataset.chatRegistered = "1";
            } catch (error) {
              host.dataset.chatError = String(error && error.stack || error);
            }
          }, 0);
        });
        host.textContent = "layout: plugins applied";
        var timer = setInterval(function () {
          if (ctx.uiRenderer && typeof ctx.uiRenderer.mount === "function") {
            clearInterval(timer);
            try {
              ctx.uiRenderer.mount(host);
              host.setAttribute("data-next-layout", "1");
            } catch (error) {
              host.textContent = "layout mount failed: " + String(error && error.stack || error);
            }
          }
        }, 50);
      });
    } catch (error) {
      host.textContent = "layout setup failed: " + String(error && error.stack || error);
    }
  }
  function api(path) {
    return fetch(path, { headers: { Authorization: "Bearer " + token } }).then(function (response) {
      if (!response.ok) throw new Error("HTTP " + response.status);
      return response.json();
    });
  }
  var codeLabels = { copyLabel: "Copy", copiedLabel: "Copied" };
  function codeBlock(text, lang) {
    return h(ui.CodeBlock, { code: text, lang: lang, copyLabel: codeLabels.copyLabel, copiedLabel: codeLabels.copiedLabel });
  }
  function terminalLabels() {
    return {
      commandLine: function (line) { return "Command line " + line; },
      signal: function (signal) { return "Signal " + signal; },
      exitCode: function (code) { return "Exit " + code; },
      noExitCode: "No exit code",
      running: "Running",
      failed: "Failed",
      done: "Done",
      copy: "Copy",
      copied: "Copied",
      noOutput: "No output",
      collapseAria: "Collapse output",
      collapse: "Collapse",
      expandAria: function (hidden) { return "Expand " + hidden + " hidden lines"; },
      expand: function (hidden) { return "Expand " + hidden + " lines"; },
    };
  }
  function renderBlocks(message) {
    var content = message && Array.isArray(message.content) ? message.content : [];
    var paired = {};
    content.forEach(function (block, index) {
      if (block && block.type === "tool_use" && block.name === "bash") {
        for (var next = index + 1; next < content.length; next += 1) {
          if (content[next] && content[next].type === "tool_result") {
            paired[next] = true;
            break;
          }
        }
      }
    });
    return content.map(function (block, index) {
      if (paired[index]) return null;
      if (typeof block === "string") {
        return h(ui.MarkdownText, { key: index, text: block, labels: { code: codeLabels, footnotes: "" } });
      }
      if (!block || typeof block !== "object") return null;
      if (block.type === "text" && typeof block.text === "string") {
        return h(ui.MarkdownText, { key: index, text: block.text, labels: { code: codeLabels, footnotes: "" } });
      }
      if (block.type === "tool_use" && block.name === "bash") {
        var command = block.input && typeof block.input.command === "string" ? block.input.command : "";
        var result = null;
        for (var next = index + 1; next < content.length; next += 1) {
          if (content[next] && content[next].type === "tool_result") { result = content[next]; break; }
        }
        var output = result
          ? (typeof result.content === "string" ? result.content : JSON.stringify(result.content, null, 2))
          : "";
        return h(ui.TerminalBlock, {
          key: index,
          command: command,
          output: output,
          exitCode: block.is_error ? 1 : 0,
          labels: terminalLabels(),
        });
      }
      if (block.type === "tool_use") {
        return h("div", { key: index, className: "next-tool-use" },
          h("div", { style: { fontSize: "11px", color: "var(--dsw-alias-label-tertiary, #999)" } }, "tool · " + (block.name || "")),
          codeBlock(JSON.stringify(block.input || {}, null, 2), "json")
        );
      }
      if (block.type === "tool_result") {
        var output = typeof block.content === "string" ? block.content : JSON.stringify(block.content, null, 2);
        return codeBlock(output, "text");
      }
      return null;
    });
  }
  function App() {
    var sessionsState = React.useState([]);
    var sessions = sessionsState[0], setSessions = sessionsState[1];
    var selectedState = React.useState(null);
    var selected = selectedState[0], setSelected = selectedState[1];
    var messagesState = React.useState([]);
    var messages = messagesState[0], setMessages = messagesState[1];
    var errorState = React.useState("");
    var error = errorState[0], setError = errorState[1];
    React.useEffect(function () {
      api("/v1/sessions").then(function (data) {
        var list = (data && data.sessions) || [];
        setSessions(list);
        if (list.length > 0) setSelected(list[0].id);
      }).catch(function (failure) { setError(String(failure)); });
    }, []);
    React.useEffect(function () {
      if (!selected) return;
      api("/v1/sessions/" + encodeURIComponent(selected)).then(function (data) {
        setMessages((data && data.messages) || []);
      }).catch(function (failure) { setError(String(failure)); });
    }, [selected]);
    return h("div", { id: "next-app", "data-dshr-next": "1", style: { display: "flex", height: "100vh" } },
      h("aside", { style: { width: "260px", borderRight: "1px solid var(--dsw-alias-border-l3, #444)", padding: "12px", overflow: "auto" } },
        h("div", { style: { fontWeight: 600, marginBottom: "8px" } }, "Sessions"),
        sessions.map(function (session) {
          return h(ui.Button, {
            key: session.id,
            size: "sm",
            variant: session.id === selected ? "primary" : "ghost",
            onClick: function () { setSelected(session.id); },
            style: { display: "block", width: "100%", marginBottom: "4px", textAlign: "left" },
          }, session.title || session.model || session.id);
        })
      ),
      h("main", { style: { flex: 1, padding: "16px", overflow: "auto" } },
        h("h1", { style: { fontSize: "18px", margin: "0 0 4px" } }, "dshr · official ui-primitives"),
        h("p", { style: { margin: "0 0 12px", color: "var(--dsw-alias-label-tertiary, #999)" } }, "React 19 prototype shell"),
        error ? h("p", { style: { color: "var(--dsw-alias-state-error-primary, #ef4444)" } }, error) : null,
        (function () {
          var demo = new URLSearchParams(location.search).get("demo");
          var list = messages.slice();
          if (demo === "tool") {
            list.push({ role: "assistant", content: [
              { type: "tool_use", name: "bash", input: { command: "echo demo" } },
              { type: "tool_result", content: "demo output" },
            ]});
          }
          return list.map(function (message, index) {
            return h("div", { key: index, style: { margin: "10px 0" } },
              h("div", { style: { fontSize: "11px", color: "var(--dsw-alias-label-tertiary, #999)" } }, message.role || ""),
              renderBlocks(message)
            );
          });
        })()
      )
    );
  }
  if (new URLSearchParams(location.search).get("demo") === "layout") {
    var host = document.createElement("div");
    host.id = "next-layout";
    host.style.cssText =
      "position:fixed;inset:0;z-index:2147483647;background:var(--dsw-alias-bg-base,#111);color:var(--dsw-alias-label-primary,#eee)";
    document.body.appendChild(host);
    host.textContent = "layout: loading sessions";
    fetch("/v1/sessions", { headers: { Authorization: "Bearer " + token } })
      .then(function (response) {
        if (!response.ok) throw new Error("HTTP " + response.status);
        return response.json();
      })
      .then(function (data) { officialLayout(host, (data && data.sessions) || []); })
      .catch(function (error) {
        officialLayout(host, []);
        host.dataset.sessionLoadError = String(error);
      });
    return;
  }
  if (new URLSearchParams(location.search).get("demo") === "workspace") {
    var workspaceHost = document.createElement("div");
    workspaceHost.id = "next-workspace-probe";
    workspaceHost.style.cssText = "position:fixed;inset:0;background:var(--dsw-alias-bg-base,#111);color:var(--dsw-alias-label-primary,#eee);padding:16px";
    document.body.appendChild(workspaceHost);
    startWorkspaceProbe(workspaceHost);
    return;
  }
  var defaultDemo = new URLSearchParams(location.search).get("demo");
  if (!defaultDemo || defaultDemo === "shell") {
    var shellHost = document.createElement("div");
    shellHost.id = "next-official-shell";
    shellHost.style.cssText = "position:fixed;inset:0;background:var(--dsw-alias-bg-base,#111);color:var(--dsw-alias-label-primary,#eee)";
    document.body.appendChild(shellHost);
    startOfficialShellProbe(shellHost);
    return;
  }
  if (new URLSearchParams(location.search).get("demo") === "conversation") {
    var conversationHost = document.createElement("div");
    conversationHost.id = "next-conversation-probe";
    conversationHost.style.cssText = "position:fixed;inset:0;background:var(--dsw-alias-bg-base,#111);color:var(--dsw-alias-label-primary,#eee);padding:16px";
    document.body.appendChild(conversationHost);
    startConversationProbe(conversationHost);
    return;
  }
  ReactDOM.createRoot(document.getElementById("root")).render(h(App));
})();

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
          var message =
            data && (data.error || data.message)
              ? String(data.error || data.message)
              : "HTTP " + response.status;
          throw new Error(message);
        }
        return data;
      });
    });
  }

  function OfficialPanels(props) {
    var panelState = React.useState(null);
    var panel = panelState[0];
    var setPanel = panelState[1];
    var settingsState = React.useState({
      phase: "idle",
      error: null,
      notice: "",
      saving: false,
      ui: null,
      model: null,
      quality: null,
      search: null,
    });
    var settings = settingsState[0];
    var setSettings = settingsState[1];
    var modelDraftState = React.useState(null);
    var modelDraft = modelDraftState[0];
    var setModelDraft = modelDraftState[1];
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
    });
    var market = marketState[0];
    var setMarket = marketState[1];

    function loadSettings() {
      setSettings(function (prev) {
        return Object.assign({}, prev, { phase: "loading", error: null, notice: "" });
      });
      Promise.all([
        dshrPanelApi("GET", "/v1/config/ui"),
        dshrPanelApi("GET", "/v1/config/model"),
        dshrPanelApi("GET", "/v1/config/quality"),
        dshrPanelApi("GET", "/v1/config/search"),
      ])
        .then(function (results) {
          var model = results[1] || {};
          setSettings({
            phase: "ready",
            error: null,
            notice: "",
            saving: false,
            ui: results[0] || {},
            model: model,
            quality: results[2] || {},
            search: results[3] || {},
          });
          setModelDraft({
            provider: model.provider || model.active_provider || "",
            model: model.model || "",
          });
        })
        .catch(function (error) {
          setSettings(function (prev) {
            return Object.assign({}, prev, {
              phase: "error",
              error: String((error && error.message) || error),
            });
          });
        });
    }

    function saveLanguage(language) {
      var revision = settings.ui && settings.ui.revision;
      var body = { language: language };
      if (typeof revision === "number") body.expected_revision = revision;
      setSettings(function (prev) {
        return Object.assign({}, prev, { saving: true, error: null, notice: "" });
      });
      dshrPanelApi("POST", "/v1/config/ui", body)
        .then(function (result) {
          window.__dshrOfficialSettingsSaved = { kind: "language", result: result };
          try {
            window.dispatchEvent(new CustomEvent("dshr-language", { detail: { language: language } }));
          } catch (ignored) {}
          setSettings(function (prev) {
            return Object.assign({}, prev, { saving: false, notice: "Language saved" });
          });
          loadSettings();
        })
        .catch(function (error) {
          setSettings(function (prev) {
            return Object.assign({}, prev, {
              saving: false,
              error: String((error && error.message) || error),
              notice: "",
            });
          });
        });
    }

    function saveModel() {
      var current = settings.model || {};
      var provider =
        (modelDraft && modelDraft.provider) ||
        current.provider ||
        current.active_provider ||
        "";
      var model = (modelDraft && modelDraft.model) || current.model || "";
      setSettings(function (prev) {
        return Object.assign({}, prev, { saving: true, error: null, notice: "" });
      });
      dshrPanelApi("POST", "/v1/config/model", { provider: provider, model: model })
        .then(function (result) {
          window.__dshrOfficialSettingsSaved = { kind: "model", result: result };
          setSettings(function (prev) {
            return Object.assign({}, prev, { saving: false, notice: "Model saved" });
          });
          loadSettings();
        })
        .catch(function (error) {
          setSettings(function (prev) {
            return Object.assign({}, prev, {
              saving: false,
              error: String((error && error.message) || error),
              notice: "",
            });
          });
        });
    }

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
          notice: (enabled ? "Enabling " : "Disabling ") + name + "…",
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

    function loadMarket(query, url) {
      setMarket(function (prev) {
        return Object.assign({}, prev, { phase: "loading", error: null, notice: "" });
      });
      dshrPanelApi("GET", "/v1/plugins/market/indexes")
        .then(function (indexResponse) {
          var indexes = (indexResponse && indexResponse.indexes) || [];
          var chosen = url || market.url || "";
          if (!chosen) {
            var usable = indexes.find(function (index) {
              return index && index.url && !index.error;
            });
            chosen = usable ? usable.url : (indexes[0] && indexes[0].url) || "";
          }
          if (!chosen) {
            setMarket({
              phase: "ready",
              error: null,
              notice: "No market index configured",
              indexes: indexes,
              url: "",
              plugins: [],
              total: 0,
              query: query || "",
              preview: null,
            });
            return null;
          }
          var path =
            "/v1/plugins/market/index?url=" +
            encodeURIComponent(chosen) +
            (query ? "&q=" + encodeURIComponent(query) : "");
          return dshrPanelApi("GET", path).then(function (result) {
            setMarket({
              phase: "ready",
              error: null,
              notice: "",
              indexes: indexes,
              url: chosen,
              plugins: (result && result.plugins) || [],
              total: (result && result.total) || 0,
              query: query || "",
              preview: null,
            });
          });
        })
        .catch(function (error) {
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              phase: "error",
              error: String((error && error.message) || error),
            });
          });
        });
    }

    function previewMarket(item) {
      var versionRow = item.defaultVersion || (item.versions && item.versions[0]) || {};
      var version = versionRow.version || versionRow;
      if (!version) return;
      setMarket(function (prev) {
        return Object.assign({}, prev, { notice: "Preparing preview…", error: null });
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

    function confirmInstall() {
      if (!market.preview) return;
      var preview = market.preview;
      setMarket(function (prev) {
        return Object.assign({}, prev, {
          notice: "Installing " + preview.item.name + "…",
          error: null,
        });
      });
      dshrPanelApi("POST", "/v1/plugins/market/install", {
        url: market.url,
        name: preview.item.name,
        version: preview.version,
        confirm: true,
      })
        .then(function () {
          setMarket(function (prev) {
            return Object.assign({}, prev, {
              preview: null,
              notice: "Installed " + preview.item.name,
            });
          });
          loadMarket(market.query, market.url);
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

    function openPanel(name) {
      setPanel(name);
      if (name === "settings") loadSettings();
      else if (name === "plugins") loadPlugins();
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

    function section(key, title, children) {
      return h(
        "section",
        { key: key, "data-section": key, style: { marginBottom: "14px" } },
        h("h3", { style: { fontSize: "13px", margin: "0 0 6px" } }, title),
        children,
      );
    }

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
      ["settings", "Settings"],
      ["plugins", "Plugins"],
      ["market", "Market"],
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
        pair[1],
      );
    });

    var content = null;
    if (panel === "settings") {
      var ui = settings.ui || {};
      var model = settings.model || {};
      content = h(
        "div",
        { id: "dshr-settings-panel" },
        errorBanner(settings.error),
        noticeBanner(settings.notice),
        settings.phase === "loading" && !settings.ui
          ? h("div", { id: "dshr-settings-loading" }, "Loading settings…")
          : null,
        section(
          "general",
          "General",
          h(
            "div",
            null,
            h(
              "label",
              { htmlFor: "dshr-settings-language", style: { display: "block", marginBottom: "4px" } },
              "Language",
            ),
            h(
              "select",
              {
                id: "dshr-settings-language",
                value: ui.language || "en",
                disabled: settings.saving,
                onChange: function (event) {
                  saveLanguage(event.target.value);
                },
              },
              h("option", { value: "en" }, "English"),
              h("option", { value: "ru" }, "Русский"),
            ),
            h(
              "div",
              { id: "dshr-settings-language-value", style: { opacity: 0.7, marginTop: "4px" } },
              "ui.language: " + String(ui.language || ""),
            ),
          ),
        ),
        section(
          "models",
          "Models",
          h(
            "div",
            null,
            h(
              "div",
              { id: "dshr-settings-model-summary" },
              "Active: " +
                String(model.active_provider || model.provider || "") +
                " / " +
                String(model.model || ""),
            ),
            h(
              "label",
              { htmlFor: "dshr-settings-provider", style: { display: "block", marginTop: "6px" } },
              "Provider",
            ),
            h(
              "select",
              {
                id: "dshr-settings-provider",
                value: (modelDraft && modelDraft.provider) || "",
                onChange: function (event) {
                  var value = event.target.value;
                  setModelDraft(function (prev) {
                    return Object.assign({}, prev || {}, { provider: value });
                  });
                },
              },
              (model.routes || []).map(function (route) {
                return h("option", { key: route, value: route }, route);
              }),
            ),
            h(
              "label",
              { htmlFor: "dshr-settings-model", style: { display: "block", marginTop: "6px" } },
              "Model",
            ),
            h("input", {
              id: "dshr-settings-model",
              value: (modelDraft && modelDraft.model) || "",
              onChange: function (event) {
                var value = event.target.value;
                setModelDraft(function (prev) {
                  return Object.assign({}, prev || {}, { model: value });
                });
              },
            }),
            h(
              "button",
              {
                id: "dshr-settings-model-save",
                type: "button",
                disabled: settings.saving,
                onClick: saveModel,
                style: { marginTop: "6px" },
              },
              "Save model",
            ),
          ),
        ),
        section(
          "quality",
          "Quality",
          h(
            "pre",
            {
              id: "dshr-settings-quality",
              style: { whiteSpace: "pre-wrap", fontSize: "11px", margin: 0, maxHeight: "160px", overflow: "auto" },
            },
            JSON.stringify(settings.quality || {}, null, 2),
          ),
        ),
        section(
          "search",
          "Web search",
          h(
            "pre",
            {
              id: "dshr-settings-search",
              style: { whiteSpace: "pre-wrap", fontSize: "11px", margin: 0 },
            },
            JSON.stringify(settings.search || {}, null, 2),
          ),
        ),
      );
    } else if (panel === "plugins") {
      content = h(
        "div",
        { id: "dshr-plugins-panel" },
        errorBanner(plugins.error),
        noticeBanner(plugins.notice),
        plugins.phase === "loading" && plugins.plugins.length === 0
          ? h("div", { id: "dshr-plugins-loading" }, "Loading plugins…")
          : null,
        h(
          "div",
          { id: "dshr-plugins-list", "data-count": String(plugins.plugins.length) },
          plugins.plugins.length === 0 && plugins.phase === "ready"
            ? h("div", { id: "dshr-plugins-empty" }, "No installed plugins")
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
                  (plugin.package || "file plugin") +
                    (plugin.enabled ? " · enabled" : " · disabled") +
                    (plugin.running ? " · running" : "") +
                    (plugin.error ? " · " + plugin.error : ""),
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
                plugin.enabled ? "Disable" : "Enable",
              ),
            );
          }),
        ),
        h(
          "div",
          { id: "dshr-plugins-clients", style: { marginTop: "8px", fontSize: "11px", opacity: 0.75 } },
          "Client halves: " +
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
      content = h(
        "div",
        { id: "dshr-market-panel" },
        errorBanner(market.error),
        noticeBanner(market.notice),
        h(
          "div",
          { style: { display: "flex", gap: "6px", marginBottom: "8px" } },
          h("input", {
            id: "dshr-market-search",
            type: "search",
            placeholder: "Search plugins…",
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
            "Search",
          ),
        ),
        h(
          "div",
          { id: "dshr-market-status", style: { fontSize: "11px", opacity: 0.75, marginBottom: "6px" } },
          market.phase === "loading"
            ? "Loading market…"
            : market.url
              ? "Index: " + market.url + " · " + String(market.total) + " plugin(s)"
              : "No index loaded",
        ),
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
                "Preview: " + preview.item.name + "@" + String(preview.version),
              ),
              h(
                "pre",
                { style: { whiteSpace: "pre-wrap", fontSize: "11px", maxHeight: "160px", overflow: "auto" } },
                JSON.stringify(preview.result, null, 2),
              ),
              h(
                "div",
                { style: { display: "flex", gap: "6px", marginTop: "6px" } },
                h(
                  "button",
                  { id: "dshr-market-confirm", type: "button", onClick: confirmInstall },
                  "Confirm install",
                ),
                h(
                  "button",
                  {
                    id: "dshr-market-cancel",
                    type: "button",
                    onClick: function () {
                      setMarket(function (prev) {
                        return Object.assign({}, prev, { preview: null });
                      });
                    },
                  },
                  "Cancel",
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
                    (item.description || "") + (item.installed ? " · installed" : ""),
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
                  "Preview",
                ),
              ),
            );
          }),
          market.phase === "ready" && (market.plugins || []).length === 0
            ? h("div", { id: "dshr-market-empty" }, "No plugins found")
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
                "aria-label": panel,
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
                  panel === "settings" ? "Settings" : panel === "plugins" ? "Plugins" : "Market",
                ),
                h(
                  "button",
                  {
                    id: "dshr-panel-close",
                    type: "button",
                    "aria-label": "Close",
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
    var environment = createSessionEnvironment();
    window.__nextShellEnvironment = environment;
    var ctx = new cordis.Context();
    ctx.provide("sessions", environment.sessions);
    environment.attach(ctx);
    ctx.provide("remoteAccess", {
      source: function () { return nextObservable({ allowed: true }); },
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
      performanceUsage: "compact",
      collapseTiming: "completion",
      foldedReplies: "all",
    };
    function configState(value) {
      return {
        getSnapshot: function () { return { value: value, values: value }; },
        subscribe: function () { return function () {}; },
        mutate: function () { return Promise.resolve(true); },
        set: function () { return Promise.resolve(true); },
        unset: function () { return Promise.resolve(true); },
      };
    }
    var chatConfigState = configState(chatConfig);
    var emptyConfigState = configState({});
    var themeConfigState = {
      getSnapshot: function () { return { values: {} }; },
      subscribe: function () { return function () {}; },
      mutate: function () { return Promise.resolve(true); },
      set: function () { return Promise.resolve(true); },
      unset: function () { return Promise.resolve(true); },
    };
    ctx.provide("configForms", {
      get: function (namespace) {
        var name = String(namespace);
        if (name === "ui-chat") return chatConfigState;
        if (name === "ui-theme") return themeConfigState;
        return emptyConfigState;
      },
      developerTools: { enabled: nextObservable(true) },
    });
    // Host facts are filled from the authenticated /v1/health handshake; the
    // defaults keep the first render stable while the request is in flight.
    var hostFacts = {
      home: "",
      workspace: "",
      platform: detectPlatform(),
      cwd: "",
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
          environment.setTranscript(sessionId, buildTranscriptWindow(detail));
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
    function startLiveStream(sessionId, text) {
      stopLiveStream(sessionId);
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
        loadTranscript(sessionId);
        setTimeout(function () { loadTranscript(sessionId); }, 500);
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
    ctx.provide("remote", {
      $host: hostFacts,
      directoryPicker: directoryPicker,
      session: {},
    });
    ctx.provide("remote.directoryPicker", directoryPicker);
    ctx.provide("remote.session", {});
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
    });
    var fileViewer = nextLive(null);
    window.__nextFileViewer = fileViewer;
    function openFileResource(address) {
      var match = /^dsh-resource:\/\/file\/session\/[^/]+\/(.+)$/.exec(String(address));
      if (!match) return;
      var path = decodeURIComponent(match[1]);
      var title = path.split("/").filter(Boolean).pop() || path;
      fileViewer.set({ loading: true, path: path, title: title });
      fetch("/v1/workspace/file?path=" + encodeURIComponent(path), {
        headers: { Authorization: "Bearer " + token },
      })
        .then(function (response) {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.json();
        })
        .then(function (data) {
          fileViewer.set({
            loading: false,
            path: data.path || path,
            title: title,
            content: data.content || "",
            truncated: data.truncated === true,
          });
        })
        .catch(function (error) {
          fileViewer.set({
            loading: false,
            path: path,
            title: title,
            error: String(error && error.message || error),
          });
        });
    }
    function FileViewer() {
      var state = React.useSyncExternalStore(fileViewer.subscribe, fileViewer.getSnapshot);
      if (state === null) return null;
      return h(
        "div",
        {
          id: "next-file-viewer",
          style: {
            display: "flex",
            flexDirection: "column",
            height: "100%",
            minWidth: "280px",
            borderLeft: "0.5px solid var(--dsw-alias-border-l2, #333)",
          },
        },
        h(
          "div",
          {
            style: {
              display: "flex",
              alignItems: "center",
              gap: "8px",
              padding: "8px 12px",
              borderBottom: "0.5px solid var(--dsw-alias-border-l2, #333)",
              fontSize: "13px",
            },
          },
          h("span", { style: { flex: 1, overflow: "hidden", textOverflow: "ellipsis" } }, state.title || state.path),
          h(
            "button",
            {
              type: "button",
              "aria-label": "Close file viewer",
              onClick: function () { fileViewer.set(null); },
            },
            "×",
          ),
        ),
        h(
          "pre",
          {
            style: {
              flex: 1,
              margin: 0,
              padding: "12px",
              overflow: "auto",
              whiteSpace: "pre-wrap",
              wordBreak: "break-word",
              font: "12px/1.5 ui-monospace, SFMono-Regular, Menlo, monospace",
            },
          },
          state.loading
            ? "Loading…"
            : state.error
              ? "Failed: " + state.error
              : state.content + (state.truncated ? "\n… (truncated)" : ""),
        ),
      );
    }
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
    ctx.provide("sidebarRight", {
      openContent: function () {},
      openResource: openFileResource,
      openTab: function () {},
    });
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
    ctx.provide("workspaces", {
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
    });
    ctx.provide("locale", locale.face);
    ctx.provide("shortcuts", {
      catalog: nextObservable([]),
      fixedCatalog: nextObservable([]),
      config: nextObservable({ document: { profiles: {} } }),
      platform: "web",
      recording: nextObservable(null),
      register: function () { return function () {}; },
      registerFixed: function () { return function () {}; },
      describeBinding: function () { return { keys: [] }; },
      edit: function () {},
      open: function () {},
      runtime: {},
    });
    window.__nextShellContext = ctx;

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
    ctx.plugin(loaded["@deepseek-ai/dsh-client-ui-renderer"]);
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
      scope.slots.inject("rightbar", function () {
        return scope.slots.register(
          { name: "rightbar", id: "dshr-file-viewer" },
          FileViewer,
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

  /// Minimal English locale face: official packages register dictionaries and
  /// bind namespaced translators, exactly like the reference locale service.
  function createLocaleFace() {
    var tables = {};
    var listeners = new Set();
    var revision = 0;
    function register(namespace, dictionaries) {
      var table = tables[namespace] || (tables[namespace] = {});
      var source = dictionaries && (dictionaries.en || dictionaries["en-US"] || dictionaries);
      if (source && typeof source === "object") Object.assign(table, source);
      revision += 1;
      listeners.forEach(function (listener) { listener(); });
      return function () {};
    }
    function translate(namespace, key, params) {
      var table = tables[namespace] || {};
      var common = tables.common || {};
      var template = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : common[key];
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
    var face = {
      getSnapshot: function () { return { active: "en", locale: "en", revision: revision }; },
      subscribe: function (listener) {
        listeners.add(listener);
        return function () { listeners.delete(listener); };
      },
      bind: bind,
      register: register,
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
    var bindings = {};
    var transcripts = {};
    var transcriptRevisions = {};
    var eventSources = {};
    var sessionsById = {};
    var ids = [];
    var projectionsBySession = {};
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
    function projectionFace(id, key) {
      var projections = projectionsBySession[id] || (projectionsBySession[id] = {});
      if (!projections[key]) projections[key] = nextObservable(undefined);
      return projections[key];
    }
    function snapshotFor(id) {
      if (snapshots[id]) return snapshots[id];
      var meta = sessionsById[id] || {};
      snapshots[id] = {
        sessionId: id,
        title: meta.title || "",
        model: meta.model || "",
        status: meta.status || "idle",
        blank: false,
        turns: [],
        running: meta.status === "running",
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
          return { ok: true, cancelled: data && data.cancelled === true };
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
        subscribe: function () { return function () {}; },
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
          ctx: ctx,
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
        delete transcripts[id];
        delete transcriptRevisions[id];
        delete eventSources[id];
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
      sessionOf: function () { return undefined; },
      subagentAddress: function () { return undefined; },
      scope: function (sessionId) {
        return {
          get: function (name) {
            if (name !== "conversation") return undefined;
            return {
              cancel: function () { return cancelSession(sessionId); },
            };
          },
        };
      },
    };
    return {
      sessions: sessions,
      statusTable: statusSource,
      setSessions: setSessions,
      setStatuses: setStatuses,
      setPending: setPending,
      clearPending: clearPending,
      setTranscript: setTranscript,
      beginLive: beginLive,
      liveText: liveText,
      liveToolStart: liveToolStart,
      liveToolEnd: liveToolEnd,
      endLive: endLive,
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
        Object.keys(bindings).forEach(function (id) {
          bindings[id].ctx = value;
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
  function buildTranscriptWindow(payload) {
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

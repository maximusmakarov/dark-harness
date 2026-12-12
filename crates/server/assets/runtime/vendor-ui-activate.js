(function () {
  var ui = window.__DSHR_VENDOR_UI__;
  if (!ui) return;
  var previous = ui.previous;
  var ID = "@deepseek-ai/dsh-client-ui-primitives";
  var VENDOR_BASE = "/v1/runtime/ui-primitives/";
  var modules = window.__DSHR_MODULES__ || (window.__DSHR_MODULES__ = {});
  var cache = Object.create(null);
  var loading = Object.create(null);

  // Keep the vendor registry live for lazy Shiki chunks, and route every other
  // bundle registration to the bridge's loader.
  window.__ModuleLoader__ = {
    load: function (definition) {
      if (definition && definition.id === ID) {
        ui.registry[ui.key(definition.id, definition.chunk)] = definition;
      } else if (previous && typeof previous.load === "function") {
        previous.load(definition);
      }
    },
  };

  function key(id, chunk) {
    return ui.key(id, chunk);
  }

  function materialize(id, chunk) {
    var k = key(id, chunk);
    if (cache[k]) return cache[k];
    var definition = ui.registry[k];
    if (!definition) {
      throw new Error("dshr official ui: missing " + k);
    }
    var exported = definition.factory(requireFor(id));
    cache[k] = exported;
    return exported;
  }

  function loadChunk(chunk) {
    var k = key(ID, chunk);
    if (ui.registry[k]) return Promise.resolve(materialize(ID, chunk));
    if (loading[k]) return loading[k];
    loading[k] = new Promise(function (resolve, reject) {
      var script = document.createElement("script");
      script.src = VENDOR_BASE + chunk;
      script.async = true;
      script.onload = function () {
        var definition = ui.registry[k];
        if (!definition) {
          delete loading[k];
          reject(new Error("dshr official ui: " + chunk + " registered nothing"));
          return;
        }
        var deps = (definition.deps || []).map(function (dep) {
          return String(dep).replace(/^\.\//, "");
        });
        Promise.all(deps.map(loadChunk)).then(
          function () {
            resolve(materialize(ID, chunk));
          },
          function (error) {
            delete loading[k];
            reject(error);
          },
        );
      };
      script.onerror = function () {
        delete loading[k];
        reject(new Error("dshr official ui: failed to load " + chunk));
      };
      document.head.appendChild(script);
    });
    return loading[k];
  }

  function requireFor(id) {
    function require(spec) {
      if (spec.indexOf("./") === 0) {
        return materialize(id, spec.slice(2));
      }
      if (Object.prototype.hasOwnProperty.call(modules, spec)) {
        return modules[spec];
      }
      throw new Error("dshr official ui: cannot resolve " + spec);
    }
    require.asset = assetUrl;
    require.async = function (spec, options) {
      if (spec.indexOf("./") === 0) {
        return loadChunk(spec.slice(2));
      }
      if (Object.prototype.hasOwnProperty.call(modules, spec)) {
        return Promise.resolve(modules[spec]);
      }
      return Promise.reject(new Error("dshr official ui: async module " + spec));
    };
    return require;
  }

  function assetUrl(reference) {
    if (typeof reference !== "string") return reference;
    var marker = "/assets/";
    var at = reference.indexOf(marker);
    if (at >= 0) {
      return "/v1/runtime/ui-primitives/assets/" + reference.slice(at + marker.length);
    }
    return reference;
  }

  function installStyles(definition) {
    if (!definition || typeof definition.meta !== "function") return;
    var meta = definition.meta();
    var sheets = meta && meta.stylesheets;
    if (!sheets) return;
    var css = [];
    Object.keys(sheets).forEach(function (name) {
      var cell = sheets[name];
      var text =
        typeof cell.text === "function"
          ? cell.text({ asset: assetUrl })
          : cell.text;
      if (typeof text === "string") css.push(text);
    });
    if (!css.length) return;
    var style = document.createElement("style");
    style.setAttribute("data-dshr-vendor-ui", "1");
    style.textContent = css.join("\n");
    document.head.appendChild(style);
  }

  try {
    var reactId = "@deepseek-ai/dsh-client-ui-react";
    var reactEntry = materialize(reactId, undefined);
    var reactDefinition = ui.registry[key(reactId, undefined)];
    var reactRequire = requireFor(reactId);
    var provides = (reactDefinition && reactDefinition.provides) || {};
    Object.keys(provides).forEach(function (provided) {
      modules[provided] = provides[provided](reactRequire);
    });
    window.React = modules["react"];
    window.ReactDOM = modules["react-dom"];
    ui.react = { ready: true, version: reactEntry && reactEntry.version };
    // The official slot/renderer modules are available in every frame; the
    // layout itself is materialized lazily by the React shell prototype.
    var slotsId = "@deepseek-ai/dsh-client-ui-slots";
    var slotsEntry = materialize(slotsId, undefined);
    modules[slotsId] = slotsEntry;
    modules[slotsId + "/client"] = slotsEntry;
    var rendererId = "@deepseek-ai/dsh-client-ui-renderer";
    var rendererEntry = materialize(rendererId, undefined);
    modules[rendererId] = rendererEntry;
    modules[rendererId + "/client"] = rendererEntry;
    ui.materialize = function (id) { return materialize(id, undefined); };
    ui.definition = function (id) { return ui.registry[ui.key(id, undefined)]; };
    ui.installStyles = installStyles;
    var entry = materialize(ID, undefined);
    installStyles(ui.registry[key(ID, undefined)]);
    // The official entry is the default design system; the hand-written shim
    // stays in the table only if this activation fails before reaching here.
    modules[ID] = entry;
    modules[ID + "/client"] = entry;
    modules[ID + "/vendor"] = entry;
    modules[ID + "/vendor/client"] = entry;
    ui.ready = true;
    ui.exports = entry;
  } catch (error) {
    ui.error = String((error && error.stack) || error);
    if (window.console) {
      console.error("[dshr] official ui-primitives did not load:", error);
    }
  }
})();

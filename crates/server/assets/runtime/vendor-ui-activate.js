(function () {
  var ui = window.__DSHR_VENDOR_UI__;
  if (!ui) return;
  window.__ModuleLoader__ = ui.previous;
  var modules = window.__DSHR_MODULES__ || (window.__DSHR_MODULES__ = {});
  var cache = Object.create(null);
  function key(id, chunk) {
    return ui.key(id, chunk);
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
    require.asset = function (reference) {
      return reference;
    };
    require.async = function (spec) {
      return Promise.reject(new Error("dshr official ui: async module " + spec));
    };
    return require;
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
          ? cell.text({ asset: function (reference) { return reference; } })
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
    var id = "@deepseek-ai/dsh-client-ui-primitives";
    var entry = materialize(id, undefined);
    installStyles(ui.registry[key(id, undefined)]);
    // The official entry is exposed under an explicit `/vendor` id while the
    // hand-written shim stays the default; the default switch happens after the
    // conformance assertions are updated for the official DOM.
    modules[id + "/vendor"] = entry;
    modules[id + "/vendor/client"] = entry;
    ui.ready = true;
    ui.exports = entry;
  } catch (error) {
    ui.error = String((error && error.stack) || error);
    if (window.console) {
      console.error("[dshr] official ui-primitives did not load:", error);
    }
  }
})();

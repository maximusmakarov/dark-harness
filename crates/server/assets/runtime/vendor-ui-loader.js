(function () {
  var previous = window.__ModuleLoader__;
  var registry = Object.create(null);
  function key(id, chunk) {
    return id + "::" + (chunk || "<entry>");
  }
  window.__DSHR_VENDOR_UI__ = {
    previous: previous,
    registry: registry,
    key: key,
    ready: false,
    error: null,
    exports: null,
  };
  window.__ModuleLoader__ = {
    load: function (definition) {
      registry[key(definition.id, definition.chunk)] = definition;
    },
  };
})();

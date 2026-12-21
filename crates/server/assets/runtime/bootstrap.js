/* dshr shared host runtime: the module table every opted-in client-half frame
 * gets before its bundle. The official @deepseek-ai/dsh-client-ui-react pack
 * (React 19) is loaded by the vendor runtime and provides react, jsx-runtime,
 * react-dom and react-dom/client; this glue owns the store subset and the
 * table. A plugin-shipped dsh.client.runtime runs afterwards and may override
 * entries. */
(function () {
  // @deepseek-ai/dsh-client-store subset: framework-free snapshot stores and the
  // defineStore shell used by slot store seats (reference packages/client/store).
  // zustand/immer semantics are reproduced with a plain deep-copied draft. A
  // store that declares `persist` keeps its snapshot in the shell's page storage
  // through the bridge adapter (`window.__DSHR_STORAGE__`): the frame itself has
  // an opaque origin and therefore no storage of its own.
  var STORE_WRITE_DELAY_MS = 120;

  function webStorage() {
    try {
      var storage = window.localStorage;
      if (!storage || typeof storage.getItem !== "function") return null;
      return {
        read: function (key) { return storage.getItem(key); },
        write: function (key, value) { storage.setItem(key, value); },
        remove: function (key) { storage.removeItem(key); },
      };
    } catch (error) {
      return null;
    }
  }

  function storeStorage() {
    var adapter = window.__DSHR_STORAGE__;
    if (adapter && typeof adapter.read === "function"
        && typeof adapter.write === "function" && typeof adapter.remove === "function") {
      return adapter;
    }
    // The main shell page has a real origin and localStorage; only opaque-origin
    // plugin frames need the bridge adapter. 0.3.0-rc.4 packages (ui-layout
    // widths, ui-workspace current selection, ui-trajectory, ...) declare
    // `persist: { name }` on createSnapshotStore/defineStore and expect it to
    // land in the page storage under exactly that key.
    return webStorage();
  }

  function persistKeyOf(spec) {
    var persist = spec && spec.persist;
    if (typeof persist === "string") return persist || null;
    if (persist && typeof persist === "object") {
      if (typeof persist.key === "string" && persist.key) return persist.key;
      if (typeof persist.name === "string" && persist.name) return persist.name;
    }
    return null;
  }

  function reportStorageError(error) {
    if (window.console) console.warn("[dshr-store] persistence failed:", error);
  }

  function shallowEqual(a, b) {
    if (Object.is(a, b)) return true;
    if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
    var aKeys = Object.keys(a);
    var bKeys = Object.keys(b);
    if (aKeys.length !== bKeys.length) return false;
    return aKeys.every(function (key) {
      return Object.prototype.hasOwnProperty.call(b, key) && Object.is(a[key], b[key]);
    });
  }

  function notifySubscribers(listeners, label) {
    var errors = [];
    for (var listener of Array.from(listeners || [])) {
      try {
        listener();
      } catch (error) {
        errors.push(error);
      }
    }
    if (errors.length > 0) {
      console.error("[dshr store] " + (label || "subscriber") + " failed", errors[0]);
    }
  }

  function createSnapshotStore(initial, spec) {
    var key = persistKeyOf(spec || {});
    var adapter = key === null ? null : storeStorage();
    var state = initial;
    var listeners = new Set();
    function notify() {
      listeners.forEach(function (listener) {
        try {
          listener();
        } catch (error) {
          console.error("[dshr-store] subscriber failed:", error);
        }
      });
    }
    function save() {
      if (!adapter) return;
      try {
        var pending = adapter.write(key, JSON.stringify(state === undefined ? null : state));
        if (pending && typeof pending.catch === "function") pending.catch(reportStorageError);
      } catch (error) {
        reportStorageError(error);
      }
    }
    if (adapter) {
      try {
        var raw = adapter.read(key);
        if (raw && typeof raw.then === "function") {
          // The opaque-frame bridge may answer asynchronously; hydrate as soon
          // as the snapshot arrives.
          raw.then(function (value) {
            if (typeof value !== "string" || value === "") return;
            try {
              state = JSON.parse(value);
              notify();
            } catch (error) {
              reportStorageError(error);
            }
          }).catch(reportStorageError);
        } else if (typeof raw === "string" && raw !== "") {
          state = JSON.parse(raw);
        }
      } catch (error) {
        reportStorageError(error);
      }
    }
    return {
      getSnapshot: function () {
        return state;
      },
      subscribe: function (listener) {
        if (typeof listener !== "function") return function () {};
        listeners.add(listener);
        return function () {
          listeners.delete(listener);
        };
      },
      set: function (next) {
        state = next;
        save();
        notify();
      },
      update: function (mutator) {
        var draft;
        try {
          draft = JSON.parse(JSON.stringify(state));
        } catch (error) {
          draft = Object.assign({}, state);
        }
        mutator(draft);
        state = draft;
        save();
        notify();
      },
      clearPersisted: function () {
        if (!adapter) return;
        try {
          var pending = adapter.remove(key);
          if (pending && typeof pending.catch === "function") pending.catch(reportStorageError);
        } catch (error) {
          reportStorageError(error);
        }
      },
    };
  }

  function defineStore(spec) {
    var shared = new Map();
    var baseKey = persistKeyOf(spec);
    // One storage key per scope: a session-scoped store keeps its own document,
    // exactly like the reference `persist` name plus the scope key.
    function storageKey(scopeKey) {
      if (!baseKey) return null;
      return scopeKey === undefined ? baseKey : baseKey + ":" + String(scopeKey);
    }
    function create(scopeKey) {
      var cacheKey = scopeKey === undefined ? "root" : String(scopeKey);
      if (shared.has(cacheKey)) return shared.get(cacheKey);
      var store = createSnapshotStore(spec.init());
      var actions = {};
      var key = storageKey(scopeKey);
      var adapter = key === null ? null : storeStorage();
      // A local mutation wins over a stored snapshot that arrives late: the
      // plugin already acted on its initial state.
      var dirty = false;
      var timer = null;
      function flush() {
        timer = null;
        if (!adapter) return;
        var snapshot;
        try {
          snapshot = JSON.stringify(store.getSnapshot());
        } catch (error) {
          reportStorageError(error);
          return;
        }
        try {
          var pending = adapter.write(key, snapshot);
          if (pending && typeof pending.catch === "function") pending.catch(reportStorageError);
        } catch (error) {
          reportStorageError(error);
        }
      }
      function schedule() {
        dirty = true;
        if (!adapter || timer !== null) return;
        timer = setTimeout(flush, STORE_WRITE_DELAY_MS);
      }
      function hydrate(value) {
        if (dirty || typeof value !== "string" || value === "") return;
        var parsed;
        try {
          parsed = JSON.parse(value);
        } catch (error) {
          reportStorageError(error);
          return;
        }
        if (parsed && typeof parsed === "object") store.set(parsed);
      }
      Object.keys(spec.actions || {}).forEach(function (name) {
        actions[name] = function () {
          var args = Array.prototype.slice.call(arguments);
          store.update(function (draft) {
            spec.actions[name].apply(null, [draft].concat(args));
          });
          schedule();
        };
      });
      var instance = {
        actions: actions,
        getSnapshot: store.getSnapshot,
        subscribe: store.subscribe,
        clearPersisted: function () {
          dirty = true;
          if (timer !== null) {
            clearTimeout(timer);
            timer = null;
          }
          if (!adapter) return;
          try {
            var pending = adapter.remove(key);
            if (pending && typeof pending.catch === "function") pending.catch(reportStorageError);
          } catch (error) {
            reportStorageError(error);
          }
        },
      };
      shared.set(cacheKey, instance);
      if (adapter) {
        try {
          var read = adapter.read(key);
          if (read && typeof read.then === "function") read.then(hydrate).catch(reportStorageError);
        } catch (error) {
          reportStorageError(error);
        }
      }
      return instance;
    }
    return { spec: spec, create: create };
  }

  window.__DSHR_MODULES__ = Object.assign(window.__DSHR_MODULES__ || {}, {
    "@deepseek-ai/dsh-client-store": {
      shallowEqual: shallowEqual,
      notifySubscribers: notifySubscribers,
      createSnapshotStore: createSnapshotStore,
      defineStore: defineStore,
    },
  });
})();

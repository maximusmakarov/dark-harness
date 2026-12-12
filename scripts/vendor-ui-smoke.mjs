#!/usr/bin/env node
/* Smoke test for the vendored official design-system runtime.
 *
 * Loads the same three pieces the server concatenates into the frame runtime
 * (vendor-ui-loader.js, the official client.js, vendor-ui-activate.js) in a
 * browser-shaped VM, and checks that the entry materializes under the React
 * build the runtime provides. It does not render components; the browser
 * conformance probe owns DOM behavior.
 */
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..');
const require = createRequire(import.meta.url);
const React = require(join(root, 'crates/server/assets/runtime/react-18.3.1.production.min.js'));

let ReactDOM;
try {
  ReactDOM = require(join(
    root,
    'crates/server/assets/runtime/react-dom-18.3.1.production.min.js',
  ));
} catch {
  // The UMD build resolves its bare `react` import through Node's package
  // resolution; the frame provides a real ReactDOM, but materialization only
  // needs the object to exist.
  ReactDOM = { createPortal: () => null, createRoot: () => ({ render() {} }) };
}

const sandbox = {
  console,
  setTimeout,
  clearTimeout,
  setInterval,
  clearInterval,
  queueMicrotask,
  Promise,
  Map,
  MessageChannel: globalThis.MessageChannel,
  MessagePort: globalThis.MessagePort,
  Set,
  Object,
  Array,
  JSON,
  Math,
  Date,
  Error,
  TypeError,
  Symbol,
  Reflect,
  Proxy,
  navigator: {
    userAgent: 'node',
    platform: 'node',
    clipboard: { writeText: async () => {} },
  },
  document: {
    createElement: () => ({
      setAttribute() {},
      appendChild() {},
      style: {},
      textContent: '',
    }),
    createTextNode: (text) => ({ textContent: text }),
    head: { appendChild() {} },
    body: { appendChild() {}, removeChild() {}, contains: () => false },
    querySelector: () => null,
    addEventListener() {},
    removeEventListener() {},
    documentElement: { dataset: {} },
  },
};
sandbox.window = sandbox;
sandbox.self = sandbox;
sandbox.globalThis = sandbox;
sandbox.window.addEventListener = () => {};
sandbox.window.removeEventListener = () => {};
sandbox.window.matchMedia = () => ({
  matches: false,
  addEventListener() {},
  removeEventListener() {},
  addListener() {},
  removeListener() {},
});
sandbox.window.localStorage = { getItem: () => null, setItem() {}, removeItem() {} };
sandbox.window.requestAnimationFrame = (callback) => setTimeout(callback, 0);
sandbox.window.cancelAnimationFrame = () => {};
sandbox.window.getComputedStyle = () => ({ getPropertyValue: () => '' });

const jsx = (type, props, key) => React.createElement(type, props, key);
sandbox.window.__DSHR_MODULES__ = {
  react: React,
  'react-dom': ReactDOM,
  'react/jsx-runtime': { jsx, jsxs: jsx, Fragment: React.Fragment },
  '@deepseek-ai/dsh-client-store': {
    createSnapshotStore: (initial) => ({
      getSnapshot: () => initial,
      subscribe: () => () => {},
      set() {},
    }),
  },
};

vm.createContext(sandbox);
vm.runInContext(
  readFileSync(join(root, 'crates/server/assets/runtime/vendor-ui-loader.js'), 'utf8'),
  sandbox,
  { filename: 'crates/server/assets/runtime/vendor-ui-loader.js' },
);
// The full runtime materializes the slot registry/renderer for the React shell;
// this unit smoke only needs the primitives, so register inert definitions.
vm.runInContext(
  `window.__ModuleLoader__.load({
     id: "@deepseek-ai/dsh-client-ui-slots",
     factory: function () { return { SlotCore: function () {} }; },
   });
   window.__ModuleLoader__.load({
     id: "@deepseek-ai/dsh-client-ui-renderer",
     factory: function () { return { SlotRegistry: function () {} }; },
   });`,
  sandbox,
);
for (const file of [
  'crates/server/assets/vendor/ui-react/client.react.js',
  'crates/server/assets/vendor/ui-react/client.react-jsx-runtime.js',
  'crates/server/assets/vendor/ui-react/client.react-dom.js',
  'crates/server/assets/vendor/ui-react/client.react-dom-client.js',
  'crates/server/assets/vendor/ui-react/client.react-virtual.js',
  'crates/server/assets/vendor/ui-react/client.rolldown-runtime.js',
  'crates/server/assets/vendor/ui-react/client.js',
  'crates/server/assets/vendor/ui-primitives/client.js',
  'crates/server/assets/runtime/vendor-ui-activate.js',
]) {
  vm.runInContext(readFileSync(join(root, file), 'utf8'), sandbox, { filename: file });
}

const ui = sandbox.window.__DSHR_VENDOR_UI__;
if (!ui || !ui.ready) {
  console.error('vendor ui did not materialize:', ui && ui.error);
  process.exit(1);
}
const exported = ui.exports;
for (const name of ['Button', 'Menu', 'MarkdownText', 'JsonBlock', 'Tooltip', 'Modal']) {
  if (typeof exported[name] === 'undefined') {
    console.error(`vendor ui is missing ${name}`);
    process.exit(1);
  }
}
const vendor = sandbox.window.__DSHR_MODULES__['@deepseek-ai/dsh-client-ui-primitives/vendor'];
const byDefault = sandbox.window.__DSHR_MODULES__['@deepseek-ai/dsh-client-ui-primitives'];
if (!vendor || byDefault !== vendor) {
  console.error('vendor ui did not publish the default module table entry');
  process.exit(1);
}
console.log(
  `vendor ui ok: ${Object.keys(exported).length} exports, ` +
    `${Object.keys(ui.registry).length} module registrations`,
);
// React 19's scheduler keeps timers alive in the VM; this is a unit smoke, so
// exit explicitly after the checks.
process.exit(0);

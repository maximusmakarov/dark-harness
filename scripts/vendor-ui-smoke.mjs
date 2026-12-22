#!/usr/bin/env node
/* Smoke test for the vendored official design-system runtime.
 *
 * Loads the same pieces the server concatenates into the frame runtime
 * (bootstrap, cordis, zod, vendor-ui-loader.js, every vendored ui-* client
 * bundle, vendor-ui-activate.js) in a browser-shaped VM, then materializes
 * the entry of every vendored ui-* package under the React build the runtime
 * provides. For every non-core feature package it also checks the plugin
 * half shape (`apply`, `inject`) and generates every stylesheet through the
 * module's `meta()` hook. It does not render components; the browser
 * conformance probe owns DOM behavior.
 */
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..');
const vendorDir = join(root, 'crates/server/assets/vendor');

// The 14 design-system core packages; every other vendored ui-* package is an
// official feature package (the FP-1 set plus settings-general and ui-tool).
const CORE_PACKAGES = new Set([
  'ui-primitives',
  'ui-react',
  'ui-theme',
  'ui-slots',
  'ui-renderer',
  'ui-layout',
  'ui-session',
  'ui-sidebar',
  'ui-workspace',
  'ui-conversation',
  'ui-chat',
  'ui-context-menu',
  'ui-shortcuts',
  'ui-responsive',
]);

const vendored = readdirSync(vendorDir)
  .filter((name) => name.startsWith('ui-'))
  .sort();
const featurePackages = vendored.filter((name) => !CORE_PACKAGES.has(name));
if (featurePackages.length !== 26) {
  console.error(
    `expected 26 vendored feature packages (24 FP-1 + settings-general + ui-tool), ` +
      `found ${featurePackages.length}: ${featurePackages.join(', ')}`,
  );
  process.exit(1);
}

const appendedStyles = [];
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
  TextEncoder,
  TextDecoder,
  navigator: {
    userAgent: 'node',
    platform: 'node',
    clipboard: { writeText: async () => {} },
  },
  document: {
    createElement: (tag) => ({
      tagName: tag,
      setAttribute() {},
      appendChild() {},
      style: {},
      textContent: '',
      innerHTML: '',
    }),
    createTextNode: (text) => ({ textContent: text }),
    head: {
      appendChild(node) {
        appendedStyles.push(node);
      },
      removeChild() {},
    },
    body: { appendChild() {}, removeChild() {}, contains: () => false },
    querySelector: () => null,
    querySelectorAll: () => [],
    addEventListener() {},
    removeEventListener() {},
    documentElement: { dataset: {}, style: {} },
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
sandbox.window.crypto = globalThis.crypto;
sandbox.window.__DSHR_MODULES__ = {};

vm.createContext(sandbox);
for (const file of [
  'crates/server/assets/runtime/bootstrap.js',
  'crates/server/assets/vendor/cordis/cordis.js',
  'crates/server/assets/vendor/zod/zod.js',
  'crates/server/assets/runtime/vendor-ui-loader.js',
]) {
  vm.runInContext(readFileSync(join(root, file), 'utf8'), sandbox, {
    filename: file,
  });
}

// Every client bundle registers itself with the vendor loader before the
// activation runs, exactly like the shell runtime concatenation.
for (const name of vendored) {
  const files =
    name === 'ui-react'
      ? [
          'client.react.js',
          'client.react-jsx-runtime.js',
          'client.react-dom.js',
          'client.react-dom-client.js',
          'client.react-virtual.js',
          'client.rolldown-runtime.js',
          'client.js',
        ]
      : ['client.js'];
  for (const file of files) {
    const relative = `crates/server/assets/vendor/${name}/${file}`;
    vm.runInContext(readFileSync(join(root, relative), 'utf8'), sandbox, {
      filename: relative,
    });
  }
}

const activation = 'crates/server/assets/runtime/vendor-ui-activate.js';
vm.runInContext(readFileSync(join(root, activation), 'utf8'), sandbox, {
  filename: activation,
});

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

// Every vendored package must materialize its entry under the host React 19
// runtime. The 24 feature packages must expose the official plugin half shape.
const failures = [];
let materialized = 0;
for (const name of vendored) {
  const id = '@deepseek-ai/dsh-client-' + name;
  const definition = ui.definition(id);
  if (!definition || definition.id !== id) {
    failures.push(`${name}: no vendor module definition`);
    continue;
  }
  let entry;
  try {
    entry = ui.materialize(id);
  } catch (error) {
    failures.push(`${name}: materialization failed: ${(error && error.message) || error}`);
    continue;
  }
  if (!entry || (typeof entry !== 'object' && typeof entry !== 'function')) {
    failures.push(`${name}: entry is not an object or function`);
    continue;
  }
  if (typeof entry.apply !== 'function' && !Array.isArray(entry.inject)) {
    failures.push(`${name}: entry has neither apply() nor inject[]`);
    continue;
  }
  if (!CORE_PACKAGES.has(name)) {
    if (typeof entry.apply !== 'function') {
      failures.push(`${name}: feature package has no apply()`);
      continue;
    }
    if (!Array.isArray(entry.inject)) {
      failures.push(`${name}: feature package has no inject[] list`);
      continue;
    }
  }
  if (typeof definition.meta === 'function') {
    try {
      const meta = definition.meta();
      const sheets = meta && meta.stylesheets ? Object.keys(meta.stylesheets).length : 0;
      if (sheets > 0) {
        const stylesheetsBefore = appendedStyles.length;
        ui.installStyles(definition);
        if (appendedStyles.length === stylesheetsBefore) {
          failures.push(`${name}: meta() stylesheets produced no style element`);
          continue;
        }
      }
    } catch (error) {
      failures.push(`${name}: meta()/styles failed: ${(error && error.message) || error}`);
      continue;
    }
  }
  materialized += 1;
}

if (failures.length > 0) {
  for (const failure of failures) console.error(`vendor ui FAIL ${failure}`);
  process.exit(1);
}
console.log(
  `vendor ui ok: ${Object.keys(exported).length} exports, ` +
    `${Object.keys(ui.registry).length} module registrations, ` +
    `${materialized} vendored package(s) materialized ` +
    `(${featurePackages.length} feature packages: ${featurePackages.join(', ')}), ` +
    `${appendedStyles.length} stylesheet(s) installed`,
);
// React 19's scheduler keeps timers alive in the VM; this is a unit smoke, so
// exit explicitly after the checks.
process.exit(0);

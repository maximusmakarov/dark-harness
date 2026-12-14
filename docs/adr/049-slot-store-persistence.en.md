[Русский](049-slot-store-persistence.md) | English

# 049. The `persist` slot-store is stored in the shell's page storage

- **Status:** Accepted
- **Date:** 2026-12-08
- **Affects:** the client-half bridge (v1.2), `@deepseek-ai/dsh-client-store`, C3.2

## Context

Since C3.1 (rounds 98–101) the shared runtime publishes `@deepseek-ai/dsh-client-store`: `createSnapshotStore`/`defineStore`/`shallowEqual`. The reference contract `packages/client/store` includes `persist` — a store declares a key and survives reload — but in dshr the key was accepted and ignored, and `clearPersisted` was a no-op.

The reason is client-half isolation: the frame lives in a sandboxed iframe without `allow-same-origin`, i.e. with an opaque origin. `localStorage`/`IndexedDB` are unavailable in it (SecurityError), and granting `allow-same-origin` is not allowed — it breaks the boundary the whole bridge rests on (ADR-013 §5).

## Decision

1. **Storage is on the shell side.** The frame never gets access to storage: the bridge publishes the adapter `window.__DSHR_STORAGE__` (`read`/`write`/`remove`, promises), and `defineStore` calls it when `persist` is declared.
2. **Transport is the existing envelope.** The frame sends `store` with `op`/`store_key`/`value`/`id` in the same `ns: "dshr-client"` envelope v1.2; the shell replies with `store-result` **addressed to the asking frame** (`event.source`), the way `config-form-snapshot` and `action-result` already do — a plugin can have several frames alive at once.
3. **Key and validation are in the shell.** The document is stored in `localStorage` under `dshr.store.<plugin>.<key>`; the store's scope-key becomes a suffix (`<key>:<scope>`). The shell rejects empty, too long (128/256 bytes) and control-character names, limits the value to 64 KiB, and returns a storage error to the plugin instead of crashing the frame.
4. **Semantics match reference `persist`, but asynchronous.** Hydration does not block `create()`: the handle immediately yields the `init()` state, applies the snapshot when it arrives, and yields to a local mutation (dirty flag). Writes are debounced by 120 ms, `clearPersisted()` removes the key and cancels a pending write. Without `persist` or without an adapter, behavior is unchanged.

## Alternatives

- **`allow-same-origin` in the frame** — gives plugins `localStorage` "like in DSH", but removes opaque-origin isolation: a shared DOM context with the shell and its cookies/token. Rejected.
- **Files on the server** (`<home>/cordis/stores/<plugin>/<key>.json`) — survives browser and profile changes, but adds a route, authorization and disk writes for plugin UI state; possible later when transferring between clients is needed.
- **An in-memory map in the shell** — does not survive a page reload, so it does not solve the task; rejected.

## Consequences

- The store survives reload and app restart, but is tied to the browser profile, not to the session or home: a different browser sees an empty store.
- The plugin name is taken from the frame's envelope, so a frame can access another plugin's keys — exactly the same trust as browser `configForms`; there is no separate per-plugin barrier and it would require a capability in the path.
- `immer` patches are still not replayed: the draft is a plain deep copy.
- The shared runtime artifact grew to 1,247,542 bytes (`bootstrap.js` 4,216 → 7,397 bytes), `checksums.txt` was updated, `dist` was rebuilt.

[Русский](041-c-full-decision.md) | English

# 041. C-full: decision on full React compatibility

- **Status:** Superseded by [042](042-c-full-phase.en.md) (16.11.2026): C-lite/C1/C1.1/C2 are closed; C-full is separated into a separate phase C5 with its own plan
- **Date:** 15.11.2026
- **Related:** [013](013-cordis-compat.en.md) §5–6, [040](040-react-client-half.en.md)

## Context

[ADR-040](040-react-client-half.en.md) left **C-full** open: the full `@deepseek-ai/dsh-client-ui-*` design system, SlotMap semantics (`ownerProps`/framework-hooks/cardinality/scope/chain/hoc), React context and shell state, composition between plugins, host services `pluginManager`/`settings`, and streaming. After rounds 79–87, C-lite, C1, C1.1, and C2 are implemented, and factual data has accumulated about where the "cheap" and "expensive" boundary lies.

## What already works (facts, not estimates)

| Layer | State | Evidence |
|---|---|---|
| React slot components | yes: `ctx.slots.register(entry, Component)`, memo/forwardRef, keyed, error boundary | bridge harness 87, smoke |
| host-state/hooks | `theme`/`wide`/`session`/`sessions`, `useTheme`/`useSession`/`useSessions`/`useHostState`, `ctx.get('sessions')` | C-lite |
| design-system shim | 30+ exports (components/icons+Proxy/hooks/clipboard) based on real imports | C2, 176,725 bytes of runtime |
| host HTTP routes | yes: loopback sidecar + allowlist proxy, exact/prefix, CORS, limits, status, MCP noise filter, loopback-only LAN | C1 + hardening |
| sessions/projections services | yes, via snapshot (≤5 s latency, simplified projection) | C1.1 |
| conformance | **n=11** real MIT plugins (target 8–12 reached) | smoke 80/80 at decision time |

## What remains in C-full and why it is a separate phase

1. **Full design system** (`@deepseek-ai/dsh-client-ui-*`): exact visual tokens, compound components, themes/animations. This is not "N more features" but reproducing a closed UI package: you need either an official package or a multiple widening of the shim (each component is a separate semantics).
2. **SlotMap semantics**: `ownerProps`, cardinality/scope/chain/hoc, framework-hooks (chat/composer/queue). It requires reverse-engineering the DSH slot contract from real plugins: there are few such plugins in the set so far, and the spec is not public. Forecast: 2–4 weeks for just a PoC of one slot family + the risk of wrong semantics.
3. **React context/shell state**: currently the shell is Leptos; passing React Context from the DSH shell is impossible without a React shell. The practical path is a custom React provider with the reference API (theme/session/slots), i.e. a subset with no parity guarantee.
4. **Host services `pluginManager`/`settings`**: needed for the UI of real plugin-management plugins (conformance `dsh-plugin-debugging`/`dsh-plugin-studio` activate, but their panels are not mounted). Achievable via the same bridge mechanism as C1.1, but requires designing the API of these services.
5. **Streaming/SSE/WebSocket** through plugin routes: a streaming proxy is needed; there are no exact consumer plugins in the set yet.

## Decision

1. **We are not doing C-full now** in full. We stop at the current scope: C-lite + C1 + C1.1 + C2 cover "the ecosystem works for simple UI plugins" and "real plugins get data".
2. Further steps — **on demand and pointwise**, each as a separate increment:
   - host services `pluginManager`/`settings` (the cheapest and most visible next step: closes 2 plugins in the set);
   - a SlotMap PoC of one slot family (e.g. `conversation.*`), if a real plugin appears that needs ownerProps;
   - a streaming proxy — only when a plugin appears that does not work without it;
   - the full design system — only when an official package/license or a visual parity requirement appears.
3. **Criterion for returning to C-full:** ≥3 real plugins in the set stop working because items 1–5 are missing (currently there are none: all 11 either work or degrade gracefully).

## Consequences

- ADR-040 remains **Proposed** for C-full; the implemented tiers (B-PoC, C-lite, C1, C1.1, C2) are considered accepted and recorded in it.
- The "C-full" tech debt in TECH-DEBT remains Deferred with a link to this ADR and a list of pointwise candidates.
- No promise of full compatibility with DSH UI plugins: the documented scope is 11 conformance plugins and the listed capabilities.

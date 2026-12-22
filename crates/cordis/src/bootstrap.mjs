// dshr Cordis sidecar: exposes a JS plugin's ctx.tool() registrations as MCP.
import readline from "node:readline";
import path from "node:path";
import fs from "node:fs/promises";
import http from "node:http";
import { createHash, randomBytes } from "node:crypto";
import { pathToFileURL, fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const entry = process.argv[2];
const root = path.resolve(process.env.DSHR_CORDIS_ROOT || process.cwd());
// Identity for the settings namespace: the plugin package, not the workspace
// that happens to contain it (a file plugin may sit in a subdirectory).
const packageDir = path.resolve(process.env.DSHR_CORDIS_PACKAGE_DIR || root);
// Created early because the settings document is loaded synchronously at boot.
const require = createRequire(path.resolve(root, entry));
const tools = new Map();
const eventListeners = new Map();
const promptSections = [];
const grants = (() => {
  try {
    return JSON.parse(process.env.DSHR_CORDIS_GRANTS || "{}");
  } catch {
    return {};
  }
})();
const extraRead = (grants.read || []).map((entry) => path.resolve(root, entry));
const extraWrite = (grants.write || []).map((entry) => path.resolve(root, entry));

function within(name, roots) {
  const absolute = path.resolve(root, name);
  if (absolute === root || absolute.startsWith(root + path.sep)) return true;
  return roots.some(
    (allowed) => absolute === allowed || absolute.startsWith(allowed + path.sep),
  );
}

function confined(name, roots = []) {
  const absolute = path.resolve(root, name);
  if (!within(name, roots)) {
    throw new Error(`path escapes the workspace: ${name}`);
  }
  return absolute;
}

// stdout is the MCP channel. Real plugins log with `console.log` (dsh-plugin-notify
// does), which used to corrupt the protocol; route everything that is not a
// JSON-RPC frame to stderr instead.
const rawStdoutWrite = process.stdout.write.bind(process.stdout);
process.stdout.write = (chunk, encoding, callback) => {
  const text =
    typeof chunk === "string"
      ? chunk
      : Buffer.isBuffer(chunk)
        ? chunk.toString("utf8")
        : String(chunk);
  if (text.trimStart().startsWith("{")) return rawStdoutWrite(chunk, encoding, callback);
  return process.stderr.write(chunk, encoding, callback);
};
for (const method of ["log", "info", "debug", "warn", "trace"]) {
  console[method] = (...args) => console.error(...args);
}

function addTool(definition) {
  const name = definition && definition.name;
  if (typeof name !== "string" || name.length === 0) {
    throw new Error("tool.name is required");
  }
  // DSH host tools come from `defineTool` (`parameters`/`execute`), while dshr
  // plugins use `inputSchema`/`handler`; accept either shape.
  const isDshShape = typeof definition.handler !== "function" && typeof definition.execute === "function";
  const handler = definition.handler ?? definition.execute;
  if (typeof handler !== "function") {
    throw new Error(`tool ${name}: handler is required`);
  }
  const schema = definition.inputSchema ?? definition.parameters ?? { type: "object" };
  tools.set(name, {
    name,
    description: definition.description || "",
    inputSchema: schema && Object.keys(schema).length > 0 ? schema : { type: "object" },
    handler: isDshShape
      ? (args) => definition.execute(args, { agent: hostAgentForExec(args && args.agent) })
      : handler,
  });
}

/// Rebuild the minimal live Agent facades that DSH `defineTool` handlers read
/// from their second `exec` argument. The host only knows metadata for an
/// Agent, but that is enough for deterministic tools such as AgentTeams'
/// `agent_teams_status` and create (workspace = session.header.cwd).
function hostAgentForExec(descriptor) {
  const id =
    descriptor && typeof descriptor.id === "string"
      ? descriptor.id
      : descriptor && typeof descriptor.sessionId === "string"
        ? descriptor.sessionId
        : undefined;
  if (!id) return undefined;
  const session = hostSessions.find((candidate) => candidate.id === id);
  const live = hostAgents.find((candidate) => candidate.id === id);
  const header = session && session.header ? session.header : {};
  return {
    ...(live || { id }),
    id,
    session,
    options: {
      provider: header.provider,
      model: header.model,
      subagentDepth: Number(header.delegationDepth) || 0,
    },
  };
}

// ---------------------------------------------------------------------------
// Host HTTP routes (C1): DSH host halves call
//   ctx.inject(['webServer'], (scope) => scope.webServer.register({ name, kind, path, handler }))
// with a plain Node `(req, res)` handler. The sidecar runs a loopback-only HTTP
// server, and the dshr server proxies only the registered paths to it.
// ---------------------------------------------------------------------------
let httpServer = null;
let httpPort = 0;
// Reference `registerUpgrade` table: exact-path protocol owners. A WebSocket (or
// any upgrade) route owns negotiation and the raw socket; dshr tunnels the
// upgraded connection to the sidecar and never parses the protocol itself.
const upgradeRoutes = new Map();
// Reference webServer owns exactly one fallback seat (the shipped composition
// puts the SPA dist server there). A second registration throws.
let fallbackHandler = null;
let fallbackAuth = "required";
const httpToken = randomBytes(16).toString("hex");
// Paths that collide with the dshr HTTP API/embedded UI must never be proxied.
const reservedPrefixes = [
  "/v1",
  "/dshr",
  "/openapi",
  "/manifest.webmanifest",
  "/style.css",
  "/icon-192.png",
  "/icon-512.png",
];

function validRoutePath(candidate) {
  if (typeof candidate !== "string" || candidate.length === 0 || candidate.length > 400) return false;
  // Reference contract: an absolute pathname with no trailing slash, query or
  // hash. "/" itself is the fallback seat, not a named route.
  if (!candidate.startsWith("/") || candidate === "/") return false;
  if (candidate.endsWith("/") || candidate.includes("?") || candidate.includes("#")) return false;
  if (candidate.includes("..")) return false;
  return !reservedPrefixes.some(
    (prefix) => candidate === prefix || candidate.startsWith(prefix + "/"),
  );
}

// Reference webServer route auth: `anonymous`, `required` (default) or `deny`.
// A request-time selector cannot cross the sidecar boundary, so it falls back to
// the safe default (`required`) rather than silently opening the route.
function authPolicy(route) {
  const auth = route && typeof route === "object" ? route.auth : undefined;
  if (auth === "anonymous" || auth === "required" || auth === "deny") return auth;
  return "required";
}

function ensureHttpServer() {
  if (httpServer) return;
  httpServer = http.createServer(async (req, res) => {
    if (req.headers["x-dshr-sidecar-token"] !== httpToken) {
      res.writeHead(403, { "content-type": "application/json" });
      res.end(JSON.stringify({ ok: false, error: "forbidden" }));
      return;
    }
    let route;
    try {
      const pathname = new URL(req.url || "/", "http://127.0.0.1").pathname;
      // Exact routes win; a `kind: "prefix"` route matches itself and children,
      // longest prefix first (DSH asset/sub-path routes).
      route = webRoutes.exact.get(pathname);
      if (!route) {
        let best = null;
        for (const candidate of webRoutes.prefix.values()) {
          const matches = pathname === candidate.path || pathname.startsWith(candidate.path + "/");
          if (matches && (best === null || candidate.path.length > best.path.length)) {
            best = candidate;
          }
        }
        route = best || undefined;
      }
    } catch {
      route = undefined;
    }
    if (!route) {
      if (fallbackHandler === null) {
        res.writeHead(404, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: false, error: "no such plugin route" }));
        return;
      }
      try {
        await fallbackHandler(req, res);
      } catch (error) {
        if (!res.headersSent) {
          res.writeHead(500, { "content-type": "application/json" });
          res.end(JSON.stringify({ ok: false, error: String(error?.message ?? error) }));
        } else if (!res.writableEnded) {
          res.end();
        }
      }
      return;
    }
    try {
      await route.handler(req, res);
    } catch (error) {
      if (!res.headersSent) {
        res.writeHead(500, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: false, error: String(error?.message ?? error) }));
      } else if (!res.writableEnded) {
        res.end();
      }
    }
  });
  httpServer.on("listening", () => {
    httpPort = httpServer.address().port;
  });
  httpServer.keepAliveTimeout = 5_000;
  httpServer.on("upgrade", (req, socket, head) => {
    const refuse = (status) => {
      try {
        socket.end(`HTTP/1.1 ${status}\r\nConnection: close\r\n\r\n`);
      } catch (error) {
        void error;
      }
      socket.destroy();
    };
    if (req.headers["x-dshr-sidecar-token"] !== httpToken) {
      refuse("403 Forbidden");
      return;
    }
    let route;
    try {
      route = upgradeRoutes.get(new URL(req.url || "/", "http://127.0.0.1").pathname);
    } catch (error) {
      void error;
      refuse("400 Bad Request");
      return;
    }
    if (!route) {
      refuse("404 Not Found");
      return;
    }
    try {
      Promise.resolve(route.handler(req, socket, head)).catch((error) => {
        console.error("[dshr-sidecar] upgrade handler failed:", error);
        socket.destroy();
      });
    } catch (error) {
      console.error("[dshr-sidecar] upgrade handler failed:", error);
      socket.destroy();
    }
  });
  httpServer.requestTimeout = 30_000;
  // A sandbox network policy of `deny` (default on Windows AppContainer) or a
  // busy loopback port makes listen fail asynchronously. Keep the sidecar and
  // its tools alive; plugins that need host routes degrade with a diagnostic.
  httpServer.on("error", (error) => {
    console.error("[dshr-sidecar] plugin HTTP server unavailable:", error?.message ?? error);
  });
  httpServer.listen(0, "127.0.0.1");
}

// Reference-shaped route tables: exact and prefix are independent namespaces,
// and a duplicate (kind, path) is a composition error, not an override.
const webRoutes = { exact: new Map(), prefix: new Map() };
let bridgeTarget = null;

function readBridgeTarget() {
  if (bridgeTarget) return bridgeTarget;
  try {
    const parsed = JSON.parse(require("node:fs").readFileSync(hostBridgeFile, "utf8"));
    if (parsed && typeof parsed.url === "string") bridgeTarget = parsed;
  } catch {
    bridgeTarget = null;
  }
  return bridgeTarget;
}

const webServer = {
  register: (route) => {
    if (!route || typeof route !== "object" || typeof route.handler !== "function") {
      throw new Error("webServer.register: handler is required");
    }
    if (!validRoutePath(route.path)) {
      throw new Error(`webserver: invalid route path "${route.path}"`);
    }
    const kind = route.kind || "exact";
    if (kind !== "exact" && kind !== "prefix") {
      throw new Error(`webserver: unsupported route kind "${kind}"`);
    }
    const table = webRoutes[kind];
    if (table.has(route.path)) {
      throw new Error(`webserver: duplicate ${kind} route "${route.path}"`);
    }
    table.set(route.path, { ...route, kind, name: route.name || route.path, auth: authPolicy(route) });
    ensureHttpServer();
    return function unregister() {
      table.delete(route.path);
    };
  },
  // Reference introspection: the origin local clients use. The sidecar serves
  // loopback from its own listener, but the dshr server origin is what host
  // halves need (e.g. for absolute URLs), so it comes from the host bridge file.
  getOrigin: () => {
    const target = readBridgeTarget();
    if (!target) throw new Error("webserver: origin read before the host bridge is available");
    return target.url;
  },
  get port() {
    const target = readBridgeTarget();
    if (!target) return undefined;
    try {
      return Number(new URL(target.url).port);
    } catch {
      return undefined;
    }
  },
  get protocol() {
    const target = readBridgeTarget();
    try {
      return target ? new URL(target.url).protocol : "http:";
    } catch {
      return "http:";
    }
  },
  // Reference `registerFallback`: one owner for every unmatched request. The
  // handler receives the normal Node (req, res) pair; dshr only proxies paths it
  // does not reserve for its own API/UI.
  registerFallback: (fallback) => {
    if (fallbackHandler !== null) {
      throw new Error("webserver: fallback already registered");
    }
    const handler =
      typeof fallback === "function"
        ? fallback
        : fallback && typeof fallback.handler === "function"
          ? fallback.handler
          : null;
    if (handler === null) throw new Error("webServer.registerFallback: handler is required");
    fallbackHandler = handler;
    fallbackAuth = authPolicy(fallback);
    ensureHttpServer();
    return function unregister() {
      if (fallbackHandler === handler) {
        fallbackHandler = null;
        fallbackAuth = "required";
      }
    };
  },
  // Reference `registerUpgrade`: an exact-path socket protocol owner (the route
  // owns negotiation and the socket). Duplicate paths throw, like routes.
  registerUpgrade: (route) => {
    if (!route || typeof route !== "object" || typeof route.handler !== "function") {
      throw new Error("webServer.registerUpgrade: handler is required");
    }
    if (!validRoutePath(route.path)) {
      throw new Error(`webserver: invalid upgrade route path "${route.path}"`);
    }
    if (upgradeRoutes.has(route.path)) {
      throw new Error(`webserver: duplicate upgrade route "${route.path}"`);
    }
    upgradeRoutes.set(route.path, { ...route, name: route.name || route.path, auth: authPolicy(route) });
    ensureHttpServer();
    return function unregister() {
      upgradeRoutes.delete(route.path);
    };
  },
};

// DSH credential seam: environment only (the sidecar inherits the harness env).
const credentialsService = {
  resolve: async (name) => {
    const value = process.env[name];
    return typeof value === "string" && value.trim() !== "" ? { value: value.trim() } : null;
  },
};

// ---------------------------------------------------------------------------
// C1.1 host bridge: the server publishes `{url, token}` in
// <home>/cordis/host.json and serves /v1/internal/session-snapshot. The sidecar
// translates that payload into the DSH-shaped `sessions`/`sessionProjections`
// services that design-system plugins resolve lazily in their route handlers.
// A snapshot (not a live proxy) keeps the service methods synchronous; it is
// refreshed every few seconds, so usage data can lag by that refresh interval.
// ---------------------------------------------------------------------------
const hostBridgeFile = process.env.DSHR_HOST_BRIDGE || "";
let hostSessions = [];

function sessionEventTime(raw, fallback) {
  const parsed = Date.parse(raw?.at ?? raw?.time);
  return Number.isFinite(parsed) ? parsed : fallback;
}

function usageFromSnapshot(rawUsage) {
  const usage = rawUsage && typeof rawUsage === "object" ? rawUsage : {};
  return {
    inputTokens: Number(usage.input_tokens ?? usage.inputTokens) || 0,
    outputTokens: Number(usage.output_tokens ?? usage.outputTokens) || 0,
    cacheReadTokens:
      Number(usage.cache_read_input_tokens ?? usage.cacheReadTokens) || 0,
    cacheWriteTokens:
      Number(usage.cache_creation_input_tokens ?? usage.cacheWriteTokens) || 0,
  };
}

/// One redacted journal event from the server → DSH-shaped SessionEvent
/// (`{type, seq, time, data}`). Message content is only the bounded preview the
/// server chose to send; full prompts, messages and tool results never exist in
/// the sidecar.
function dshEventFromRedacted(raw, createdMs) {
  const type = typeof raw?.type === "string" ? raw.type : "plugin:dshr/unknown";
  const seq = Number.isFinite(Number(raw?.seq)) ? Number(raw.seq) : 0;
  const time = sessionEventTime(raw, createdMs);
  const data = {};
  if (raw?.turn_id !== undefined && raw?.turn_id !== null) data.turnId = String(raw.turn_id);
  if (raw?.turn !== undefined && raw?.turn !== null) data.turn = Number(raw.turn);
  switch (type) {
    case "session/created":
      data.provider = raw.provider ?? "";
      data.model = raw.model ?? "";
      data.cwd = raw.cwd ?? "";
      break;
    case "user/message":
      data.content =
        typeof raw.preview === "string" && raw.preview !== ""
          ? [{ type: "text", text: raw.preview }]
          : [];
      data.source =
        raw.source && typeof raw.source === "object" ? raw.source : { kind: "user" };
      break;
    case "assistant/message":
      data.message = {
        role: "assistant",
        content:
          typeof raw.preview === "string" && raw.preview !== ""
            ? [{ type: "text", text: raw.preview }]
            : [],
      };
      data.usage = usageFromSnapshot(raw.usage);
      data.latencyMs = Number(raw.latency_ms ?? raw.latencyMs) || 0;
      data.stopReason = raw.stop_reason ?? raw.stopReason ?? null;
      data.toolCalls = Array.isArray(raw.tool_calls)
        ? raw.tool_calls.map((call) => ({
            callId: call?.call_id ?? call?.callId ?? null,
            name: call?.name ?? null,
          }))
        : [];
      break;
    case "tool/result":
      data.callId = raw.tool_call_id ?? raw.callId ?? null;
      data.name = raw.name ?? null;
      data.isError = Boolean(raw.is_error ?? raw.isError);
      break;
    case "turn/end":
      data.reason = raw.reason ?? null;
      break;
    case "compaction":
      data.replacedUntilSeq = raw.replaced_until_seq ?? raw.replacedUntilSeq ?? null;
      break;
    case "request/context":
      data.model = raw.model ?? raw.data?.model ?? null;
      break;
    case "session/title":
      data.title = raw.title ?? raw.data?.title ?? null;
      break;
    default:
      // Legacy/plugin records keep only scalar metadata; content-bearing keys
      // are never copied.
      for (const [key, value] of Object.entries(raw ?? {})) {
        if (
          ["seq", "type", "at", "time", "turn", "turn_id", "preview", "content"].includes(key)
        ) {
          continue;
        }
        if (
          typeof value === "string" ||
          typeof value === "number" ||
          typeof value === "boolean" ||
          value === null
        ) {
          data[key] = value;
        }
      }
  }
  return {
    type,
    seq,
    time,
    at: new Date(time).toISOString(),
    data,
  };
}

/// Older servers only sent aggregate snapshot fields. Synthesize an equivalent
/// redacted log so sessions keep folding in that case; the live server sends
/// the complete journal-derived `events` array.
function legacyEventsFromSnapshot(raw, createdMs) {
  const descriptors = [];
  const outline = Array.isArray(raw.turn_outline) ? raw.turn_outline : [];
  for (const entry of outline) {
    const seq = Number(entry?.seq) || 0;
    descriptors.push({
      seq,
      order: 0,
      raw: {
        seq,
        type: "turn/start",
        at: raw.created_at,
        turn: Number(entry?.turn),
        turn_id: entry?.turn_id ?? `turn-${entry?.turn}`,
        prompt: typeof entry?.prompt === "string" ? entry.prompt : "",
        response: typeof entry?.response === "string" ? entry.response : "",
      },
    });
  }
  const usageEvents = Array.isArray(raw.usage_events) ? raw.usage_events : [];
  for (const event of usageEvents) {
    const seq = Number(event?.seq) || 0;
    descriptors.push({
      seq,
      order: 1,
      raw: {
        seq,
        type: "assistant/message",
        at: event?.at ?? raw.created_at,
        turn_id: event?.turn,
        usage: event,
        latency_ms: event?.latency_ms,
        preview: "",
      },
    });
  }
  descriptors.sort((left, right) => left.seq - right.seq || left.order - right.order);
  let previousSeq = 0;
  for (const descriptor of descriptors) {
    if (descriptor.seq <= previousSeq) descriptor.seq = previousSeq + 1;
    previousSeq = descriptor.seq;
    descriptor.raw.seq = descriptor.seq;
  }
  const lastSeq = Number.isFinite(Number(raw.last_seq)) ? Number(raw.last_seq) : -1;
  if (lastSeq > previousSeq) {
    descriptors.push({
      seq: lastSeq,
      order: 2,
      raw: {
        seq: lastSeq,
        type: "plugin:dshr/snapshot",
        at: raw.created_at,
      },
    });
  }
  return descriptors.map((entry) => entry.raw);
}

function dshSessionFromSnapshot(raw) {
  const createdMs = Number.isFinite(Date.parse(raw.created_at)) ? Date.parse(raw.created_at) : 0;
  const redacted = Array.isArray(raw.events)
    ? raw.events
    : legacyEventsFromSnapshot(raw, createdMs);
  const log = redacted
    .map((event) => dshEventFromRedacted(event, createdMs))
    .sort((left, right) => left.seq - right.seq);
  const lastSeq = Number.isFinite(Number(raw.last_seq))
    ? Number(raw.last_seq)
    : (log.at(-1)?.seq ?? -1);
  const thread = {
    parentSession: typeof raw.parent_session === "string" ? raw.parent_session : null,
    rootSession: typeof raw.root_session === "string" ? raw.root_session : raw.id,
    origin: typeof raw.origin === "string" ? raw.origin : null,
    delegationDepth: Number(raw.delegation_depth) || 0,
    children: [],
  };
  const header = {
    id: raw.id,
    createdAt: createdMs,
    title: raw.title || "",
    cwd: typeof raw.cwd === "string" ? raw.cwd : undefined,
    model: typeof raw.model === "string" ? raw.model : undefined,
    parentSession: thread.parentSession ?? undefined,
    origin: thread.origin ?? undefined,
    delegationDepth: thread.delegationDepth,
    isSeeded: Boolean(raw.parent_session) && !raw.origin,
  };
  const events = log;
  const session = {
    id: raw.id,
    header,
    log,
    events,
    // Reference ReadonlySessionData cursor: one past the last event seq, so
    // `cursorBefore(seq)` is the last event's seq (-1 for an empty log).
    seq: lastSeq + 1,
    lastSeq,
    inheritedEventCount: 0,
    thread,
    readonlyView() {
      return session;
    },
    snapshotEvents(fromSeq = 0, toSeqExclusive = Number.POSITIVE_INFINITY) {
      return events
        .filter((event) => event.seq >= fromSeq && event.seq < toSeqExclusive)
        .map((event) => cloneProjectionValue(event));
    },
    eventAt(seq) {
      return events.find((event) => event.seq === Number(seq));
    },
    readEvents(fromSeq = 0, toSeqExclusive = Number.POSITIVE_INFINITY) {
      return Promise.resolve(session.snapshotEvents(fromSeq, toSeqExclusive));
    },
  };
  return session;
}

function applyProjectionSessions(previousSessions, nextSessions) {
  projectionRegistry.sync(previousSessions, nextSessions);
}

function rebuildThreadLinks(sessions = hostSessions) {
  const byParent = new Map();
  for (const session of sessions) {
    const parent = session.thread?.parentSession;
    if (typeof parent !== "string" || parent === "") continue;
    const children = byParent.get(parent) ?? [];
    children.push(session.id);
    byParent.set(parent, children);
  }
  for (const session of sessions) {
    if (session.thread) {
      session.thread.children = [...(byParent.get(session.id) ?? [])];
    }
  }
}

async function readHostBridge() {
  if (!hostBridgeFile) return null;
  try {
    const text = await fs.readFile(hostBridgeFile, "utf8");
    const bridge = JSON.parse(text);
    if (!bridge || typeof bridge.url !== "string" || typeof bridge.token !== "string") return null;
    return bridge;
  } catch {
    return null;
  }
}

/// Fetch internal host JSON with the per-run token. Throws on a missing
/// bridge or non-2xx response so callers can keep their own best-effort catch.
async function hostFetchJson(path, init) {
  const bridge = await readHostBridge();
  if (!bridge) throw new Error("host bridge is unavailable");
  const response = await fetch(bridge.url + path, {
    ...init,
    headers: {
      "x-dshr-internal-token": bridge.token,
      ...(init?.headers ?? {}),
    },
    signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) throw new Error(`host HTTP ${response.status}`);
  return response.json();
}

async function refreshHostSessions() {
  try {
    const payload = await hostFetchJson("/v1/internal/session-snapshot");
    if (!payload || !Array.isArray(payload.sessions)) return;
    const previous = hostSessions;
    const next = payload.sessions.map(dshSessionFromSnapshot);
    rebuildThreadLinks(next);
    hostSessions = next;
    applyProjectionSessions(previous, next);
  } catch {
    // The server may not be listening yet (bridge file is absent/stale); the
    // feed loop retries, and plugins see an empty session list until it succeeds.
  }
}

let hostAgents = [];
let hostAgentsRevision = -1;

/// Round 121: hydrate the live agent tree from the host server.
async function refreshHostAgents() {
  try {
    const payload = await hostFetchJson("/v1/internal/agents");
    if (!payload || !Array.isArray(payload.agents)) return;
    applyHostAgents(payload.agents, Number(payload.revision ?? 0));
  } catch {
    // The server may not be listening yet; the poll loop retries.
  }
}

/// Replaces the agent list and emits creation/disposal edges for the diff.
function applyHostAgents(next, revision) {
  if (revision === hostAgentsRevision) return;
  hostAgentsRevision = revision;
  const normalise = (agent) => ({
    ...agent,
    parentId: agent.parent_id ?? agent.parentId,
    rootId: agent.root_id ?? agent.rootId,
    sessionId: agent.session_id ?? agent.sessionId,
  });
  const previous = new Map(hostAgents.map((agent) => [agent.id, agent]));
  const updated = next.map(normalise);
  const current = new Map(updated.map((agent) => [agent.id, agent]));
  hostAgents = updated;
  for (const agent of current.values()) {
    if (!previous.has(agent.id)) emitAgentEvent("agent/created", agent);
  }
  for (const agent of previous.values()) {
    if (!current.has(agent.id)) emitAgentEvent("agent/disposed", agent);
  }
}

function emitAgentEvent(name, agent) {
  // `ctx` is defined below; the poll loop only starts after it exists.
  if (typeof ctx === "undefined" || typeof ctx.emit !== "function") return;
  ctx.emit(name, agent);
}

async function runAgentFeed() {
  for (;;) {
    await refreshHostAgents();
    await hostFeedDelay(2000);
  }
}

/// C5.3: replaces or prepends one session from the live feed (same shape as the
/// snapshot entry, so projections re-derive exactly as after a hydration).
function mergeHostSession(raw) {
  const entry = dshSessionFromSnapshot(raw);
  const previous = hostSessions;
  const index = hostSessions.findIndex((item) => item.id === entry.id);
  const next = [...hostSessions];
  if (index >= 0) next[index] = entry;
  else next.unshift(entry);
  rebuildThreadLinks(next);
  hostSessions = next;
  applyProjectionSessions(previous, next);
}

function parseSseFrame(frame) {
  let event = "message";
  const data = [];
  for (const line of frame.split("\n")) {
    if (line.startsWith("event:")) event = line.slice(6).trim();
    else if (line.startsWith("data:")) data.push(line.slice(5).trim());
  }
  return { event, data: data.join("\n") };
}

async function streamHostSessions(bridge) {
  const response = await fetch(bridge.url + "/v1/internal/session-events", {
    headers: {
      "x-dshr-internal-token": bridge.token,
      accept: "text/event-stream",
    },
  });
  if (!response.ok || !response.body) throw new Error("session feed " + response.status);
  const decoder = new TextDecoder();
  let buffer = "";
  for await (const chunk of response.body) {
    buffer += decoder.decode(chunk, { stream: true });
    let boundary = buffer.indexOf("\n\n");
    while (boundary >= 0) {
      const frame = buffer.slice(0, boundary);
      buffer = buffer.slice(boundary + 2);
      const { event, data } = parseSseFrame(frame);
      if (event === "resync") {
        await refreshHostSessions();
      } else if (event === "session" && data !== "") {
        try {
          const payload = JSON.parse(data);
          if (payload && payload.session) mergeHostSession(payload.session);
        } catch {
          // A malformed frame is skipped; the next event or a resync repairs it.
        }
      }
      boundary = buffer.indexOf("\n\n");
    }
  }
}

// Sleeps without keeping the sidecar process alive: an unref'd timer does not
// hold the event loop, so stdin close still shuts the sidecar down.
function hostFeedDelay(ms) {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);
    if (typeof timer.unref === "function") timer.unref();
  });
}

/// Keeps the session list live: subscribe to the server feed, and on any failure
/// re-hydrate from the snapshot before reconnecting (a 404 from an older server
/// degrades to the snapshot with backoff instead of a fixed 5 s poll).
async function runHostFeed() {
  let backoff = 500;
  for (;;) {
    const bridge = await readHostBridge();
    if (!bridge) {
      await hostFeedDelay(1000);
      continue;
    }
    // Hydrate before subscribing: the feed only carries updates, so a sidecar
    // that starts after sessions exist must not serve an empty list meanwhile.
    await refreshHostSessions();
    try {
      await streamHostSessions(bridge);
      backoff = 500;
    } catch {
      backoff = Math.min(backoff * 2, 10000);
    }
    await refreshHostSessions();
    await hostFeedDelay(backoff);
  }
}

// ---------------------------------------------------------------------------
// C1.2 `configForms` host service: plugins register settings cards that read and
// mutate a form snapshot. dshr has no DSH configuration engine, so this shim
// backs each entry with a small JSON file under <home>/cordis/config-forms/
// (writable, revision-checked). It is enough for real settings cards to render,
// toggle and persist; it is not the DSH configuration model.
// ---------------------------------------------------------------------------
const configFormsDir = hostBridgeFile
  ? path.join(path.dirname(hostBridgeFile), "config-forms")
  : "";
const configForms = new Map();
const configFormListeners = new Map();
// Cross-process writer-lock budget; tests shorten it through this variable.
const configFormLockTimeoutMs = (() => {
  const raw = Number(process.env.DSHR_CONFIG_FORM_LOCK_MS);
  return Number.isFinite(raw) && raw >= 0 ? Math.min(raw, 60000) : 2000;
})();

function configFormPath(entryId) {
  if (!configFormsDir) return "";
  return path.join(configFormsDir, encodeURIComponent(entryId) + ".json");
}

/** Read the on-disk `{value, revision}` document (or a legacy bare value). */
function readConfigFormDocument(entryId) {
  const file = configFormPath(entryId);
  if (!file) return null;
  try {
    const raw = JSON.parse(require("node:fs").readFileSync(file, "utf8"));
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
    if (raw.value && typeof raw.value === "object" && !Array.isArray(raw.value)) {
      return { value: raw.value, revision: Number(raw.revision) || 0 };
    }
    return { value: raw, revision: 0 };
  } catch {
    return null;
  }
}

function sleepSync(milliseconds) {
  if (milliseconds <= 0) return;
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, milliseconds);
}

/// `<file>.lock` sentinel shared with the server relay. A held lock makes the
/// caller wait up to DSHR_CONFIG_FORM_LOCK_MS and then fail, never race.
function acquireConfigFormLock(file) {
  if (!file) return { ok: true, release: () => {} };
  const lock = `${file}.lock`;
  const deadline = Date.now() + configFormLockTimeoutMs;
  for (;;) {
    let descriptor;
    try {
      require("node:fs").mkdirSync(path.dirname(lock), { recursive: true });
      descriptor = require("node:fs").openSync(lock, "wx");
    } catch (error) {
      if (error && error.code === "EEXIST") {
        if (Date.now() >= deadline) return { ok: false, release: () => {} };
        sleepSync(10);
        continue;
      }
      return { ok: false, release: () => {} };
    }
    try {
      require("node:fs").writeSync(descriptor, String(process.pid));
    } catch {
      // The sentinel itself is the lock; the pid is diagnostic.
    }
    return {
      ok: true,
      release: () => {
        try {
          require("node:fs").closeSync(descriptor);
        } catch {}
        try {
          require("node:fs").unlinkSync(lock);
        } catch {}
      },
    };
  }
}

function applyConfigFormOps(value, operations) {
  let next;
  try {
    next = JSON.parse(JSON.stringify(value));
  } catch {
    next = {};
  }
  for (const operation of operations) {
    if (!operation || (operation.op !== "set" && operation.op !== "unset")) return null;
    const pathSegments = Array.isArray(operation.path) ? operation.path : [operation.path];
    if (pathSegments.length === 0) return null;
    let cursor = next;
    for (let index = 0; index < pathSegments.length - 1; index += 1) {
      const segment = String(pathSegments[index]);
      if (typeof cursor[segment] !== "object" || cursor[segment] === null) cursor[segment] = {};
      cursor = cursor[segment];
    }
    const last = String(pathSegments[pathSegments.length - 1]);
    if (operation.op === "unset") delete cursor[last];
    else cursor[last] = operation.value;
  }
  return next;
}

function loadConfigForm(entryId) {
  if (configForms.has(entryId)) return configForms.get(entryId);
  const document = readConfigFormDocument(entryId);
  const value = document?.value ?? {};
  const state = {
    entryId,
    status: "ready",
    writable: true,
    value,
    base: {},
    user: value,
    revision: String(document?.revision ?? 0),
    listeners: new Set(),
    snapshot: null,
    getSnapshot: () => {
      if (!state.snapshot) {
        state.snapshot = {
          status: state.status,
          value: state.value,
          base: state.base,
          user: state.user,
          revision: Number(state.revision) || 0,
          writable: state.writable,
        };
      }
      return state.snapshot;
    },
    subscribe: (listener) => {
      if (typeof listener !== "function") return () => {};
      state.listeners.add(listener);
      return () => state.listeners.delete(listener);
    },
    mutate: async (operations, expectedRevision) => {
      if (!Array.isArray(operations)) return false;
      const file = configFormPath(entryId);
      const lock = acquireConfigFormLock(file);
      if (!lock.ok) return false;
      try {
        // The host half may have written since this form was loaded; adopt the
        // disk document so the revision fence compares against the real one.
        const document = readConfigFormDocument(entryId);
        if (document) {
          state.value = document.value;
          state.user = document.value;
          state.revision = String(document.revision);
          state.snapshot = null;
        }
        if (
          expectedRevision !== undefined &&
          Number(expectedRevision) !== (Number(state.revision) || 0)
        ) {
          return false;
        }
        const next = applyConfigFormOps(state.value, operations);
        if (next === null) return false;
        state.value = next;
        state.user = next;
        state.revision = String((Number(state.revision) || 0) + 1);
        state.snapshot = null;
        try {
          if (file) {
            require("node:fs").mkdirSync(configFormsDir, { recursive: true });
            const temporary = `${file}.tmp-${process.pid}`;
            require("node:fs").writeFileSync(
              temporary,
              JSON.stringify({ value: state.value, revision: Number(state.revision) || 0 }, null, 2),
            );
            require("node:fs").renameSync(temporary, file);
          }
        } catch (error) {
          console.error("[cordis] configForms persist failed:", error);
        }
        state.listeners.forEach((listener) => {
          try {
            listener();
          } catch (error) {
            console.error("[cordis] configForms listener failed:", error);
          }
        });
        return true;
      } finally {
        lock.release();
      }
    },
    set: (field, value) =>
      state.mutate([{ op: "set", path: [field], value: value }]),
    unset: (field) => state.mutate([{ op: "unset", path: [field] }]),
  };
  configForms.set(entryId, state);
  return state;
}

const configFormsService = {
  // Forms are created lazily: an unknown entry yields a writable form (C1.2
  // seat injection), never `undefined`.
  get: (entryId) => loadConfigForm(String(entryId)),
  entries: () => [...configForms.keys()],
};

// `settings` service (round 122): registered namespaces with schema defaults,
// the registrant's composition base and a persisted user layer. The storage is
// one JSON document next to the host bridge (`<home>/cordis/settings.json`),
// written atomically; it is the same shape DSH configuration surfaces render.
const settingsPath = hostBridgeFile
  ? path.join(path.dirname(hostBridgeFile), "settings.json")
  : "";
const settingsNamespaces = new Map();
// C5.6a: automatic-page policy of this plugin instance (`settings.configure`).
let settingsPresentation;
let settingsDoc = loadSettingsDocument();
// t5: identity of the plugin module this sidecar hosts. The profile-patch
// engine (`configEditor`) owns rows whose module is this package, and its
// override layer sits between the composition `base` and the settings user
// layer: schema defaults → base → profile patch → user settings.
let activePluginNamespace = null;
let activePluginSchema = null;
let activePluginEntryId = null;

function loadSettingsDocument() {
  if (!settingsPath) return {};
  try {
    const parsed = JSON.parse(require("node:fs").readFileSync(settingsPath, "utf8"));
    return parsed && typeof parsed === "object" && !Array.isArray(parsed) ? parsed : {};
  } catch {
    return {};
  }
}

function persistSettingsDocument() {
  if (!settingsPath) return;
  try {
    const staging = settingsPath + ".part";
    require("node:fs").writeFileSync(staging, JSON.stringify(settingsDoc, null, 2));
    require("node:fs").renameSync(staging, settingsPath);
  } catch (error) {
    console.error("[cordis] settings persist failed:", error);
  }
}

function settingsUserSection(ns) {
  const section = settingsDoc[ns];
  return section && typeof section === "object" && !Array.isArray(section)
    ? cloneSettingsValue(section)
    : {};
}

function cloneSettingsValue(value) {
  // Clone plain JSON-like data so layers stay isolated, but keep non-plain
  // values by reference: schemastery `volatile()` defaults (and similar live
  // references) are objects with methods that `structuredClone` would flatten
  // into `{}`, which makes a plugin's Config schema reject its own defaults.
  const seen = new WeakMap();
  const walk = (input) => {
    if (typeof input !== "object" || input === null) return input;
    if (seen.has(input)) return seen.get(input);
    if (Array.isArray(input)) {
      const copy = [];
      seen.set(input, copy);
      for (const item of input) copy.push(walk(item));
      return copy;
    }
    const prototype = Object.getPrototypeOf(input);
    if (prototype !== Object.prototype && prototype !== null) return input;
    // A live reference (like schemastery's frozen `volatile()`) carries a
    // symbol protocol or method; copying it would strip that behavior.
    if (
      Object.getOwnPropertySymbols(input).length > 0 ||
      Object.getOwnPropertyNames(input).some((name) => typeof input[name] === "function")
    ) {
      return input;
    }
    const copy = Object.create(prototype);
    seen.set(input, copy);
    for (const [key, child] of Object.entries(input)) copy[key] = walk(child);
    return copy;
  };
  return walk(value);
}

/// Resolve schema defaults, then the registrant's base, then the user layer.
function resolveSettings(entry) {
  const { schema, base } = entry;
  const merged = {
    ...cloneSettingsValue(base ?? {}),
    ...cloneSettingsValue(profileOverrideForNamespace(entry.ns)),
    ...settingsUserSection(entry.ns),
  };
  if (typeof schema !== "function") return merged;
  try {
    return schema(merged);
  } catch (error) {
    const fallback = typeof schema === "function" ? schema({}) : {};
    console.error("[cordis] settings value rejected by schema:", entry.ns, error);
    return entry.lastGood ?? fallback ?? merged;
  }
}

// --- Settings secret redaction (C5.6b) -------------------------------------
// A schemastery node declares a write-only field with `role('secret')`. Such
// values never cross a wire boundary: a descriptor carries the stripped value
// plus the list of secret positions, so a settings page can render a
// write-only input without ever receiving the secret. Port of the reference
// `@deepseek-ai/dsh-settings/redact`.
function redactIsRecord(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function redactWalk(node, value, path, secrets) {
  if (node === undefined || node === null) return value;
  if (node.meta && node.meta.role === "secret") {
    secrets.push({ path, set: value !== undefined });
    return undefined;
  }
  switch (node.type) {
    case "object": {
      const properties = node.dict || {};
      const source = redactIsRecord(value) ? value : undefined;
      const rebuilt = {};
      if (source !== undefined) {
        for (const [key, entry] of Object.entries(source)) {
          if (key in properties) continue;
          rebuilt[key] = entry;
        }
      }
      for (const [key, child] of Object.entries(properties)) {
        const stripped = redactWalk(child, source === undefined ? undefined : source[key], [...path, key], secrets);
        if (stripped !== undefined) rebuilt[key] = stripped;
      }
      return source === undefined && Object.keys(rebuilt).length === 0 ? value : rebuilt;
    }
    case "dict": {
      if (!redactIsRecord(value)) return value;
      const rebuilt = {};
      for (const [key, entryValue] of Object.entries(value)) {
        const stripped = redactWalk(node.inner, entryValue, [...path, key], secrets);
        if (stripped !== undefined) rebuilt[key] = stripped;
      }
      return rebuilt;
    }
    case "array": {
      if (!Array.isArray(value)) return value;
      return value.map((entryValue, index) => redactWalk(node.inner, entryValue, [...path, String(index)], secrets));
    }
    case "union":
    case "intersect":
      return (node.list || []).reduce(
        (current, child) => redactWalk(child, current, path, secrets),
        value,
      );
    case "transform":
      return redactWalk(node.inner, value, path, secrets);
    default:
      return value;
  }
}

/// Strips every `role('secret')` field the schema declares from `value` and
/// reports each position (with whether it held a value).
function redactSettingsValue(schema, value) {
  const secrets = [];
  const stripped = redactWalk(schema, value, [], secrets);
  const positions = new Map();
  for (const secret of secrets) {
    const key = JSON.stringify(secret.path);
    const previous = positions.get(key);
    positions.set(key, {
      path: secret.path,
      set: secret.set || Boolean(previous && previous.set),
    });
  }
  return { value: stripped, secrets: [...positions.values()] };
}

function settingsDescriptor(entry) {
  const redacted = redactSettingsValue(entry.schema, entry.value);
  const base =
    entry.base === undefined ? undefined : redactSettingsValue(entry.schema, entry.base).value;
  const profile = redactSettingsValue(entry.schema, profileOverrideForNamespace(entry.ns)).value;
  const user = redactSettingsValue(entry.schema, settingsUserSection(entry.ns)).value;
  return {
    ns: entry.ns,
    // A plugin brings its own page unless it asked for a generated one.
    autoGenerate: entry.ns === pluginNamespace ? (settingsPresentation?.auto ?? true) : true,
    schema: typeof entry.schema?.toJSON === "function" ? entry.schema.toJSON() : undefined,
    value: redacted.value,
    secrets: redacted.secrets,
    base,
    profile,
    user,
    revision: entry.revision,
    applies: entry.applies,
  };
}

function commitSettings(entry) {
  const previous = entry.value;
  entry.value = resolveSettings(entry);
  entry.lastGood = entry.value;
  entry.revision += 1;
  for (const listener of [...entry.listeners]) {
    try {
      const result = listener(entry.value, previous);
      if (result && typeof result.catch === "function") {
        result.catch((error) => console.error("[cordis] settings watcher failed:", error));
      }
    } catch (error) {
      console.error("[cordis] settings watcher failed:", error);
    }
  }
}

const settingsService = {
  writable: true,
  documentPath: settingsPath || undefined,
  prepareDocument: async () => settingsPath || undefined,
  register: (ns, schema, options = {}) => {
    const name = String(ns);
    if (settingsNamespaces.has(name)) {
      throw new Error(`settings namespace '${name}' is already registered`);
    }
    const entry = {
      ns: name,
      schema,
      base: options.base,
      applies: options.applies ?? "live",
      revision: 0,
      listeners: new Set(),
      value: {},
    };
    entry.value = resolveSettings(entry);
    entry.lastGood = entry.value;
    settingsNamespaces.set(name, entry);
    const scope = {
      get: () => cloneSettingsValue(entry.value),
      watch: (callback) => {
        if (typeof callback !== "function") return () => {};
        entry.listeners.add(callback);
        return () => entry.listeners.delete(callback);
      },
      update: async (patch) => {
        const section = { ...settingsUserSection(name), ...(patch ?? {}) };
        validateSettingsSection(entry, section);
        settingsDoc[name] = cloneSettingsValue(section);
        persistSettingsDocument();
        commitSettings(entry);
      },
      replace: async (section) => {
        const next = section && typeof section === "object" ? section : {};
        validateSettingsSection(entry, next);
        if (next && Object.keys(next).length > 0) {
          settingsDoc[name] = cloneSettingsValue(next);
        }
        else delete settingsDoc[name];
        persistSettingsDocument();
        commitSettings(entry);
      },
    };
    return {
      ...scope,
      dispose: () => settingsNamespaces.delete(name),
    };
  },
  describe: () => [...settingsNamespaces.values()].map(settingsDescriptor),
  get: (ns) => {
    const value = settingsNamespaces.get(String(ns))?.value;
    return value === undefined ? undefined : cloneSettingsValue(value);
  },
  update: async (ns, patch, expectedRevision) => {
    const entry = expectSettings(ns, expectedRevision);
    const section = { ...settingsUserSection(entry.ns), ...(patch ?? {}) };
    validateSettingsSection(entry, section);
    settingsDoc[entry.ns] = cloneSettingsValue(section);
    persistSettingsDocument();
    commitSettings(entry);
  },
  replace: async (ns, section, expectedRevision) => {
    const entry = expectSettings(ns, expectedRevision);
    const next = section && typeof section === "object" ? section : {};
    validateSettingsSection(entry, next);
    if (next && Object.keys(next).length > 0) {
      settingsDoc[entry.ns] = cloneSettingsValue(next);
    }
    else delete settingsDoc[entry.ns];
    persistSettingsDocument();
    commitSettings(entry);
  },
  mutate: async (ns, ops, expectedRevision) => {
    const entry = expectSettings(ns, expectedRevision);
    const section = { ...settingsUserSection(entry.ns) };
    for (const op of ops ?? []) {
      const pathParts = Array.isArray(op?.path) ? op.path : String(op?.path ?? "").split(".").filter(Boolean);
      if (pathParts.length === 0) continue;
      if (op.op === "unset") deleteAtPath(section, pathParts);
      else setAtPath(section, pathParts, op.value);
    }
    validateSettingsSection(entry, section);
    if (Object.keys(section).length > 0) settingsDoc[entry.ns] = cloneSettingsValue(section);
    else delete settingsDoc[entry.ns];
    persistSettingsDocument();
    commitSettings(entry);
  },
  // Plugin-facing page policy (reference `configure(presentation, owner)`): the
  // caller owns its settings page unless `auto` asks for a generated one. dshr
  // has no fibers, so the policy belongs to this sidecar's single plugin.
  configure: (presentation) => {
    if (settingsPresentation !== undefined) {
      throw new Error("Settings presentation is already configured for this plugin instance");
    }
    const policy = { ...(presentation ?? {}) };
    settingsPresentation = policy;
    return () => {
      if (settingsPresentation !== policy) return;
      settingsPresentation = undefined;
    };
  },
};

function expectSettings(ns, expectedRevision) {
  const entry = settingsNamespaces.get(String(ns));
  if (!entry) throw new Error(`settings namespace '${ns}' is not registered`);
  if (typeof expectedRevision === "number" && expectedRevision !== entry.revision) {
    throw new Error(`settings namespace '${ns}' moved to revision ${entry.revision}`);
  }
  return entry;
}

/// Reference settings validate a write against the full plugin Config schema
/// before persisting; a rejected value leaves the stored layer and revision
/// untouched.
function validateSettingsSection(entry, section) {
  if (typeof entry.schema !== "function") return;
  try {
    entry.schema({
      ...(entry.base ?? {}),
      ...profileOverrideForNamespace(entry.ns),
      ...(section ?? {}),
    });
  } catch (error) {
    throw new Error(
      `settings namespace '${entry.ns}' rejected the value: ${
        error && typeof error.message === "string" ? error.message : String(error)
      }`,
    );
  }
}

function setAtPath(target, pathParts, value) {
  let node = target;
  for (const part of pathParts.slice(0, -1)) {
    if (node[part] === undefined || typeof node[part] !== "object" || Array.isArray(node[part])) node[part] = {};
    node = node[part];
  }
  node[pathParts[pathParts.length - 1]] = value;
}

function deleteAtPath(target, pathParts) {
  let node = target;
  for (const part of pathParts.slice(0, -1)) {
    if (node[part] === undefined || typeof node[part] !== "object") return;
    node = node[part];
  }
  delete node[pathParts[pathParts.length - 1]];
}

// `agents` service (round 121): the host's live agent tree, hydrated from
// `/v1/internal/agents`. The sidecar never constructs agents itself.
const agentsService = {
  list: () => hostAgents.slice(),
  roots: () => hostAgents.filter((agent) => !agent.parentId),
  get: (id) => hostAgents.find((agent) => agent.id === String(id)),
  isOwnedBy: (id, owner) => {
    const agent = agentsService.get(id);
    const ownerId = typeof owner === "string" ? owner : owner?.id;
    return agent !== undefined && agent.parentId === ownerId;
  },
  rootOf: (agentOrId) => {
    const id = typeof agentOrId === "string" ? agentOrId : agentOrId?.id;
    return agentsService.get(id)?.rootId ?? id;
  },
  resolveName: (value) => (typeof value === "string" ? value : value?.id),
  getProvider: (name) => subagentProviders.get(String(name)),
};

// --- Compatibility services ------------------------------------------------
// Plugins probe `ctx.get(<name>)` and degrade when it is undefined, but many
// read properties immediately. These services answer honestly: an empty list or
// a fail-closed denial instead of a `TypeError`, and each one is documented in
// docs/PLUGINS.md §"Матрица сервисов".
const profileHome = hostBridgeFile ? path.dirname(hostBridgeFile) : root;

const loaderService = {
  loaded: true,
  pending: false,
  await: async () => {},
  whenReady: async () => {},
  // The sidecar owns one plugin row; host-package checks (for example
  // Timeline's conflict check) only need a read-only entry list.
  entries: () => [],
};

const profileContextService = {
  profile: process.env.DSHR_PROFILE ?? "default",
  cwd: root,
  home: profileHome,
  workspace: root,
};

function emptyHostCapabilities() {
  return { schema: 1, host: "dshr", provided: [] };
}

// Host capabilities are advertised by the Rust server. Older servers do not
// send the field; plugins then see the honest empty set instead of crashing.
function normalizeHostCapabilities(value) {
  if (
    !value ||
    typeof value !== "object" ||
    Array.isArray(value) ||
    !Array.isArray(value.provided)
  ) {
    return emptyHostCapabilities();
  }
  return {
    schema: Number.isInteger(value.schema) ? value.schema : 1,
    host: typeof value.host === "string" ? value.host : "dshr",
    provided: value.provided
      .filter(
        (entry) =>
          entry &&
          typeof entry === "object" &&
          typeof entry.id === "string" &&
          typeof entry.version === "string" &&
          typeof entry.owner === "string",
      )
      .map((entry) => ({ id: entry.id, version: entry.version, owner: entry.owner })),
  };
}

let hostInfo = {
  presets: [],
  defaultPreset: "coding",
  provider: null,
  model: null,
  workspaces: [],
  pluginPackages: [],
  workspace: null,
  spillRoot: null,
  hostCapabilities: emptyHostCapabilities(),
  sandbox: { defaultMode: "read-only", workspaceRoot: null, additionalWritableRoots: [] },
};

async function refreshHostInfo() {
  try {
    const payload = await hostFetchJson("/v1/internal/host-info");
    if (!payload || typeof payload !== "object") return;
    hostInfo = {
      presets: Array.isArray(payload.presets) ? payload.presets : [],
      defaultPreset: typeof payload.defaultPreset === "string" ? payload.defaultPreset : "coding",
      provider: typeof payload.provider === "string" ? payload.provider : null,
      model: typeof payload.model === "string" ? payload.model : null,
      workspaces: Array.isArray(payload.workspaces) ? payload.workspaces : [],
      pluginPackages: Array.isArray(payload.pluginPackages) ? payload.pluginPackages : [],
      workspace: typeof payload.workspace === "string" ? payload.workspace : null,
      spillRoot: typeof payload.spillRoot === "string" ? payload.spillRoot : null,
      hostCapabilities: normalizeHostCapabilities(payload.hostCapabilities),
      sandbox:
        payload.sandbox && typeof payload.sandbox === "object"
          ? {
              defaultMode:
                typeof payload.sandbox.defaultMode === "string"
                  ? payload.sandbox.defaultMode
                  : "read-only",
              workspaceRoot:
                typeof payload.sandbox.workspaceRoot === "string"
                  ? payload.sandbox.workspaceRoot
                  : null,
              additionalWritableRoots: Array.isArray(payload.sandbox.additionalWritableRoots)
                ? payload.sandbox.additionalWritableRoots.filter(
                    (entry) => typeof entry === "string",
                  )
                : [],
            }
          : { defaultMode: "read-only", workspaceRoot: null, additionalWritableRoots: [] },
    };
  } catch {
    // The server may not be listening yet; the timer retries.
  }
}

const hostCapabilitiesService = {
  snapshot: () => hostInfo.hostCapabilities,
};

const workspaceRegistryService = {
  current: () => hostInfo.workspace ?? root,
  list: () =>
    hostInfo.workspaces.length === 0
      ? [root]
      : hostInfo.workspaces.map((entry) => entry.path).filter(Boolean),
  get: (value) => {
    const paths = workspaceRegistryService.list();
    if (value === undefined) return root;
    return paths.find((path) => path === String(value));
  },
  roots: () => workspaceRegistryService.list(),
};

// HS-1: `sandboxPolicy` compatibility service. The enforcing sandbox lives in
// the Rust host (tools run with the server's permission mode); the sidecar
// exposes the reference resolver shape so plugins that read or narrow the
// policy get the deployment default and session workspace instead of
// `undefined`. `registerWritableRoot` tracks runtime-only grants per session;
// dshr's host tools enforce their own policy, so these roots are advisory for
// sidecar plugins.
const sandboxAdditionalRoots = new Map();
const sandboxPolicyService = {
  get defaultMode() {
    return hostInfo.sandbox?.defaultMode ?? "read-only";
  },
  get workspaceRoot() {
    return hostInfo.sandbox?.workspaceRoot ?? hostInfo.workspace ?? root;
  },
  get additionalWritableRoots() {
    const roots = hostInfo.sandbox?.additionalWritableRoots ?? [];
    return roots.length > 0 ? [...roots] : undefined;
  },
  resolve: (request = {}) => {
    const session = request?.session;
    const sessionId =
      typeof session === "string" ? session : (session?.id ?? session?.header?.id);
    const workspaceRoot =
      session?.header?.cwd ?? hostInfo.sandbox?.workspaceRoot ?? hostInfo.workspace ?? root;
    const mode = request?.mode ?? sandboxPolicyService.overrideOf(session) ?? sandboxPolicyService.defaultMode;
    const additional = [...(hostInfo.sandbox?.additionalWritableRoots ?? [])];
    if (sessionId !== undefined) {
      const registrations = sandboxAdditionalRoots.get(sessionId);
      if (registrations) additional.push(...registrations.values());
    }
    const policy = { mode, workspaceRoot };
    if (additional.length > 0) policy.additionalWritableRoots = [...new Set(additional)];
    if (sessionId !== undefined) policy.sessionId = sessionId;
    return policy;
  },
  registerWritableRoot: (session, directory) => {
    const sessionId =
      typeof session === "string" ? session : (session?.id ?? session?.header?.id);
    if (typeof sessionId !== "string" || sessionId.length === 0) {
      throw new Error("sandboxPolicy.registerWritableRoot: session is required");
    }
    if (
      typeof directory !== "string" ||
      !path.isAbsolute(directory) ||
      directory.includes("\u0000")
    ) {
      throw new Error(
        "sandboxPolicy.registerWritableRoot: directory must be an absolute path without NUL bytes",
      );
    }
    let registrations = sandboxAdditionalRoots.get(sessionId);
    if (registrations === undefined) {
      registrations = new Map();
      sandboxAdditionalRoots.set(sessionId, registrations);
    }
    const key = Symbol();
    registrations.set(key, directory);
    return () => {
      const current = sandboxAdditionalRoots.get(sessionId);
      if (!current) return;
      current.delete(key);
      if (current.size === 0) sandboxAdditionalRoots.delete(sessionId);
    };
  },
  overrideOf: (session) => {
    const sessionId =
      typeof session === "string" ? session : (session?.id ?? session?.header?.id);
    if (typeof sessionId !== "string") return undefined;
    const found = hostSessions.find((item) => item.id === sessionId);
    const mode =
      found?.sandboxMode ??
      found?.projections?.values?.sandboxMode ??
      found?.projections?.values?.sandboxPolicy?.mode;
    return typeof mode === "string" && mode.length > 0 ? mode : undefined;
  },
};

// HS-1: `spillStore` local filesystem backend. Mirrors `dsh-spill-local`:
// private session-scoped files, an opaque locator, exact UTF-8 byte count and
// the retrieval hint. The host's own spill directory is shared when the server
// advertises it in host-info.
function spillRootPath() {
  return (
    process.env.DSHR_SPILL_ROOT ||
    hostInfo.spillRoot ||
    path.join(hostInfo.workspace ?? workspaceRegistryService.current(), ".dshr", "spills")
  );
}

const spillStoreService = {
  root: () => spillRootPath(),
  saveText: async (input) => {
    if (!input || typeof input !== "object") {
      throw new Error("spillStore.saveText: input is required");
    }
    const sessionId = input.owner?.sessionId;
    if (typeof sessionId !== "string" || sessionId.length === 0) {
      throw new Error("spillStore.saveText: owner.sessionId is required");
    }
    if (typeof input.content !== "string") {
      throw new Error("spillStore.saveText: content must be a string");
    }
    const suggested =
      typeof input.suggestedName === "string" && input.suggestedName.length > 0
        ? input.suggestedName
        : "spill.txt";
    const safeName =
      suggested
        .replace(/[^A-Za-z0-9._-]+/g, "_")
        .replace(/^\.+/, "")
        .slice(0, 80) || "spill.txt";
    const sessionDir =
      "session-" + createHash("sha256").update(sessionId).digest("hex").slice(0, 12);
    const directory = path.join(spillRootPath(), sessionDir);
    await fs.mkdir(directory, { recursive: true, mode: 0o700 });
    const locator = path.join(directory, `${randomBytes(8).toString("hex")}-${safeName}`);
    await fs.writeFile(locator, input.content, { encoding: "utf8", mode: 0o600 });
    return {
      locator,
      bytes: Buffer.byteLength(input.content, "utf8"),
      retrievalHint: "Use read with offset/limit, or grep this path to search within it.",
    };
  },
};

// ---------------------------------------------------------------------------
// t5: `configEditor` — mutating profile-patch engine.
//
// dshr runs one plugin module per sidecar, so the engine owns the profile rows
// whose module is this plugin package (`activePluginNamespace`) plus the
// implicit row of this sidecar. The profile patch document lives next to the
// host bridge (`<home>/cordis/profile.json`) and uses the DSH patch item shape:
//
//   { version: 2, revision: N, items: [
//       { insert: [{ id, name, config?, disabled? }, ...] },
//       { id, config?, disabled? },   // override item
//   ] }
//
// Layers for one row: schema defaults → composition base (the settings
// registration base) → profile override (this document) → settings user layer
// (`settings.json`). A profile override is refused when the higher user layer
// would shadow the stored config, like the reference profile editor refuses an
// edit shadowed by a higher layer. Every mutation runs under an exclusive
// cross-process lock and is revision-fenced; a schema rejection leaves the
// document and revision untouched (fail-closed). Documents from older layouts
// are migrated to version 2 before use; newer documents are refused.
// ---------------------------------------------------------------------------
const PROFILE_DOCUMENT_VERSION = 2;
const configEditorListeners = new Set();
const profileDocumentPath = path.join(profileHome, "profile.json");
const configEditorLockTimeoutMs = (() => {
  const raw = Number(process.env.DSHR_CONFIG_EDITOR_LOCK_MS);
  return Number.isFinite(raw) && raw >= 0 ? Math.min(raw, 60000) : 2000;
})();

function configEditorError(message, code) {
  const error = new Error(message);
  if (code) error.code = code;
  return error;
}

function isPlainConfigRecord(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function delay(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, Math.max(0, milliseconds)));
}

function freshProfileDocument() {
  return { version: PROFILE_DOCUMENT_VERSION, revision: 0, items: [] };
}

function normalizeProfileRow(raw) {
  if (!isPlainConfigRecord(raw)) {
    throw configEditorError("configEditor: profile row must be an object", "migration");
  }
  if (typeof raw.id !== "string" || raw.id.length === 0) {
    throw configEditorError("configEditor: profile row id must be a non-empty string", "migration");
  }
  if (typeof raw.name !== "string" || raw.name.length === 0) {
    throw configEditorError(
      `configEditor: profile row '${raw.id}' must name its module`,
      "migration",
    );
  }
  if (raw.config !== undefined && !isPlainConfigRecord(raw.config)) {
    throw configEditorError(
      `configEditor: profile row '${raw.id}' config must be an object`,
      "migration",
    );
  }
  const row = { id: raw.id, name: raw.name };
  if (raw.config !== undefined) row.config = cloneSettingsValue(raw.config);
  if (raw.disabled !== undefined) row.disabled = raw.disabled === true;
  return row;
}

function normalizeProfileItems(rawItems) {
  if (!Array.isArray(rawItems)) {
    throw configEditorError("configEditor: profile patch items must be a list", "migration");
  }
  return rawItems.map((item) => {
    if (!isPlainConfigRecord(item)) {
      throw configEditorError("configEditor: profile patch item must be an object", "migration");
    }
    if (Array.isArray(item.insert)) {
      return { insert: item.insert.map(normalizeProfileRow) };
    }
    if (typeof item.id === "string" && item.id.length > 0) {
      const override = { id: item.id };
      if (item.config !== undefined) {
        if (!isPlainConfigRecord(item.config)) {
          throw configEditorError(
            `configEditor: profile override '${item.id}' config must be an object`,
            "migration",
          );
        }
        override.config = cloneSettingsValue(item.config);
      }
      if (item.disabled !== undefined) override.disabled = item.disabled === true;
      return override;
    }
    throw configEditorError(
      "configEditor: profile patch item must be an insert list or an override with an id",
      "migration",
    );
  });
}

/// Upgrade older profile documents (`version: 1`, a flat `entries` list, a
/// `rows` map or a bare patch item list) to the version-2 envelope.
function migrateProfileDocument(raw) {
  if (raw === undefined || raw === null) {
    return { document: freshProfileDocument(), migrated: false };
  }
  if (Array.isArray(raw)) {
    return {
      document: {
        version: PROFILE_DOCUMENT_VERSION,
        revision: 0,
        items: normalizeProfileItems(raw),
      },
      migrated: true,
    };
  }
  if (!isPlainConfigRecord(raw)) {
    throw configEditorError(
      "configEditor: profile document must be an object or item list",
      "migration",
    );
  }
  const version = raw.version === undefined ? 1 : Number(raw.version);
  if (!Number.isInteger(version) || version < 1) {
    throw configEditorError("configEditor: profile document version is invalid", "migration");
  }
  if (version > PROFILE_DOCUMENT_VERSION) {
    throw configEditorError(
      `configEditor: profile document version ${version} is newer than supported version ${PROFILE_DOCUMENT_VERSION}`,
      "migration",
    );
  }
  const revision = Number.isInteger(raw.revision) && raw.revision >= 0 ? raw.revision : 0;
  let items;
  if (Array.isArray(raw.items)) {
    items = normalizeProfileItems(raw.items);
  } else if (Array.isArray(raw.entries)) {
    // Version 1 stored a flat entry list; each entry was a profile insert row.
    const rows = raw.entries.map(normalizeProfileRow);
    items = rows.length > 0 ? [{ insert: rows }] : [];
    if (isPlainConfigRecord(raw.overrides)) {
      for (const [id, config] of Object.entries(raw.overrides)) {
        if (!isPlainConfigRecord(config)) {
          throw configEditorError(
            `configEditor: profile override '${id}' config must be an object`,
            "migration",
          );
        }
        items.push({ id, config: cloneSettingsValue(config) });
      }
    }
  } else if (raw.rows !== undefined) {
    const list = Array.isArray(raw.rows)
      ? raw.rows
      : isPlainConfigRecord(raw.rows)
        ? Object.entries(raw.rows).map(([id, row]) => ({
            id,
            ...(isPlainConfigRecord(row) ? row : { config: row }),
          }))
        : null;
    if (list === null) {
      throw configEditorError("configEditor: profile document rows are invalid", "migration");
    }
    const rows = list.map(normalizeProfileRow);
    items = rows.length > 0 ? [{ insert: rows }] : [];
  } else {
    items = [];
  }
  return {
    document: { version: PROFILE_DOCUMENT_VERSION, revision, items },
    migrated: version < PROFILE_DOCUMENT_VERSION,
  };
}

function readProfileDocumentFile() {
  let text;
  try {
    text = require("node:fs").readFileSync(profileDocumentPath, "utf8");
  } catch (error) {
    if (error && error.code === "ENOENT") return freshProfileDocument();
    throw configEditorError(
      `configEditor: cannot read ${profileDocumentPath}: ${
        error && error.message ? error.message : error
      }`,
      "io",
    );
  }
  let raw;
  try {
    raw = JSON.parse(text);
  } catch (error) {
    throw configEditorError(
      `configEditor: cannot parse ${profileDocumentPath}: ${
        error && error.message ? error.message : error
      }`,
      "parse",
    );
  }
  return migrateProfileDocument(raw).document;
}

function writeProfileDocumentFile(document) {
  const sync = require("node:fs");
  sync.mkdirSync(path.dirname(profileDocumentPath), { recursive: true });
  const temporary = `${profileDocumentPath}.tmp-${process.pid}-${Date.now()}`;
  sync.writeFileSync(temporary, JSON.stringify(document, null, 2), {
    encoding: "utf8",
    mode: 0o600,
  });
  sync.renameSync(temporary, profileDocumentPath);
}

/// Acquire the cross-process writer sentinel without blocking the event loop
/// (the change callback may await while the lock is held).
async function acquireProfileLock(file) {
  const sync = require("node:fs");
  const lock = `${file}.lock`;
  const deadline = Date.now() + configEditorLockTimeoutMs;
  for (;;) {
    let descriptor;
    try {
      sync.mkdirSync(path.dirname(lock), { recursive: true });
      descriptor = sync.openSync(lock, "wx");
    } catch (error) {
      if (error && error.code === "EEXIST") {
        if (Date.now() >= deadline) return { ok: false, release: () => {} };
        await delay(10);
        continue;
      }
      return { ok: false, release: () => {} };
    }
    try {
      sync.writeSync(descriptor, String(process.pid));
    } catch {
      // The sentinel itself is the lock; the pid is diagnostic.
    }
    return {
      ok: true,
      release: () => {
        try {
          sync.closeSync(descriptor);
        } catch {}
        try {
          sync.unlinkSync(lock);
        } catch {}
      },
    };
  }
}

/// Compose every row of the profile document. Rows for other modules stay
/// opaque: a sidecar preserves them but never edits or validates them.
function profileRowMap(document) {
  const rows = new Map();
  if (activePluginEntryId && activePluginNamespace) {
    rows.set(activePluginEntryId, {
      id: activePluginEntryId,
      name: activePluginNamespace,
      config: {},
      disabled: false,
      inserted: false,
    });
  }
  for (const item of document.items) {
    if (Array.isArray(item.insert)) {
      for (const raw of item.insert) {
        if (rows.has(raw.id)) {
          throw configEditorError(
            `configEditor: profile patch inserts duplicate row id '${raw.id}'`,
            "duplicate",
          );
        }
        rows.set(raw.id, {
          id: raw.id,
          name: raw.name,
          config: raw.config ? cloneSettingsValue(raw.config) : {},
          disabled: raw.disabled === true,
          inserted: true,
        });
      }
    } else if (typeof item.id === "string") {
      const existing = rows.get(item.id);
      if (existing) {
        if (item.config !== undefined) {
          existing.config = cloneSettingsValue(item.config);
        }
        if (item.disabled !== undefined) existing.disabled = item.disabled === true;
      } else {
        rows.set(item.id, {
          id: item.id,
          name: null,
          config: item.config ? cloneSettingsValue(item.config) : {},
          disabled: item.disabled === true,
          inserted: false,
          unknown: true,
        });
      }
    }
  }
  return rows;
}

function profileModuleRows(document) {
  if (!activePluginNamespace) return [];
  return [...profileRowMap(document).values()].filter(
    (row) => !row.unknown && (row.id === activePluginEntryId || row.name === activePluginNamespace),
  );
}

function rowLabel(row) {
  return `row '${row.id}' (${row.name})`;
}

function schemaForRow(row) {
  if (!activePluginNamespace || row.name !== activePluginNamespace) return undefined;
  if (activePluginSchema !== undefined && activePluginSchema !== null) return activePluginSchema;
  // A plugin may declare its Config through `settings.register` instead of an
  // exported `Config`; the registered schema then owns the module's rows.
  return settingsNamespaces.get(activePluginNamespace)?.schema;
}

function assertSchemaShape(schema, label) {
  if (schema === undefined || schema === null) return;
  if (typeof schema === "function") return;
  if (typeof schema === "object" && typeof schema.resolve === "function") return;
  throw configEditorError(
    `configEditor: invalid Config schema for ${label}: expected a function or a schema with resolve()`,
    "schema",
  );
}

function applyConfigSchema(schema, merged, label) {
  assertSchemaShape(schema, label);
  if (schema === undefined || schema === null) return cloneSettingsValue(merged);
  const input = cloneSettingsValue(merged);
  let resolved;
  try {
    resolved = typeof schema === "function" ? schema(input) : schema.resolve(input);
  } catch (error) {
    throw configEditorError(
      `configEditor: ${label} config rejected by schema: ${
        error && error.message ? error.message : String(error)
      }`,
      "schema",
    );
  }
  if (resolved === undefined || resolved === null) {
    throw configEditorError(`configEditor: ${label} schema returned no config`, "schema");
  }
  return resolved;
}

function validateRowConfig(schema, candidate, label) {
  if (!isPlainConfigRecord(candidate)) {
    throw configEditorError(`configEditor: ${label} config must be an object`, "schema");
  }
  assertSchemaShape(schema, label);
  if (schema === undefined || schema === null) return;
  applyConfigSchema(schema, candidate, label);
}

function settingsEntryForActivePlugin() {
  if (!activePluginNamespace) return undefined;
  return settingsNamespaces.get(activePluginNamespace);
}

function rowBase(settingsEntry) {
  // The composition base belongs to the module, so every row of this module
  // inherits the same lower layer.
  return settingsEntry?.base ?? {};
}

function effectiveRowConfig(row, settingsEntry, schema) {
  const base = rowBase(settingsEntry);
  const override = isPlainConfigRecord(row.config) ? row.config : {};
  const layers =
    row.id === activePluginEntryId
      ? {
          ...cloneSettingsValue(base),
          ...cloneSettingsValue(override),
          ...settingsUserSection(activePluginNamespace),
        }
      : { ...cloneSettingsValue(base), ...cloneSettingsValue(override) };
  return applyConfigSchema(schema, layers, rowLabel(row));
}

function inheritedRowConfig(row, settingsEntry, schema) {
  return applyConfigSchema(schema, rowBase(settingsEntry), rowLabel(row));
}

/// Active rows of this module: not disabled and resolvable by the module's
/// schema. A row the schema rejects is a failed entry and is not listed.
function activeProfileRows(document) {
  const settingsEntry = settingsEntryForActivePlugin();
  const active = [];
  for (const row of profileModuleRows(document)) {
    if (row.disabled) continue;
    let inherited;
    let effective;
    try {
      const schema = schemaForRow(row);
      inherited = inheritedRowConfig(row, settingsEntry, schema);
      effective = effectiveRowConfig(row, settingsEntry, schema);
    } catch {
      continue;
    }
    active.push({ row, inherited, effective, settingsEntry });
  }
  return { active, settingsEntry };
}

function configEntrySnapshot(row, effective, document) {
  return {
    id: row.id,
    name: row.name,
    config: cloneSettingsValue(effective),
    disabled: false,
    inserted: row.inserted === true,
    revision: document.revision,
  };
}

function configEditorSnapshot() {
  const document = readProfileDocumentFile();
  const { active } = activeProfileRows(document);
  const entries = active.map(({ row, effective }) =>
    configEntrySnapshot(row, effective, document),
  );
  const configuration = active.map(({ row, inherited, effective }) => ({
    entry: configEntrySnapshot(row, effective, document),
    inherited: cloneSettingsValue(inherited),
    override: cloneSettingsValue(isPlainConfigRecord(row.config) ? row.config : {}),
    inserted: row.inserted === true,
  }));
  return { revision: document.revision, entries, configuration };
}

function notifyConfigEditorChanged() {
  if (configEditorListeners.size === 0) return;
  let snapshot;
  try {
    snapshot = configEditorSnapshot();
  } catch (error) {
    console.error("[cordis] configEditor snapshot failed:", error);
    return;
  }
  for (const listener of [...configEditorListeners]) {
    try {
      const result = listener(snapshot);
      if (result && typeof result.catch === "function") {
        result.catch((error) => console.error("[cordis] configEditor watcher failed:", error));
      }
    } catch (error) {
      console.error("[cordis] configEditor watcher failed:", error);
    }
  }
}

/// The profile override for a settings namespace: the stored config of the
/// row that hosts this sidecar (`activePluginEntryId`).
function profileOverrideForNamespace(ns) {
  if (!activePluginNamespace || ns !== activePluginNamespace) return {};
  try {
    const document = readProfileDocumentFile();
    const row = profileRowMap(document).get(activePluginEntryId);
    return row && isPlainConfigRecord(row.config) ? cloneSettingsValue(row.config) : {};
  } catch {
    return {};
  }
}

function expectedRevisionOf(reference, options) {
  if (options !== undefined && options !== null) {
    if (typeof options === "number" && Number.isFinite(options)) return options;
    if (isPlainConfigRecord(options) && typeof options.expectedRevision === "number") {
      return options.expectedRevision;
    }
  }
  if (isPlainConfigRecord(reference) && typeof reference.revision === "number") {
    return reference.revision;
  }
  return undefined;
}

function checkConfigEditorFence(document, reference, options) {
  const expected = expectedRevisionOf(reference, options);
  if (expected === undefined) return;
  if (expected !== document.revision) {
    throw configEditorError(
      `configEditor: stale revision (expected ${expected}, current ${document.revision})`,
      "conflict",
    );
  }
}

function findRowForEntry(document, reference, { allowInactive = false } = {}) {
  const id = typeof reference === "string" ? reference : reference?.id;
  if (typeof id !== "string" || id.length === 0) {
    throw configEditorError("configEditor: entry must be an entry object or a row id", "missing");
  }
  const row = profileRowMap(document).get(id);
  if (
    !row ||
    row.unknown ||
    (row.id !== activePluginEntryId && row.name !== activePluginNamespace)
  ) {
    throw configEditorError(
      `configEditor: entry '${id}' is not in the active profile of this sidecar`,
      "missing",
    );
  }
  if (
    isPlainConfigRecord(reference) &&
    typeof reference.name === "string" &&
    row.name !== reference.name
  ) {
    throw configEditorError(`configEditor: entry '${id}' was replaced`, "replaced");
  }
  if (!allowInactive && row.disabled) {
    throw configEditorError(`configEditor: entry '${id}' is not active`, "inactive");
  }
  return row;
}

function assertNotShadowed(row, candidate) {
  if (row.id !== activePluginEntryId || !activePluginNamespace) return;
  const user = settingsUserSection(activePluginNamespace);
  for (const key of Object.keys(candidate)) {
    if (Object.prototype.hasOwnProperty.call(user, key)) {
      throw configEditorError(
        `configEditor: a higher layer (settings user section) overrides '${key}' for row '${row.id}'`,
        "overridden",
      );
    }
  }
}

function removeOverrideItems(document, id) {
  document.items = document.items.filter(
    (item) =>
      !(item && typeof item.id === "string" && item.id === id && !Array.isArray(item.insert)),
  );
}

function setRowConfig(document, id, candidate) {
  const next = cloneSettingsValue(candidate);
  const overrideDisabled = document.items.find(
    (item) =>
      item &&
      !Array.isArray(item.insert) &&
      item.id === id &&
      item.disabled !== undefined,
  )?.disabled;
  let updatedInserted = false;
  for (const item of document.items) {
    if (!Array.isArray(item.insert)) continue;
    for (const row of item.insert) {
      if (row.id !== id) continue;
      row.config = cloneSettingsValue(next);
      updatedInserted = true;
    }
  }
  // An override item after the insert would win over the stored config; drop
  // it so the complete config written now is the effective one.
  removeOverrideItems(document, id);
  if (updatedInserted) {
    // A switch override still belongs to the row and outranks its config.
    if (overrideDisabled !== undefined) {
      document.items.push({ id, disabled: overrideDisabled === true });
    }
  } else {
    const row = profileRowMap(document).get(id);
    const override = { id, config: cloneSettingsValue(next) };
    if (row && row.disabled) override.disabled = true;
    document.items.push(override);
  }
}

function removeInsertedRow(document, id) {
  let removed = false;
  document.items = document.items.filter((item) => {
    if (!Array.isArray(item.insert)) return true;
    item.insert = item.insert.filter((row) => {
      if (row.id !== id) return true;
      removed = true;
      return false;
    });
    return item.insert.length > 0;
  });
  removeOverrideItems(document, id);
  return removed;
}

async function runProfileMutation(work) {
  const lock = await acquireProfileLock(profileDocumentPath);
  if (!lock.ok) {
    throw configEditorError("configEditor: profile document is locked by another writer", "locked");
  }
  try {
    const document = readProfileDocumentFile();
    const result = (await work(document)) ?? {};
    if (!result.changed) return result.value;
    document.version = PROFILE_DOCUMENT_VERSION;
    document.revision = (Number.isInteger(document.revision) ? document.revision : 0) + 1;
    writeProfileDocumentFile(document);
    if (result.touchedRunning && activePluginNamespace) {
      const settingsEntry = settingsNamespaces.get(activePluginNamespace);
      if (settingsEntry) commitSettings(settingsEntry);
    }
    notifyConfigEditorChanged();
    return result.value;
  } finally {
    lock.release();
  }
}

async function configEditorEdit(entry, change, options) {
  if (typeof change !== "function") {
    throw configEditorError("configEditor.edit expects a change function", "invalid");
  }
  return runProfileMutation(async (document) => {
    checkConfigEditorFence(document, entry, options);
    const row = findRowForEntry(document, entry);
    const settingsEntry = settingsEntryForActivePlugin();
    const schema = schemaForRow(row);
    const label = rowLabel(row);
    const inherited = inheritedRowConfig(row, settingsEntry, schema);
    const current = effectiveRowConfig(row, settingsEntry, schema);
    const candidate = await change(cloneSettingsValue(current), cloneSettingsValue(inherited));
    validateRowConfig(schema, candidate, label);
    assertNotShadowed(row, candidate);
    setRowConfig(document, row.id, candidate);
    return { changed: true, touchedRunning: row.id === activePluginEntryId };
  });
}

async function configEditorEditRow(entry, change, options) {
  if (typeof change !== "function") {
    throw configEditorError("configEditor.editRow expects a change function", "invalid");
  }
  return runProfileMutation(async (document) => {
    checkConfigEditorFence(document, entry, options);
    const row = findRowForEntry(document, entry, { allowInactive: true });
    const settingsEntry = settingsEntryForActivePlugin();
    const schema = schemaForRow(row);
    const label = rowLabel(row);
    const inherited = applyConfigSchema(schema, rowBase(settingsEntry), label);
    const current = row.disabled
      ? cloneSettingsValue(isPlainConfigRecord(row.config) ? row.config : {})
      : effectiveRowConfig(row, settingsEntry, schema);
    const candidate = await change(cloneSettingsValue(current), cloneSettingsValue(inherited));
    if (!row.disabled) {
      validateRowConfig(schema, candidate, label);
      assertNotShadowed(row, candidate);
    } else {
      if (!isPlainConfigRecord(candidate)) {
        throw configEditorError(`configEditor: ${label} config must be an object`, "schema");
      }
      // Fail closed on a structurally invalid schema even when the switched-off
      // row stores the config as given.
      assertSchemaShape(schema, label);
    }
    setRowConfig(document, row.id, candidate);
    return { changed: true, touchedRunning: row.id === activePluginEntryId };
  });
}

async function configEditorInsert(spec, options) {
  if (!isPlainConfigRecord(spec)) {
    throw configEditorError("configEditor.insert expects { id, name, config }", "invalid");
  }
  const id = typeof spec.id === "string" ? spec.id : "";
  const name = typeof spec.name === "string" ? spec.name : "";
  const config = spec.config === undefined ? {} : spec.config;
  if (id.length === 0) {
    throw configEditorError("configEditor.insert: row id is required", "invalid");
  }
  if (name.length === 0) {
    throw configEditorError(`configEditor.insert: row '${id}' needs a module name`, "invalid");
  }
  if (!isPlainConfigRecord(config)) {
    throw configEditorError(`configEditor.insert: row '${id}' config must be an object`, "schema");
  }
  return runProfileMutation(async (document) => {
    checkConfigEditorFence(document, undefined, options);
    if (!activePluginNamespace) {
      throw configEditorError("configEditor: this sidecar has no identified plugin module", "module");
    }
    if (name !== activePluginNamespace) {
      throw configEditorError(
        `configEditor.insert: row '${id}' cannot start: module '${name}' is not loaded by this sidecar`,
        "module",
      );
    }
    if (profileRowMap(document).has(id)) {
      throw configEditorError(
        `configEditor.insert: row id '${id}' is already used by the composed profile`,
        "duplicate",
      );
    }
    validateRowConfig(activePluginSchema, config, `row '${id}' (${name})`);
    const row = { id, name, config: cloneSettingsValue(config) };
    if (spec.disabled === true) row.disabled = true;
    document.items.push({ insert: [row] });
    return { changed: true, touchedRunning: false };
  });
}

async function configEditorRemove(entry, options) {
  return runProfileMutation(async (document) => {
    checkConfigEditorFence(document, entry, options);
    const row = findRowForEntry(document, entry, { allowInactive: true });
    if (!row.inserted) {
      throw configEditorError(
        `configEditor.remove: row '${row.id}' is not added by the profile patch`,
        "not-inserted",
      );
    }
    if (row.id === activePluginEntryId) {
      throw configEditorError(
        `configEditor.remove: row '${row.id}' hosts this sidecar and cannot be removed`,
        "running",
      );
    }
    if (!removeInsertedRow(document, row.id)) {
      throw configEditorError(`configEditor.remove: row '${row.id}' is gone`, "missing");
    }
    return { changed: true, touchedRunning: false };
  });
}

const configEditorService = {
  // The reference service has no `supported` flag; the field is kept true for
  // probe plugins written against the earlier dshr gap notice.
  supported: true,
  writable: true,
  get documentPath() {
    return profileDocumentPath;
  },
  get revision() {
    try {
      return readProfileDocumentFile().revision;
    } catch {
      return 0;
    }
  },
  entries: () => configEditorSnapshot().entries,
  configuration: () => configEditorSnapshot().configuration,
  edit: configEditorEdit,
  editRow: configEditorEditRow,
  insert: configEditorInsert,
  remove: configEditorRemove,
  watch: (callback) => {
    if (typeof callback !== "function") return () => {};
    configEditorListeners.add(callback);
    return () => configEditorListeners.delete(callback);
  },
};

/// Upgrade a legacy profile document at boot so reads and edits share one
/// format. A document newer than this sidecar understands is left untouched;
/// mutating operations refuse it instead of overwriting.
async function migrateProfileDocumentAtBoot() {
  const sync = require("node:fs");
  if (!sync.existsSync(profileDocumentPath)) return;
  let raw;
  try {
    raw = JSON.parse(sync.readFileSync(profileDocumentPath, "utf8"));
  } catch (error) {
    console.error("[cordis] configEditor profile document is unreadable:", error);
    return;
  }
  try {
    if (!migrateProfileDocument(raw).migrated) return;
  } catch (error) {
    console.error("[cordis] configEditor profile migration refused:", error);
    return;
  }
  const lock = await acquireProfileLock(profileDocumentPath);
  if (!lock.ok) return;
  try {
    const current = JSON.parse(sync.readFileSync(profileDocumentPath, "utf8"));
    const result = migrateProfileDocument(current);
    if (!result.migrated) return;
    writeProfileDocumentFile(result.document);
  } catch (error) {
    console.error("[cordis] configEditor profile migration failed:", error);
  } finally {
    lock.release();
  }
}

await migrateProfileDocumentAtBoot();

// Shell/client-only services are not available to a host half. They are named
// explicitly (and skipped by `ctx.inject`) instead of failing with a TypeError
// or silently pretending to exist.
const unsupportedSidecarServices = {
  attachments:
    "client/shell service: attachments are handled by the dshr server and web shell; the sidecar has no attachment store",
  inputTriggers:
    "client UI service: the dshr shell does not expose DSH input-trigger slots to host halves",
  directoryPicker:
    "client UI service: directory selection is a dshr shell route (/v1/fs/dirs), not a Cordis host service",
  connection:
    "client transport service: the sidecar communicates through the MCP stdio channel and has no DSH connection service",
};

// Read-only projection of the host's session snapshot. Writes stay with the
// host: the sidecar must not append to or create session journals.
function persistenceSnapshot(session) {
  return {
    header: {
      version: 4,
      id: session.id,
      createdAt: session.header?.createdAt ?? 0,
      cwd: session.header?.cwd ?? root,
      isSeeded: false,
    },
    revision: `${session.log?.length ?? 0}:${session.header?.createdAt ?? 0}`,
    eventCount: session.log?.length ?? 0,
  };
}

function sessionSummary(session) {
  return {
    id: session.id,
    title: session.header?.title ?? "",
    createdAt: session.header?.createdAt ?? 0,
    turns: session.projections?.values?.sessionStats?.turns ?? 0,
  };
}

const sessionPersistenceService = {
  identity: Symbol("sessionPersistence"),
  stat: async (id) => {
    const session = hostSessions.find((entry) => entry.id === String(id));
    return session === undefined ? undefined : persistenceSnapshot(session);
  },
  list: async () => hostSessions.map(persistenceSnapshot),
  open: async (id, access) => {
    if (access === "write") throw new Error("sessionPersistence is read-only in the dshr sidecar");
    const session = hostSessions.find((entry) => entry.id === String(id));
    if (session === undefined) throw new Error(`session not found: ${id}`);
    return {
      id: session.id,
      header: persistenceSnapshot(session).header,
      async read(options = {}) {
        const from = Number(options.fromSeq ?? 0);
        return { events: session.log.slice(from), nextSeq: session.log.length };
      },
      async append() { throw new Error("sessionPersistence is read-only in the dshr sidecar"); },
      async flush() {},
      async close() {},
    };
  },
  async create() { throw new Error("sessionPersistence is read-only in the dshr sidecar"); },
  async flush() {},
};

const agentPresetsService = {
  list: () => (hostInfo.presets.length > 0 ? hostInfo.presets : []),
  get: (key) => hostInfo.presets.find((preset) => preset.key === String(key)),
};

const credentialsServiceStub = {
  get: async () => undefined,
  list: async () => [],
  has: async () => false,
};

let hostJobs = [];

async function refreshHostJobs() {
  try {
    const payload = await hostFetchJson("/v1/internal/jobs");
    hostJobs = Array.isArray(payload?.jobs) ? payload.jobs : [];
  } catch {
    // The server may not be listening yet; the timer retries.
  }
}

async function hostJobsRequest(path, init) {
  return hostFetchJson(path, init);
}

async function* hostLlmStream(options) {
  const bridge = await readHostBridge();
  if (!bridge) throw new Error("host bridge is unavailable");
  const response = await fetch(bridge.url + "/v1/internal/llm/stream", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-dshr-internal-token": bridge.token,
    },
    body: JSON.stringify(options ?? {}),
    signal: AbortSignal.timeout(120_000),
  });
  if (!response.ok) throw new Error(`host llm HTTP ${response.status}`);
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  for (;;) {
    const { value, done } = await reader.read();
    buffer += decoder.decode(value ?? new Uint8Array(), { stream: !done });
    let newline = buffer.indexOf("\n");
    while (newline >= 0) {
      const line = buffer.slice(0, newline).trim();
      buffer = buffer.slice(newline + 1);
      if (line !== "") yield JSON.parse(line);
      newline = buffer.indexOf("\n");
    }
    if (done) break;
  }
  const tail = buffer.trim();
  if (tail !== "") yield JSON.parse(tail);
}

const llmAdapters = new Map();
const llmService = {
  registerAdapter(providers, adapter) {
    const names = Array.isArray(providers) ? providers : [providers];
    for (const provider of names) llmAdapters.set(String(provider), adapter);
    return () => {
      for (const provider of names) {
        if (llmAdapters.get(String(provider)) === adapter) llmAdapters.delete(String(provider));
      }
    };
  },
  async *stream(options) {
    const adapter = llmAdapters.get(String(options?.provider ?? ""));
    if (adapter && typeof adapter.stream === "function") {
      yield* adapter.stream(options);
      return;
    }
    yield* hostLlmStream(options);
  },
};

const conversationService = {
  list: () => hostSessions.map(sessionSummary),
  get: (id) => hostSessions.find((session) => session.id === String(id)),
  messages: async (id) =>
    hostSessions.find((session) => session.id === String(id))?.log ?? [],
};

const jobsService = {
  list: () => hostJobs,
  get: (id) => hostJobs.find((job) => job.id === String(id)),
  output: async (id) =>
    (await hostJobsRequest(`/v1/internal/jobs/output?id=${encodeURIComponent(String(id))}`)).output,
  kill: async (id) => {
    await hostJobsRequest("/v1/internal/jobs/kill", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ id: String(id) }),
    });
    return true;
  },
};

const sessionQueryService = {
  list: () => hostSessions.map(sessionSummary),
  search: async (query) => {
    const needle = String(query ?? "").trim().toLowerCase();
    if (needle === "") return hostSessions.map(sessionSummary);
    return hostSessions
      .filter((session) => {
        const haystack = `${session.id} ${session.header?.title ?? ""}`.toLowerCase();
        return haystack.includes(needle);
      })
      .map(sessionSummary);
  },
};

const pluginPackagesService = {
  list: () => hostInfo.pluginPackages,
  get: (name) => hostInfo.pluginPackages.find((entry) => entry.name === String(name)),
};

// Approval is fail-closed in the sidecar: there is no human to ask here.
const approvalService = {
  request: async (request) => ({
    approved: false,
    decision: "deny",
    reason: "the dshr sidecar cannot prompt for approval",
    request,
  }),
  interactive: false,
};

const agentDefaultModelService = {
  get provider() { return hostInfo.provider; },
  get model() { return hostInfo.model; },
  get: () => ({ provider: hostInfo.provider, model: hostInfo.model }),
};

// `commands` service: plugin slash-commands. The sidecar keeps the registry and
// runs handlers on demand; wiring them into the host UI is a later increment.
const commandsRegistry = new Map();
const commandsService = {
  register: (command) => {
    const name = command?.name;
    if (typeof name !== "string" || name.length === 0) {
      throw new Error("command name is required");
    }
    commandsRegistry.set(name, command);
    // Every command is also an MCP tool, so the host can list and run it: the
    // agent registry exposes it as `cmd__<plugin>__<name>`.
    const toolName = `__dshr_command__${name}`;
    tools.set(toolName, {
      name: toolName,
      description: command.description || `Plugin command '${name}'`,
      inputSchema: {
        type: "object",
        properties: {
          args: { type: "string", description: "Command arguments" },
          agent: { type: "object", description: "Session agent descriptor" },
        },
        additionalProperties: false,
        "x-dshr-command": {
          hint: typeof command.input?.hint === "string" ? command.input.hint : null,
          attachments: command.input?.attachments === true,
        },
      },
      handler: async (args) => {
        const raw = typeof args?.args === "string" ? args.args : "";
        const result = await command.handler({
          command: name,
          rawInput: raw,
          args: raw,
          agent: args?.agent,
          env: {},
        });
        return typeof result === "string" ? result : JSON.stringify(result ?? null);
      },
    });
    return () => {
      commandsRegistry.delete(name);
      tools.delete(toolName);
    };
  },
  list: () =>
    [...commandsRegistry.values()].map((command) => ({
      name: command.name,
      description: command.description ?? "",
      input: command.input,
    })),
  get: (name) => commandsRegistry.get(String(name)),
  run: async (name, invocation) => {
    const command = commandsRegistry.get(String(name));
    if (!command) throw new Error(`unknown command '${name}'`);
    return command.handler(invocation);
  },
};

// `subagents` service: provider registry only. dshr's agent tree lives in the
// host process, so the sidecar cannot start children itself; plugins that need a
// provider find the registered ones and degrade when there are none.
const subagentProviders = new Map();
const subagentsService = {
  list: () => [...subagentProviders.keys()],
  getProvider: (name) => subagentProviders.get(String(name)),
  registerProvider: (provider) => {
    const name = provider?.name;
    if (typeof name !== "string" || name.length === 0) {
      throw new Error("subagent provider name is required");
    }
    subagentProviders.set(name, provider);
    ctx.emit("subagent/provider-added", provider);
    return () => {
      subagentProviders.delete(name);
      ctx.emit("subagent/provider-removed", name);
    };
  },
  // The remaining Host subagent surface is not implemented yet. These two
  // functions exist so plugins that guard an older, remove-only delivery API
  // (AgentTeams) can finish loading. Calling them is an explicit error rather
  // than a silent no-op. The real start/send contract is wired separately.
  followup: async () => {
    throw new Error("subagent followup is not available in this dshr build");
  },
  sendMessage: async () => {
    throw new Error("subagent message delivery is not available in this dshr build");
  },
  // Host setup hook for continuable children. dshr has no host subagent
  // children yet, so retain the registration (and its disposer) for the
  // future start path without inventing a child that does not exist.
  registerContinuableSetup: (setup) => {
    if (typeof setup !== "function") throw new Error("continuable setup must be a function");
    subagentContinuableSetups.add(setup);
    return () => {
      subagentContinuableSetups.delete(setup);
    };
  },
};
const subagentContinuableSetups = new Set();

// ---------------------------------------------------------------------------
// t6: session projection registry and thread/event-log bridge.
//
// Reference `SessionProjectionRegistry` contract: domain units register a key,
// a state schema, init/apply folds, an optional client view and a state
// version; the registry drives every live unit synchronously as committed
// events arrive, notifies per-key `onChanged` listeners and then
// `onEventChanged` once per event, and persists checkpoints as a cold-read
// shortcut. The sidecar receives events from the host snapshot/live feed (the
// full redacted journal: every seq/type/turn id, bounded previews only).
// ---------------------------------------------------------------------------
const PROJECTION_CACHE_VERSION = 1;
const projectionCachePath = path.join(profileHome, "projection-cache.json");

function cloneProjectionValue(value) {
  if (value === undefined) return undefined;
  try {
    return JSON.parse(JSON.stringify(value));
  } catch {
    return value;
  }
}

function projectionPreviewText(content, limit) {
  let text = "";
  let unread = false;
  for (const block of Array.isArray(content) ? content : []) {
    if (!block || block.type !== "text" || typeof block.text !== "string") continue;
    if (text.length >= limit * 2) {
      unread = true;
      break;
    }
    const clipped = block.text.length > limit * 2;
    const chunk = clipped ? block.text.slice(0, limit * 2) : block.text;
    text += text === "" ? chunk : ` ${chunk}`;
    if (clipped) {
      unread = true;
      break;
    }
  }
  const normalized = text.replace(/\s+/g, " ").trim();
  if (normalized.length > limit - 1) return `${normalized.slice(0, limit - 1).trimEnd()}…`;
  return unread ? `${normalized}…` : normalized;
}

function normalizeProjectionSchema(schema, label, key) {
  if (schema && typeof schema.parse === "function") return schema;
  if (typeof schema === "function") return { parse: (value) => schema(value) };
  throw new Error(`session projection ${JSON.stringify(key)} ${label} must provide parse()`);
}

function readProjectionCacheDocument() {
  try {
    const parsed = JSON.parse(require("node:fs").readFileSync(projectionCachePath, "utf8"));
    if (
      parsed &&
      parsed.version === PROJECTION_CACHE_VERSION &&
      parsed.sessions &&
      typeof parsed.sessions === "object"
    ) {
      return parsed;
    }
  } catch {
    // Missing or corrupt cache: cold fold is always correct.
  }
  return { version: PROJECTION_CACHE_VERSION, sessions: {} };
}

function writeProjectionCacheDocument(document) {
  try {
    const sync = require("node:fs");
    sync.mkdirSync(path.dirname(projectionCachePath), { recursive: true });
    const temporary = `${projectionCachePath}.tmp-${process.pid}-${Date.now()}`;
    sync.writeFileSync(temporary, JSON.stringify(document, null, 2), {
      encoding: "utf8",
      mode: 0o600,
    });
    sync.renameSync(temporary, projectionCachePath);
  } catch (error) {
    console.error("[cordis] projection cache persist failed:", error);
  }
}

function projectionLifecycle(header) {
  return {
    createdAt: Number(header?.createdAt) || 0,
    cwd: typeof header?.cwd === "string" ? header.cwd : "",
    isSeeded: Boolean(header?.isSeeded),
  };
}

function sameProjectionLifecycle(left, right) {
  return (
    Boolean(left) &&
    Boolean(right) &&
    Number(left.createdAt) === Number(right.createdAt) &&
    String(left.cwd ?? "") === String(right.cwd ?? "") &&
    Boolean(left.isSeeded) === Boolean(right.isSeeded)
  );
}

function projectionSelection(keys) {
  if (keys === undefined || keys === null) return undefined;
  if (keys instanceof Set) return keys;
  if (Array.isArray(keys)) return new Set(keys);
  return undefined;
}

/// Effective cursor for reads: during an event drive it is the event's seq
/// (a snapshot read inside `onChanged` sees that event, not later ones).
function projectionSessionCursor(session) {
  const last = Number.isFinite(session?.lastSeq) ? session.lastSeq : -1;
  const cursor = session?.projectionCursor;
  return Number.isFinite(cursor) ? Math.min(last, cursor) : last;
}

function projectionSession(subject) {
  if (typeof subject === "string") return hostSessions.find((session) => session.id === subject);
  if (!subject || typeof subject !== "object") return undefined;
  if (typeof subject.readonlyView === "function" && Array.isArray(subject.events)) return subject;
  if (typeof subject.id === "string") {
    const live = hostSessions.find((session) => session.id === subject.id);
    if (live) return live;
    if (Array.isArray(subject.events) && subject.header) return subject;
  }
  return undefined;
}

class SessionProjectionRegistry {
  constructor() {
    this.registrations = new Map();
    this.summaryKeySet = undefined;
    this.listeners = new Set();
    this.eventListeners = new Set();
    this.deprecatedStateOfKeys = new Set();
    this.sessionIndex = new Map();
    this.cache = readProjectionCacheDocument();
  }

  normalizeDefinition(definition) {
    if (!definition || typeof definition !== "object") {
      throw new Error("session projection definition must be an object");
    }
    const key = definition.key;
    if (typeof key !== "string" || key.length === 0) {
      throw new Error("session projection key must be a non-empty string");
    }
    if (!Number.isSafeInteger(definition.stateVersion) || definition.stateVersion < 0) {
      throw new Error(
        `session projection ${JSON.stringify(key)} stateVersion must be a non-negative integer`,
      );
    }
    if (typeof definition.init !== "function" || typeof definition.apply !== "function") {
      throw new Error(`session projection ${JSON.stringify(key)} needs init and apply functions`);
    }
    const stateSchema = normalizeProjectionSchema(
      definition.stateSchema,
      "stateSchema",
      key,
    );
    let wire;
    if (definition.wire !== undefined) {
      if (
        !definition.wire ||
        typeof definition.wire.view !== "function"
      ) {
        throw new Error(`session projection ${JSON.stringify(key)} wire needs a view function`);
      }
      wire = {
        view: definition.wire.view,
        viewSchema: normalizeProjectionSchema(
          definition.wire.viewSchema,
          "wire.viewSchema",
          key,
        ),
        summary: definition.wire.summary !== false,
      };
    }
    return {
      key,
      stateSchema,
      init: definition.init,
      apply: definition.apply,
      wire,
      stateVersion: definition.stateVersion,
    };
  }

  installInternal(definition) {
    const erased = this.normalizeDefinition(definition);
    const existing = this.registrations.get(erased.key);
    if (existing && existing.refs > 0 && !existing.internal) return existing;
    const registration = { def: erased, cells: new Map(), refs: 1, internal: true };
    this.registrations.set(erased.key, registration);
    this.summaryKeySet = undefined;
    return registration;
  }

  register(definition) {
    let erased;
    try {
      erased = this.normalizeDefinition(definition);
    } catch (error) {
      const rejected = Promise.reject(error);
      rejected.catch(() => {});
      return Object.assign(async () => {}, {
        then: (onFulfilled, onRejected) => rejected.then(onFulfilled, onRejected),
        catch: (onRejected) => rejected.catch(onRejected),
        finally: (onFinally) => rejected.finally(onFinally),
      });
    }
    const existing = this.registrations.get(erased.key);
    let registration;
    let disposed = false;
    const release = async () => {
      if (disposed) return;
      disposed = true;
      registration.refs = Math.max(0, registration.refs - 1);
      if (registration.refs === 0) this.summaryKeySet = undefined;
    };
    if (existing && existing.refs > 0 && !existing.internal) {
      if (existing.def.stateVersion !== erased.stateVersion) {
        const error = new Error(
          `session projection key ${JSON.stringify(erased.key)} is already registered at stateVersion ${existing.def.stateVersion}; refusing to share it with stateVersion ${erased.stateVersion}`,
        );
        const rejected = Promise.reject(error);
        rejected.catch(() => {});
        return Object.assign(async () => {}, {
          then: (onFulfilled, onRejected) => rejected.then(onFulfilled, onRejected),
          catch: (onRejected) => rejected.catch(onRejected),
          finally: (onFinally) => rejected.finally(onFinally),
        });
      }
      if (existing.def.wire?.summary !== erased.wire?.summary) {
        const error = new Error(
          `session projection key ${JSON.stringify(erased.key)} is already registered with summary=${String(existing.def.wire?.summary)}; refusing to share it with summary=${String(erased.wire?.summary)}`,
        );
        const rejected = Promise.reject(error);
        rejected.catch(() => {});
        return Object.assign(async () => {}, {
          then: (onFulfilled, onRejected) => rejected.then(onFulfilled, onRejected),
          catch: (onRejected) => rejected.catch(onRejected),
          finally: (onFinally) => rejected.finally(onFinally),
        });
      }
      existing.refs += 1;
      registration = existing;
    } else {
      // A plugin unit replaces an internal built-in of the same key; its
      // registrants own the key from here on.
      registration = { def: erased, cells: new Map(), refs: 1, internal: false };
      this.registrations.set(erased.key, registration);
      this.summaryKeySet = undefined;
    }
    const handle = {
      dispose: async () => {
        await release();
      },
      stateOf: (session) => this.handleState(registration, session),
      readerFor: (session) => () => handle.stateOf(session),
    };
    const promise = Promise.resolve(handle);
    return Object.assign(
      async () => {
        await release();
      },
      {
        then: (onFulfilled, onRejected) => promise.then(onFulfilled, onRejected),
        catch: (onRejected) => promise.catch(onRejected),
        finally: (onFinally) => promise.finally(onFinally),
      },
    );
  }

  persistCache() {
    const sessions = {};
    for (const [sessionId, entry] of Object.entries(this.cache.sessions ?? {})) {
      sessions[sessionId] = {
        lifecycle: cloneProjectionValue(entry.lifecycle),
        rows: cloneProjectionValue(entry.rows ?? {}) ?? {},
      };
    }
    for (const registration of this.registrations.values()) {
      for (const [sessionId, cell] of registration.cells.entries()) {
        if (!cell.lifecycle) continue;
        const entry =
          sessions[sessionId] ??
          (sessions[sessionId] = { lifecycle: cell.lifecycle, rows: {} });
        if (!sameProjectionLifecycle(entry.lifecycle, cell.lifecycle)) {
          entry.lifecycle = cell.lifecycle;
          entry.rows = {};
        }
        entry.rows[registration.def.key] = {
          ver: registration.def.stateVersion,
          seq: cell.observedSeq,
          val: cloneProjectionValue(cell.state),
        };
      }
    }
    this.cache = { version: PROJECTION_CACHE_VERSION, sessions };
    writeProjectionCacheDocument(this.cache);
  }

  cachedRow(session, key, stateVersion, limit = session.lastSeq) {
    const entry = this.cache.sessions?.[session.id];
    if (!entry || !sameProjectionLifecycle(entry.lifecycle, projectionLifecycle(session.header))) {
      return undefined;
    }
    const row = entry.rows?.[key];
    if (!row || row.ver !== stateVersion || !Number.isFinite(Number(row.seq))) return undefined;
    if (Number(row.seq) > limit) return undefined;
    return row;
  }

  buildCell(definition, session, throughSeq) {
    const limit = Number.isFinite(Number(throughSeq)) ? Number(throughSeq) : session.lastSeq;
    let state;
    let observedSeq;
    const row = this.cachedRow(session, definition.key, definition.stateVersion, limit);
    if (row !== undefined && Number(row.seq) <= limit) {
      try {
        state = definition.stateSchema.parse(cloneProjectionValue(row.val));
        observedSeq = Number(row.seq);
      } catch {
        state = undefined;
      }
    }
    if (state === undefined) {
      state = definition.init(session.header, session.inheritedEventCount ?? 0);
      observedSeq = -1;
    }
    for (const event of session.log) {
      if (event.seq <= observedSeq || event.seq > limit) continue;
      state = definition.apply(state, event);
      observedSeq = event.seq;
    }
    return {
      state,
      observedSeq,
      views: [undefined, undefined],
      lifecycle: projectionLifecycle(session.header),
    };
  }

  advanceCell(definition, cell, session, throughSeq) {
    const limit = Number.isFinite(Number(throughSeq)) ? Number(throughSeq) : session.lastSeq;
    if (cell.observedSeq >= limit) return false;
    let advanced = false;
    for (const event of session.log) {
      if (event.seq <= cell.observedSeq || event.seq > limit) continue;
      const previousState = cell.state;
      const next = definition.apply(previousState, event);
      if (!Object.is(next, previousState)) {
        cell.views[0] = cell.views[1];
        cell.views[1] = undefined;
      }
      cell.state = next;
      cell.observedSeq = event.seq;
      advanced = true;
    }
    cell.lifecycle = projectionLifecycle(session.header);
    return advanced;
  }

  cellFor(registration, session) {
    this.sessionIndex.set(session.id, session);
    const definition = registration.def;
    const cursor = projectionSessionCursor(session);
    let cell = registration.cells.get(session.id);
    let changed = false;
    if (cell === undefined) {
      cell = this.buildCell(definition, session, cursor);
      registration.cells.set(session.id, cell);
      changed = true;
    } else if (this.advanceCell(definition, cell, session, cursor)) {
      changed = true;
    }
    if (changed) this.persistCache();
    return cell;
  }

  handleState(registration, session) {
    const resolved = projectionSession(session);
    if (!resolved) {
      throw new Error(`session projection ${JSON.stringify(registration.def.key)} cannot read a missing session`);
    }
    return this.cellFor(registration, resolved).state;
  }

  resetSession(sessionId) {
    for (const registration of this.registrations.values()) {
      registration.cells.delete(sessionId);
    }
    if (this.cache.sessions?.[sessionId]) {
      delete this.cache.sessions[sessionId];
      writeProjectionCacheDocument(this.cache);
    }
  }

  /// Drive newly committed events synchronously when a live session update
  /// arrives; listeners fire inside this call, before the feed handler returns.
  sync(previousSessions, nextSessions) {
    const previous = new Map(previousSessions.map((session) => [session.id, session]));
    for (const session of nextSessions) {
      this.sessionIndex.set(session.id, session);
      const old = previous.get(session.id);
      if (!old) continue;
      if (session.lastSeq < old.lastSeq) {
        this.resetSession(session.id);
        continue;
      }
      this.drive(session, old.lastSeq);
    }
  }

  drive(session, previousLastSeq) {
    this.sessionIndex.set(session.id, session);
    const observed = this.listeners.size > 0 || this.eventListeners.size > 0;
    const newEvents = session.log.filter(
      (event) => event.seq > previousLastSeq && event.seq <= session.lastSeq,
    );
    if (newEvents.length === 0) return;
    let advanced = false;
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      let cell = registration.cells.get(session.id);
      if (cell === undefined) {
        cell = this.buildCell(definition, session, previousLastSeq);
        registration.cells.set(session.id, cell);
        advanced = true;
      } else if (cell.observedSeq < previousLastSeq) {
        if (this.advanceCell(definition, cell, session, previousLastSeq)) advanced = true;
      }
    }
    for (const event of newEvents) {
      const changes = [];
      session.projectionCursor = event.seq;
      try {
        for (const registration of this.registrations.values()) {
          if (registration.refs === 0) continue;
          const definition = registration.def;
          const cell = registration.cells.get(session.id);
          if (cell === undefined || cell.observedSeq >= event.seq) continue;
          const previousState = cell.state;
          let next;
          try {
            next = definition.apply(previousState, event);
          } catch (error) {
            console.error(
              `[cordis] session projection ${JSON.stringify(definition.key)} apply failed:`,
              error,
            );
            continue;
          }
          const changed = !Object.is(next, previousState);
          cell.state = next;
          cell.observedSeq = event.seq;
          cell.lifecycle = projectionLifecycle(session.header);
          advanced = true;
          if (!changed || definition.wire === undefined) continue;
          cell.views[0] = cell.views[1];
          if (!observed) {
            cell.views[1] = undefined;
            continue;
          }
          let rawView;
          try {
            rawView = definition.wire.view(next);
          } catch (error) {
            console.error(
              `[cordis] session projection ${JSON.stringify(definition.key)} view failed:`,
              error,
            );
            cell.views[1] = undefined;
            continue;
          }
          cell.views[1] = rawView;
          if (Object.is(cell.views[0], cell.views[1])) continue;
          let value;
          try {
            value = definition.wire.viewSchema.parse(rawView);
          } catch (error) {
            console.error(
              `[cordis] session projection ${JSON.stringify(definition.key)} view schema failed:`,
              error,
            );
            continue;
          }
          changes.push({ key: definition.key, val: value });
          for (const listener of [...this.listeners]) {
            try {
              listener(session, definition.key, value, event.seq);
            } catch (error) {
              console.error("[cordis] sessionProjections.onChanged listener failed:", error);
            }
          }
        }
      } finally {
        if (changes.length > 0) {
          for (const listener of [...this.eventListeners]) {
            try {
              listener(session, changes, event.seq);
            } catch (error) {
              console.error("[cordis] sessionProjections.onEventChanged listener failed:", error);
            }
          }
        }
        delete session.projectionCursor;
      }
    }
    if (advanced) this.persistCache();
  }

  snapshot(subject, keys) {
    const session = projectionSession(subject);
    if (!session) return { asOfSeq: -1, values: {}, meta: {} };
    const selection = projectionSelection(keys);
    const values = {};
    const meta = {};
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      if (definition.wire === undefined) continue;
      if (selection !== undefined && !selection.has(definition.key)) continue;
      const cell = this.cellFor(registration, session);
      let value;
      try {
        value = definition.wire.viewSchema.parse(definition.wire.view(cell.state));
      } catch (error) {
        console.error(
          `[cordis] session projection ${JSON.stringify(definition.key)} snapshot failed:`,
          error,
        );
        continue;
      }
      values[definition.key] = value;
      meta[definition.key] = {
        seq: cell.observedSeq,
        stateVersion: definition.stateVersion,
        registered: true,
        error: false,
      };
    }
    return {
      asOfSeq: projectionSessionCursor(session),
      values,
      meta,
    };
  }

  snapshotData(data, keys) {
    return this.snapshot(data, keys);
  }

  cachedSnapshot(subject, keys) {
    const session = projectionSession(subject);
    if (!session) return undefined;
    const selection = projectionSelection(keys);
    const values = {};
    let asOfSeq;
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      if (definition.wire === undefined) continue;
      if (selection !== undefined && !selection.has(definition.key)) continue;
      const cell = registration.cells.get(session.id);
      if (cell === undefined) continue;
      try {
        values[definition.key] = definition.wire.viewSchema.parse(
          definition.wire.view(cell.state),
        );
      } catch {
        continue;
      }
      if (asOfSeq === undefined || cell.observedSeq < asOfSeq) asOfSeq = cell.observedSeq;
    }
    return asOfSeq === undefined ? undefined : { asOfSeq, values };
  }

  summaryKeys() {
    if (this.summaryKeySet === undefined) {
      const keys = new Set();
      for (const registration of this.registrations.values()) {
        if (registration.refs === 0) continue;
        if (registration.def.wire === undefined || !registration.def.wire.summary) continue;
        keys.add(registration.def.key);
      }
      this.summaryKeySet = keys;
    }
    return this.summaryKeySet;
  }

  onChanged(listener) {
    if (typeof listener !== "function") return () => {};
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  onEventChanged(listener) {
    if (typeof listener !== "function") return () => {};
    this.eventListeners.add(listener);
    return () => this.eventListeners.delete(listener);
  }

  stateOf(session, key) {
    if (!this.deprecatedStateOfKeys.has(key)) {
      this.deprecatedStateOfKeys.add(key);
      console.error(
        `[cordis] sessionProjections.stateOf(session, ${JSON.stringify(key)}) is deprecated; read handle.stateOf(session)`,
      );
    }
    const registration = this.registrations.get(key);
    if (registration === undefined || registration.refs === 0) return undefined;
    return this.handleState(registration, session);
  }

  checkpoint(session) {
    const resolved = projectionSession(session);
    if (!resolved) return {};
    const rows = {};
    for (const registration of this.registrations.values()) {
      const cell =
        registration.refs === 0
          ? registration.cells.get(resolved.id)
          : this.cellFor(registration, resolved);
      if (cell === undefined) continue;
      rows[registration.def.key] = {
        ver: registration.def.stateVersion,
        seq: cell.observedSeq,
        val: cloneProjectionValue(cell.state),
      };
    }
    return rows;
  }

  restoreFloor(checkpoint) {
    let floor;
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const row = checkpoint?.[registration.def.key];
      const need =
        row !== undefined && row.ver === registration.def.stateVersion
          ? Number(row.seq) + 1
          : 1;
      floor = floor === undefined ? need : Math.min(floor, need);
    }
    if (floor === undefined) return undefined;
    return Math.max(floor - 1, 1);
  }

  viewCheckpoint(checkpoint, keys) {
    const selection = projectionSelection(keys);
    const values = {};
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      if (definition.wire === undefined) continue;
      if (selection !== undefined && !selection.has(definition.key)) continue;
      const row = checkpoint?.[definition.key];
      if (row === undefined || row.ver !== definition.stateVersion) continue;
      try {
        const state = definition.stateSchema.parse(cloneProjectionValue(row.val));
        values[definition.key] = definition.wire.viewSchema.parse(
          definition.wire.view(state),
        );
      } catch {
        continue;
      }
    }
    return values;
  }

  restore(checkpoint, events, baseSeq, header, inheritedEventCount) {
    const ordered = Array.isArray(events) ? [...events] : [];
    const startSeq = Number(baseSeq) || 1;
    const endSeq = ordered.at(-1)?.seq ?? startSeq - 1;
    const values = {};
    const refreshed = {};
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      const row = checkpoint?.[definition.key];
      const usable =
        row !== undefined &&
        row.ver === definition.stateVersion &&
        Number(row.seq) >= startSeq - 1 &&
        Number(row.seq) <= endSeq;
      if (!usable && startSeq > 1) {
        throw new Error(
          `session projection ${JSON.stringify(definition.key)} cannot restore from seq ${startSeq}: its checkpoint row is missing, version-mismatched, or beyond the supplied log end; re-read from seq 1`,
        );
      }
      let state;
      let fromSeq;
      if (usable) {
        state = definition.stateSchema.parse(cloneProjectionValue(row.val));
        fromSeq = Number(row.seq);
      } else {
        state = definition.init(header, inheritedEventCount ?? 0);
        fromSeq = startSeq - 1;
      }
      for (const event of ordered) {
        if (event.seq <= fromSeq) continue;
        if (event.seq > endSeq) break;
        state = definition.apply(state, event);
      }
      if (definition.wire !== undefined) {
        values[definition.key] = definition.wire.viewSchema.parse(
          definition.wire.view(state),
        );
      }
      refreshed[definition.key] = {
        ver: definition.stateVersion,
        seq: endSeq,
        val: cloneProjectionValue(state),
      };
    }
    return { snapshot: { asOfSeq: endSeq, values }, checkpoint: refreshed };
  }

  hydrate(sessionOrView, checkpoint, events, baseSeq) {
    const session = projectionSession(sessionOrView);
    if (!session) {
      return { asOfSeq: -1, values: {} };
    }
    const ordered = Array.isArray(events) ? [...events] : session.log;
    const endSeq = ordered.at(-1)?.seq ?? (Number(baseSeq) || 1) - 1;
    let complete = true;
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const cell = registration.cells.get(session.id);
      if (!cell || cell.observedSeq !== endSeq) {
        complete = false;
        break;
      }
    }
    if (complete) return this.snapshot(session);
    const restored = this.restore(
      checkpoint,
      ordered,
      baseSeq,
      session.header,
      session.inheritedEventCount ?? 0,
    );
    for (const registration of this.registrations.values()) {
      if (registration.refs === 0) continue;
      const row = restored.checkpoint[registration.def.key];
      if (!row) continue;
      registration.cells.set(session.id, {
        state: row.val,
        observedSeq: row.seq,
        views: [undefined, undefined],
        lifecycle: projectionLifecycle(session.header),
      });
    }
    this.persistCache();
    return restored.snapshot;
  }
}

const projectionRegistry = new SessionProjectionRegistry();

// Built-in units registered with the same fold contract plugins use. Each is
// replaced when a plugin registers the same key (reference parity lets the
// domain own the key).
projectionRegistry.installInternal({
  key: "sessionStats",
  stateVersion: 1,
  stateSchema: { parse: (value) => value },
  init: () => ({ turns: 0, steps: 0, llmMs: 0 }),
  apply: (state, event) => {
    if (event.type === "turn/start") {
      return { ...state, turns: state.turns + 1 };
    }
    if (event.type === "assistant/message") {
      const latency = Number(event.data?.latencyMs ?? event.data?.latency_ms) || 0;
      return { ...state, steps: state.steps + 1, llmMs: state.llmMs + latency };
    }
    return state;
  },
  wire: {
    viewSchema: { parse: (value) => value },
    view: (state) => ({ turns: state.turns, steps: state.steps, llmMs: state.llmMs }),
    summary: true,
  },
});
projectionRegistry.installInternal({
  key: "tokenUsage",
  stateVersion: 1,
  stateSchema: { parse: (value) => value },
  init: () => ({
    uncachedInputTokens: 0,
    cacheReadTokens: 0,
    cacheWriteTokens: 0,
    outputTokens: 0,
  }),
  apply: (state, event) => {
    if (event.type !== "assistant/message") return state;
    const usage = event.data?.usage ?? {};
    const input = Number(usage.inputTokens) || 0;
    const cacheRead = Number(usage.cacheReadTokens) || 0;
    const cacheWrite = Number(usage.cacheWriteTokens) || 0;
    const output = Number(usage.outputTokens) || 0;
    const next = {
      uncachedInputTokens: state.uncachedInputTokens + Math.max(0, input - cacheRead),
      cacheReadTokens: state.cacheReadTokens + cacheRead,
      cacheWriteTokens: state.cacheWriteTokens + cacheWrite,
      outputTokens: state.outputTokens + output,
    };
    if (
      next.uncachedInputTokens === state.uncachedInputTokens &&
      next.cacheReadTokens === state.cacheReadTokens &&
      next.cacheWriteTokens === state.cacheWriteTokens &&
      next.outputTokens === state.outputTokens
    ) {
      return state;
    }
    return next;
  },
  wire: {
    viewSchema: { parse: (value) => value },
    view: (state) => state,
    summary: true,
  },
});
projectionRegistry.installInternal({
  key: "turnOutline",
  stateVersion: 2,
  stateSchema: { parse: (value) => value },
  init: () => ({ turns: [], draft: "" }),
  apply: (state, event) => {
    switch (event.type) {
      case "turn/start": {
        const turn = Number(event.data?.turn);
        if (!Number.isFinite(turn)) return state;
        const last = state.turns.at(-1);
        if (last !== undefined && turn <= last.turn) return state;
        const legacyPrompt =
          typeof event.data?.prompt === "string" ? event.data.prompt : "";
        const legacyResponse =
          typeof event.data?.response === "string" ? event.data.response : "";
        return {
          turns: [
            ...state.turns,
            {
              turn,
              seq: event.seq,
              prompt: legacyPrompt,
              response: legacyResponse,
            },
          ],
          draft: "",
        };
      }
      case "user/message": {
        if (event.data?.source?.kind !== "user") return state;
        const last = state.turns.at(-1);
        if (last === undefined || last.prompt !== "") return state;
        const prompt = projectionPreviewText(event.data?.content, 50);
        if (prompt === "") return state;
        return {
          turns: [...state.turns.slice(0, -1), { ...last, prompt }],
          draft: state.draft,
        };
      }
      case "assistant/message": {
        const draft = projectionPreviewText(event.data?.message?.content, 120);
        if (draft === "" || draft === state.draft) return state;
        return { turns: state.turns, draft };
      }
      case "turn/end": {
        if (state.draft === "") return state;
        const last = state.turns.at(-1);
        if (last === undefined || last.response === state.draft) {
          return { turns: state.turns, draft: "" };
        }
        return {
          turns: [...state.turns.slice(0, -1), { ...last, response: state.draft }],
          draft: "",
        };
      }
      default:
        return state;
    }
  },
  wire: {
    viewSchema: { parse: (value) => value },
    view: (state) => state.turns,
    summary: false,
  },
});

const sessionProjectionsService = {
  getProjections: (session, keys) => projectionRegistry.snapshot(session, keys),
  snapshot: (session, keys) => projectionRegistry.snapshot(session, keys),
  snapshotData: (data, keys) => projectionRegistry.snapshotData(data, keys),
  getProjectionsFromCache: (session, keys) => projectionRegistry.snapshot(session, keys),
  cachedSnapshot: (session, keys) => projectionRegistry.cachedSnapshot(session, keys),
  summaryKeys: () => projectionRegistry.summaryKeys(),
  onChanged: (listener) => projectionRegistry.onChanged(listener),
  onEventChanged: (listener) => projectionRegistry.onEventChanged(listener),
  register: (definition) => projectionRegistry.register(definition),
  stateOf: (session, key) => projectionRegistry.stateOf(session, key),
  checkpoint: (session) => projectionRegistry.checkpoint(session),
  restoreFloor: (checkpoint) => projectionRegistry.restoreFloor(checkpoint),
  viewCheckpoint: (checkpoint, keys) => projectionRegistry.viewCheckpoint(checkpoint, keys),
  restore: (checkpoint, events, baseSeq, header, inheritedEventCount) =>
    projectionRegistry.restore(checkpoint, events, baseSeq, header, inheritedEventCount),
  hydrate: (session, checkpoint, events, baseSeq) =>
    projectionRegistry.hydrate(session, checkpoint, events, baseSeq),
};

/// Persisted projection cache service (reference `sessionProjectionCache`
/// read face): serves client views straight from the durable checkpoint rows
/// without touching the live session log. Rows are keyed by the session
/// lifecycle (createdAt/cwd/isSeeded) and the unit stateVersion.
const sessionProjectionCacheService = {
  cachedSnapshot: (subject, keys) => {
    const session = projectionSession(subject);
    const id =
      session?.id ??
      (typeof subject === "string" ? subject : subject?.id ?? subject?.sessionId);
    if (typeof id !== "string" || id.length === 0) return undefined;
    const entry = projectionRegistry.cache.sessions?.[id];
    if (!entry) return undefined;
    const header = session?.header ?? subject?.header ?? subject;
    if (!sameProjectionLifecycle(entry.lifecycle, projectionLifecycle(header))) return undefined;
    const selection = projectionSelection(keys);
    const values = {};
    let asOfSeq;
    for (const registration of projectionRegistry.registrations.values()) {
      if (registration.refs === 0) continue;
      const definition = registration.def;
      if (definition.wire === undefined) continue;
      if (selection !== undefined && !selection.has(definition.key)) continue;
      const row = entry.rows?.[definition.key];
      if (!row || row.ver !== definition.stateVersion) continue;
      try {
        const state = definition.stateSchema.parse(cloneProjectionValue(row.val));
        values[definition.key] = definition.wire.viewSchema.parse(
          definition.wire.view(state),
        );
      } catch {
        continue;
      }
      if (asOfSeq === undefined || Number(row.seq) < asOfSeq) asOfSeq = Number(row.seq);
    }
    return asOfSeq === undefined ? undefined : { asOfSeq, values };
  },
  invalidate: (sessionId) => {
    const id = typeof sessionId === "string" ? sessionId : sessionId?.id;
    if (typeof id !== "string") return false;
    projectionRegistry.resetSession(id);
    return true;
  },
};

const sessionsService = {
  list: () => hostSessions,
  get: (id) => hostSessions.find((session) => session.id === id),
  /// Full redacted event log for one session (bounded previews only).
  eventLog: (id, options = {}) => {
    const session = hostSessions.find((item) => item.id === id);
    if (!session) return undefined;
    const fromSeq = Number.isFinite(Number(options.fromSeq)) ? Number(options.fromSeq) : 1;
    const toRaw = options.toSeq ?? options.toSeqExclusive;
    const toSeq = Number.isFinite(Number(toRaw)) ? Number(toRaw) : Number.POSITIVE_INFINITY;
    return {
      id: session.id,
      session: session.header,
      asOfSeq: session.lastSeq,
      last_seq: session.lastSeq,
      events: session.snapshotEvents(fromSeq, toSeq),
    };
  },
  events: (id, options = {}) => sessionsService.eventLog(id, options),
  readEvents: (id, fromSeq = 1, toSeqExclusive = Number.POSITIVE_INFINITY) =>
    Promise.resolve(
      sessionsService.eventLog(id, { fromSeq, toSeq: toSeqExclusive })?.events ?? [],
    ),
  /// Full thread view: ancestors, direct children and the redacted event log
  /// of every session in the lineage tree (origins side/rewind included).
  thread: (id) => {
    const target = hostSessions.find((session) => session.id === id);
    if (!target) return undefined;
    const byId = new Map(hostSessions.map((session) => [session.id, session]));
    const ancestors = [];
    let cursor = target.header?.parentSession;
    for (let guard = 0; cursor && guard < 64; guard += 1) {
      ancestors.push(cursor);
      cursor = byId.get(cursor)?.header?.parentSession;
    }
    ancestors.reverse();
    const rootSession = ancestors[0] ?? target.id;
    const childrenByParent = new Map();
    for (const session of hostSessions) {
      const parent = session.header?.parentSession;
      if (typeof parent !== "string" || parent === "") continue;
      const list = childrenByParent.get(parent) ?? [];
      list.push(session.id);
      childrenByParent.set(parent, list);
    }
    const lineageIds = [];
    const queue = [rootSession];
    const seen = new Set();
    while (queue.length > 0) {
      const current = queue.shift();
      if (seen.has(current)) continue;
      seen.add(current);
      lineageIds.push(current);
      for (const child of childrenByParent.get(current) ?? []) queue.push(child);
    }
    const children = (childrenByParent.get(target.id) ?? [])
      .map((childId) => byId.get(childId))
      .filter(Boolean)
      .map((session) => ({
        id: session.id,
        title: session.header?.title ?? "",
        origin: session.header?.origin ?? null,
        parentSession: session.header?.parentSession ?? null,
        delegationDepth: session.header?.delegationDepth ?? 0,
        lastSeq: session.lastSeq,
      }));
    const lineage = lineageIds
      .map((sessionId) => byId.get(sessionId))
      .filter(Boolean)
      .map((session) => ({
        session: session.header,
        events: session.snapshotEvents(1, Number.POSITIVE_INFINITY),
        lastSeq: session.lastSeq,
      }));
    return {
      session: target.header,
      rootSession,
      parentSession: target.header?.parentSession ?? null,
      origin: target.header?.origin ?? null,
      delegationDepth: target.header?.delegationDepth ?? 0,
      ancestors,
      children,
      lineage,
      lastSeq: target.lastSeq,
    };
  },
};

// ---------------------------------------------------------------------------
// C5.5 `pluginManager` host service: a thin facade over the server's plugin
// endpoints, authenticated with the per-run internal token from the host bridge.
// The upstream manager is pnpm-backed; dshr reuses the CLI it already ships
// (install/remove/enable/disable run in the server process), so a plugin sees one
// asynchronous contract instead of driving package managers itself.
// ---------------------------------------------------------------------------
async function pluginManagerCall(method, path, body) {
  const bridge = await readHostBridge();
  if (!bridge) return { ok: false, error: "no-host-bridge" };
  try {
    const response = await fetch(bridge.url + path, {
      method,
      headers: {
        "x-dshr-internal-token": bridge.token,
        "content-type": "application/json",
      },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(10000),
    });
    let payload = null;
    try {
      payload = await response.json();
    } catch {
      payload = null;
    }
    if (!response.ok) {
      const detail =
        payload && typeof payload.error === "string"
          ? payload.error
          : "status " + response.status;
      return {
        ok: false,
        error: detail,
        status: response.status,
        ...(payload && typeof payload === "object" ? { body: payload } : {}),
      };
    }
    return payload ?? { ok: true };
  } catch (error) {
    return { ok: false, error: String(error) };
  }
}

// Reference `listBundles()` returns an array of BundleInfo records; dshr's
// installed-plugin endpoint is adapted to the essential fields (including
// `names` filtering) so official clients can destructure the result. dshr
// does not reproduce DSH bundle-patch composition or registry update plans;
// installed plugins are already materialized in the profile.
async function pluginManagerBundles(options) {
  const payload = await pluginManagerCall("GET", "/v1/plugins/installed");
  if (payload && payload.ok === false) {
    throw new Error(`pluginManager: ${payload.error ?? "listing failed"}`);
  }
  const plugins = Array.isArray(payload?.plugins) ? payload.plugins : [];
  const only = Array.isArray(options?.names) ? new Set(options.names.map(String)) : null;
  return plugins
    .filter((plugin) => only === null || only.has(String(plugin.name)))
    .map((plugin) => {
      const name = String(plugin.name ?? "");
      const record = {
        name,
        package: typeof plugin.package === "string" ? plugin.package : name,
        official: name.startsWith("@deepseek-ai/dsh-"),
        availability: "installation",
        enabled: Boolean(plugin.enabled),
        installed: true,
        optional: false,
        removable: true,
        rows: [],
      };
      if (typeof plugin.version === "string") record.version = plugin.version;
      return record;
    });
}

const pluginManagerService = {
  list: (options) => pluginManagerBundles(options),
  listBundles: (options) => pluginManagerBundles(options),
  status: () => pluginManagerCall("GET", "/v1/plugins/status"),
  setPluginEnabled: (name, enabled) =>
    pluginManagerCall("POST", "/v1/plugins/toggle", { name, enabled: Boolean(enabled) }),
  installBundle: (spec, options) => {
    const approved = options?.approvedBuilds ?? options?.allowBuilds;
    const builds = Array.isArray(approved) ? approved.map(String) : [];
    return pluginManagerCall("POST", "/v1/plugins/install", {
      name: String(spec),
      ...(builds.length > 0 ? { approvedBuilds: builds } : {}),
    });
  },
  removeBundle: (name) => pluginManagerCall("POST", "/v1/plugins/remove", { name: String(name) }),
};

// C6.1: plugin-provided skills. A host half registers a provider factory with
// `ctx.skills.registerProvider`; the sidecar keeps the factories and answers the
// host's `__dshr_skills` control tool by calling `list`/`get` on demand, because
// loading a body may need the network on the plugin side.
const skillProviderFactories = [];
const skillProviderAbort = new AbortController();

const skillsService = {
  registerProvider: (factory) => {
    if (typeof factory !== "function") {
      throw new Error("skills.registerProvider expects a function");
    }
    const entry = { factory, provider: null, invalidated: false };
    skillProviderFactories.push(entry);
    return () => {
      entry.provider = null;
      const index = skillProviderFactories.indexOf(entry);
      if (index >= 0) skillProviderFactories.splice(index, 1);
    };
  },
};

// Reference providers receive a control object with a lifetime `signal` and
// `invalidate()`. `invalidate` drops the cached provider so the next host
// lookup re-runs the factory and sees the changed catalog; providers are
// sidecar-scoped (dshr has no per-agent skill provider seat).
function skillProviderFor(entry) {
  if (entry.provider) return entry.provider;
  try {
    entry.provider = entry.factory({
      signal: skillProviderAbort.signal,
      invalidate: () => {
        entry.provider = null;
        entry.invalidated = true;
      },
    });
    return entry.provider;
  } catch (error) {
    console.error("[cordis] skills provider failed:", error);
    return null;
  }
}

const serviceMap = {
  webServer,
  credentials: credentialsService,
  sessions: sessionsService,
  sessionProjections: sessionProjectionsService,
  sessionProjectionCache: sessionProjectionCacheService,
  configForms: configFormsService,
  pluginManager: pluginManagerService,
  subagents: subagentsService,
  agents: agentsService,
  commands: commandsService,
  settings: settingsService,
  loader: loaderService,
  profileContext: profileContextService,
  workspaceRegistry: workspaceRegistryService,
  agentPresets: agentPresetsService,
  credentials: credentialsServiceStub,
  jobs: jobsService,
  sessionPersistence: sessionPersistenceService,
  sessionQuery: sessionQueryService,
  pluginPackages: pluginPackagesService,
  approval: approvalService,
  agentDefaultModel: agentDefaultModelService,
  skills: skillsService,
  llm: llmService,
  conversation: conversationService,
  sandboxPolicy: sandboxPolicyService,
  spillStore: spillStoreService,
  configEditor: configEditorService,
  hostCapabilities: hostCapabilitiesService,
};

const ctx = {
  // Reference loader context: the file URL the plugin package was loaded from.
  baseUrl: pathToFileURL(root + path.sep).href,
  // Plugin configuration (reference `ctx.config`); dshr has no per-plugin config
  // schema yet, so plugins see an empty object instead of `undefined`.
  config: {},
  tool: (definition) => addTool(definition),
  get: (name) => serviceMap[name],
  sessions: sessionsService,
  sessionProjections: sessionProjectionsService,
  sessionProjectionCache: sessionProjectionCacheService,
  subagents: subagentsService,
  agents: agentsService,
  commands: commandsService,
  settings: settingsService,
  loader: loaderService,
  profileContext: profileContextService,
  workspaceRegistry: workspaceRegistryService,
  agentPresets: agentPresetsService,
  credentials: credentialsServiceStub,
  jobs: jobsService,
  sessionPersistence: sessionPersistenceService,
  sessionQuery: sessionQueryService,
  pluginPackages: pluginPackagesService,
  approval: approvalService,
  agentDefaultModel: agentDefaultModelService,
  webServer,
  configForms: configFormsService,
  skills: skillsService,
  llm: llmService,
  conversation: conversationService,
  sandboxPolicy: sandboxPolicyService,
  spillStore: spillStoreService,
  configEditor: configEditorService,
  hostCapabilities: hostCapabilitiesService,
  unsupportedServices: unsupportedSidecarServices,
  dshr: {
    fs: null,
    exec: null,
    net: null,
    unsupportedServices: unsupportedSidecarServices,
  },
  // Reference fiber helper: run the callback only when every dependency exists.
  inject: (dependencies, callback) => {
    if (typeof callback !== "function") return () => {};
    const list = Array.isArray(dependencies) ? dependencies : [dependencies];
    const ready = list.every((name) => serviceMap[name] !== undefined);
    if (!ready) return () => {};
    try {
      const result = callback(ctx);
      return typeof result === "function" ? result : () => {};
    } catch (error) {
      console.error("[cordis] inject callback failed:", error);
      return () => {};
    }
  },
  log: (...args) => console.error("[cordis]", ...args),
  logger: {
    debug: (...args) => console.error("[cordis:debug]", ...args),
    info: (...args) => console.error("[cordis:info]", ...args),
    warn: (...args) => console.error("[cordis:warn]", ...args),
    error: (...args) => console.error("[cordis:error]", ...args),
  },
  // --- reference surface (ADR-040 §C-lite / cordis-compat) -----------------
  // `effect` runs a disposer factory; `on` subscribes to plugin-local events;
  // `provide` publishes a service under the name `ctx.get` uses.
  effect: (callback, label) => {
    try {
      const dispose = callback();
      return typeof dispose === "function" ? dispose : () => {};
    } catch (error) {
      console.error("[cordis] effect failed:", label ?? "", error);
      return () => {};
    }
  },
  on: (event, callback) => {
    if (typeof callback !== "function") return () => {};
    const listeners = eventListeners.get(event) ?? new Set();
    listeners.add(callback);
    eventListeners.set(event, listeners);
    return () => listeners.delete(callback);
  },
  emit: (event, ...args) => {
    const listeners = eventListeners.get(event);
    if (!listeners) return;
    for (const listener of [...listeners]) {
      try {
        listener(...args);
      } catch (error) {
        console.error("[cordis] listener failed:", event, error);
      }
    }
  },
  provide: (name, value) => {
    const resolved = typeof value === "function" ? value(ctx) : value;
    serviceMap[name] = resolved;
    return () => {
      if (serviceMap[name] === resolved) delete serviceMap[name];
    };
  },
  // DSH packages extend `Service` from @deepseek-ai/cordis, whose constructor
  // registers through `ctx.reflect.provide`; our single-plugin context maps it
  // onto the same service map.
  reflect: {
    provide: (name, value) => ctx.provide(name, value),
  },
  tools: {
    register: (definition) => {
      addTool(definition);
      return () => tools.delete(definition.name);
    },
    list: () => [...tools.values()],
  },
  systemPrompt: {
    section: (section) => {
      promptSections.push(section);
      return () => {
        const index = promptSections.indexOf(section);
        if (index >= 0) promptSections.splice(index, 1);
      };
    },
    sections: () => [...promptSections],
  },
  sandbox: {
    // dshr confines through its own sandbox policy; a plugin asking for a
    // narrower scope gets the workspace path back unchanged.
    confine: (value) => value,
  },
  fs: {
    readFile: async (name) => {
      if (!within(name, extraRead)) {
        throw new Error(`path escapes the workspace (no read grant): ${name}`);
      }
      return fs.readFile(confined(name, extraRead), "utf8");
    },
    writeFile: async (name, contents) => {
      if (!within(name, extraWrite)) {
        throw new Error(`path escapes the workspace (no write grant): ${name}`);
      }
      return fs.writeFile(confined(name, extraWrite), contents);
    },
    readdir: async (name) => {
      if (!within(name, extraRead)) {
        throw new Error(`path escapes the workspace (no read grant): ${name}`);
      }
      return fs.readdir(confined(name, extraRead));
    },
  },
  exec: () => {
    throw new Error("ctx.exec is disabled by the dshr capability bus");
  },
  net: () => {
    throw new Error("ctx.net is disabled by the dshr capability bus");
  },
};

// Keep the documented `ctx.dshr` surface complete after `ctx` is assembled.
ctx.dshr.fs = ctx.fs;
ctx.dshr.exec = ctx.exec;
ctx.dshr.net = ctx.net;

// Internal control tool (not served to the agent; the host filters `__dshr_`
// tools out of the registry). It reports the loopback port + route table.
addTool({
  name: "__dshr_routes",
  description: "internal: host HTTP route table",
  inputSchema: { type: "object" },
  handler: async () => {
    // `listen(0)` completes asynchronously; an early route query must not report
    // port 0 (the host would treat the plugin as route-less).
    if (httpServer && httpPort === 0) {
      await new Promise((resolve) => {
        if (httpServer.listening) resolve();
        else httpServer.once("listening", resolve);
      });
    }
    return {
      port: httpPort,
      token: httpToken,
      fallback: fallbackHandler !== null,
      fallbackAuth,
      upgrades: [...upgradeRoutes.values()].map((route) => ({ path: route.path, auth: route.auth })),
      routes: [
        ...[...webRoutes.exact.values()].map((route) => ({
          path: route.path,
          kind: "exact",
          auth: route.auth,
        })),
        ...[...webRoutes.prefix.values()].map((route) => ({
          path: route.path,
          kind: "prefix",
          auth: route.auth,
        })),
      ],
    };
  },
});

// Control tool for plugin-provided skills (C6.1). Like `__dshr_routes` it is
// filtered out of the agent's tool table; the host calls it to learn which
// candidates exist and to load one body.
addTool({
  name: "__dshr_skills",
  description: "internal: plugin-provided skill candidates and bodies",
  inputSchema: { type: "object" },
  handler: async (args) => {
    const action = args && typeof args.action === "string" ? args.action : "list";
    if (action === "list") {
      const skills = [];
      for (let index = 0; index < skillProviderFactories.length; index += 1) {
        const entry = skillProviderFactories[index];
        const provider = skillProviderFor(entry);
        if (!provider || typeof provider.list !== "function") continue;
        let candidates;
        try {
          candidates = await provider.list({ signal: skillProviderAbort.signal });
        } catch (error) {
          console.error("[cordis] skills list failed:", error);
          continue;
        }
        for (const candidate of Array.isArray(candidates) ? candidates : []) {
          const name = candidate && typeof candidate.name === "string" ? candidate.name : "";
          if (!name) continue;
          const description =
            candidate && typeof candidate.description === "string" ? candidate.description : "";
          skills.push({ index, name, description, candidate });
        }
      }
      return { skills };
    }
    if (action === "get") {
      const index = Number(args && args.index);
      const entry = Number.isInteger(index) ? skillProviderFactories[index] : undefined;
      if (!entry) return { error: "unknown skill provider" };
      const provider = skillProviderFor(entry);
      if (!provider || typeof provider.get !== "function") {
        return { error: "skill provider cannot load bodies" };
      }
      let loaded;
      try {
        loaded = await provider.get(args.candidate, {
          signal: skillProviderAbort.signal,
        });
      } catch (error) {
        return { error: String(error && error.message ? error.message : error) };
      }
      if (typeof loaded === "string") return { body: loaded };
      if (loaded && typeof loaded === "object") {
        for (const field of ["body", "content", "text", "markdown"]) {
          if (typeof loaded[field] === "string") return { body: loaded[field] };
        }
        try {
          return { body: JSON.stringify(loaded) };
        } catch (error) {
          return { error: String(error) };
        }
      }
      return { error: "skill provider returned no body" };
    }
    return { error: `unknown skills action '${action}'` };
  },
});

// Control tool for settings namespaces (C5.6). `list` returns the same redacted
// descriptors a plugin's own settings page would render, and `update` applies
// one user-layer patch with an optional revision fence. Secret values never
// travel back: the descriptor strips them, so a field the user leaves empty is
// simply absent from the patch and keeps its stored value.
addTool({
  name: "__dshr_settings",
  description: "internal: settings namespaces",
  inputSchema: { type: "object" },
  handler: async (args) => {
    const action = args && typeof args.action === "string" ? args.action : "list";
    if (action === "list") {
      return { namespaces: settingsService.describe() };
    }
    if (action === "update") {
      const ns = args && typeof args.ns === "string" ? args.ns : "";
      const entry = settingsNamespaces.get(ns);
      if (!entry) {
        return { error: `settings namespace '${ns}' is not registered`, code: "missing" };
      }
      const expected =
        typeof args.expectedRevision === "number" ? args.expectedRevision : undefined;
      if (expected !== undefined && expected !== entry.revision) {
        return {
          error: `settings namespace '${ns}' moved to revision ${entry.revision}`,
          code: "revision",
          revision: entry.revision,
        };
      }
      const patch =
        args && typeof args.patch === "object" && args.patch !== null && !Array.isArray(args.patch)
          ? args.patch
          : {};
      try {
        await settingsService.update(ns, patch, expected);
      } catch (error) {
        return { error: String(error && error.message ? error.message : error), code: "invalid" };
      }
      return { namespace: settingsDescriptor(settingsNamespaces.get(ns)) };
    }
    return { error: `unknown settings action '${action}'` };
  },
});


// ---------------------------------------------------------------------------
// Host-package compatibility (`@deepseek-ai/dsh-*`).
//
// Real DSH plugins often import host packages such as `@deepseek-ai/dsh-tools`
// from their Node half. A sidecar only provides the `ctx` surface, so those
// imports used to fail before `apply` ran. We install a Node resolve hook that
// maps the packages we can emulate onto small in-tree shims. Unknown host
// packages still fail normally: a wrong export is worse than a clear error.
// ---------------------------------------------------------------------------
const compatDir = path.join(path.dirname(fileURLToPath(import.meta.url)), "compat");
const COMPAT_SHIMS = {
  // DSH plugins extend this Service base class. The sidecar owns a single
  // plugin context, so registration maps straight onto ctx.provide instead of
  // requiring a full Cordis application (whose static `inject` waits forever
  // for host services that only exist in the reference installation).
  "cordis.mjs": `export class Service {
  constructor(ctx, name) {
    this.ctx = ctx;
    this.name = name ?? this.constructor.provide;
    const provide = ctx.reflect?.provide ?? ctx.provide;
    if (typeof provide === "function") provide.call(ctx.reflect ?? ctx, this.name, this, this.constructor.check);
  }
}
export class Context {}
export default { Service, Context };
`,
  "dsh-tools.mjs": `export class ToolArgsError extends Error {
  constructor(reasons) {
    const list = Array.isArray(reasons) ? reasons : [String(reasons)];
    super(list.join("; "));
    this.name = "ToolArgsError";
    this.reasons = list;
  }
}
export class ToolContextUnavailableError extends Error {
  constructor(message = "tool context is unavailable") {
    super(message);
    this.name = "ToolContextUnavailableError";
  }
}
export const TOOL_ABORTED_BEFORE_DISPATCH = "TOOL_ABORTED_BEFORE_DISPATCH";
function normalizeToolSchema(schema) {
  if (!schema || typeof schema !== "object" || Array.isArray(schema)) return schema;
  const next = { ...schema };
  const required = Array.isArray(schema.required) ? [...schema.required] : [];
  if (schema.required === true || schema.required === false) delete next.required;
  if (schema.properties && typeof schema.properties === "object" && !Array.isArray(schema.properties)) {
    const properties = {};
    for (const [key, value] of Object.entries(schema.properties)) {
      if (value && typeof value === "object" && value.required === true && !required.includes(key)) {
        required.push(key);
      }
      properties[key] = normalizeToolSchema(value);
    }
    next.properties = properties;
  }
  if (required.length > 0) next.required = required;
  else delete next.required;
  if (schema.items && typeof schema.items === "object") next.items = normalizeToolSchema(schema.items);
  for (const key of ["oneOf", "anyOf", "allOf"]) {
    if (Array.isArray(schema[key])) next[key] = schema[key].map(normalizeToolSchema);
  }
  return next;
}
export function projectToolSchema(parameters) {
  if (!parameters || typeof parameters !== "object") return { type: "object", properties: {} };
  if (parameters.type === "object" && parameters.properties) return normalizeToolSchema(parameters);
  return normalizeToolSchema({ type: "object", properties: parameters });
}
export function defineTool(definition) {
  if (!definition || typeof definition !== "object") {
    throw new TypeError("defineTool expects an object");
  }
  const inputSchema = normalizeToolSchema(definition.inputSchema ?? projectToolSchema(definition.parameters));
  if (inputSchema && typeof inputSchema === "object") {
    inputSchema["x-dshr-agent-context"] = true;
    if (inputSchema.additionalProperties === false) inputSchema.additionalProperties = true;
  }
  return {
    ...definition,
    inputSchema,
  };
}
export default { defineTool, projectToolSchema, normalizeToolSchema, ToolArgsError, ToolContextUnavailableError, TOOL_ABORTED_BEFORE_DISPATCH };
`,
  "dsh-llm.mjs": `import { randomUUID } from "node:crypto";
function build(role, input = {}) {
  const message = {
    id: input.id ?? randomUUID(),
    role,
    content: Array.isArray(input.content) ? input.content : [],
  };
  if (input.source !== undefined) message.source = input.source;
  for (const [key, value] of Object.entries(input)) {
    if (!["id", "content", "source"].includes(key)) message[key] = value;
  }
  return message;
}
export function createUserMessage(input) { return build("user", input); }
export function createAssistantMessage(input) { return build("assistant", input); }
export function createSystemMessage(input) { return build("system", input); }
export function createDeveloperMessage(input) { return build("developer", input); }
export function createToolResultMessage(input = {}) {
  return {
    id: input.id ?? randomUUID(),
    role: "tool",
    source: { callId: input.callId },
    content: Array.isArray(input.content) ? input.content : [],
    isError: input.isError === true,
  };
}
export function createMessage(role, input) {
  return typeof role === "string" ? build(role, input) : build(input?.role ?? "user", role);
}
export class HarnessError extends Error {
  constructor(message, code, options) {
    super(message, options);
    this.name = "HarnessError";
    this.code = code;
  }
}
export class LlmError extends HarnessError {
  constructor(message, failure, options) {
    super(message, failure, options);
    this.name = "LlmError";
    this.failure = failure;
  }
}
export function ReasoningEffortId(value) { return value; }
export default { createUserMessage, createAssistantMessage, createSystemMessage, createDeveloperMessage, createToolResultMessage, createMessage, HarnessError, LlmError, ReasoningEffortId };
`,
  "dsh-error.mjs": `export class HarnessError extends Error {
  constructor(message, code, options) {
    super(message, options);
    this.name = "HarnessError";
    this.code = code;
  }
}
export default { HarnessError };
`,
  "dsh-brand.mjs": `export function brandString(value) { return value; }
export function brandNumber(value) { return value; }
export default { brandString, brandNumber };
`,
  "dsh-skill.mjs": `export const BUNDLED_SKILL_RANK = 600;
const SKILL_NAME = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
export function isSkillName(name) { return typeof name === "string" && SKILL_NAME.test(name); }
export function isModelInvocable(skill) { return Boolean(skill && skill.invocation && skill.invocation.modelInvocable); }
export function isUserInvocable(skill) { return Boolean(skill && skill.invocation && skill.invocation.userInvocable); }
export function escapeText(value) {
  return String(value).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}
export function renderSkillContent(skill) {
  return \`<skill_content name="\${skill.name}">\\n<skill_resources>\\n</skill_resources>\\n\\n<skill_instructions>\\n\${skill.content}\\n</skill_instructions>\\n</skill_content>\`;
}
export default { BUNDLED_SKILL_RANK, isSkillName, isModelInvocable, isUserInvocable, escapeText, renderSkillContent };
`,
  // AgentTeams imports these host packages from its Node half. dshr has no
  // Cordis host packages installed beside a profile plugin, so the loader
  // resolves these small, honest adapters only when the real package is
  // absent. Unknown host packages still fail normally.
  "dsh-session.mjs": `export const SESSION_FORMAT_VERSION = 4;
// Plugin-private event kinds are intentionally not in this set: dshr's session
// log has no writer for them. AgentTeams then omits those optional monitor
// records instead of calling a non-existent Session.append.
export const KNOWN_SESSION_EVENT_TYPES = new Set();
export default { SESSION_FORMAT_VERSION, KNOWN_SESSION_EVENT_TYPES };
`,
  "dsh-subagent.mjs": `import { HarnessError } from "./dsh-error.mjs";
export class SubagentError extends HarnessError {
  constructor(message, code, options) {
    super(message, code, options);
    this.name = "SubagentError";
    this.code = code;
  }
}
export function delegationDepthOf(agent) {
  const runtime = agent && agent.options ? agent.options.subagentDepth : undefined;
  if (runtime !== undefined && (!Number.isSafeInteger(runtime) || runtime < 0 || Object.is(runtime, -0))) {
    throw new SubagentError("agent subagentDepth must be a non-negative safe integer", "INVALID_DEPTH");
  }
  const headerDepth = agent && agent.session && agent.session.header
    ? Number(agent.session.header.delegationDepth) || 0
    : Number(agent && agent.depth) || 0;
  return Math.max(headerDepth, runtime === undefined ? 0 : runtime);
}
export function foldSubagentDescriptor(events) {
  if (!Array.isArray(events)) return undefined;
  const event = events.find((candidate) => candidate && candidate.type === "subagent/descriptor");
  if (!event) return undefined;
  const data = event.data;
  if (!data || typeof data !== "object" || data.version !== 3) return undefined;
  return data;
}
export default { SubagentError, delegationDepthOf, foldSubagentDescriptor };
`,
  "dsh-agent.mjs": `export function installModelSelection(agentCtx, selectionRef) {
  // dshr has no agent/pre-step middleware chain. Model selection still goes
  // through the explicit selectionRef used by AgentTeams; only the optional
  // "model switched" notice is unavailable.
  return function () {};
}
export default { installModelSelection };
`,
  "schemastery.mjs": `function cloneValue(value) {
  if (value === undefined) return undefined;
  try { return JSON.parse(JSON.stringify(value)); } catch { return value; }
}
function isRecord(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
function make(kind, fields) {
  const schema = function (value) { return resolveSchema(schema, value); };
  schema.kind = kind;
  Object.assign(schema, fields || {});
  schema.required = function () { schema._required = true; return schema; };
  schema.default = function (value) { schema._hasDefault = true; schema._default = value; return schema; };
  schema.min = function (value) { schema._min = value; return schema; };
  return schema;
}
function resolveSchema(schema, value) {
  if (schema.kind === "const") {
    if (value !== schema.value) throw new Error("expected " + String(schema.value));
    return schema.value;
  }
  if (value === undefined) {
    if (schema._hasDefault) return cloneValue(schema._default);
    if (schema.kind === "union") {
      for (const member of schema.list) {
        if (member.kind === "const" && member.value === undefined) return undefined;
        try {
          const resolved = resolveSchema(member, undefined);
          if (resolved !== undefined) return resolved;
        } catch (ignored) {}
      }
      return undefined;
    }
    if (schema.kind === "object") {
      const out = {};
      for (const [key, child] of Object.entries(schema.dict)) out[key] = resolveSchema(child, undefined);
      return out;
    }
    if (schema._required) throw new Error("missing required value");
    return undefined;
  }
  if (schema.kind === "union") {
    for (const member of schema.list) {
      try { return resolveSchema(member, value); } catch (ignored) {}
    }
    throw new Error("value does not match any union member");
  }
  if (schema.kind === "object") {
    if (!isRecord(value)) throw new Error("expected object");
    const out = {};
    for (const [key, child] of Object.entries(schema.dict)) out[key] = resolveSchema(child, value[key]);
    for (const [key, entry] of Object.entries(value)) if (!(key in out)) out[key] = entry;
    return out;
  }
  if (schema.kind === "dict") {
    if (!isRecord(value)) throw new Error("expected dictionary");
    const out = {};
    for (const [key, entry] of Object.entries(value)) out[key] = resolveSchema(schema.inner, entry);
    return out;
  }
  if (schema.kind === "array") {
    if (!Array.isArray(value)) throw new Error("expected array");
    if (schema._min !== undefined && value.length < schema._min) throw new Error("array too short");
    return value.map((entry) => resolveSchema(schema.inner, entry));
  }
  if (schema.kind === "string") {
    if (typeof value !== "string") throw new Error("expected string");
    if (schema._min !== undefined && value.length < schema._min) throw new Error("string too short");
    return value;
  }
  if (schema.kind === "natural") {
    if (!Number.isSafeInteger(value) || value < 0) throw new Error("expected natural number");
    if (schema._min !== undefined && value < schema._min) throw new Error("number too small");
    return value;
  }
  if (schema.kind === "boolean") {
    if (typeof value !== "boolean") throw new Error("expected boolean");
    return value;
  }
  return value;
}
const z = {
  string: () => make("string"),
  boolean: () => make("boolean"),
  natural: () => make("natural"),
  const: (value) => make("const", { value }),
  array: (inner) => make("array", { inner }),
  dict: (inner) => make("dict", { inner }),
  object: (dict) => make("object", { dict: dict || {} }),
  union: (list) => make("union", { list }),
};
export default z;
`,
}
async function installCompatShims() {
  await fs.mkdir(compatDir, { recursive: true });
  for (const [name, source] of Object.entries(COMPAT_SHIMS)) {
    const file = path.join(compatDir, name);
    let current = "";
    try {
      current = await fs.readFile(file, "utf8");
    } catch {
      current = "";
    }
    if (current !== source) await fs.writeFile(file, source);
  }
  const loaderSource = `import path from "node:path";
import fs from "node:fs";
import { pathToFileURL } from "node:url";
const dir = ${JSON.stringify(compatDir)};
export async function resolve(specifier, context, nextResolve) {
  if (specifier.startsWith("@deepseek-ai/")) {
    const base = specifier.slice("@deepseek-ai/".length).split("/")[0];
    const shim = path.join(dir, base + ".mjs");
    // The scoped Cordis package always uses the sidecar single-plugin Service.
    if (base === "cordis" && fs.existsSync(shim)) {
      return { url: pathToFileURL(shim).href, shortCircuit: true };
    }
    // Prefer the real package installed with the plugin; dshr's shims are a
    // fallback for host packages the sidecar does not install itself.
    try {
      return await nextResolve(specifier, context);
    } catch {}
    if (fs.existsSync(shim)) return { url: pathToFileURL(shim).href, shortCircuit: true };
  }
  return nextResolve(specifier, context);
}
`;
  const loader = path.join(compatDir, "loader.mjs");
  await fs.writeFile(loader, loaderSource);
  const { register } = await import("node:module");
  if (typeof register === "function") {
    register(pathToFileURL(loader).href);
  }
}

let resolvedEntry = path.resolve(root, entry);
try {
  resolvedEntry = require.resolve(resolvedEntry);
} catch {
  // Keep the explicit path; the import below reports the real error.
}
await installCompatShims();
const module = await import(pathToFileURL(resolvedEntry).href);
const plugin = module.default ?? module;

// C5.6a: a plugin's exported `Config` schema is its settings namespace, so the
// settings document, the config form and the value handed to `apply` all agree.
// The namespace id is the package name (the entry id in DSH terms).
async function pluginNameFromPackage(directory) {
  try {
    const manifest = JSON.parse(await fs.readFile(path.join(directory, "package.json"), "utf8"));
    if (typeof manifest.name === "string" && manifest.name.trim()) return manifest.name.trim();
  } catch {
    // No readable manifest: the directory name is the best stable id.
  }
  return path.basename(directory) || null;
}

function pluginConfigSchema(candidate, namespace) {
  return namespace?.Config ?? namespace?.config ?? candidate?.Config ?? candidate?.config;
}

const pluginNamespace = await pluginNameFromPackage(packageDir);
// t5: identity used by the configEditor profile engine. The entry id comes
// from the host (`plugins.cordis[].name`); the module name is the package name
// that also names the settings namespace.
activePluginNamespace = pluginNamespace;
activePluginEntryId =
  process.env.DSHR_CORDIS_ENTRY_ID || pluginNamespace || path.basename(packageDir) || "plugin";
activePluginSchema = pluginConfigSchema(plugin, module);
{
  const schema = activePluginSchema;
  if (pluginNamespace && schema) {
    try {
      settingsService.register(pluginNamespace, schema, {});
    } catch (error) {
      console.error("[cordis] plugin settings registration failed:", error);
    }
  }
}

let cordis = null;
try {
  cordis = await import(pathToFileURL(require.resolve("cordis")).href);
} catch {
  cordis = null;
}

let applied = false;
if (cordis && typeof cordis.Context === "function") {
  try {
    const app = new cordis.Context();
    app.tool = ctx.tool;
    app.log = ctx.log;
    app.get = ctx.get;
    app.inject = ctx.inject;
    app.webServer = ctx.webServer;
    app.dshr = {
      fs: ctx.fs,
      exec: ctx.exec,
      net: ctx.net,
      unsupportedServices: unsupportedSidecarServices,
    };
    app.plugin(plugin);
    await new Promise((resolve) => setTimeout(resolve, 50));
    applied = true;
  } catch (error) {
    console.error("[cordis] real cordis failed, using direct apply:", error);
  }
}
// Cordis calls `apply(ctx, config)` where `config` is the user config resolved
// against the plugin's exported `Config` schema. dshr has no per-plugin config
// store yet, so resolve the schema defaults instead of passing `undefined`.
function resolvePluginConfig(candidate, namespace) {
  // DSH plugins export `Config` as a *named* export (`export const Config`),
  // so the schema is not on the default object.
  const schema =
    namespace?.Config ??
    namespace?.config ??
    candidate.Config ??
    candidate.config;
  if (!schema) return {};
  try {
    if (typeof schema === "function") return schema({}) ?? {};
    if (typeof schema.resolve === "function") return schema.resolve({}) ?? {};
  } catch (error) {
    console.error("[cordis] plugin config defaults failed:", error);
  }
  return {};
}

// The layered settings value (schema defaults → base → user section) is what
// the plugin sees, so an edit in the settings document reaches `apply`.
function pluginConfig() {
  if (pluginNamespace) {
    const value = settingsService.get(pluginNamespace);
    if (value !== undefined) return value;
  }
  return resolvePluginConfig(plugin, module);
}

if (!applied && typeof plugin.apply === "function") {
  await plugin.apply(ctx, pluginConfig());
} else if (!applied && typeof plugin === "function") {
  await plugin(ctx);
} else if (!applied && plugin.tools) {
  for (const definition of plugin.tools) addTool(definition);
}

const send = (value) => process.stdout.write(`${JSON.stringify(value)}\n`);
const respond = (id, result) => send({ jsonrpc: "2.0", id, result });
const fail = (id, code, message) => send({ jsonrpc: "2.0", id, error: { code, message } });

const input = readline.createInterface({ input: process.stdin });
// Start the live session feed once stdin (the MCP channel) holds the event loop:
// an unref'd reconnect timer must never be the only pending handle.
if (hostBridgeFile) {
  refreshHostSessions();
  refreshHostInfo();
  refreshHostJobs();
  setInterval(refreshHostInfo, 5000).unref?.();
  setInterval(refreshHostJobs, 5000).unref?.();
  runHostFeed();
  runAgentFeed();
}
for await (const line of input) {
  if (!line.trim()) continue;
  let request;
  try {
    request = JSON.parse(line);
  } catch {
    continue;
  }
  if (!("id" in request)) continue;
  const id = request.id;
  const method = request.method || "";
  if (method === "initialize") {
    respond(id, {
      protocolVersion: "2024-11-05",
      capabilities: { tools: {} },
      serverInfo: { name: "dshr-cordis", version: "0.3.0" },
    });
  } else if (method === "tools/list") {
    respond(id, {
      tools: [...tools.values()].map(({ name, description, inputSchema }) => ({
        name,
        description,
        inputSchema,
      })),
    });
  } else if (method === "tools/call") {
    const name = request.params?.name;
    const tool = tools.get(name);
    if (!tool) {
      fail(id, -32602, `unknown tool: ${name}`);
      continue;
    }
    try {
      const output = await tool.handler(request.params?.arguments ?? {});
      respond(id, {
        content: [{ type: "text", text: typeof output === "string" ? output : JSON.stringify(output) }],
        isError: false,
      });
    } catch (error) {
      respond(id, {
        content: [{ type: "text", text: String(error) }],
        isError: true,
      });
    }
  } else if (method === "resources/list") {
    respond(id, { resources: [] });
  } else if (method === "prompts/list") {
    respond(id, { prompts: [] });
  } else {
    fail(id, -32601, "method not found");
  }
}

[Русский](CONFORMANCE.md) | English

# Conformance: real DSH plugins under the dshr sidecar

The matrix was captured on 16.11.2026 by running [scripts/conformance.py](../scripts/conformance.py):
for each package a clean `<home>` is created, `dshr plugin npm add` is run,
then `dshr prompt` mounts the host half via the sidecar, and the output is used to
collect tool names (`cordis__<plugin>__*`) and commands
(`cmd__<plugin>__*`) and all warnings.

Node: pack `node@22.11.0` (except the case noted below). Installation comes from the
public registry, so package counts include peers and transitive
dependencies.

| Plugin | Install | Packages | Tools | Commands | Result |
|---|---|---|---|---|---|
| `dsh-remote@1.2.0` | ok | 59 | **21** (`rw_*`) | 3 (`remote`, `remote-forget-key`, `remote-ignore`) | works |
| `dsh-mnemon@0.5.46` | ok | 54 | **3** (`mnemon_view_route`, `mnemon_view_action`, `mnemon_subagent_result`) | 1 (`mnemon`) | works |
| `dsh-plugin-debugging@0.8.1` | ok | 36 | **8** (`dsh_diagnose_plugin_load`, `dsh_dump_config`, `dsh_hot_reload`, …) | — | works |
| `dsh-session-superagent@0.10.12` | ok | 12 | — | — | needs Node ≥ 22.15: the plugin imports `zstdDecompressSync` from `node:zlib`; on node 22.11 the sidecar hints about Node, with Node 26 it mounts |
| `@kt11/dsh-deepseek-balance@0.2.1` | ok | 1 | — | — | host half without tools: serves HTTP routes (`/v1/plugins/...`), verified in C1 |
| `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` | ok | 1 | — | — | host half without tools |
| `dsh-genui@0.3.3` | ok | 122 | — | — | client half (UI), no host tools |
| `dsh-plugin-codegraph-panel@0.6.5` | ok | 2 | — | — | client half (panel), no host tools |
| `dsh-plugin-studio@0.3.1` | ok | 14 | — | — | client half (settings), no host tools |
| `dsh-plugin-notify@0.1.1` | ok | 467 | **2** (`notify_user`, `user_activity`) | 1 (`notify`) | works (large tree: ~6.5 min to install) |
| `dsh-plugin-market@1.3.0` | ok | 15 | — | — | client half (sidebar) + HTTP routes `/plugin-market/*`; in the published package `workspace:^` and `link:` specs — since round 225 the resolver rewrites them to registry-latest with WARN (`@deepseek-ai/cordis` 4.1.0, `@deepseek-ai/schemastery` 3.19.0) |

## What this means

- **Four plugins with host tools work end-to-end** (`dsh-remote`,
  `dsh-mnemon`, `dsh-plugin-debugging`, `dsh-plugin-notify`): the sidecar brings up their half, exposes
  the tools to the agent and executes them; `dsh-remote` additionally publishes
  commands that are visible to the agent (`cmd__dsh-remote__*`) and over HTTP
  (`/v1/commands`).
- **Four plugins are client halves** without host tools: their UI
  mounts in a separate C-lite track (React/slots); this matrix only checks
  that the host half does not break startup.
- **One plugin requires a newer Node** (`dsh-session-superagent`): the sidecar
  now hints at this in a warning ("the plugin needs a newer Node"),
  and `dshr runtime install node@24 …` satisfies the requirement.
- **A plugin with a broken upstream manifest now installs**
  (`dsh-plugin-market`): the published package still contains `workspace:^` and
  `link:` specs that cannot be resolved from the registry. Since round 225 the resolver
  substitutes registry-latest for `workspace:*`/`^`/`~` and `link:`/`file:`/
  `portal:`, prints a WARN with the name and spec, and `workspace:<range>` preserves the
  range; `npm:` aliases and git URLs are still rejected.

## Triage outside the matrix (round 222)

`@michengai/dsh-skills-manager@1.4.8` was previously listed as failing on initialization.
Check on the current sidecar:

```sh
dshr plugin npm add @michengai/dsh-skills-manager@1.4.8   # 357–395 пакетов
dshr serve --port <port>                                  # GET /v1/plugins/status
printf 'say ok\n' | dshr prompt                           # список инструментов
```

The plugin applies and registers `cordis__@michengai/dsh-skills-manager__create_skill`
(visible both in `/v1/plugins/status` and in the `dshr prompt` output). The real gap was
not a crash: the sidecar did not provide the `skills` service, so
`ctx.skills.registerProvider(...)` threw a TypeError, `ctx.effect` logged it
(`[cordis] effect failed`) and continued — external skill providers were not
registered. Closed in round 223 ([ADR-050](adr/050-plugin-skill-providers.en.md)):
the plugin's providers now reach the `skill` tool (a list without arguments,
the body on request).

A separate harness observation: on a "cold" home `conformance.py` showed
`tools=0` for this plugin, although on a warm home the same `dshr prompt` prints
`create_skill`; the cause has not been established, so the matrix set (n=11) was not changed.

## How to reproduce

```sh
# один раз: runtime pack (или DSHR_NODE с системным node)
dshr runtime install node@22.11.0 --from <tar.gz|zip> --sha256 <hex>
# матрица
python3 scripts/conformance.py --dshr ./target/debug/dshr \
    --node-pack ~/.dshr/runtimes --out /tmp/conformance
```

The script writes `conformance.json` (machine format) and prints a table; for
regular runs it should be invoked in nightly CI with `DSHR_NODE` instead of a pack.

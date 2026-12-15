[Русский](SECURITY.md) | English

# Security

## Supported versions

Only the current `main` / latest release receives security fixes.

## Reporting

Please use GitHub **private security advisories** for this repository. Do not open a public issue with exploit details.

Include: affected version/commit, reproduction, impact, and whether a sandbox boundary is involved.

## Trust model

- Model output is untrusted; tools still execute with the user's OS permissions unless a sandbox is active.
- Sandbox modes restrict **writes** (and process/network syscalls), not reads: read-only/workspace-write still allow reading the whole filesystem by design. Treat untrusted repositories/pages as capable of steering the model toward secrets; use a VM/container with a separate user for that. See docs/LIMITATIONS.md §2.3.
- Approvals gate shell and out-of-workspace writes; `--danger` disables them by explicit choice.
- Sandbox: macOS Seatbelt, Linux Landlock + seccomp. Windows uses **AppContainer by default** and fails closed when it is unavailable; it is a filesystem/network boundary with the documented limitations below. File isolation and network denial were verified on a real Windows 11 24H2 VM (rounds 342–344), and network **allow** is rejected fail-closed. Setup is 0.2–0.4 s for small workspaces but scales with the number of files because Windows propagates the inherited ACL.
- MCP servers and sidecars are separate processes and are **not** sandboxed by `dshr`.
- WASM plugins have no host imports, a fuel limit and a 64 MiB memory cap; sha256 is checked and Ed25519 signatures are verified when the trust policy requires them. The default policy may allow unsigned plugins.
- ACP runs with local tools unless the editor asks for permissions; fs/terminal capabilities are delegated to the client.

## Known gaps

See [docs/TECH-DEBT.md](docs/TECH-DEBT.en.md) and [docs/COMPATIBILITY.md](docs/COMPATIBILITY.en.md). Accepted/deferred boundaries are the Windows large-tree ACL cost (use `dshr sandbox create`), C-full, and the desktop installer/signing decision. `web_fetch` distillation is a gated hypothesis, not debt. ACP image/client MCP and the WASM component model remain documented gaps.

Linux sandboxing requires Landlock ABI v3 and fails closed on older kernels. Plugin host routes follow the reference WebServer auth policy: `required` by default, `anonymous` or `deny` per route ([ADR-052](docs/adr/052-plugin-route-auth.en.md)). Requests need the shell credential (bearer/cookie) or the per-frame capability that the bridge adds to same-origin `fetch`/`WebSocket`; a foreign origin is still rejected and loopback-only binding remains the outer boundary. MCP servers and plugin sidecars run as separate unsandboxed processes; npm lifecycle scripts of plugins are not disabled. macOS builds are ad-hoc signed and not notarized, and Windows binaries are not Authenticode-signed; the Windows NSIS installer is not part of the release pipeline.

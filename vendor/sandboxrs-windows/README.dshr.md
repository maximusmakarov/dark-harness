# dshr fork of sandboxrs-windows 0.1.1

Changes:

1. **No baseline read/execute grant.** Upstream grants read/execute over
   `SystemRoot`, `ProgramFiles`, and related roots for every sandbox. The grant
   is inheritable, so Windows propagates it across the whole `C:\Windows` tree:
   measured **17–38 s per setup** on a real Windows 11 24H2 VM, which made the
   AppContainer backend unusable. AppContainer already reads system binaries
   through the default ACLs (verified: `cmd`, `curl`, subprocesses, and reads of
   pre-existing workspace files all work). Workspace/temp policy grants are
   unchanged.
2. **One inheritable ACE per policy root instead of a per-file walk.** The
   directory grant already sets `SUB_CONTAINERS_AND_OBJECTS_INHERIT`, so the
   recursive loop set the same effective ACE for every entry and made setup
   O(entries). A file whose inheritance is disabled stays inaccessible to the
   sandbox (fail closed), but the common case is one ACE on the root. Setup on
   an empty workspace dropped from ~9–11 s to ~0.2–0.5 s; a 2 000-file tree still
   costs ~2.4 s because Windows propagates the inherited ACE to existing
   children (~1.2 ms/entry).
3. **Backend probe skipped in `backend::select`.** The probe launched a
   throwaway AppContainer for every command and dominated startup. AppContainer
   setup still fails closed if the profile/ACL cannot be created.

4. **Plain arguments are not quoted.** `quote_arg` now follows
   `std::process::Command`: only empty arguments or arguments with whitespace or
   quotes are quoted. Unconditionally quoting every argument made
   `cmd.exe /C echo ok>inside.txt` fail to parse its `/C` switch on Windows.

Upstream: https://github.com/TarunKurella/sandboxrs-windows (MIT).

Measured on the dshr Windows 11 VM (QEMU TCG, so absolute numbers are slow; the
phase split is what matters): profile ensure 0.17–0.21 s, workspace grant
0.04–0.3 s (empty), baseline grant 17–38 s. `DSHR_SANDBOX_TIMING=1` prints the
phase breakdown from `__sandbox-exec`.

@echo off
chcp 65001 >nul
call C:\b8\d10\run-b8-test.cmd appcontainer_protected_read_scope_denies_workspace_secrets
call C:\b8\d10\run-b8-test.cmd appcontainer_allows_workspace_write_and_denies_outside
call C:\b8\d10\run-b8-test.cmd the_helper_rejects_network_allow

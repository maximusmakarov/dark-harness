@echo off
chcp 65001 >nul
call C:\b8\d10\run-b8-test.cmd direct_node_plugin_in_appcontainer
call C:\b8\d10\run-b8-test.cmd mcp_cmd_shim_outside_workspace
call C:\b8\d10\run-b8-test.cmd npx_cmd_shim_is_executable

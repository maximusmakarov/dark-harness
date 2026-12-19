@echo off
chcp 65001 >nul
call C:\b8\d10\run-b8-test.cmd setup_timeout_does_not_kill_long_lived_child
call C:\b8\d10\run-b8-test.cmd setup_failure_stays_fail_closed
call C:\b8\d10\run-b8-test.cmd mcp_sidecar_survives_past_setup_timeout
call C:\b8\d10\run-b8-test.cmd persistent_shell_survives_setup_timeout_and_dies_with_session

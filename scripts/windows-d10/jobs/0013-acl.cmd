@echo off
chcp 65001 >nul
call C:\b8\d10\run-b8-test.cmd acl_journal_restores_original_dacl_after_normal_exit
call C:\b8\d10\run-b8-test.cmd acl_journal_records_run_sid_roots_sddls_and_phase
call C:\b8\d10\run-b8-test.cmd acl_kill_helper_journal_is_repaired_idempotently
call C:\b8\d10\run-b8-test.cmd acl_hardening_failure_rolls_back_and_keeps_secret_closed
call C:\b8\d10\run-b8-test.cmd acl_concurrent_helpers_keep_secret_hardened_until_last_exit
call C:\b8\d10\run-b8-test.cmd acl_secret_created_during_run_is_not_hardened_boundary
call C:\b8\d10\run-b8-test.cmd acl_explicit_home_flag_is_shared_with_repair_and_doctor

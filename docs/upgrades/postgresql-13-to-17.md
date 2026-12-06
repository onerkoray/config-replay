## Config Replay: postgresql

8 default shifts · 0 rule divergences · 0 redacted changes · 58 introduced · 11 removed (0 set explicitly) · 310 unchanged

### Default shifts (8)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/checkpoint_completion_target` | `0.5` | `0.9` |
| `/settings/hash_mem_multiplier` | `1.0` | `2.0` |
| `/settings/log_autovacuum_min_duration` | `-1` | `10min` |
| `/settings/log_checkpoints` | `false` | `true` |
| `/settings/password_encryption` | `md5` | `scram-sha-256` |
| `/settings/unix_socket_directories` | `/var/run/postgresql` | `/run/postgresql` |
| `/settings/vacuum_cost_page_miss` | `10` | `2` |
| `/settings/wal_compression` | `false` | `off` |

### Removed (11)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/db_user_namespace` | `false` | — |
| `/settings/force_parallel_mode` | `off` | — |
| `/settings/lc_collate` | `en_US.utf8` | — |
| `/settings/lc_ctype` | `en_US.utf8` | — |
| `/settings/old_snapshot_threshold` | `-1` | — |
| `/settings/operator_precedence_warning` | `false` | — |
| `/settings/promote_trigger_file` | `` | — |
| `/settings/stats_temp_directory` | `pg_stat_tmp` | — |
| `/settings/trace_recovery_messages` | `log` | — |
| `/settings/vacuum_cleanup_index_scale_factor` | `0.1` | — |
| `/settings/vacuum_defer_cleanup_age` | `0` | — |

### Introduced (58)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/allow_alter_system` | — | `true` |
| `/settings/archive_library` | — | `` |
| `/settings/client_connection_check_interval` | — | `0` |
| `/settings/commit_timestamp_buffers` | — | `512kB` |
| `/settings/composite_type_mismatch` | — | `error` |
| `/settings/compute_query_id` | — | `auto` |
| `/settings/createrole_self_grant` | — | `` |
| `/settings/debug_discard_caches` | — | `0` |
| `/settings/debug_io_direct` | — | `` |
| `/settings/debug_logical_replication_streaming` | — | `buffered` |
| `/settings/debug_parallel_query` | — | `off` |
| `/settings/default_toast_compression` | — | `pglz` |
| `/settings/enable_async_append` | — | `true` |
| `/settings/enable_group_by_reordering` | — | `true` |
| `/settings/enable_memoize` | — | `true` |
| `/settings/enable_presorted_aggregate` | — | `true` |
| `/settings/event_triggers` | — | `true` |
| `/settings/file_extend_method` | — | `posix_fallocate` |
| `/settings/gss_accept_delegation` | — | `false` |
| `/settings/huge_page_size` | — | `0` |
| `/settings/huge_pages_status` | — | `off` |
| `/settings/icu_validation_level` | — | `warning` |
| `/settings/idle_session_timeout` | — | `0` |
| `/settings/in_hot_standby` | — | `false` |
| `/settings/io_combine_limit` | — | `128kB` |
| `/settings/log_recovery_conflict_waits` | — | `false` |
| `/settings/log_startup_progress_interval` | — | `10s` |
| `/settings/max_notify_queue_pages` | — | `1048576` |
| `/settings/max_parallel_apply_workers_per_subscription` | — | `2` |
| `/settings/min_dynamic_shared_memory` | — | `0` |
| `/settings/multixact_member_buffers` | — | `256kB` |
| `/settings/multixact_offset_buffers` | — | `128kB` |
| `/settings/notify_buffers` | — | `128kB` |
| `/settings/output_plugin_libraries` | — | `pgoutput, test_decoding` |
| `/settings/recovery_init_sync_method` | — | `fsync` |
| `/settings/recovery_prefetch` | — | `try` |
| `/settings/recursive_worktable_factor` | — | `10.0` |
| `/settings/remove_temp_files_after_crash` | — | `true` |
| `/settings/reserved_connections` | — | `0` |
| `/settings/scram_iterations` | — | `4096` |
| `/settings/send_abort_for_crash` | — | `false` |
| `/settings/send_abort_for_kill` | — | `false` |
| `/settings/serializable_buffers` | — | `256kB` |
| `/settings/ssl_crl_dir` | — | `` |
| `/settings/stats_fetch_consistency` | — | `cache` |
| `/settings/subtransaction_buffers` | — | `512kB` |
| `/settings/summarize_wal` | — | `false` |
| `/settings/sync_replication_slots` | — | `false` |
| `/settings/synchronized_standby_slots` | — | `` |
| `/settings/trace_connection_negotiation` | — | `false` |
| `/settings/track_wal_io_timing` | — | `false` |
| `/settings/transaction_buffers` | — | `512kB` |
| `/settings/transaction_timeout` | — | `0` |
| `/settings/vacuum_buffer_usage_limit` | — | `2MB` |
| `/settings/vacuum_failsafe_age` | — | `1600000000` |
| `/settings/vacuum_multixact_failsafe_age` | — | `1600000000` |
| `/settings/wal_decode_buffer_size` | — | `512kB` |
| `/settings/wal_summary_keep_time` | — | `10d` |

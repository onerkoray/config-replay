## Config Replay: postgresql

3 default shifts · 0 rule divergences · 0 redacted changes · 19 introduced · 2 removed (0 set explicitly) · 324 unchanged

### Default shifts (3)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/checkpoint_completion_target` | `0.5` | `0.9` |
| `/settings/password_encryption` | `md5` | `scram-sha-256` |
| `/settings/vacuum_cost_page_miss` | `10` | `2` |

### Removed (2)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/operator_precedence_warning` | `false` | — |
| `/settings/vacuum_cleanup_index_scale_factor` | `0.1` | — |

### Introduced (19)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/client_connection_check_interval` | — | `0` |
| `/settings/composite_type_mismatch` | — | `error` |
| `/settings/compute_query_id` | — | `auto` |
| `/settings/debug_discard_caches` | — | `0` |
| `/settings/default_toast_compression` | — | `pglz` |
| `/settings/enable_async_append` | — | `true` |
| `/settings/enable_memoize` | — | `true` |
| `/settings/huge_page_size` | — | `0` |
| `/settings/idle_session_timeout` | — | `0` |
| `/settings/in_hot_standby` | — | `false` |
| `/settings/log_recovery_conflict_waits` | — | `false` |
| `/settings/min_dynamic_shared_memory` | — | `0` |
| `/settings/output_plugin_libraries` | — | `pgoutput, test_decoding` |
| `/settings/recovery_init_sync_method` | — | `fsync` |
| `/settings/remove_temp_files_after_crash` | — | `true` |
| `/settings/ssl_crl_dir` | — | `` |
| `/settings/track_wal_io_timing` | — | `false` |
| `/settings/vacuum_failsafe_age` | — | `1600000000` |
| `/settings/vacuum_multixact_failsafe_age` | — | `1600000000` |

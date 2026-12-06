## Config Replay: postgresql

4 default shifts · 0 rule divergences · 0 redacted changes · 21 introduced · 1 removed (0 set explicitly) · 371 unchanged

### Default shifts (4)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/data_checksums` | `false` | `true` |
| `/settings/effective_io_concurrency` | `1` | `16` |
| `/settings/log_connections` | `false` | `` |
| `/settings/maintenance_io_concurrency` | `10` | `16` |

### Removed (1)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/ssl_ecdh_curve` | `prime256v1` | — |

### Introduced (21)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/autovacuum_vacuum_max_threshold` | — | `100000000` |
| `/settings/autovacuum_worker_slots` | — | `16` |
| `/settings/enable_distinct_reordering` | — | `true` |
| `/settings/enable_self_join_elimination` | — | `true` |
| `/settings/extension_control_path` | — | `$system` |
| `/settings/file_copy_method` | — | `copy` |
| `/settings/idle_replication_slot_timeout` | — | `0` |
| `/settings/io_max_combine_limit` | — | `128kB` |
| `/settings/io_max_concurrency` | — | `64` |
| `/settings/io_method` | — | `worker` |
| `/settings/io_workers` | — | `3` |
| `/settings/log_lock_failures` | — | `false` |
| `/settings/max_active_replication_origins` | — | `10` |
| `/settings/md5_password_warnings` | — | `true` |
| `/settings/num_os_semaphores` | — | `124` |
| `/settings/oauth_validator_libraries` | — | `` |
| `/settings/ssl_groups` | — | `X25519:prime256v1` |
| `/settings/ssl_tls13_ciphers` | — | `` |
| `/settings/track_cost_delay_timing` | — | `false` |
| `/settings/vacuum_max_eager_freeze_failure_rate` | — | `0.03` |
| `/settings/vacuum_truncate` | — | `true` |

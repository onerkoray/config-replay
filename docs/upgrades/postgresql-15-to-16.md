## Config Replay: postgresql

0 default shifts · 0 rule divergences · 0 redacted changes · 14 introduced · 5 removed (0 set explicitly) · 346 unchanged

### Removed (5)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/force_parallel_mode` | `off` | — |
| `/settings/lc_collate` | `en_US.utf8` | — |
| `/settings/lc_ctype` | `en_US.utf8` | — |
| `/settings/promote_trigger_file` | `` | — |
| `/settings/vacuum_defer_cleanup_age` | `0` | — |

### Introduced (14)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/createrole_self_grant` | — | `` |
| `/settings/debug_io_direct` | — | `` |
| `/settings/debug_logical_replication_streaming` | — | `buffered` |
| `/settings/debug_parallel_query` | — | `off` |
| `/settings/enable_presorted_aggregate` | — | `true` |
| `/settings/file_extend_method` | — | `posix_fallocate` |
| `/settings/gss_accept_delegation` | — | `false` |
| `/settings/icu_validation_level` | — | `warning` |
| `/settings/max_parallel_apply_workers_per_subscription` | — | `2` |
| `/settings/reserved_connections` | — | `0` |
| `/settings/scram_iterations` | — | `4096` |
| `/settings/send_abort_for_crash` | — | `false` |
| `/settings/send_abort_for_kill` | — | `false` |
| `/settings/vacuum_buffer_usage_limit` | — | `256kB` |

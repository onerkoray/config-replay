## Config Replay: postgresql

5 default shifts · 0 rule divergences · 0 redacted changes · 6 introduced · 1 removed (0 set explicitly) · 340 unchanged

### Default shifts (5)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/hash_mem_multiplier` | `1.0` | `2.0` |
| `/settings/log_autovacuum_min_duration` | `-1` | `10min` |
| `/settings/log_checkpoints` | `false` | `true` |
| `/settings/unix_socket_directories` | `/var/run/postgresql` | `/run/postgresql` |
| `/settings/wal_compression` | `false` | `off` |

### Removed (1)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/stats_temp_directory` | `pg_stat_tmp` | — |

### Introduced (6)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/archive_library` | — | `` |
| `/settings/log_startup_progress_interval` | — | `10s` |
| `/settings/recovery_prefetch` | — | `try` |
| `/settings/recursive_worktable_factor` | — | `10.0` |
| `/settings/stats_fetch_consistency` | — | `cache` |
| `/settings/wal_decode_buffer_size` | — | `512kB` |

## Config Replay: mariadb

6 default shifts · 0 rule divergences · 0 redacted changes · 22 introduced · 2 removed (0 set explicitly) · 614 unchanged

### Default shifts (6)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/explicit_defaults_for_timestamp` | `OFF` | `ON` |
| `/settings/innodb_buffer_pool_chunk_size` | `134217728` | `0` |
| `/settings/innodb_log_write_ahead_size` | `8192` | `4096` |
| `/settings/innodb_prefix_index_cluster_optimization` | `OFF` | `ON` |
| `/settings/innodb_use_native_aio` | `OFF` | `ON` |
| `/settings/optimizer_prune_level` | `1` | `2` |

### Removed (2)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/wsrep_replicate_myisam` | `OFF` | — |
| `/settings/wsrep_strict_ddl` | `OFF` | — |

### Introduced (22)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/allow_suspicious_udfs` | — | `OFF` |
| `/settings/binlog_alter_two_phase` | — | `OFF` |
| `/settings/innodb_alter_copy_bulk` | — | `ON` |
| `/settings/innodb_buffer_pool_in_core_dump` | — | `OFF` |
| `/settings/innodb_buffer_pool_size_auto_min` | — | `8796093022208` |
| `/settings/innodb_buffer_pool_size_max` | — | `8796093022208` |
| `/settings/innodb_linux_aio` | — | `auto` |
| `/settings/innodb_log_checkpoint_now` | — | `OFF` |
| `/settings/innodb_log_file_buffering` | — | `OFF` |
| `/settings/innodb_log_file_mmap` | — | `OFF` |
| `/settings/innodb_log_spin_wait_delay` | — | `0` |
| `/settings/log_slow_min_examined_row_limit` | — | `0` |
| `/settings/log_slow_query` | — | `OFF` |
| `/settings/log_slow_query_file` | — | `{hostname}-slow.log` |
| `/settings/log_slow_query_time` | — | `10.000000` |
| `/settings/optimizer_extra_pruning_depth` | — | `8` |
| `/settings/replicate_rewrite_db` | — | `` |
| `/settings/skip_grant_tables` | — | `OFF` |
| `/settings/slave_max_statement_time` | — | `0.000000` |
| `/settings/system_versioning_insert_history` | — | `OFF` |
| `/settings/wsrep_allowlist` | — | `` |
| `/settings/wsrep_status_file` | — | `` |

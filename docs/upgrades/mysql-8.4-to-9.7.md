## Config Replay: mysql

10 default shifts · 0 rule divergences · 0 redacted changes · 15 introduced · 7 removed (0 set explicitly) · 584 unchanged

### Default shifts (10)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/back_log` | `50` | `10000` |
| `/settings/binlog_transaction_dependency_history_size` | `25000` | `10000000` |
| `/settings/caching_sha2_password_digest_rounds` | `5000` | `10000` |
| `/settings/enforce_gtid_consistency` | `OFF` | `ON` |
| `/settings/explain_format` | `TRADITIONAL` | `TREE` |
| `/settings/explain_json_format_version` | `1` | `2` |
| `/settings/gtid_mode` | `OFF` | `ON` |
| `/settings/innodb_change_buffer_max_size` | `25` | `5` |
| `/settings/innodb_change_buffering` | `none` | `all` |
| `/settings/innodb_log_writer_threads` | `ON` | `OFF` |

### Removed (7)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/innodb_log_file_size` | `50331648` | — |
| `/settings/innodb_log_files_in_group` | `2` | — |
| `/settings/innodb_undo_tablespaces` | `2` | — |
| `/settings/mysql_native_password_proxy_users` | `OFF` | — |
| `/settings/replica_parallel_type` | `LOGICAL_CLOCK` | — |
| `/settings/slave_parallel_type` | `LOGICAL_CLOCK` | — |
| `/settings/temptable_use_mmap` | `OFF` | — |

### Introduced (15)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/activate_mandatory_roles` | — | `ON` |
| `/settings/caching_sha2_password_enforce_storage_format` | — | `OFF` |
| `/settings/caching_sha2_password_proxy_users` | — | `OFF` |
| `/settings/caching_sha2_password_storage_format` | — | `CRYPT5` |
| `/settings/connection_memory_status_limit` | — | `18446744073709551615` |
| `/settings/container_aware` | — | `OFF` |
| `/settings/enable_cascade_triggers` | — | `OFF` |
| `/settings/enable_secondary_engine_statistics` | — | `ON` |
| `/settings/external_table_secondary_storage_engine` | — | `` |
| `/settings/external_table_storage_engine` | — | `` |
| `/settings/global_connection_memory_status_limit` | — | `18446744073709551615` |
| `/settings/innodb_native_foreign_keys` | — | `OFF` |
| `/settings/replica_allow_higher_version_source` | — | `ON` |
| `/settings/server_memory` | — | `0` |
| `/settings/table_open_cache_triggers` | — | `524288` |

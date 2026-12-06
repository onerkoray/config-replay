## Config Replay: mysql

14 default shifts · 1 rule divergences · 0 redacted changes · 5 introduced · 15 removed (0 set explicitly) · 584 unchanged

### Default shifts (14)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/group_replication_consistency` | `EVENTUAL` | `BEFORE_ON_PRIMARY_FAILOVER` |
| `/settings/innodb_adaptive_hash_index` | `ON` | `OFF` |
| `/settings/innodb_buffer_pool_in_core_file` | `ON` | `OFF` |
| `/settings/innodb_change_buffering` | `all` | `none` |
| `/settings/innodb_doublewrite_pages` | `4` | `128` |
| `/settings/innodb_flush_method` | `fsync` | `O_DIRECT` |
| `/settings/innodb_io_capacity` | `200` | `10000` |
| `/settings/innodb_io_capacity_max` | `2000` | `20000` |
| `/settings/innodb_log_buffer_size` | `16777216` | `67108864` |
| `/settings/innodb_purge_threads` | `4` | `1` |
| `/settings/innodb_use_fdatasync` | `OFF` | `ON` |
| `/settings/optimizer_switch/hash_set_operations` | — | `on` |
| `/settings/temptable_max_mmap` | `1073741824` | `0` |
| `/settings/temptable_use_mmap` | `ON` | `OFF` |

### Removed (15)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/avoid_temporal_upgrade` | `OFF` | — |
| `/settings/binlog_transaction_dependency_tracking` | `COMMIT_ORDER` | — |
| `/settings/default_authentication_plugin` | `caching_sha2_password` | — |
| `/settings/expire_logs_days` | `0` | — |
| `/settings/have_openssl` | `YES` | — |
| `/settings/have_ssl` | `YES` | — |
| `/settings/log_bin_use_v1_row_events` | `OFF` | — |
| `/settings/master_info_repository` | `TABLE` | — |
| `/settings/new` | `OFF` | — |
| `/settings/old` | `OFF` | — |
| `/settings/relay_log_info_file` | `relay-log.info` | — |
| `/settings/relay_log_info_repository` | `TABLE` | — |
| `/settings/show_old_temporals` | `OFF` | — |
| `/settings/slave_rows_search_algorithms` | `INDEX_SCAN,HASH_SCAN` | — |
| `/settings/transaction_write_set_extraction` | `XXHASH64` | — |

### Rule divergences (1)

Explicit values, rules, and shape changes.

| path | baseline | target |
|---|---|---|
| `/settings/host_cache_size` | `178` | `0` |

### Introduced (5)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/explain_json_format_version` | — | `1` |
| `/settings/restrict_fk_on_non_standard_key` | — | `ON` |
| `/settings/set_operations_buffer_size` | — | `262144` |
| `/settings/tls_certificates_enforced_validation` | — | `OFF` |
| `/settings/version_with_update` | — | `8.4.13.1` |

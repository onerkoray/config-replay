## Config Replay: mariadb

18 default shifts · 0 rule divergences · 0 redacted changes · 57 introduced · 17 removed (0 set explicitly) · 588 unchanged

### Default shifts (18)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/character_sets_dir` | `/usr/share/mysql/charsets/` | `/usr/share/mariadb/charsets/` |
| `/settings/collation_connection` | `utf8mb4_general_ci` | `utf8mb4_uca1400_ai_ci` |
| `/settings/collation_database` | `utf8mb4_general_ci` | `utf8mb4_uca1400_ai_ci` |
| `/settings/collation_server` | `utf8mb4_general_ci` | `utf8mb4_uca1400_ai_ci` |
| `/settings/explicit_defaults_for_timestamp` | `OFF` | `ON` |
| `/settings/have_ssl` | `DISABLED` | `YES` |
| `/settings/histogram_type` | `DOUBLE_PREC_HB` | `JSON_HB` |
| `/settings/innodb_buffer_pool_chunk_size` | `134217728` | `0` |
| `/settings/innodb_log_write_ahead_size` | `8192` | `4096` |
| `/settings/innodb_prefix_index_cluster_optimization` | `OFF` | `ON` |
| `/settings/innodb_undo_tablespaces` | `0` | `3` |
| `/settings/innodb_use_native_aio` | `OFF` | `ON` |
| `/settings/optimizer_adjust_secondary_key_costs` | `fix_reuse_range_for_ref,fix_card_multiplier` | `0` |
| `/settings/optimizer_prune_level` | `1` | `2` |
| `/settings/optimizer_switch/engine_condition_pushdown` | `off` | — |
| `/settings/optimizer_switch/hash_join_cardinality` | `off` | `on` |
| `/settings/optimizer_switch/sargable_casefold` | — | `on` |
| `/settings/session_track_system_variables` | `autocommit,character_set_client,character_set_connection,character_set_results,t…` | `autocommit,character_set_client,character_set_connection,character_set_results,r…` |

### Removed (17)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/date_format` | `%Y-%m-%d` | — |
| `/settings/datetime_format` | `%Y-%m-%d %H:%i:%s` | — |
| `/settings/debug_no_thread_alarm` | `OFF` | — |
| `/settings/innodb_change_buffer_max_size` | `25` | — |
| `/settings/innodb_change_buffering` | `none` | — |
| `/settings/innodb_defragment` | `OFF` | — |
| `/settings/innodb_defragment_fill_factor` | `0.900000` | — |
| `/settings/innodb_defragment_fill_factor_n_recs` | `20` | — |
| `/settings/innodb_defragment_frequency` | `40` | — |
| `/settings/innodb_defragment_n_pages` | `7` | — |
| `/settings/innodb_defragment_stats_accuracy` | `0` | — |
| `/settings/max_tmp_tables` | `32` | — |
| `/settings/old_alter_table` | `DEFAULT` | — |
| `/settings/time_format` | `%H:%i:%s` | — |
| `/settings/wsrep_causal_reads` | `OFF` | — |
| `/settings/wsrep_replicate_myisam` | `OFF` | — |
| `/settings/wsrep_strict_ddl` | `OFF` | — |

### Introduced (57)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/allow_suspicious_udfs` | — | `OFF` |
| `/settings/binlog_alter_two_phase` | — | `OFF` |
| `/settings/binlog_do_db` | — | `` |
| `/settings/binlog_gtid_index` | — | `ON` |
| `/settings/binlog_gtid_index_page_size` | — | `4096` |
| `/settings/binlog_gtid_index_span_min` | — | `65536` |
| `/settings/binlog_ignore_db` | — | `` |
| `/settings/binlog_legacy_event_pos` | — | `OFF` |
| `/settings/binlog_row_event_max_size` | — | `8192` |
| `/settings/binlog_space_limit` | — | `0` |
| `/settings/block_encryption_mode` | — | `aes-128-ecb` |
| `/settings/character_set_collations` | — | *object* |
| `/settings/character_set_collations/utf8mb4` | — | `utf8mb4_uca1400_ai_ci` |
| `/settings/innodb_alter_copy_bulk` | — | `ON` |
| `/settings/innodb_buffer_pool_in_core_dump` | — | `OFF` |
| `/settings/innodb_buffer_pool_size_auto_min` | — | `8796093022208` |
| `/settings/innodb_buffer_pool_size_max` | — | `8796093022208` |
| `/settings/innodb_data_file_buffering` | — | `OFF` |
| `/settings/innodb_data_file_write_through` | — | `OFF` |
| `/settings/innodb_linux_aio` | — | `auto` |
| `/settings/innodb_log_checkpoint_now` | — | `OFF` |
| `/settings/innodb_log_file_buffering` | — | `OFF` |
| `/settings/innodb_log_file_mmap` | — | `OFF` |
| `/settings/innodb_log_file_write_through` | — | `OFF` |
| `/settings/innodb_log_spin_wait_delay` | — | `0` |
| `/settings/innodb_truncate_temporary_tablespace_now` | — | `OFF` |
| `/settings/log_slow_min_examined_row_limit` | — | `0` |
| `/settings/log_slow_query` | — | `OFF` |
| `/settings/log_slow_query_file` | — | `{hostname}-slow.log` |
| `/settings/log_slow_query_time` | — | `10.000000` |
| `/settings/max_binlog_total_size` | — | `0` |
| `/settings/new_mode` | — | `` |
| `/settings/optimizer_disk_read_cost` | — | `10.240000` |
| `/settings/optimizer_disk_read_ratio` | — | `0.020000` |
| `/settings/optimizer_extra_pruning_depth` | — | `8` |
| `/settings/optimizer_index_block_copy_cost` | — | `0.035600` |
| `/settings/optimizer_key_compare_cost` | — | `0.011361` |
| `/settings/optimizer_key_copy_cost` | — | `0.015685` |
| `/settings/optimizer_key_lookup_cost` | — | `0.435777` |
| `/settings/optimizer_key_next_find_cost` | — | `0.082347` |
| `/settings/optimizer_row_copy_cost` | — | `0.060866` |
| `/settings/optimizer_row_lookup_cost` | — | `0.130839` |
| `/settings/optimizer_row_next_find_cost` | — | `0.045916` |
| `/settings/optimizer_rowid_compare_cost` | — | `0.002653` |
| `/settings/optimizer_rowid_copy_cost` | — | `0.002653` |
| `/settings/optimizer_scan_setup_cost` | — | `10.000000` |
| `/settings/optimizer_where_cost` | — | `0.032000` |
| `/settings/redirect_url` | — | `` |
| `/settings/replicate_rewrite_db` | — | `` |
| `/settings/skip_grant_tables` | — | `OFF` |
| `/settings/slave_connections_needed_for_purge` | — | `0` |
| `/settings/slave_max_statement_time` | — | `0.000000` |
| `/settings/system_versioning_insert_history` | — | `OFF` |
| `/settings/transaction_isolation` | — | `REPEATABLE-READ` |
| `/settings/transaction_read_only` | — | `OFF` |
| `/settings/wsrep_allowlist` | — | `` |
| `/settings/wsrep_status_file` | — | `` |

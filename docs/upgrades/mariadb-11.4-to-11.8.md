## Config Replay: mariadb

7 default shifts · 0 rule divergences · 0 redacted changes · 11 introduced · 1 removed (0 set explicitly) · 658 unchanged

### Default shifts (7)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/character_set_collations/ucs2` | — | `ucs2_uca1400_ai_ci` |
| `/settings/character_set_collations/utf16` | — | `utf16_uca1400_ai_ci` |
| `/settings/character_set_collations/utf32` | — | `utf32_uca1400_ai_ci` |
| `/settings/character_set_collations/utf8mb3` | — | `utf8mb3_uca1400_ai_ci` |
| `/settings/innodb_prefix_index_cluster_optimization` | `ON` | `OFF` |
| `/settings/innodb_snapshot_isolation` | `OFF` | `ON` |
| `/settings/optimizer_switch/cset_narrowing` | `off` | `on` |

### Removed (1)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/wsrep_load_data_splitting` | `OFF` | — |

### Introduced (11)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/binlog_large_commit_threshold` | — | `134217728` |
| `/settings/innodb_adaptive_hash_index_cells` | — | `69257` |
| `/settings/innodb_index_shrink` | — | `ON` |
| `/settings/log_slow_always_query_time` | — | `31536000.000000` |
| `/settings/max_tmp_session_space_usage` | — | `1099511627776` |
| `/settings/max_tmp_total_space_usage` | — | `1099511627776` |
| `/settings/mhnsw_default_distance` | — | `euclidean` |
| `/settings/mhnsw_default_m` | — | `6` |
| `/settings/mhnsw_ef_search` | — | `20` |
| `/settings/mhnsw_max_cache_size` | — | `16777216` |
| `/settings/slave_abort_blocking_timeout` | — | `31536000.000000` |

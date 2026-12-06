## Config Replay: postgresql

1 default shifts · 0 rule divergences · 0 redacted changes · 19 introduced · 3 removed (0 set explicitly) · 356 unchanged

### Default shifts (1)

Inherited values that changed: the configuration did not, the behavior did.

| path | baseline | target |
|---|---|---|
| `/settings/vacuum_buffer_usage_limit` | `256kB` | `2MB` |

### Removed (3)

Present in the baseline only.

| path | baseline | target |
|---|---|---|
| `/settings/db_user_namespace` | `false` | — |
| `/settings/old_snapshot_threshold` | `-1` | — |
| `/settings/trace_recovery_messages` | `log` | — |

### Introduced (19)

Present in the target only.

| path | baseline | target |
|---|---|---|
| `/settings/allow_alter_system` | — | `true` |
| `/settings/commit_timestamp_buffers` | — | `512kB` |
| `/settings/enable_group_by_reordering` | — | `true` |
| `/settings/event_triggers` | — | `true` |
| `/settings/huge_pages_status` | — | `off` |
| `/settings/io_combine_limit` | — | `128kB` |
| `/settings/max_notify_queue_pages` | — | `1048576` |
| `/settings/multixact_member_buffers` | — | `256kB` |
| `/settings/multixact_offset_buffers` | — | `128kB` |
| `/settings/notify_buffers` | — | `128kB` |
| `/settings/serializable_buffers` | — | `256kB` |
| `/settings/subtransaction_buffers` | — | `512kB` |
| `/settings/summarize_wal` | — | `false` |
| `/settings/sync_replication_slots` | — | `false` |
| `/settings/synchronized_standby_slots` | — | `` |
| `/settings/trace_connection_negotiation` | — | `false` |
| `/settings/transaction_buffers` | — | `512kB` |
| `/settings/transaction_timeout` | — | `0` |
| `/settings/wal_summary_keep_time` | — | `10d` |

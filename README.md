# Config Replay

<!-- project-logo -->
<img src="brand/logo.svg" alt="Config Replay logo" width="72">

[![CI](https://github.com/onerkoray/config-replay/actions/workflows/ci.yml/badge.svg)](https://github.com/onerkoray/config-replay/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![config-replay on crates.io](https://img.shields.io/crates/v/config-replay)](https://crates.io/crates/config-replay)

[Cite v0.1.0](CITATION.cff) · [DOI 10.5281/zenodo.25832318](https://doi.org/10.5281/zenodo.25832318)

Compare what two versions of an application actually do with the same
configuration. A schema can accept a saved policy in both versions while a
changed default silently alters behavior.

An upgrade from MySQL 8.0 to 8.4 with an unchanged `my.cnf` turns off the
adaptive hash index, stops change buffering, switches the flush method to
`O_DIRECT` and multiplies `innodb_io_capacity` by fifty. None of it shows in
a config-file diff. Config Replay compares the **effective** settings of
both versions, separates what you set from what you inherited, and reports
the inherited values that moved:

```sh
config-replay import --from mysql --input mysql-8.0.tsv > a.json
config-replay import --from mysql --input mysql-8.4.tsv > b.json
config-replay --baseline a.json --target b.json --fail-on upgrade \
  --out-md notes.md --pin-out keep-8.0-defaults.cnf --pin-format mysql
```

**In the browser:** `web/` is a page that runs the same Rust code as WebAssembly. Pick PostgreSQL 13–18, MySQL 8.0–9.7 or MariaDB 10.6–11.8 and any two versions, or load two exports of your own servers; it lists every moved default, removed and new setting, and downloads the notes and the pin file. `.github/workflows/pages.yml` builds it, checks that it reproduces the committed notes and pin files, and publishes it with GitHub Pages.

| real upgrade (same explicit settings) | default shifts | for example | notes | pin file |
|---|---:|---|---|---|
| PostgreSQL 13 → 14 | 3 | `password_encryption` md5 → scram-sha-256, `checkpoint_completion_target` 0.5 → 0.9 | [notes](docs/upgrades/postgresql-13-to-14.md) | [pin](docs/upgrades/postgresql-13-to-14.pin) |
| PostgreSQL 14 → 15 | 5 | `hash_mem_multiplier` 1 → 2, `log_checkpoints` on, `log_autovacuum_min_duration` 10min | [notes](docs/upgrades/postgresql-14-to-15.md) | [pin](docs/upgrades/postgresql-14-to-15.pin) |
| PostgreSQL 15 → 16 | 0 | none: only new and removed settings | [notes](docs/upgrades/postgresql-15-to-16.md) | [pin](docs/upgrades/postgresql-15-to-16.pin) |
| PostgreSQL 16 → 17 | 1 | `vacuum_buffer_usage_limit` 256kB → 2MB | [notes](docs/upgrades/postgresql-16-to-17.md) | [pin](docs/upgrades/postgresql-16-to-17.pin) |
| PostgreSQL 17 → 18 | 4 | `data_checksums` on, `effective_io_concurrency` 1 → 16 | [notes](docs/upgrades/postgresql-17-to-18.md) | [pin](docs/upgrades/postgresql-17-to-18.pin) |
| PostgreSQL 13 → 17 (one jump) | 8 | the four steps above, net | [notes](docs/upgrades/postgresql-13-to-17.md) | [pin](docs/upgrades/postgresql-13-to-17.pin) |
| MySQL 8.0 → 8.4 | 14 | `innodb_flush_method` O_DIRECT, `innodb_io_capacity` 200 → 10000 | [notes](docs/upgrades/mysql-8.0-to-8.4.md) | [pin](docs/upgrades/mysql-8.0-to-8.4.pin) |
| MariaDB 10.6 → 10.11 | 6 | `explicit_defaults_for_timestamp` ON, `innodb_use_native_aio` ON, `optimizer_prune_level` 1 → 2 | [notes](docs/upgrades/mariadb-10.6-to-10.11.md) | [pin](docs/upgrades/mariadb-10.6-to-10.11.pin) |
| MariaDB 10.11 → 11.4 | 12 | `collation_server` utf8mb4_general_ci → utf8mb4_uca1400_ai_ci, `innodb_undo_tablespaces` 0 → 3, `histogram_type` JSON_HB | [notes](docs/upgrades/mariadb-10.11-to-11.4.md) | [pin](docs/upgrades/mariadb-10.11-to-11.4.pin) |
| MariaDB 11.4 → 11.8 | 7 | `innodb_snapshot_isolation` ON, `optimizer_switch` cset_narrowing on | [notes](docs/upgrades/mariadb-11.4-to-11.8.md) | [pin](docs/upgrades/mariadb-11.4-to-11.8.pin) |
| MariaDB 10.6 → 11.4 (one jump) | 18 | the two LTS steps above, net | [notes](docs/upgrades/mariadb-10.6-to-11.4.md) | [pin](docs/upgrades/mariadb-10.6-to-11.4.pin) |
| MySQL 8.4 → 9.7 | 10 | `gtid_mode` ON, `explain_format` TREE, `innodb_change_buffering` back to all | [notes](docs/upgrades/mysql-8.4-to-9.7.md) | [pin](docs/upgrades/mysql-8.4-to-9.7.pin) |

The dumps come from the official Docker images ([scripts/capture.sh](scripts/capture.sh));
CI regenerates the notes from them on every change. Some defaults depend on
the host (MySQL sizes `innodb_purge_threads` from the CPU count) or on other
settings (MySQL 9 derives `back_log` from `max_connections`), so capture
both versions on comparable machines with the same configuration.

## How it compares

| | sees inherited defaults | separates default from explicit | multi-version | output for CI |
|---|---|---|---|---|
| `diff` of config files | no | — | — | text |
| [dyff](https://github.com/homeport/dyff), `jq` diffs | only what the files contain | no | — | text |
| release notes, [postgresqlco.nf](https://postgresqlco.nf), [why-upgrade.depesz.com](https://why-upgrade.depesz.com) | per release, not for your configuration | — | yes | — |
| **Config Replay** | yes, from the running software | yes, per setting | any two snapshots | JSON, HTML, Markdown, pin file, exit codes |

After comparing settings, you can rehearse schema changes with [PgChangeProof](https://github.com/onerkoray/pgchangeproof). The [interactive preview](https://pgchangeproof.korayoner.dev/#demo) compares a migration across PostgreSQL 16, 17 and 18.

## Install

Use a Rust toolchain that supports Edition 2024 and the locked dependencies.

```sh
cargo install --locked config-replay --version 0.2.0
config-replay --version
```

### Build from a local checkout

```sh
cargo install --path . --locked
config-replay --version
```

After downloading the locked dependencies with `cargo fetch --locked`, add
`--offline` to install or test without registry access. The installed CLI
works offline. The fixtures and usage guide are included in the source archive.

## Demo

```sh
config-replay --baseline fixtures/baseline.json --target fixtures/target.json --fail-on default-shift
```

The demo returns exit code 1 and writes `report.json` and `report.html`.
Both snapshots represent `fixtures/cloakdb-policy.json`. The explicit
email rule stays the same. The inherited behavior for an unmatched column
changes from `keep` to `reject`. The CloakDB-style adapter is a model for
the integration contract and uses demonstration version profiles.

The real CloakDB integration uses `cloak effective-policy --policy policy.yaml`
on each build. Use the integration's `examples/replay/check.sh` with two
local CloakDB executables and a Config Replay executable. The same synthetic
CloakDB policy and data produce zero below-threshold rows at `k=5`
and five at `k=6`. The CLI snapshot comparison reports that inherited
threshold as a default shift.

Regenerate the two effective snapshots in a byte-preserving shell:

```sh
cargo run --locked -- export --adapter cloakdb-demo --profile legacy --input fixtures/cloakdb-policy.json > baseline.local.json
cargo run --locked -- export --adapter cloakdb-demo --profile current --input fixtures/cloakdb-policy.json > target.local.json
```

`export` emits the full effective snapshot, which may contain secrets.
Share only the redacted comparison reports after reviewing public fields.

## Importers

`config-replay import` reads a dump you produced (no subprocess, no network)
and writes a snapshot to stdout.

| `--from` | produce the input with | default vs explicit |
|---|---|---|
| `postgresql` | `psql -c "COPY (SELECT name, setting, unit, vartype, source FROM pg_settings ORDER BY name) TO STDOUT WITH CSV HEADER"` | `source` is `default` or `override` |
| `mysql` | `mysql -B -e "SELECT v.VARIABLE_NAME, v.VARIABLE_VALUE, i.VARIABLE_SOURCE FROM performance_schema.global_variables v JOIN performance_schema.variables_info i USING (VARIABLE_NAME)"` | `VARIABLE_SOURCE` is `COMPILED` |
| `mariadb` | `mariadb -B -e "SELECT VARIABLE_NAME, GLOBAL_VALUE, GLOBAL_VALUE_ORIGIN FROM information_schema.SYSTEM_VARIABLES WHERE VARIABLE_SCOPE <> 'SESSION ONLY'"` | `GLOBAL_VALUE_ORIGIN` is `COMPILE-TIME`, or `AUTO` (sized by the server) |
| `key-value` | `sshd -T`, `sysctl -a`, `git config -l`, … plus `--defaults` with the same dump of an empty configuration | equal to the defaults dump |

PostgreSQL values with units are canonicalised to the largest exact unit
(`16384` × `8kB` → `128MB`), so a unit change between versions is not a
value change. Host names, release numbers and data directories become
`{hostname}`, `{version}` and `{data_directory}`. Version numbers and
computed memory sizes are dropped. `--ignore NAME` (repeatable, `prefix*`
allowed) leaves out noise such as `performance_schema_*`.

`--pin-out FILE --pin-format postgresql|mysql|key-value` writes one line per
shifted default that restores its baseline value. It is a review list, not
advice: many new defaults are improvements.

## Snapshot contract

The root holds `version: 1`, a public `adapter` identifier, a `settings`
object, and a `rules` array. Each setting has an `origin` of `default` or
`explicit` and a JSON `value`. Each rule has a unique public `id`,
a signed integer `priority`, and a JSON `effect`. Both snapshots must use
the same adapter identifier. Export resolved values and effects from the
application after it interprets input, including conditional behavior that
can be represented in the snapshot.

Object members compare by name and arrays by index. Rules sort by descending
priority. Equal priorities preserve input order. Reported rule order is
zero-based. An exporter can set `rule_order: "independent"` when rule order
has no meaning, as in CloakDB column policies. Both snapshots must use the
same order mode. JSON integer and floating-point representations remain distinct.
An origin change on an otherwise equal value is ignored.

| Result | Meaning |
| --- | --- |
| `unchanged` | The public scalar, container kind, or masked subtree is equal. |
| `default_shifted` | The value changed and was inherited from defaults in both snapshots. |
| `rule_diverged` | A rule or another unmasked effective value changed, including additions and removals. |
| `redacted_changed` | A secret value or subtree changed. This classification takes precedence over the origin. |
| `introduced` | A setting exists only in the target. |
| `removed` | A setting exists only in the baseline; the entry's `before_origin` says whether it was set explicitly. |

A snapshot may carry `"redaction": {"name_heuristic": false, "secret_settings": [...]}`
when its producer knows which settings hold secrets. The heuristic stays on
unless both snapshots turn it off.

## Redaction and CI

Common secret field names are masked case-insensitively across snake-case,
kebab-case and camel-case forms. A masked field hides its whole subtree.
Add repeatable `--redact-path` RFC 6901 JSON Pointers for project-specific
fields, such as `/settings/connection/endpoint` or `/rules/export/effect/url`.
Paths use the report structure and omit the setting's `value` wrapper.
Each custom path must match at least one snapshot. Reports include secret
change status, with no raw secret values or digests for masked fields.
Field names, IDs, and unmasked values remain visible. Treat key names and
identifiers as public metadata. Mask the parent for objects with sensitive keys.

Use `--out-json` and `--out-html` to write reports to separate files.
`--out-md` adds a changes-only Markdown report.
`--fail-on any` (default) fails on any change. `default-shift` fails on
visible `default_shifted` findings. `upgrade` also fails when a setting the
baseline set explicitly no longer exists. Use `any` when masked changes should
also block CI. `none` writes findings without failing the check.
Exit codes are 0 for pass, 1 for findings matching the gate, and 2 for
usage, input, or output errors. Reports count entries rather than domain
events. Container shape entries and their children can both appear.

Runtime, including `import`, operates on local files without network calls or subprocesses.
Inputs are limited to 4 MiB each and reject duplicate JSON keys. Use the
CLI on a stable workspace with ordinary user permissions. After fetching
the locked dependencies, `cargo test --offline --locked` works offline.
See [architecture](ARCHITECTURE.md) for the flow between modules.
See [security](SECURITY.md) for snapshot and report handling.

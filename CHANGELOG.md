# Changelog

## Unreleased

### Changed

- The page follows the korayoner.dev site kit (scripts/kit/): one head with canonical address, theme colours, a favicon set (SVG, ICO, 96 px PNG, touch icon) and a social card (og.png); the family logo tile; a footer with the licence, the source and the other projects. CI checks that the page still matches the kit.

- **Browser page** (`web/`): the Config Replay engine compiled to WebAssembly (`web/wasm`, `replay(engine, baseline, target, ignore)`). Any two of the captured PostgreSQL, MySQL and MariaDB versions, or two exports of your own servers (read on the device); moved defaults, removed and new settings with filters, the CI gate's verdict, the pin line per setting, and the notes, pin file and JSON report to download. A smoke test checks that the page reproduces the committed `docs/upgrades` notes and pin files.
- `config_replay::VERSION`.
- **MariaDB importer** (`--from mariadb`, `--pin-format mariadb`) reads
  `information_schema.SYSTEM_VARIABLES`; `COMPILE-TIME` and server-sized
  `AUTO` values count as defaults. Build, host and replication-state
  variables are dropped. Upgrade notes for the LTS line 10.6 → 10.11 →
  11.4 and 11.4 → 11.8 from the official images: 11.4 changes the default
  collation from `utf8mb4_general_ci` to `utf8mb4_uca1400_ai_ci`, 11.8
  turns on `innodb_snapshot_isolation`.
- `character_set_collations` and `optimizer_trace` are flag lists even with
  one entry, so adding a pair reads as one shifted flag.
- Pin files leave out read-only `have_*` variables and installation paths.

- Upgrade notes for every PostgreSQL step from 13 to 18 and for MySQL
  8.4 → 9.7, from the official images. PostgreSQL 15 → 16 shifts no
  default; MySQL 9.7 turns `gtid_mode` on and brings change buffering back.
- The MySQL importer drops `version_with_update`, `gtid_executed` and
  `gtid_purged`: build and replication state, not configuration.

## 0.2.0

- **Import real software.** `config-replay import --from postgresql|mysql|key-value`
  builds snapshots from `pg_settings`, MySQL `performance_schema` variables, or
  any `key value` dump (`sshd -T`, `sysctl -a`, `git config -l`) with a
  second dump of the defaults. Units are canonicalised (`16384 × 8kB` →
  `128MB`), host names, versions and data paths are neutralised,
  `optimizer_switch`-style flag lists become objects.
- **Real upgrade notes** in [docs/upgrades](docs/upgrades/), regenerated and
  diffed in CI from dumps of the official images: PostgreSQL 13 → 17
  (8 default shifts, including `password_encryption` md5 → scram-sha-256),
  17 → 18 (4, including `data_checksums`), MySQL 8.0 → 8.4 (14 InnoDB and
  optimizer defaults).
- **Pin file.** `--pin-out FILE --pin-format …` writes the config lines that
  keep every shifted default at its baseline value, for review.
- **Markdown report.** `--out-md` lists changes only, grouped by result, for
  a pull-request comment or upgrade notes.
- **Introduced and removed settings** get their own results; the new
  `--fail-on upgrade` gate fails on default shifts and on removed settings
  the baseline set explicitly. Entries carry `before_origin`/`after_origin`.
- **Producer redaction hints.** A snapshot may declare its secret settings
  and turn off the field-name heuristic; the importers do, so
  `password_encryption` and `key_buffer_size` stay visible.
- Report `version` is now 2.

## 0.1.0

- Compare versioned effective configuration snapshots with default provenance
  and ordered or independent rules.
- Classify unchanged values, default shifts, rule divergences, and changes
  to redacted fields. Produce deterministic JSON and standalone HTML reports.
- Support built-in secret field names and custom JSON Pointer redaction.
- Provide configurable CI failure gates and synthetic adapter fixtures.
- Verify the real CloakDB policy exporter and the replay gate with two local
  builds and a controlled change to the risk threshold.

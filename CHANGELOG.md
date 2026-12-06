# Changelog

## Unreleased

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

# Config Replay

[![CI](https://github.com/onerkoray/config-replay/actions/workflows/ci.yml/badge.svg)](https://github.com/onerkoray/config-replay/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Compare what two versions of an application actually do with the same
configuration. A schema can accept a saved policy in both versions while a
changed default silently alters behavior.

## Install locally

Use a Rust toolchain that supports Edition 2024 and the locked dependencies.
From a source checkout or extracted local release archive:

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
`--fail-on any` (default) fails on any change. `default-shift` fails on
visible `default_shifted` findings. Use `any` when masked changes should
also block CI. `none` writes findings without failing the check.
Exit codes are 0 for pass, 1 for findings matching the gate, and 2 for
usage, input, or output errors. Reports count entries rather than domain
events. Container shape entries and their children can both appear.

Runtime operates on local files without network calls or subprocesses.
Inputs are limited to 4 MiB each and reject duplicate JSON keys. Use the
CLI on a stable workspace with ordinary user permissions. After fetching
the locked dependencies, `cargo test --offline --locked` works offline.
See [architecture](ARCHITECTURE.md) for the flow between modules.
See [security](SECURITY.md) for snapshot and report handling.

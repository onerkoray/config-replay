#!/usr/bin/env bash
# Regenerate docs/upgrades/ from fixtures/real/ with a built binary.
#   cargo build --release --locked && scripts/upgrade-notes.sh
set -euo pipefail
bin=${BIN:-target/release/config-replay}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p docs/upgrades
run() { # from baseline target source slug [import options]
  local from=$1 base=$2 target=$3 slug=$4; shift 4
  "$bin" import --from "$from" --input "fixtures/real/$base" "$@" > "$work/a.json"
  "$bin" import --from "$from" --input "fixtures/real/$target" "$@" > "$work/b.json"
  "$bin" --baseline "$work/a.json" --target "$work/b.json" --out-json "$work/r.json" --out-html "$work/r.html" \
    --out-md "docs/upgrades/$slug.md" --pin-out "docs/upgrades/$slug.pin" --pin-format "$from" --fail-on none
}
run postgresql postgresql-13.csv postgresql-17.csv postgresql-13-to-17
run postgresql postgresql-17.csv postgresql-18.csv postgresql-17-to-18
run mysql mysql-8.0.tsv mysql-8.4.tsv mysql-8.0-to-8.4 --ignore 'performance_schema_*'

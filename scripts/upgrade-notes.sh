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
for pair in 13:14 14:15 15:16 16:17 17:18 13:17; do
  run postgresql "postgresql-${pair%:*}.csv" "postgresql-${pair#*:}.csv" "postgresql-${pair%:*}-to-${pair#*:}"
done
run mysql mysql-8.0.tsv mysql-8.4.tsv mysql-8.0-to-8.4 --ignore 'performance_schema_*'
run mysql mysql-8.4.tsv mysql-9.7.tsv mysql-8.4-to-9.7 --ignore 'performance_schema_*'
for pair in 10.6:10.11 10.11:11.4 11.4:11.8 10.6:11.4; do
  run mariadb "mariadb-${pair%:*}.tsv" "mariadb-${pair#*:}.tsv" "mariadb-${pair%:*}-to-${pair#*:}" --ignore 'performance_schema_*'
done

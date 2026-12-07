#!/usr/bin/env bash
# Capture the settings dumps in fixtures/real/ from official Docker images.
# Every server gets the same explicit settings, so the comparisons isolate
# what the new version changes on its own.
#
#   scripts/capture.sh            # writes fixtures/real/*
set -euo pipefail
out=${1:-fixtures/real}
mkdir -p "$out"
pg_query="COPY (SELECT name, setting, unit, vartype, source FROM pg_settings ORDER BY name) TO STDOUT WITH CSV HEADER"
for v in 13 14 15 16 17 18; do
  name=config-replay-pg$v
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --name "$name" -e POSTGRES_PASSWORD=x "postgres:$v-alpine" \
    -c shared_buffers=256MB -c max_connections=50 -c log_min_duration_statement=500 -c work_mem=16MB >/dev/null
  until docker exec "$name" pg_isready -U postgres -q; do sleep 1; done
  sleep 2
  docker exec "$name" psql -U postgres -c "$pg_query" > "$out/postgresql-$v.csv"
  docker rm -f "$name" >/dev/null
done
my_query="SELECT v.VARIABLE_NAME, v.VARIABLE_VALUE, i.VARIABLE_SOURCE FROM performance_schema.global_variables v JOIN performance_schema.variables_info i USING (VARIABLE_NAME) ORDER BY 1"
for v in 8.0 8.4 9.7; do
  name=config-replay-mysql${v/./}
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --name "$name" -e MYSQL_ROOT_PASSWORD=x "mysql:$v" \
    --max-connections=50 --innodb-buffer-pool-size=256M >/dev/null
  until docker exec "$name" mysql -uroot -px -B -e "SELECT 1" >/dev/null 2>&1; do sleep 2; done
  docker exec "$name" mysql -uroot -px -B -e "$my_query" 2>/dev/null > "$out/mysql-$v.tsv"
  docker rm -f "$name" >/dev/null
done
maria_query="SELECT VARIABLE_NAME, GLOBAL_VALUE, GLOBAL_VALUE_ORIGIN FROM information_schema.SYSTEM_VARIABLES WHERE VARIABLE_SCOPE <> 'SESSION ONLY' ORDER BY 1"
for v in 10.6 10.11 11.4 11.8; do
  name=config-replay-mariadb${v/./}
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --name "$name" -e MARIADB_ROOT_PASSWORD=x "mariadb:$v" \
    --max-connections=50 --innodb-buffer-pool-size=256M >/dev/null
  until docker exec "$name" mariadb -uroot -px -B -e "SELECT 1" >/dev/null 2>&1; do sleep 2; done
  docker exec "$name" mariadb -uroot -px -B -e "$maria_query" 2>/dev/null > "$out/mariadb-$v.tsv"
  docker rm -f "$name" >/dev/null
done

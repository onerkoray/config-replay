// Node smoke test of the WebAssembly build: node web/smoke.mjs (after wasm-bindgen).
// The browser must reproduce the committed upgrade notes and pin files.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { replay, version } from "./pkg/config_replay_browser.js";

const read = (path) => readFile(new URL(path, import.meta.url), "utf8");
await init({ module_or_path: await readFile(new URL("./pkg/config_replay_browser_bg.wasm", import.meta.url)) });

const pairs = [["postgresql", "13", "14", "csv"], ["mysql", "8.0", "8.4", "tsv"], ["mariadb", "10.6", "10.11", "tsv"]];
for (const [engine, from, to, ext] of pairs) {
  const out = JSON.parse(replay(engine, await read(`../fixtures/real/${engine}-${from}.${ext}`), await read(`../fixtures/real/${engine}-${to}.${ext}`), engine === "postgresql" ? "" : "performance_schema_*"));
  const doc = `../docs/upgrades/${engine}-${from}-to-${to}`;
  assert.equal(out.pins, await read(`${doc}.pin`), `${doc}.pin`);
  assert.ok((await read(`${doc}.md`)).includes(out.markdown.split("\n")[2]), `${doc}.md summary line`);
  assert.ok(Object.keys(out.baseline).length > 100);
}
assert.throws(() => replay("postgresql", "nonsense", "nonsense", ""), /Baseline/);
console.log(`Config Replay ${version()} in WebAssembly: notes and pin files match docs/upgrades.`);

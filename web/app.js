// Config Replay in the browser. The comparison, the Markdown notes and the
// pin file come from the Rust engine compiled to WebAssembly, the same code
// as `config-replay import` and `config-replay --baseline --target`.
import init, { replay, version } from './pkg/config_replay_browser.js';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const fmt = new Intl.NumberFormat('en-US');

const ENGINES = {
  postgresql: { name: 'PostgreSQL', versions: ['13', '14', '15', '16', '17', '18'], ext: 'csv', conf: 'postgresql.conf', pin: 'postgresql.conf',
    export: `psql -c "COPY (SELECT name, setting, unit, vartype, source FROM pg_settings ORDER BY name) TO STDOUT WITH CSV HEADER" > settings.csv` },
  mysql: { name: 'MySQL', versions: ['8.0', '8.4', '9.7'], ext: 'tsv', conf: 'my.cnf', pin: 'my.cnf',
    export: `mysql -B -e "SELECT v.VARIABLE_NAME, v.VARIABLE_VALUE, i.VARIABLE_SOURCE FROM performance_schema.global_variables v JOIN performance_schema.variables_info i USING (VARIABLE_NAME)" > settings.tsv` },
  mariadb: { name: 'MariaDB', versions: ['10.6', '10.11', '11.4', '11.8'], ext: 'tsv', conf: 'my.cnf', pin: 'my.cnf',
    export: `mariadb -B -e "SELECT VARIABLE_NAME, GLOBAL_VALUE, GLOBAL_VALUE_ORIGIN FROM information_schema.SYSTEM_VARIABLES WHERE VARIABLE_SCOPE <> 'SESSION ONLY'" > settings.tsv` },
};
const STATUS = {
  default_shifted: ['~', 'Default moved', 'You did not set it; the new version changed its value, so behavior changes with the same configuration.'],
  removed: ['−', 'Removed', 'The setting no longer exists. If your configuration sets it, the new server may refuse to start.'],
  introduced: ['+', 'New', 'The setting exists only in the new version. Its default is what you get.'],
  unchanged: ['=', 'Unchanged', 'Same value in both versions.'],
  rule_diverged: ['~', 'Rule changed', 'An explicitly configured rule behaves differently.'],
  redacted_changed: ['~', 'Secret changed', 'A redacted value changed; the value itself is not shown.'],
};
const ORDER = ['default_shifted', 'removed', 'introduced', 'rule_diverged', 'redacted_changed', 'unchanged'];
const S = { quiet: true, engine: 'mysql', from: '8.0', to: '8.4', own: null, out: null, filter: 'changes', q: '', sel: null };

function toast(text, error = false) { const t = $('toast'); t.textContent = text; t.classList.toggle('error', error); t.hidden = false; clearTimeout(toast.t); toast.t = setTimeout(() => { t.hidden = true; }, 3500); }
const show = (p) => !p || p.kind === 'missing' ? null : p.kind === 'redacted' ? '‹redacted›' : p.kind === 'scalar' ? (typeof p.value === 'string' ? p.value : JSON.stringify(p.value)) : `‹${p.kind}›`;
const name = (path) => path.replace(/^\/settings\//, '');
const label = () => S.own ? `${S.own.a.name} → ${S.own.b.name}` : `${ENGINES[S.engine].name} ${S.from} → ${S.to}`;

// ------------------------------------------------------------------ data
const cache = new Map();
async function fixture(engine, v) {
  const url = `fixtures/${engine}-${v}.${ENGINES[engine].ext}`;
  if (!cache.has(url)) cache.set(url, fetch(url).then((r) => { if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`); return r.text(); }));
  return cache.get(url);
}
async function run() {
  try {
    const [a, b] = S.own ? [S.own.a.text, S.own.b.text] : await Promise.all([fixture(S.engine, S.from), fixture(S.engine, S.to)]);
    S.out = JSON.parse(replay(S.engine, a, b, S.engine === 'postgresql' || !S.quiet ? '' : 'performance_schema_*'));
    const first = S.out.report.entries.filter((e) => e.status !== 'unchanged').sort(byOrder)[0];
    if (!S.sel || !S.out.report.entries.some((e) => e.path === S.sel)) S.sel = first?.path ?? null;
    if (!S.own) history.replaceState(null, '', `#${S.engine}/${S.from}/${S.to}`);
    render();
  } catch (e) { toast(String(e), true); }
}
const byOrder = (x, y) => ORDER.indexOf(x.status) - ORDER.indexOf(y.status) || x.path.localeCompare(y.path);

// ------------------------------------------------------------------ render
function chrome() {
  for (const b of document.querySelectorAll('#engines button')) b.setAttribute('aria-pressed', String(b.dataset.engine === S.engine));
  const vs = ENGINES[S.engine].versions;
  $('from').innerHTML = vs.map((v) => `<option ${v === S.from ? 'selected' : ''}>${v}</option>`).join('');
  $('to').innerHTML = vs.map((v) => `<option ${v === S.to ? 'selected' : ''}>${v}</option>`).join('');
  for (const id of ['from', 'to', 'swap']) $(id).disabled = !!S.own;
}
function render() {
  chrome();
  const s = S.out.report.summary, E = ENGINES[S.engine];
  const changed = s.default_shifted + s.removed + s.introduced + s.rule_diverged + s.redacted_changed;
  const total = changed + s.unchanged;
  const top = S.out.report.entries.filter((e) => e.status === 'default_shifted').slice(0, 3).map((e) => `<code>${esc(name(e.path))}</code> ${esc(show(e.before))} → ${esc(show(e.after))}`);
  $('lede').innerHTML = `<b>${esc(label())}, same ${E.conf}:</b> ${s.default_shifted ? `${s.default_shifted} inherited default${s.default_shifted === 1 ? '' : 's'} move${s.default_shifted === 1 ? 's' : ''}` : 'no inherited default moves'}, ${s.removed} setting${s.removed === 1 ? '' : 's'} go${s.removed === 1 ? 'es' : ''} away and ${s.introduced} ${s.introduced === 1 ? 'is' : 'are'} new. ${top.length ? `For example ${top.join('; ')}.` : ''} None of it shows in a diff of the configuration file.`;
  const gateFail = s.default_shifted + s.removed_explicit > 0;
  const kpi = (f, glyph, title, n, sub) => `<button class="kpi" data-f="${f}" aria-pressed="${S.filter === f}"><span class="l"><span class="status st-${f}"><i>${glyph}</i>${title}</span></span><b>${fmt.format(n)}</b><small>${esc(sub)}</small></button>`;
  $('kpis').innerHTML = `<button class="kpi gate ${gateFail ? 'fail' : 'pass'}" data-f="changes" aria-pressed="${S.filter === 'changes'}"><span class="l">CI gate <code>--fail-on upgrade</code></span><b>${gateFail ? `~ Would fail · ${s.default_shifted + s.removed_explicit} to review` : '✓ Would pass'}</b><small>${fmt.format(changed)} of ${fmt.format(total)} settings differ</small></button>`
    + kpi('default_shifted', '~', 'Default moved', s.default_shifted, 'inherited, now different')
    + kpi('removed', '−', 'Removed', s.removed, `${s.removed_explicit} set explicitly`)
    + kpi('introduced', '+', 'New', s.introduced, 'new knobs, new defaults')
    + kpi('unchanged', '=', 'Unchanged', s.unchanged, 'same value');
  renderPills(); renderList(); renderInsp();
  $('version').textContent = `Config Replay ${version()} in WebAssembly`;
}
function renderPills() {
  const s = S.out.report.summary;
  const n = { changes: s.default_shifted + s.removed + s.introduced + s.rule_diverged + s.redacted_changed, default_shifted: s.default_shifted, removed: s.removed, introduced: s.introduced, unchanged: s.unchanged };
  const lab = { changes: 'All differences', default_shifted: '~ Default moved', removed: '− Removed', introduced: '+ New', unchanged: '= Unchanged' };
  $('pills').innerHTML = Object.keys(lab).map((f) => `<button class="pill" data-f="${f}" aria-pressed="${S.filter === f}">${lab[f]}<span class="n">${fmt.format(n[f])}</span></button>`).join('')
    + (S.engine === 'postgresql' ? '' : `<label class="quiet" title="Performance Schema sizes are computed by the server from other settings, so they move between versions on their own. The committed notes leave them out the same way (--ignore 'performance_schema_*')."><input type="checkbox" id="quiet" ${S.quiet ? 'checked' : ''}> hide <code>performance_schema_*</code> sizing</label>`);
  if ($('quiet')) $('quiet').onchange = () => { S.quiet = $('quiet').checked; run(); };
}
function visibleEntries() {
  const q = S.q.toLowerCase();
  return S.out.report.entries.filter((e) => (S.filter === 'changes' ? e.status !== 'unchanged' : e.status === S.filter) && (!q || e.path.toLowerCase().includes(q))).sort(byOrder);
}
function renderList() {
  const rows = visibleEntries();
  const cell = (p, cls) => { const v = show(p); return v == null ? '<span class="none">—</span>' : `<span class="${cls}">${esc(v)}</span>`; };
  $('list').innerHTML = `<colgroup><col style="width:34%"><col class="st" style="width:130px"><col><col></colgroup>
    <thead><tr><th>setting</th><th>status</th><th>${esc(S.own ? S.own.a.name : `${ENGINES[S.engine].name} ${S.from}`)}</th><th>${esc(S.own ? S.own.b.name : `${ENGINES[S.engine].name} ${S.to}`)}</th></tr></thead><tbody>
    ${rows.length ? rows.slice(0, 600).map((e) => `<tr class="row" data-path="${esc(e.path)}" aria-selected="${e.path === S.sel}"><td class="name">${esc(name(e.path))}${e.before_origin === 'explicit' || e.after_origin === 'explicit' ? '<span class="exp" title="set explicitly in the configuration">SET</span>' : ''}</td>
      <td><span class="status st-${e.status}"><i>${STATUS[e.status][0]}</i>${STATUS[e.status][1]}</span></td><td class="v">${cell(e.before, e.status === 'unchanged' ? 'to' : 'from')}</td><td class="v">${cell(e.after, 'to')}</td></tr>`).join('')
      : `<tr><td colspan="4" class="empty">Nothing here for this filter.</td></tr>`}</tbody>`;
}
function renderInsp() {
  const e = S.out.report.entries.find((x) => x.path === S.sel), E = ENGINES[S.engine];
  const nm = e ? name(e.path) : '';
  const pinLine = e && e.status === 'default_shifted' ? S.out.pins.split('\n').find((l) => l.replace(/^#\s*/, '').startsWith(`${nm.split('/')[0]} `) || l.replace(/^#\s*/, '').startsWith(`${nm.split('/')[0]}:`)) : null;
  const origin = (o) => o ? `<small>${o === 'explicit' ? 'set in the configuration' : 'default'}</small>` : '';
  const head = S.own ? [S.own.a.name, S.own.b.name] : [`${E.name} ${S.from}`, `${E.name} ${S.to}`];
  $('insp').innerHTML = `${e ? `<div class="ih"><span class="status st-${e.status}"><i>${STATUS[e.status][0]}</i>${STATUS[e.status][1]}</span><h2>${esc(nm)}</h2><p>${esc(STATUS[e.status][2])}</p></div>
    <div class="sec"><dl class="cmp"><dt>${esc(head[0])}</dt><dd>${esc(show(e.before) ?? '—')}${origin(e.before_origin)}</dd><dt>${esc(head[1])}</dt><dd>${esc(show(e.after) ?? '—')}${origin(e.after_origin)}</dd></dl>
    ${pinLine ? `<h4 style="margin-top:14px">Keep the old value<button class="copy" id="copy-pin">Copy</button></h4><pre class="code">${esc(pinLine)}</pre>` : ''}</div>` : '<div class="ih"><p>Select a setting.</p></div>'}
    <div class="sec"><h4>Download</h4><div class="dl">
      <button class="btn primary" id="dl-md">Upgrade notes <span>.md</span></button>
      <button class="btn" id="dl-pin">Pin file <span>${esc(E.pin)}</span></button>
      <button class="btn" id="dl-json">Report <span>.json</span></button></div></div>
    <div class="sec"><h4>Pin file<button class="copy" id="copy-pins">Copy</button></h4><p class="help">Every inherited default that moved, set back to its old value. Review each line: some defaults moved for good reasons.</p><pre class="code">${esc(S.out.pins)}</pre></div>
    <div class="sec"><h4>Compare your own servers</h4><p class="help">Run this on both versions, then load the two files with <b>Your exports</b>. They are read here and not uploaded.</p><pre class="code">${esc(E.export)}</pre>
      <p class="help" style="margin-top:10px">In CI: <code>config-replay import --from ${S.engine} --input a.${E.ext} &gt; a.json</code>, the same for the target, then <code>config-replay --baseline a.json --target b.json --fail-on upgrade</code>.</p></div>`;
  if ($('copy-pin')) $('copy-pin').onclick = () => navigator.clipboard?.writeText(pinLine).then(() => toast('Copied'));
  $('copy-pins').onclick = () => navigator.clipboard?.writeText(S.out.pins).then(() => toast('Copied'));
  const base = S.own ? 'config-replay' : `${S.engine}-${S.from}-to-${S.to}`;
  $('dl-md').onclick = () => download(`${base}.md`, S.out.markdown, 'text/markdown');
  $('dl-pin').onclick = () => download(`${base}.pin`, S.out.pins, 'text/plain');
  $('dl-json').onclick = () => download(`${base}.json`, JSON.stringify(S.out.report, null, 2), 'application/json');
}
function download(n, data, type) {
  const url = URL.createObjectURL(new Blob([data], { type }));
  const a = Object.assign(document.createElement('a'), { href: url, download: n });
  document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// ------------------------------------------------------------------ wiring
$('engines').addEventListener('click', (e) => {
  const b = e.target.closest('[data-engine]'); if (!b) return;
  S.own = null; S.engine = b.dataset.engine; const vs = ENGINES[S.engine].versions; S.from = vs.at(-2); S.to = vs.at(-1); S.sel = null; run();
});
$('from').addEventListener('change', () => { S.from = $('from').value; S.sel = null; run(); });
$('to').addEventListener('change', () => { S.to = $('to').value; S.sel = null; run(); });
$('swap').addEventListener('click', () => { [S.from, S.to] = [S.to, S.from]; S.sel = null; run(); });
const filterClick = (e) => { const b = e.target.closest('[data-f]'); if (!b) return; S.filter = b.dataset.f; renderPills(); renderList(); for (const k of document.querySelectorAll('.kpi')) k.setAttribute('aria-pressed', String(k.dataset.f === S.filter)); };
$('pills').addEventListener('click', filterClick);
$('kpis').addEventListener('click', filterClick);
$('q').addEventListener('input', () => { S.q = $('q').value.trim(); renderList(); });
$('list').addEventListener('click', (e) => {
  const r = e.target.closest('[data-path]'); if (!r) return; S.sel = r.dataset.path;
  for (const x of document.querySelectorAll('#list tr.row')) x.setAttribute('aria-selected', String(x === r));
  renderInsp(); if (matchMedia('(max-width: 980px)').matches) $('insp').scrollIntoView({ behavior: 'smooth', block: 'start' });
});
function detect(text) {
  const head = text.slice(0, 200).split(/\r?\n/)[0];
  if (/^name,setting/.test(head)) return 'postgresql';
  if (/^VARIABLE_NAME\tVARIABLE_VALUE\tVARIABLE_SOURCE/.test(head)) return 'mysql';
  if (/^VARIABLE_NAME\tGLOBAL_VALUE\tGLOBAL_VALUE_ORIGIN/.test(head)) return 'mariadb';
  return null;
}
$('own').addEventListener('change', async (e) => {
  const files = [...e.target.files]; e.target.value = '';
  if (files.length !== 2) { toast('Choose two exports at once: the current version and the new one.', true); return; }
  if (files.some((f) => f.size > 2 * 1024 * 1024)) { toast('Each export must be under 2 MiB.', true); return; }
  files.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
  const [a, b] = await Promise.all(files.map(async (f) => ({ name: f.name, text: await f.text() })));
  const ea = detect(a.text), eb = detect(b.text);
  if (!ea || ea !== eb) { toast('Both files must be exports of the same engine, made with the commands in the side panel.', true); return; }
  S.engine = ea; S.own = { a, b }; S.sel = null;
  await run();
  toast(`Compared ${a.name} (as the current version) with ${b.name}. Files are compared in name order.`);
});
$('theme').addEventListener('click', () => {
  const t = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  document.documentElement.dataset.theme = t;
  try { localStorage.setItem('config-replay-theme', t); } catch { /* storage unavailable */ }
});

const [he, hf, ht] = location.hash.slice(1).split('/');
if (ENGINES[he] && ENGINES[he].versions.includes(hf) && ENGINES[he].versions.includes(ht)) Object.assign(S, { engine: he, from: hf, to: ht });
try { await init(); await run(); }
catch (e) { toast(`Could not load the WebAssembly module: ${e}`, true); }

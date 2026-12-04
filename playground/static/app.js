const state = {
  catalog: null,
  session: null,
  tab: "methods",
  method: null,
  filter: "",
  result: null,
  resultView: "summary",
};

const $ = (id) => document.getElementById(id);

async function boot() {
  const [catalog, session] = await Promise.all([
    fetch("/api/catalog").then((r) => r.json()),
    fetch("/api/session").then((r) => r.json()),
  ]);
  state.catalog = catalog;
  state.session = session;
  renderSession();
  bind();
  renderNav();
  showTab("methods");
  if (catalog.methods.length) selectMethod(catalog.methods[0].name);
}

function renderSession() {
  const s = state.session;
  const pill = $("auth-pill");
  pill.className = "pill";
  if (s.auth === "ok") {
    pill.classList.add("ok");
    pill.textContent = "cookies loaded";
  } else if (s.auth === "invalid") {
    pill.classList.add("bad");
    pill.textContent = "cookies rejected";
  } else {
    pill.classList.add("warn");
    pill.textContent = "no cookies";
  }
  const bits = [];
  if (s.league_id) bits.push(`league ${s.league_id}`);
  bits.push(`season ${s.season}`);
  bits.push("127.0.0.1 only");
  $("session-meta").textContent = bits.join(" · ");
}

function bind() {
  document.querySelectorAll(".tabs [role=tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const tab = btn.id.replace("tab-", "");
      showTab(tab);
    });
  });
  $("search").addEventListener("input", (e) => {
    state.filter = e.target.value.trim().toLowerCase();
    renderNav();
    if (state.tab === "models") renderModels();
    if (state.tab === "ids") renderIds();
    if (state.tab === "routes") renderRoutes();
  });
  $("run-form").addEventListener("submit", (e) => {
    e.preventDefault();
    run();
  });
  $("res-summary").addEventListener("click", () => setResultView("summary"));
  $("res-raw").addEventListener("click", () => setResultView("raw"));
}

function showTab(tab) {
  state.tab = tab;
  document.body.dataset.tab = tab;
  document.querySelectorAll(".tabs [role=tab]").forEach((btn) => {
    btn.setAttribute("aria-selected", String(btn.id === `tab-${tab}`));
  });
  document.querySelectorAll(".panel").forEach((p) => {
    p.hidden = p.id !== `panel-${tab}`;
  });
  $("search").placeholder =
    tab === "methods" ? "Filter methods" :
    tab === "models" ? "Filter types" :
    tab === "ids" ? "Filter ids" : "Filter routes";
  renderNav();
  if (tab === "routes") renderRoutes();
  if (tab === "models") renderModels();
  if (tab === "ids") renderIds();
}

function matches(text) {
  if (!state.filter) return true;
  return text.toLowerCase().includes(state.filter);
}

function renderNav() {
  const body = $("nav-body");
  body.replaceChildren();
  if (state.tab === "methods") {
    const groups = new Map();
    for (const m of state.catalog.methods) {
      const hay = `${m.name} ${m.summary} ${m.views.join(" ")} ${m.returns}`;
      if (!matches(hay)) continue;
      if (!groups.has(m.group)) groups.set(m.group, []);
      groups.get(m.group).push(m);
    }
    for (const [group, methods] of groups) {
      const label = document.createElement("div");
      label.className = "group-label";
      label.textContent = group;
      body.append(label);
      for (const m of methods) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "nav-item";
        b.setAttribute("aria-current", String(state.method === m.name));
        b.innerHTML = `<span>${escapeHtml(m.name)}</span><span class="item-sub">${escapeHtml(m.returns)}</span>`;
        b.addEventListener("click", () => {
          selectMethod(m.name);
          if (window.matchMedia("(max-width: 860px)").matches) {
            $("main").scrollIntoView({ block: "start" });
          }
        });
        body.append(b);
      }
    }
    if (!body.children.length) {
      const p = document.createElement("p");
      p.className = "empty";
      p.style.padding = "8px";
      p.textContent = "No methods match.";
      body.append(p);
    }
    return;
  }
  if (state.tab === "models") {
    for (const t of state.catalog.types) {
      const hay = `${t.name} ${t.module} ${t.docs} ${t.fields.map((f) => f.name).join(" ")}`;
      if (!matches(hay)) continue;
      const b = document.createElement("button");
      b.type = "button";
      b.className = "nav-item";
      b.innerHTML = `<span>${escapeHtml(t.name)}</span><span class="item-sub">${escapeHtml(t.kind)} · ${escapeHtml(t.module)}</span>`;
      b.addEventListener("click", () => {
        const el = document.getElementById(`type-${cssId(t.module, t.name)}`);
        if (el) {
          el.open = true;
          el.scrollIntoView({ block: "start" });
        }
      });
      body.append(b);
    }
    return;
  }
  const items = state.tab === "routes"
    ? routeNavItems()
    : idNavItems();
  for (const item of items) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "nav-item";
    b.textContent = item.label;
    b.addEventListener("click", () => {
      const el = document.getElementById(item.id);
      if (el) el.scrollIntoView({ block: "start" });
    });
    body.append(b);
  }
}

function routeNavItems() {
  const items = [];
  if (matches("hosts origin")) items.push({ id: "routes-hosts", label: "Hosts" });
  if (matches("paths urls")) items.push({ id: "routes-urls", label: "Paths and views" });
  if (matches("paging limits")) items.push({ id: "routes-paging", label: "Paging" });
  return items;
}

function idNavItems() {
  const items = [];
  for (const key of Object.keys(state.catalog.id_tables)) {
    if (matches(key)) items.push({ id: `ids-${key}`, label: key.replace(/_/g, " ") });
  }
  if (matches("enums")) items.push({ id: "ids-enums", label: "enums" });
  return items;
}

function selectMethod(name) {
  state.method = name;
  state.result = null;
  const m = state.catalog.methods.find((x) => x.name === name);
  renderNav();
  $("method-empty").hidden = true;
  $("run-form").hidden = false;
  $("result").hidden = true;
  const needs = m.auth === "cookies";
  const authed = state.session.auth === "ok";
  $("method-head").innerHTML = `
    <h2>${escapeHtml(m.name)}</h2>
    <p class="lead">${escapeHtml(m.summary)}</p>
    <div class="chips">
      <span class="chip ${needs ? "auth-need" : "auth-none"}">${needs ? "needs cookies" : "no cookies"}</span>
      <span class="chip">${escapeHtml(m.origin)}</span>
      <span class="chip">${escapeHtml(m.path)}</span>
      ${m.views.map((v) => `<span class="chip">${escapeHtml(v)}</span>`).join("")}
      <span class="chip">${escapeHtml(m.returns)}</span>
    </div>
  `;
  const fields = $("fields");
  fields.replaceChildren();
  const defaults = defaultParams(m);
  for (const p of m.params) {
    const wrap = document.createElement("div");
    wrap.className = "field";
    const id = `p-${p.name}`;
    wrap.innerHTML = `<label for="${id}">${escapeHtml(p.name)}</label>`;
    const input = document.createElement("input");
    input.id = id;
    input.name = p.name;
    input.required = p.required;
    input.inputMode = "numeric";
    input.autocomplete = "off";
    if (defaults[p.name] != null) input.value = String(defaults[p.name]);
    wrap.append(input);
    fields.append(wrap);
  }
  const hint = $("run-hint");
  const btn = $("run-btn");
  if (needs && !authed) {
    btn.disabled = true;
    hint.textContent = "Add ESPN_S2 and ESPN_SWID to .env and restart.";
  } else {
    btn.disabled = false;
    hint.textContent = needs ? "Uses the cookies in .env. They are not sent to this page." : "Public ESPN read. No cookies.";
  }
}

function defaultParams(m) {
  const s = state.session;
  const out = { season: s.season };
  const week = 1;
  for (const p of m.params) {
    if (p.name === "scoring_period" || p.name === "start_scoring_period") out[p.name] = week;
    if (p.name === "end_scoring_period") out[p.name] = week;
    if (p.name === "limit") out[p.name] = 10;
    if (p.name === "player_id") out[p.name] = 3139477;
    if (p.name === "start") out[p.name] = yyyymmdd(-1);
    if (p.name === "end") out[p.name] = yyyymmdd(0);
  }
  return out;
}

function yyyymmdd(dayOffset) {
  const d = new Date();
  d.setDate(d.getDate() + dayOffset);
  const y = d.getFullYear();
  const mo = String(d.getMonth() + 1).padStart(2, "0");
  const da = String(d.getDate()).padStart(2, "0");
  return Number(`${y}${mo}${da}`);
}

async function run() {
  const m = state.catalog.methods.find((x) => x.name === state.method);
  const params = {};
  for (const p of m.params) {
    const input = document.getElementById(`p-${p.name}`);
    const raw = input.value.trim();
    if (!raw) {
      if (p.required) {
        showError(`Missing ${p.name}`);
        return;
      }
      continue;
    }
    const n = Number(raw);
    params[p.name] = Number.isFinite(n) ? n : raw;
  }
  const btn = $("run-btn");
  btn.disabled = true;
  btn.textContent = "Running";
  $("result").hidden = true;
  try {
    const res = await fetch("/api/call", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ method: m.name, params }),
    });
    const body = await res.json();
    state.result = body;
    renderResult();
  } catch (e) {
    state.result = { ok: false, error: String(e), kind: "Network" };
    renderResult();
  } finally {
    btn.disabled = state.catalog.methods.find((x) => x.name === state.method).auth === "cookies" && state.session.auth !== "ok";
    btn.textContent = "Run";
  }
}

function showError(msg) {
  state.result = { ok: false, error: msg, kind: "BadParam" };
  renderResult();
}

function setResultView(view) {
  state.resultView = view;
  renderResult();
}

function renderResult() {
  const r = state.result;
  const box = $("result");
  box.hidden = !r;
  if (!r) return;
  $("res-summary").setAttribute("aria-selected", String(state.resultView === "summary"));
  $("res-raw").setAttribute("aria-selected", String(state.resultView === "raw"));
  const meta = $("result-meta");
  const pre = $("result-body");
  if (!r.ok) {
    meta.textContent = r.kind || "error";
    pre.innerHTML = "";
    pre.textContent = r.error || "request failed";
    pre.classList.add("err-text");
    return;
  }
  pre.classList.remove("err-text");
  meta.textContent = r.ms != null ? `${r.ms} ms` : "";
  const payload = state.resultView === "raw" ? r.result.raw : r.result.summary;
  pre.innerHTML = highlight(JSON.stringify(payload, null, 2));
}

function highlight(text) {
  const max = 400000;
  const clipped = text.length > max;
  const slice = clipped ? text.slice(0, max) + "\n… truncated for display" : text;
  return slice.replace(/("(?:\\.|[^"\\])*")\s*:|("(?:\\.|[^"\\])*")|\b(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)\b|\b(true|false)\b|\bnull\b/g,
    (all, key, str, num, bool) => {
      if (key) return `<span class="k">${escapeHtml(key)}</span>:`;
      if (str) return `<span class="s">${escapeHtml(str)}</span>`;
      if (num) return `<span class="n">${escapeHtml(num)}</span>`;
      if (bool) return `<span class="b">${bool}</span>`;
      return `<span class="null">null</span>`;
    });
}

function renderRoutes() {
  const c = state.catalog;
  const hostRows = Object.entries(c.hosts)
    .filter(([k, v]) => matches(`${k} ${stringify(v)}`))
    .map(([k, v]) => `<tr><td class="mono">${escapeHtml(k)}</td><td class="mono">${escapeHtml(stringify(v))}</td></tr>`)
    .join("");
  const urlRows = Object.entries(c.urls)
    .filter(([k, v]) => matches(`${k} ${stringify(v)}`))
    .map(([k, v]) => `<tr><td class="mono">${escapeHtml(k)}</td><td class="mono">${escapeHtml(stringify(v))}</td></tr>`)
    .join("");
  const pagingRows = Object.entries(c.paging)
    .filter(([k, v]) => matches(`${k} ${stringify(v)}`))
    .map(([k, v]) => `<tr><td class="mono">${escapeHtml(k)}</td><td class="mono">${escapeHtml(stringify(v))}</td></tr>`)
    .join("");
  $("routes-body").innerHTML = `
    <h3 id="routes-hosts">Hosts</h3>
    <div class="table-wrap"><table><thead><tr><th>Key</th><th>Value</th></tr></thead><tbody>${hostRows}</tbody></table></div>
    <h3 id="routes-urls">Paths, views, and query names</h3>
    <div class="table-wrap"><table><thead><tr><th>Key</th><th>Value</th></tr></thead><tbody>${urlRows}</tbody></table></div>
    <h3 id="routes-paging">Paging and lock values</h3>
    <div class="table-wrap"><table><thead><tr><th>Key</th><th>Value</th></tr></thead><tbody>${pagingRows}</tbody></table></div>
  `;
}

function renderModels() {
  const parts = [];
  for (const t of state.catalog.types) {
    const hay = `${t.name} ${t.module} ${t.docs} ${t.fields.map((f) => f.name + " " + f.ty).join(" ")} ${t.variants.join(" ")}`;
    if (!matches(hay)) continue;
    const id = `type-${cssId(t.module, t.name)}`;
    let body = "";
    if (t.docs) body += `<p class="docs">${formatDocs(t.docs)}</p>`;
    if (t.fields.length) {
      body += `<div class="table-wrap"><table><thead><tr><th>Field</th><th>Type</th><th>Docs</th></tr></thead><tbody>${
        t.fields.map((f) => `<tr><td data-label="Field">${escapeHtml(f.name)}</td><td data-label="Type">${escapeHtml(f.ty)}</td><td data-label="Docs">${f.docs ? formatDocs(f.docs) : "—"}</td></tr>`).join("")
      }</tbody></table></div>`;
    }
    if (t.variants.length) {
      body += `<p class="docs">${t.variants.map((v) => `<span class="chip">${escapeHtml(v)}</span>`).join(" ")}</p>`;
    }
    parts.push(`<details class="model" id="${id}"><summary><span class="name">${escapeHtml(t.name)}</span><span class="kind">${escapeHtml(t.kind)}</span><span class="mod">${escapeHtml(t.module)}</span></summary>${body}</details>`);
  }
  $("models-body").innerHTML = parts.join("") || `<p class="empty">No types match.</p>`;
}

function renderIds() {
  const c = state.catalog;
  let html = "";
  for (const [key, table] of Object.entries(c.id_tables)) {
    if (!matches(key + JSON.stringify(table))) continue;
    html += `<h3 id="ids-${key}">${escapeHtml(key.replace(/_/g, " "))}</h3>`;
    html += renderIdTable(table);
  }
  if (matches("enums") || Object.keys(c.enums).some((k) => matches(k))) {
    html += `<details class="model" id="ids-enums"><summary><span class="name">enums</span><span class="kind">data/enums.yaml</span></summary><pre class="json">${highlight(JSON.stringify(c.enums, null, 2))}</pre></details>`;
  }
  $("ids-body").innerHTML = html || `<p class="empty">No ids match.</p>`;
}

function renderIdTable(table) {
  if (Array.isArray(table)) {
    const first = table[0];
    if (first && typeof first === "object" && !Array.isArray(first)) {
      const keys = Object.keys(first);
      const head = keys.map((k) => `<th>${escapeHtml(k)}</th>`).join("");
      const rows = table.map((row) => {
        const cells = keys.map((k) => `<td class="mono">${escapeHtml(stringify(row[k]))}</td>`);
        return `<tr>${cells.join("")}</tr>`;
      }).join("");
      return `<div class="table-wrap id-table"><table><thead><tr>${head}</tr></thead><tbody>${rows}</tbody></table></div>`;
    }
    const rows = table.map((row) => `<tr><td class="mono">${escapeHtml(stringify(row))}</td></tr>`).join("");
    return `<div class="table-wrap id-table"><table><tbody>${rows}</tbody></table></div>`;
  }
  return `<pre class="json">${highlight(JSON.stringify(table, null, 2))}</pre>`;
}

function formatDocs(s) {
  return escapeHtml(s)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
}

function stringify(v) {
  if (typeof v === "string") return v;
  return JSON.stringify(v);
}

function escapeHtml(s) {
  return String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function cssId(module, name) {
  return `${module}-${name}`.replace(/[^a-zA-Z0-9_-]/g, "-");
}

boot().catch((e) => {
  document.body.insertAdjacentHTML("afterbegin", `<div class="err">${escapeHtml(String(e))}</div>`);
});

// SW3 Images — UI controller. All user-visible text from files (names,
// errors) is written with textContent, never parsed as HTML. Interface text
// comes from the active translator `t` (see i18n.js).
import * as L from "./lib.js";
import {
  LANGUAGES,
  cacheLanguage,
  cachedLanguage,
  languageNameIn,
  normalizeLanguage,
  translatePage,
  translator,
  withNodes,
} from "./i18n.js";

const api = window.__TAURI__ ? tauriApi() : (await import("./dev-mock.js")).default;

function tauriApi() {
  const T = window.__TAURI__;
  return {
    invoke: T.core.invoke,
    channel(onMessage) {
      const ch = new T.core.Channel();
      ch.onmessage = onMessage;
      return ch;
    },
    onDragDrop(handler) {
      return T.webview.getCurrentWebview().onDragDropEvent((e) => handler(e.payload));
    },
    on(event, handler) {
      return T.event.listen(event, (e) => handler(e.payload));
    },
  };
}

const $ = (id) => document.getElementById(id);

// Translate before anything is shown. platform.js keeps a non-English page
// hidden until this point, so English never flashes.
let t = translator(cachedLanguage());
document.documentElement.lang = t.lang;
translatePage(document, t);
document.documentElement.classList.remove("i18n-pending");

/** Write text only when it changed: no redundant DOM work, and live regions stay quiet. */
function setText(node, text) {
  if (node.textContent !== text) node.textContent = text;
}

// ------------------------------------------------------------------ state

const PREFS_KEY = "sw3.prefs";
const state = {
  images: [], // current selection: { id, path, name, format, width, height, size } (ids come from Rust)
  prefs: loadPrefs(),
  scanning: 0,
  job: null,
  updating: false,
  update: null, // { info, phase: "available" | "downloading" | "installing", pct }
  version: null,
  workers: null,
};

function loadPrefs() {
  const defaults = { mode: "original", maxWidth: 1920, webp: false };
  try {
    const saved = JSON.parse(localStorage.getItem(PREFS_KEY) || "{}");
    return {
      mode: saved.mode === "max" ? "max" : "original",
      maxWidth: L.parseMaxWidth(saved.maxWidth) ?? defaults.maxWidth,
      webp: Boolean(saved.webp),
    };
  } catch {
    return defaults;
  }
}

function savePrefs() {
  try {
    localStorage.setItem(PREFS_KEY, JSON.stringify(state.prefs));
  } catch {
    /* storage unavailable — preferences just won't persist */
  }
}

// ------------------------------------------------------------------ toast

let toastTimer;
function toast(message, ms = 3800) {
  const el = $("toast");
  el.textContent = message;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (el.hidden = true), ms);
}

/** Errors from Rust arrive already translated. */
function errorText(e) {
  return typeof e === "string" ? e : e?.message || t("error.generic");
}

// ------------------------------------------------------------ setup view

const tplTile = $("tpl-tile").content.firstElementChild;
const grid = $("grid");

function renderSetup() {
  const n = state.images.length;
  $("drop-empty").hidden = n > 0;
  $("drop-bar").hidden = n === 0;
  $("files-head").hidden = n === 0;
  grid.hidden = n === 0;
  $("scanning").hidden = state.scanning === 0;
  if (n > 0) {
    $("count").textContent = t("files.count", { n });
    $("total-size").textContent = L.formatBytes(state.images.reduce((s, i) => s + i.size, 0), t);
  }
  renderCompressButton();
}

function renderCompressButton() {
  const n = state.images.length;
  const widthOk = state.prefs.mode !== "max" || L.parseMaxWidth($("max-width").value) !== null;
  $("compress").disabled = n === 0 || !widthOk || state.scanning > 0;
  const label = $("compress-label");
  if (n === 0) fitText(label, [t("compress.empty")]);
  else if (!widthOk) fitText(label, [t("compress.invalidWidth")]);
  // "128 Bilder komprimieren" doesn't fit; "Komprimieren" does, and the count
  // is shown above the images anyway.
  else fitText(label, [t("compress.start", { n }), t("compress.startShort")]);
}

/** Show the first text that fits on one line; if none does, the last one in a
 * slightly smaller size (and, as a last resort, cut off with an ellipsis). */
function fitText(node, texts) {
  node.classList.remove("tight");
  for (const text of texts) {
    setText(node, text);
    if (node.scrollWidth <= node.clientWidth) return;
  }
  node.classList.add("tight");
}

function appendTiles(images) {
  const frag = document.createDocumentFragment();
  for (const img of images) {
    const tile = tplTile.cloneNode(true);
    tile.dataset.id = img.id;
    tile.title = tileTitle(img);
    tile.querySelector(".thumb").classList.add(L.tileVariant(img.id - 1));
    tile.querySelector(".tile-name").textContent = img.name;
    frag.append(tile);
  }
  grid.append(frag);
}

function tileTitle(img) {
  return `${img.name}\n${L.formatDims(img.width, img.height)} · ${L.formatBytes(img.size, t)}`;
}

/** Tell Rust to drop images the UI no longer shows. */
function forget(ids) {
  if (ids.length) api.invoke("forget_images", { ids }).catch(() => {});
}

function addScanned(result) {
  const incoming = result.images;
  const { merged, added, duplicates } = L.mergeImages(state.images, incoming);
  const addedImages = merged.slice(state.images.length);
  const kept = new Set(addedImages.map((i) => i.id));
  forget(incoming.filter((i) => !kept.has(i.id)).map((i) => i.id));
  state.images = merged;
  appendTiles(addedImages);
  renderSetup();
  const notes = [];
  if (result.skipped > 0) notes.push(t("files.skipped", { n: result.skipped }));
  if (duplicates > 0) notes.push(t("files.duplicates", { n: duplicates }));
  if (added === 0 && notes.length === 0) notes.push(t("files.none"));
  if (notes.length) toast(notes.join(" · "));
}

async function scanWith(promise) {
  state.scanning++;
  renderSetup();
  try {
    const result = await promise;
    if (result) addScanned(result); // null: the file dialog was cancelled
  } catch (e) {
    toast(errorText(e));
  } finally {
    state.scanning--;
    renderSetup();
  }
}

function browse() {
  if (!$("setup").hidden) scanWith(api.invoke("pick_images"));
}

document.querySelectorAll("[data-browse]").forEach((b) => b.addEventListener("click", browse));

grid.addEventListener("click", (e) => {
  const btn = e.target.closest(".remove");
  if (!btn) return;
  const tile = btn.closest(".tile");
  const id = Number(tile.dataset.id);
  state.images = state.images.filter((i) => i.id !== id);
  forget([id]);
  tile.remove();
  renderSetup();
});

$("clear").addEventListener("click", () => {
  forget(state.images.map((i) => i.id));
  state.images = [];
  grid.replaceChildren();
  renderSetup();
});

// Options -------------------------------------------------------------------

function renderOptions() {
  const { mode, webp } = state.prefs;
  document.querySelector(`input[name="size"][value="${mode}"]`).checked = true;
  $("choice-original").classList.toggle("on", mode === "original");
  $("choice-max").classList.toggle("on", mode === "max");
  $("webp").checked = webp;
  $("choice-webp").classList.toggle("on", webp);
  const valid = L.parseMaxWidth($("max-width").value) !== null;
  $("max-width").parentElement.classList.toggle("invalid", mode === "max" && !valid);
  renderCompressButton();
}

document.querySelectorAll('input[name="size"]').forEach((r) =>
  r.addEventListener("change", () => {
    state.prefs.mode = r.value;
    savePrefs();
    renderOptions();
    if (r.value === "max") $("max-width").focus();
  }),
);
$("webp").addEventListener("change", (e) => {
  state.prefs.webp = e.target.checked;
  savePrefs();
  renderOptions();
});
$("max-width").addEventListener("input", (e) => {
  e.target.value = e.target.value.replace(/\D/g, "").slice(0, 4);
  const w = L.parseMaxWidth(e.target.value);
  if (w !== null) {
    state.prefs.maxWidth = w;
    savePrefs();
  }
  renderOptions();
});
$("max-width").addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !$("compress").disabled) startBatch();
});

// Output folder ---------------------------------------------------------------

function renderOutput(out) {
  $("out-label").textContent = out.label;
  $("out-label").parentElement.parentElement.title = out.path;
}

$("change-dir").addEventListener("click", async () => {
  try {
    const out = await api.invoke("pick_output_dir");
    if (out) renderOutput(out);
  } catch (e) {
    toast(errorText(e));
  }
});

// -------------------------------------------------------------- run view

const tplRow = $("tpl-row").content.firstElementChild;
const list = $("list");

function showView(name) {
  $("setup").hidden = name !== "setup";
  $("run").hidden = name !== "run";
}

async function startBatch() {
  if (state.images.length === 0 || state.job?.running) return;
  const maxWidth = L.parseMaxWidth($("max-width").value);
  if (state.prefs.mode === "max" && maxWidth === null) return;
  const opts = L.buildOptions({ ...state.prefs, maxWidth });

  const items = state.images.map((img) => ({ ...img, status: "queued", progress: 0, outSize: 0 }));
  const job = {
    items,
    byId: new Map(items.map((i) => [i.id, i])),
    opts,
    running: true,
    stopping: false,
    stopped: false,
    startedAt: performance.now(),
    elapsedMs: 0,
    channel: null,
  };
  job.channel = api.channel((ev) => onEvent(job, ev));
  state.job = job;

  buildRows(job);
  showView("run");
  renderRunButtons();
  scheduleHero();
  job.ticker = setInterval(scheduleHero, 500);

  try {
    await api.invoke("start_batch", {
      ids: items.map((i) => i.id),
      options: opts,
      onEvent: job.channel,
    });
  } catch (e) {
    // Couldn't start (e.g. output folder not writable): back to the setup
    // screen with the selection intact.
    clearInterval(job.ticker);
    state.job = null;
    list.replaceChildren();
    showView("setup");
    toast(errorText(e), 6000);
  }
}

$("compress").addEventListener("click", startBatch);

function buildRows(job) {
  const frag = document.createDocumentFragment();
  for (const it of job.items) {
    const row = tplRow.cloneNode(true);
    row.dataset.id = it.id;
    row.querySelector(".thumb").classList.add(L.tileVariant(it.id - 1));
    row.querySelector(".row-name").textContent = it.name;
    row.querySelector(".row-name").title = it.path;
    it.el = {
      row,
      dims: row.querySelector(".row-dims"),
      size: row.querySelector(".row-size"),
      status: row.querySelector(".row-status"),
      rendered: null,
    };
    renderRow(it);
    frag.append(row);
  }
  list.replaceChildren(frag);
  list.scrollTop = 0;
}

function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
}

function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("class", "ico");
  const use = document.createElementNS("http://www.w3.org/2000/svg", "use");
  use.setAttribute("href", `#${name}`);
  svg.append(use);
  return svg;
}

function renderRow(it) {
  const { row, dims, size, status } = it.el;
  // Fast path: progress ticks only touch the bar.
  if (it.el.rendered === "working" && it.status === "working") {
    const pct = Math.round(it.progress * 100);
    it.el.fill.style.width = `${pct}%`;
    it.el.pct.textContent = L.formatPercent(pct, t);
    return;
  }
  row.className = `row ${it.status}`;
  it.el.rendered = it.status;
  row.title = "";

  if (it.status === "done") {
    dims.textContent = L.dimsLabel(it.width, it.height, it.outWidth, t);
    size.textContent = `${L.formatBytes(it.size, t)} → ${L.formatBytes(it.outSize, t)}`;
  } else {
    dims.textContent = L.formatDims(it.width, it.height);
    size.textContent = L.formatBytes(it.size, t);
  }

  const parts = [];
  switch (it.status) {
    case "queued":
      parts.push(el("span", "status-muted", t("row.waiting")));
      break;
    case "working": {
      const bar = el("div", "mini-bar");
      const fill = el("div", "mini-fill");
      bar.append(fill);
      const pct = Math.round(it.progress * 100);
      fill.style.width = `${pct}%`;
      const label = el("span", "mini-pct", L.formatPercent(pct, t));
      it.el.fill = fill;
      it.el.pct = label;
      parts.push(bar, label);
      break;
    }
    case "done": {
      // Converting to WebP can occasionally grow a file that was already
      // tiny; say so instead of pretending it was optimal.
      const saved = L.savingsPct(it.size, it.outSize);
      const grew = it.outSize > it.size;
      const label =
        saved > 0
          ? `-${L.formatPercent(saved, t)}`
          : grew
            ? `+${L.formatPercent(L.growthPct(it.size, it.outSize), t)}`
            : t("row.optimal");
      const pill = el("span", saved > 0 ? "pill" : "pill same");
      pill.append(icon("i-check"), document.createTextNode(label));
      row.title = `${it.outName}\n${it.note}`;
      parts.push(pill);
      break;
    }
    case "failed": {
      parts.push(el("span", "status-failed", t("row.failed")));
      const retry = el("button", "btn-retry", t("row.retry"));
      retry.type = "button";
      parts.push(retry);
      row.title = it.error || "";
      break;
    }
    case "cancelled":
      parts.push(el("span", "status-muted", t("row.skipped")));
      break;
  }
  status.replaceChildren(...parts);
}

function onEvent(job, ev) {
  if (ev.kind === "finished") {
    finishJob(job, ev);
    return;
  }
  const it = job.byId.get(ev.id);
  if (!it) return;
  switch (ev.kind) {
    case "started":
      it.status = "working";
      it.progress = 0;
      follow(it);
      break;
    case "progress":
      it.progress = Math.max(it.progress, ev.progress);
      break;
    case "done":
      Object.assign(it, {
        status: "done",
        progress: 1,
        outSize: ev.outSize,
        outName: ev.outName,
        outWidth: ev.width,
        outHeight: ev.height,
        note: ev.note,
      });
      break;
    case "failed":
      it.status = "failed";
      it.error = ev.error;
      break;
    case "cancelled":
      it.status = "cancelled";
      break;
  }
  renderRow(it);
  scheduleHero();
}

// Keep the rows being worked on in view, unless the user is scrolling.
let lastUserScroll = 0;
["wheel", "touchmove", "mousedown", "keydown"].forEach((t) =>
  list.addEventListener(t, () => (lastUserScroll = Date.now()), { passive: true }),
);
function follow(it) {
  if (Date.now() - lastUserScroll < 4000) return;
  it.el.row.scrollIntoView({ block: "nearest", behavior: "smooth" });
}

list.addEventListener("click", async (e) => {
  const btn = e.target.closest(".btn-retry");
  if (!btn || !state.job) return;
  const job = state.job;
  const it = job.byId.get(Number(btn.closest(".row").dataset.id));
  if (!it) return;
  it.status = "working";
  it.progress = 0;
  it.error = undefined;
  renderRow(it);
  scheduleHero();
  try {
    await api.invoke("retry_file", { id: it.id, options: job.opts, onEvent: job.channel });
  } catch (e) {
    it.status = "failed";
    it.error = errorText(e);
    renderRow(it);
    scheduleHero();
  }
});

function finishJob(job, ev) {
  job.running = false;
  job.stopped = job.stopping;
  job.elapsedMs = ev?.elapsedMs ?? performance.now() - job.startedAt;
  clearInterval(job.ticker);
  renderRunButtons();
  scheduleHero();
}

// Hero ----------------------------------------------------------------------

let heroQueued = false;
function scheduleHero() {
  if (heroQueued) return;
  heroQueued = true;
  requestAnimationFrame(() => {
    heroQueued = false;
    if (state.job) renderHero(state.job);
  });
}

function renderHero(job) {
  const total = job.items.length;
  const done = L.doneTotals(job.items);
  const busy = job.items.some((i) => i.status === "working");
  const live = job.running || busy;
  const elapsed = job.running ? performance.now() - job.startedAt : job.elapsedMs;
  const { fraction, etaSeconds } = L.batchProgress(job.items, elapsed);

  const phase = job.running ? (job.stopping ? "run.stopping" : "run.compressing") : job.stopped ? "run.stopped" : "run.done";
  setText($("hero-label"), `${t(phase)} · ${L.optionsLabel(job.opts, t)}`);

  let title;
  if (live) title = t("run.progress", { done: done.done + done.failed, n: total });
  else if (job.stopped || done.failed > 0) title = t("run.compressedOf", { done: done.done, total });
  else title = t("run.compressed", { n: done.done });
  setText($("hero-title"), title);

  // A stopped batch shows how much of the whole selection got processed.
  const shown = live ? fraction : job.stopped ? (done.done + done.failed) / total : 1;
  const pct = live ? Math.min(99, Math.floor(shown * 100)) : Math.floor(shown * 100);
  setText($("hero-pct"), L.formatPercent(pct, t));
  $("hero-bar").style.width = `${shown * 100}%`;

  let eta;
  if (live) eta = job.stopping ? t("run.finishing") : L.formatEta(etaSeconds, t) || t("run.estimating");
  else {
    eta = t(job.stopped ? "run.stoppedAfter" : "run.finishedIn", { time: L.formatDuration(elapsed, t) });
    if (done.failed > 0) eta = t("run.failed", { n: done.failed, rest: eta });
  }
  setText($("hero-eta"), eta);

  const bytes = $("hero-bytes");
  if (done.done > 0) {
    bytes.replaceChildren(
      ...withNodes(t(live ? "run.bytesSoFar" : "run.bytesTotal"), {
        before: el("b", null, L.formatBytes(done.orig, t)),
        after: el("b", null, L.formatBytes(done.out, t)),
      }),
    );
    const saved = el("b", null, L.formatPercent(L.savingsPct(done.orig, done.out), t));
    $("hero-saved").replaceChildren(...withNodes(t("run.smaller"), { pct: saved }));
  } else {
    bytes.textContent = live ? t("run.firstImages") : "";
    $("hero-saved").textContent = "";
  }
}

// Footer buttons ------------------------------------------------------------

function renderRunButtons() {
  const job = state.job;
  const stop = $("stop");
  if (job?.running) {
    stop.textContent = job.stopping ? t("run.stoppingButton") : t("run.stop");
    stop.disabled = job.stopping;
  } else {
    stop.textContent = t("run.newBatch");
    stop.disabled = false;
  }
}

$("stop").addEventListener("click", async () => {
  const job = state.job;
  if (!job) return;
  if (job.running) {
    job.stopping = true;
    renderRunButtons();
    scheduleHero();
    try {
      await api.invoke("stop_batch");
    } catch (e) {
      toast(errorText(e));
    }
    return;
  }
  newBatch();
});

function newBatch() {
  forget(state.images.map((i) => i.id));
  state.job = null;
  state.images = [];
  grid.replaceChildren();
  list.replaceChildren();
  showView("setup");
  renderSetup();
}

$("show-folder").addEventListener("click", () => api.invoke("open_output_dir").catch((e) => toast(errorText(e))));

// ---------------------------------------------------------- drag & drop
// The webview only shows the drop overlay; the dropped paths are handled by
// Rust (scanned there, never passed back through the UI).

const veil = $("drag-veil");
api.onDragDrop((p) => {
  const busy = state.job?.running;
  if (p.type === "enter" || p.type === "over") {
    if (!busy) veil.hidden = false;
  } else {
    veil.hidden = true;
  }
});
api.on("drop-ignored", () => toast(t("files.busy")));
api.on("scan-started", () => {
  if (state.job && !state.job.running) newBatch(); // dropping on a finished batch starts a new one
  state.scanning++;
  renderSetup();
});
api.on("scanned", (result) => {
  state.scanning = Math.max(0, state.scanning - 1);
  addScanned(result);
});

// -------------------------------------------------------------- updates

function renderUpdate() {
  const u = state.update;
  $("update").hidden = !u;
  if (!u) return;
  let text;
  if (u.phase === "downloading") text = u.pct == null ? t("update.downloading") : t("update.downloadingPct", { pct: L.formatPercent(u.pct, t) });
  else if (u.phase === "installing") text = t("update.installing");
  else if (u.phase === "failed") text = t("update.available");
  else text = t("update.version", { version: u.info.version });
  setText($("update-text"), text);
  $("update").title = u.info.notes || "";
  $("update-btn").disabled = u.phase === "downloading" || u.phase === "installing";
}

async function checkForUpdate(manual = false) {
  try {
    const info = await api.invoke("check_for_update");
    if (!info) {
      if (manual) toast(state.version ? t("update.latestVersion", { version: state.version }) : t("update.latest"));
      return;
    }
    if (!state.updating) state.update = { info, phase: "available" };
    renderUpdate();
  } catch (e) {
    // Offline or no release published yet — automatic checks retry later.
    if (manual) toast(errorText(e));
  }
}

$("update-btn").addEventListener("click", async () => {
  if (state.updating || !state.update) return;
  if (state.job?.running) {
    toast(t("update.finishBatch"));
    return;
  }
  state.updating = true;
  state.update = { ...state.update, phase: "downloading", pct: null };
  renderUpdate();
  const ch = api.channel((ev) => {
    if (ev.kind === "progress" && ev.total) {
      state.update.pct = Math.round((100 * ev.downloaded) / ev.total);
    } else if (ev.kind === "installing") {
      state.update.phase = "installing";
    }
    renderUpdate();
  });
  try {
    await api.invoke("install_update", { onEvent: ch });
  } catch (e) {
    toast(errorText(e));
    state.update = { ...state.update, phase: "failed" };
    state.updating = false;
    renderUpdate();
  }
});

// ------------------------------------------------------------- language

/** Switch the interface to another language, re-rendering everything shown. */
function setLanguage(code) {
  t = translator(code);
  document.documentElement.lang = t.lang;
  translatePage(document, t);
  renderOptions();
  renderSetup();
  const byId = new Map(state.images.map((i) => [i.id, i]));
  for (const tile of grid.children) {
    const img = byId.get(Number(tile.dataset.id));
    if (img) tile.title = tileTitle(img);
  }
  if (state.job) {
    for (const it of state.job.items) {
      it.el.rendered = null;
      renderRow(it);
    }
    scheduleHero();
  }
  renderRunButtons();
  renderUpdate();
  renderAppTitle();
  renderLanguageDialog();
}

/** Remember the language (Rust keeps it; this copy is for the first paint)
 * and translate the menu bar, dialogs and notifications too. */
async function saveLanguage(code) {
  cacheLanguage(code);
  try {
    await api.invoke("set_language", { language: code });
  } catch (e) {
    toast(errorText(e));
  }
}

function renderAppTitle() {
  if (state.version == null) return;
  $("app-title").title = t("app.tooltip", { version: state.version, n: state.workers });
}

// Settings and first-run dialog ------------------------------------------------

const langDialog = { mode: null, opener: null };
const langVeil = $("lang-veil");
const langGrid = $("lang-grid");

function buildLanguageOptions() {
  const frag = document.createDocumentFragment();
  for (const lang of LANGUAGES) {
    const option = el("label", "choice lang-option");
    const input = document.createElement("input");
    input.type = "radio";
    input.name = "language";
    input.value = lang.code;
    const name = el("strong", null, lang.name);
    name.lang = lang.code;
    const text = el("span", "choice-text");
    text.append(name, el("small"));
    option.append(input, el("span", "mark radio"), text);
    frag.append(option);
  }
  langGrid.replaceChildren(frag);
}

function renderLanguageDialog() {
  const welcome = langDialog.mode === "welcome";
  setText($("lang-title"), t(welcome ? "welcome.title" : "settings.title"));
  setText($("lang-lead"), welcome ? t("welcome.lead") : "");
  setText($("lang-done-label"), t(welcome ? "welcome.continue" : "settings.done"));
  $("lang-badge").hidden = !welcome;
  $("lang-lead").hidden = !welcome;
  $("lang-section").hidden = welcome;
  $("lang-close").hidden = welcome;
  $("lang-done-arrow").toggleAttribute("hidden", !welcome); // an SVG element: no .hidden property
  langGrid.setAttribute("aria-labelledby", welcome ? "lang-title" : "lang-heading");
  for (const option of langGrid.children) {
    const input = option.querySelector("input");
    const on = input.value === t.lang;
    input.checked = on;
    option.classList.toggle("on", on);
    // Each language in its own name, with the name in the current language below.
    const other = input.value === t.lang ? null : languageNameIn(input.value, t);
    const name = option.querySelector("strong").textContent;
    const sub = option.querySelector("small");
    setText(sub, other && other.toLocaleLowerCase() !== name.toLocaleLowerCase() ? other : "");
    sub.hidden = !sub.textContent;
  }
}

/** "welcome" (first launch: pick a language, then Continue) or "settings". */
function openLanguageDialog(mode) {
  if (langDialog.mode) return;
  langDialog.mode = mode;
  langDialog.opener = document.activeElement;
  renderLanguageDialog();
  langVeil.hidden = false;
  for (const id of ["setup", "run"]) $(id).inert = true;
  document.querySelector(".titlebar").inert = true;
  langGrid.querySelector("input:checked")?.focus();
}

function closeLanguageDialog() {
  if (!langDialog.mode) return;
  // On first launch, closing confirms the language shown (English unless
  // another one was picked), so the question isn't asked again.
  if (langDialog.mode === "welcome") saveLanguage(t.lang);
  langDialog.mode = null;
  langVeil.hidden = true;
  for (const id of ["setup", "run"]) $(id).inert = false;
  document.querySelector(".titlebar").inert = false;
  if (langDialog.opener?.isConnected) langDialog.opener.focus();
}

langGrid.addEventListener("change", (e) => {
  const code = normalizeLanguage(e.target.value);
  if (!code || code === t.lang) return;
  setLanguage(code);
  // Settings apply right away; on first launch the choice is saved on Continue.
  if (langDialog.mode === "settings") saveLanguage(code);
});
$("lang-done").addEventListener("click", closeLanguageDialog);
$("lang-close").addEventListener("click", closeLanguageDialog);
$("open-settings").addEventListener("click", () => openLanguageDialog("settings"));
langVeil.addEventListener("mousedown", (e) => {
  if (e.target === langVeil && langDialog.mode === "settings") closeLanguageDialog();
});
document.addEventListener("keydown", (e) => {
  if (!langDialog.mode) return;
  if (e.key === "Escape" || (e.key === "Enter" && e.target.name === "language")) {
    e.preventDefault();
    closeLanguageDialog();
  } else if (e.key === "Tab") {
    // Keep keyboard focus inside the dialog.
    const focusable = [...$("lang-dialog").querySelectorAll("button, input:checked")].filter((n) => !n.closest("[hidden]"));
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (!$("lang-dialog").contains(document.activeElement)) {
      e.preventDefault();
      first.focus();
    } else if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
});
buildLanguageOptions();

// ------------------------------------------------------------------ init

// Native menu items (File → Add Images… ⌘O, Check for Updates…, Settings… ⌘,).
api.on("menu", (id) => {
  if (id === "add_images") browse();
  else if (id === "check_updates") checkForUpdate(true);
  else if (id === "settings") openLanguageDialog("settings");
});
// Feels like a native app: no browser context menu outside text fields.
document.addEventListener("contextmenu", (e) => {
  if (!e.target.closest("input")) e.preventDefault();
});

$("max-width").value = String(state.prefs.maxWidth);
renderOptions();
renderSetup();
// Labels are fitted to their button; measure again with the real fonts.
document.fonts?.ready.then(renderCompressButton);

try {
  const info = await api.invoke("app_info");
  state.version = info.version;
  state.workers = info.workers;
  renderOutput(info.output);
  renderAppTitle();
  // Rust has the language the user chose; none yet means this is the first
  // launch, so ask (with English selected).
  const chosen = normalizeLanguage(info.language);
  if (chosen) {
    if (chosen !== t.lang) setLanguage(chosen);
    cacheLanguage(chosen);
  } else {
    openLanguageDialog("welcome");
  }
} catch (e) {
  toast(errorText(e));
}

setTimeout(() => checkForUpdate(), 2500);
setInterval(() => checkForUpdate(), 6 * 60 * 60 * 1000);

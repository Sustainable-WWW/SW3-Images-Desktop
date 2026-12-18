// Languages of the interface. Every visible string goes through a
// translator, t("key", { name: value }). The strings live in ui/locales/,
// one file per language, with English as the reference. The native menu,
// dialogs and messages from Rust are translated in src-tauri/src/i18n.rs,
// which lists the same languages (npm test checks both).

import en from "./locales/en.js";
import da from "./locales/da.js";
import de from "./locales/de.js";
import es from "./locales/es.js";
import fr from "./locales/fr.js";
import it from "./locales/it.js";
import nl from "./locales/nl.js";
import nb from "./locales/nb.js";
import ptBR from "./locales/pt-BR.js";
import sv from "./locales/sv.js";

/** Sorted by each language's own name, as language pickers usually are. */
export const LANGUAGES = [
  { code: "da", name: "Dansk", messages: da },
  { code: "de", name: "Deutsch", messages: de },
  { code: "en", name: "English", messages: en },
  { code: "es", name: "Español", messages: es },
  { code: "fr", name: "Français", messages: fr },
  { code: "it", name: "Italiano", messages: it },
  { code: "nl", name: "Nederlands", messages: nl },
  { code: "nb", name: "Norsk", messages: nb },
  { code: "pt-BR", name: "Português (Brasil)", messages: ptBR },
  { code: "sv", name: "Svenska", messages: sv },
];

export const DEFAULT_LANGUAGE = "en";

/** The interface's copy of the chosen language, so a page can be translated
 * before its first paint (platform.js reads it). Rust keeps the real one. */
export const STORAGE_KEY = "sw3.lang";

const byCode = new Map(LANGUAGES.map((l) => [l.code, l]));

/** A supported language code, or null. */
export function normalizeLanguage(code) {
  return typeof code === "string" && byCode.has(code) ? code : null;
}

export function cachedLanguage() {
  try {
    return normalizeLanguage(localStorage.getItem(STORAGE_KEY));
  } catch {
    return null;
  }
}

export function cacheLanguage(code) {
  try {
    localStorage.setItem(STORAGE_KEY, code);
  } catch {
    /* storage unavailable: the page is translated a moment later instead */
  }
}

/**
 * A translator for one language. Missing keys fall back to English, then to
 * the key itself. `{name}` placeholders are filled from `params`; for
 * messages with plural forms, `params.n` picks the form.
 */
export function translator(code) {
  const lang = byCode.get(normalizeLanguage(code) ?? DEFAULT_LANGUAGE);
  const plurals = new Intl.PluralRules(lang.code);
  const formats = new Map();
  const format = (options) => {
    const key = JSON.stringify(options);
    if (!formats.has(key)) formats.set(key, new Intl.NumberFormat(lang.code, options));
    return formats.get(key);
  };

  function t(key, params = {}) {
    let msg = lang.messages[key] ?? en[key] ?? key;
    if (typeof msg === "object") msg = msg[plurals.select(Number(params.n))] ?? msg.other;
    return msg.replace(/\{(\w+)\}/g, (m, name) => (name in params ? String(params[name]) : m));
  }
  t.lang = lang.code;
  /** 3.4 → "3.4" or "3,4" */
  t.decimal = (x, digits = 1) =>
    format({ minimumFractionDigits: digits, maximumFractionDigits: digits, useGrouping: false }).format(x);
  /** 88 → "88%", "88 %" or "88 %", as the language writes it. */
  t.percent = (whole) => format({ style: "percent", maximumFractionDigits: 0 }).format(whole / 100);
  return t;
}

/** "Deutsch" → "German", in the translator's language (null if unknown or unsupported). */
export function languageNameIn(code, t) {
  try {
    const name = new Intl.DisplayNames([t.lang], { type: "language" }).of(code);
    return name && name !== code ? name.charAt(0).toLocaleUpperCase(t.lang) + name.slice(1) : null;
  } catch {
    return null; // Intl.DisplayNames needs Safari 14.1+
  }
}

/**
 * Translate the static text of a page or template:
 *   data-i18n="key"        text content
 *   data-i18n-aria="key"   aria-label
 *   data-i18n-title="key"  title (tooltip)
 * A translation can place child elements marked data-slot="name" with
 * {name}, e.g. "or {browse}" around a <button data-slot="browse">; the
 * elements themselves (and their listeners) are kept.
 */
export function translatePage(root, t) {
  for (const el of root.querySelectorAll("[data-i18n]")) fill(el, t(el.dataset.i18n));
  for (const el of root.querySelectorAll("[data-i18n-aria]")) el.setAttribute("aria-label", t(el.dataset.i18nAria));
  for (const el of root.querySelectorAll("[data-i18n-title]")) el.title = t(el.dataset.i18nTitle);
  for (const tpl of root.querySelectorAll("template")) translatePage(tpl.content, t);
}

function fill(el, text) {
  const slots = new Map([...el.children].filter((c) => c.dataset.slot).map((c) => [c.dataset.slot, c]));
  if (slots.size === 0) {
    if (el.textContent !== text) el.textContent = text;
    return;
  }
  el.replaceChildren(...withNodes(text, slots));
}

/** Split "a {x} b" into text nodes and the nodes given for each {name}. */
export function withNodes(text, nodes) {
  const get = (name) => (nodes instanceof Map ? nodes.get(name) : nodes[name]);
  return text
    .split(/\{(\w+)\}/)
    .map((part, i) => {
      if (i % 2 === 0) return part ? document.createTextNode(part) : null;
      const node = get(part);
      return node instanceof Node ? node : document.createTextNode(node ?? `{${part}}`);
    })
    .filter(Boolean);
}

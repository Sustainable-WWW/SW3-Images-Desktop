// Translations: every language has exactly the strings English has, with the
// same {placeholders} and plural forms, and the interface and Rust offer the
// same languages.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DEFAULT_LANGUAGE, LANGUAGES, normalizeLanguage, translator } from "../../ui/i18n.js";
import en from "../../ui/locales/en.js";

const placeholders = (s) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();
const forms = (msg) => (typeof msg === "string" ? { other: msg } : msg);

test("English is the default and every language is complete", () => {
  assert.equal(DEFAULT_LANGUAGE, "en");
  for (const { code, messages } of LANGUAGES) {
    assert.deepEqual(Object.keys(messages).sort(), Object.keys(en).sort(), `${code}: keys differ from en.js`);
    for (const [key, msg] of Object.entries(messages)) {
      const ref = en[key];
      assert.equal(typeof msg, typeof ref, `${code} ${key}: plural forms differ from English`);
      const want = placeholders(forms(ref).other);
      for (const [form, text] of Object.entries(forms(msg))) {
        assert.ok(["one", "other"].includes(form), `${code} ${key}: unknown plural form ${form}`);
        assert.ok(text.trim().length > 0, `${code} ${key}.${form} is empty`);
        assert.deepEqual(placeholders(text), want, `${code} ${key}.${form}: placeholders`);
      }
    }
  }
});

test("no text is left untranslated by accident", () => {
  // Strings that are naturally the same as in English in some languages:
  // units, SI time formats, "Format", "Version", "Stop" (da), "Privacy" (it, nl)
  // and French "{n} image(s)".
  const mayMatch = /^(unit\.\w+|time\.\w+|options\.format|about\.version|about\.privacyTitle|run\.stop|files\.count)$/;
  for (const { code, messages } of LANGUAGES) {
    if (code === "en") continue;
    const copied = Object.keys(en).filter((k) => !mayMatch.test(k) && JSON.stringify(messages[k]) === JSON.stringify(en[k]));
    assert.deepEqual(copied, [], `${code} has English strings`);
  }
});

test("plural forms follow each language's rules", () => {
  assert.equal(translator("en")("files.count", { n: 0 }), "0 images");
  assert.equal(translator("en")("files.count", { n: 1 }), "1 image");
  assert.equal(translator("fr")("files.count", { n: 0 }), "0 image", "French counts 0 as singular");
  assert.equal(translator("fr")("run.compressed", { n: 2 }), "2 images compressées");
  assert.equal(translator("de")("run.progress", { done: 3, n: 128 }), "3 von 128 Bildern");
  assert.equal(translator("da")("compress.start", { n: 1 }), "Komprimér 1 billede");
  assert.equal(translator("pt-BR")("run.failed", { n: 2, rest: "x" }), "2 falharam · x");
});

test("unknown languages fall back to English", () => {
  for (const bad of [null, undefined, "", "xx", "EN", "pt", "../en", 42]) {
    assert.equal(normalizeLanguage(bad), null, String(bad));
    assert.equal(translator(bad).lang, "en");
  }
  assert.equal(translator("sv")("no.such.key"), "no.such.key");
});

test("the interface and Rust offer the same languages", () => {
  const rust = readFileSync(new URL("../../src-tauri/src/i18n.rs", import.meta.url), "utf8");
  const codes = [...rust.matchAll(/Lang::\w+ => "([\w-]+)",/g)].map((m) => m[1]).sort();
  assert.deepEqual(codes, LANGUAGES.map((l) => l.code).sort());
});

test("the language list shows each language in its own name, sorted", () => {
  const names = LANGUAGES.map((l) => l.name);
  assert.deepEqual(names, [...names].sort((a, b) => a.localeCompare(b)));
  assert.equal(new Set(LANGUAGES.map((l) => l.code)).size, LANGUAGES.length);
});

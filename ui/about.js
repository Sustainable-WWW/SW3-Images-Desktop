// About window: shows the version and opens the allowlisted web pages. Its
// text follows the app's language, including when it changes while open.
import { cachedLanguage, normalizeLanguage, translatePage, translator } from "./i18n.js";

const invoke = window.__TAURI__?.core.invoke;
let t = translator(cachedLanguage());
let version = null;

function render() {
  document.documentElement.lang = t.lang;
  document.title = t("about.title");
  translatePage(document, t);
  document.getElementById("version").textContent = t("about.version", { version: version ?? "–" });
}

document.getElementById("year").textContent = String(new Date().getFullYear());
render();
document.documentElement.classList.remove("i18n-pending");

document.querySelectorAll("[data-link]").forEach((btn) =>
  btn.addEventListener("click", () => invoke?.("open_link", { name: btn.dataset.link })),
);

document.getElementById("licenses").addEventListener("click", () => invoke?.("open_licenses"));

document.addEventListener("contextmenu", (e) => {
  if (!e.target.closest("section p")) e.preventDefault();
});

window.__TAURI__?.event.listen("language-changed", (e) => {
  const code = normalizeLanguage(e.payload);
  if (code) {
    t = translator(code);
    render();
  }
});

if (invoke) {
  try {
    const info = await invoke("app_info");
    version = info.version;
    const lang = normalizeLanguage(info.language);
    if (lang) t = translator(lang);
    render();
  } catch {
    /* version stays as a dash */
  }
}

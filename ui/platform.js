// Loaded as a classic script in <head>, so it runs before the first paint:
// - the space for the macOS window buttons is right in the very first frame;
// - a page in another language than English stays hidden until app.js (or
//   about.js) has translated it, so English text never flashes. styles.css
//   shows it after 1 s regardless, in case a script fails.
if (navigator.userAgent.includes("Mac")) document.documentElement.classList.add("mac");
try {
  const lang = localStorage.getItem("sw3.lang");
  if (lang && lang !== "en" && /^[a-z]{2}(-[A-Z]{2})?$/.test(lang)) {
    document.documentElement.lang = lang;
    document.documentElement.classList.add("i18n-pending");
  }
} catch {
  /* storage unavailable: English until the script knows better */
}

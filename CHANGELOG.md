# Changelog

All notable changes to SW3 Images. The release workflow publishes each
version's section below as its GitHub release notes, which the in-app update
prompt also shows.

## [Unreleased]

SW3 Images in your language.

- **Ten languages.** English, Dansk, Deutsch, Español, Français, Italiano,
  Nederlands, Norsk, Português (Brasil) and Svenska. The first time you
  open the app, it asks which one you want (English is selected); after
  that it remembers your choice. If you're updating from an earlier
  version, it asks once too.
- **Settings.** A new gear button in the top-right corner (and
  **Settings…** in the menu, ⌘, on a Mac or Ctrl+, on Windows) lets you
  change the language at any time. The change applies right away,
  including to the menus, the About window, file dialogs and the
  notification when a batch is done.
- Sizes, percentages and times are written the way each language writes
  them, for example "3,4 MB", "88 %" or "3,4 Mo" in French.
- When an image can't be compressed, the reason (file moved, not an image,
  too large…) is shown in your language too.
- **Fix:** with 1,000 images or more, the compress button no longer wraps
  onto two lines.
- **Security update.** Several libraries the app is built on were updated
  to fix newly reported security issues.

### For developers

- Interface strings live in `ui/locales/` (one file per language, English
  as the reference) and are applied by `ui/i18n.js`; the native side's
  strings are in `src-tauri/src/i18n.rs`. Tests check that every language
  has every string, with the same placeholders and plural forms.
- The language is stored in `settings.json` next to the output folder; the
  interface keeps a copy in `localStorage` so it is translated before the
  first paint. New command: `set_language` (only known language codes are
  accepted); `app_info` now also returns `language`.
- Problems with input files (missing, not an image, too large…) are now a
  typed `sw3_images::problem::Problem`, so their messages can be translated.
- The Window and Help menus are registered with macOS explicitly, so they
  keep their special behavior whatever they're called.
- The About window is 40 px wider, so the longer translations fit.
- Dependencies: `url` 2.5.9 (RUSTSEC-2026-0592), `cookie` 0.18.4
  (RUSTSEC-2026-0594) and `serde_json` 1.0.157 (RUSTSEC-2026-0649, -0650,
  -0659); `serde` 1.0.230 and `pin-project-lite` 0.2.19 replace yanked
  versions. License notices regenerated.

## [0.1.5] — 2026-11-21

Dark mode, better contrast and a smoother start.

- **Dark mode.** SW3 Images now follows your Mac's or PC's light or dark
  appearance, and switches as soon as you change it. The About and license
  windows follow it too.
- **Easier to see and use.** Text, buttons, checkboxes, the focus outline
  and the drop zone now meet the WCAG 2.2 AA contrast requirements in both
  light and dark mode; several outlines were too faint before. Small buttons
  are a little larger, and screen readers now announce the image list,
  "Reading images…" and progress updates.
- **Smoother start.** The window no longer shifts as it appears, and its
  text shows up a little sooner.

### For developers

- All colours are tokens in `ui/styles.css`: a light set plus a
  `prefers-color-scheme: dark` override, each pair checked against WCAG 2.2
  AA.
- The first-screen fonts are preloaded, `lib.js` is modulepreloaded, and
  `ui/platform.js` sets the macOS title-bar class before the first paint.
- Removed unused CSS, an unused element id and the dev mock's `scan_paths`
  command.

## [0.1.4] — 2026-11-09

The version for Intel Macs, which 0.1.3 was missing.

- **New: a version for Intel Macs.** Download the `_x64.dmg` for a Mac with
  an Intel processor (macOS 11 Big Sur or later). 0.1.3 was meant to include
  it, but its build failed.

### For developers

- The Intel Mac build uses Homebrew's native NASM on the self-hosted Apple
  Silicon Mac. The setup-nasm action only ships Intel macOS binaries, which
  can't run there without Rosetta.

## [0.1.3] — 2026-11-09

SW3 Images now has a version for Intel Macs, and update checks use an updated
security library.

- **New: a version for Intel Macs.** Download the `_x64.dmg` for a Mac with
  an Intel processor (macOS 11 Big Sur or later). Macs with Apple Silicon
  keep their own version, built just for them.
- **Security update.** The secure connection used to check for updates now
  uses the latest version of its TLS library (rustls), which fixes several
  recently reported security issues.

### For developers

- Both macOS builds and the macOS tests now run on a self-hosted Mac runner;
  Windows still builds on GitHub's runners. The Intel version is
  cross-compiled there, without Rosetta.
- The dependency check and the license notices now cover the Intel Mac build
  too. Four advisories in the `zip` crate are documented as not affecting
  the app: only the Windows updater uses it, for signature-checked `.zip`
  updates, which this app doesn't ship.

## [0.1.2] — 2026-11-09

Fixes drag and drop, which stopped working in 0.1.1.

- **Dropping images and folders onto the window works again.** In 0.1.1
  they were ignored, and images could only be added with "browse files".

### For developers

- A new test checks that dropped files reach the app's drop handler, so drag
  and drop can't silently break again.

## [0.1.1] — 2026-09-25

A big quality update. Every image is now checked for visible changes in both
detail **and color** before it's saved, color profiles are preserved, and the
app is now fully open source under the MIT license.

### Better compression, verified quality and color

- **New quality engine.** Every compressed candidate is measured against
  your original with SSIMULACRA 2, a modern perceptual metric that also
  catches color artifacts. A file is only saved if it can't be told apart
  from the original side by side at normal viewing size (large photos are
  judged at up to 1920 px, the width of a Full HD screen; smaller images at
  full size).
- **New color check.** A second test (CIEDE2000 color difference) catches
  color casts and shifted colors, such as a brand color that drifts. Artifact
  metrics barely notice those.
- **Color profiles are kept.** Photos in Display P3 (iPhone, Mac), Adobe RGB
  and other wide-gamut color spaces keep their profile in JPEG, PNG and WebP
  output. Previously the profile was removed, which made these photos look
  duller in browsers.
- **Sharper colored details in JPEG.** For each image the engine now chooses
  between standard chroma subsampling (4:2:0) and full-resolution color
  (4:4:4), which keeps red text, logos and saturated edges crisp.
- **More accurate WebP.** WebP uses libwebp's precise ("sharp") color
  conversion, a near-lossless mode for text and graphics, and an extra
  maximum-effort pass that makes files about 9% smaller at the same quality.
- **Smaller PNGs.** A new palette quantizer is tried at three dithering
  levels, and 16-bit PNGs are reduced to 8 bits when the difference is
  invisible.
- **Better resizing.** Resizing now happens in linear light with
  premultiplied alpha: no more dark fringes around transparent edges, and no
  color shifts in fine patterns.
- **Faster.** The quality search typically needs 3–5 test encodes per image
  instead of 8.

Large photos still typically shrink 85–90% in our tests. A few images now
come out slightly larger than with 0.1.0. Those are the ones where 0.1.0
made visible changes, usually to colors.

### Reliability

- **Memory budget.** Large images now wait for free memory instead of five
  big photos at once exhausting RAM.
- **Nothing gets damaged.** Animated PNG and WebP files and CMYK JPEGs are
  kept exactly as they are. Previously an animation could be flattened to its
  first frame. They're skipped, with a clear message, when resizing or WebP
  conversion is selected.
- Images over 90 megapixels are rejected from the file header, before any
  memory is used to decode them.
- Very small images (down to 1×1 px) now compress correctly.
- EXIF orientation (rotated phone photos) is now applied to PNG and WebP
  files too.
- Fixed: color profiles written into JPEG files were ignored by browsers.
- Files that get bigger when converted to WebP now show "+x%" instead of
  "Already optimal".

### Privacy and security

- Your images never leave your computer, and the app collects no usage
  data. The only network request is the update check, which reads the
  release list from GitHub.
- Hardened internals: the interface can only refer to images you added
  (dropped files are handled natively), and its content security policy is
  stricter.
- An update can no longer be installed while a batch is running.
- Clearer update messages: "You're on the latest version" instead of
  "Could not fetch a valid release json", and a plain message when you're
  offline.

### Open source and licensing

- SW3 Images is now fully licensed under the **MIT License** (see LICENSE).
  Two components under copyleft licenses (DSSIM, AGPL-3.0; libimagequant,
  GPL-3.0) were replaced with permissive alternatives (SSIMULACRA 2,
  BSD-2-Clause; quantizr, MIT).
- Full third-party license notices are included in the repository and in
  the app: **Help → Open-Source Licenses**, or the link in the About window.
- The About window now includes a privacy statement and an "as is"
  disclaimer.

### For developers

- The release workflow checks for the updater signing key before building,
  and takes its release notes from this changelog.
- CI now also runs cargo-deny (known vulnerabilities and a license
  allowlist), checks that the license notices are up to date, and uses the
  current GitHub Actions versions.
- 89 automated tests covering quality, color, file safety, security
  configuration and the UI.
- Test and design-preview files are no longer bundled into the app.

## [0.1.0] — 2026-09-25

First desktop release of SW3 Images for macOS (Apple Silicon) and Windows.

- Compress JPG, PNG and WebP images without visible quality loss.
- No file limit: drop images or whole folders.
- Up to 5 images compressed at the same time.
- Resize to a maximum width and convert to WebP.
- Results saved automatically to `Pictures/SW3 Compressed`.
- Native notification when a batch finishes.
- Automatic updates from GitHub Releases.

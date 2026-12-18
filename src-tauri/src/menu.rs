//! Native menu bar + the About window.
//!
//! macOS: the menu lives in the system menu bar (app menu → About SW3 Images,
//! Settings…). Windows: it is attached to the main window only, with
//! Settings… under File and About under Help. Every label comes from
//! `i18n`, and the menu is rebuilt when the language changes.

use crate::i18n::{self, Texts};
use tauri::menu::{Menu, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

#[cfg(target_os = "macos")]
const WINDOW_MENU: &str = "window_menu";
#[cfg(target_os = "macos")]
const HELP_MENU: &str = "help_menu";

/// External pages the app may open. The webview can only pick one of these
/// by name — it can never make the app open an arbitrary URL.
pub fn link_url(name: &str) -> Option<&'static str> {
    match name {
        "sustainablewww" => Some("https://sustainablewww.se"),
        "michael" => Some("https://michaelandersen.net"),
        "github" => Some("https://github.com/Sustainable-WWW/SW3-Images-Desktop"),
        "releases" => Some("https://github.com/Sustainable-WWW/SW3-Images-Desktop/releases"),
        _ => None,
    }
}

pub fn build<R: Runtime>(app: &AppHandle<R>, t: &Texts) -> tauri::Result<Menu<R>> {
    let about = MenuItemBuilder::with_id("about", t.about).build(app)?;
    let check = MenuItemBuilder::with_id("check_updates", t.check_updates).build(app)?;
    let settings = MenuItemBuilder::with_id("settings", t.settings).accelerator("CmdOrCtrl+,").build(app)?;
    let add = MenuItemBuilder::with_id("add_images", t.add_images).accelerator("CmdOrCtrl+O").build(app)?;
    let folder = MenuItemBuilder::with_id("open_folder", t.open_folder).accelerator("CmdOrCtrl+Shift+O").build(app)?;
    let website = MenuItemBuilder::with_id("link:sustainablewww", t.website).build(app)?;
    let source = MenuItemBuilder::with_id("link:github", t.on_github).build(app)?;
    let licenses = MenuItemBuilder::with_id("licenses", t.licenses).build(app)?;

    let file = SubmenuBuilder::new(app, t.menu_file).item(&add).item(&folder).separator();
    let edit = SubmenuBuilder::new(app, t.menu_edit)
        .undo_with_text(t.undo)
        .redo_with_text(t.redo)
        .separator()
        .cut_with_text(t.cut)
        .copy_with_text(t.copy)
        .paste_with_text(t.paste)
        .select_all_with_text(t.select_all)
        .build()?;

    #[cfg(target_os = "macos")]
    {
        let app_menu = SubmenuBuilder::new(app, "SW3 Images")
            .item(&about)
            .item(&check)
            .separator()
            .item(&settings)
            .separator()
            .services_with_text(t.services)
            .separator()
            .hide_with_text(t.hide)
            .hide_others_with_text(t.hide_others)
            .show_all_with_text(t.show_all)
            .separator()
            .quit_with_text(t.quit)
            .build()?;
        let file = file.close_window_with_text(t.close_window).build()?;
        let window = SubmenuBuilder::with_id(app, WINDOW_MENU, t.menu_window)
            .minimize_with_text(t.minimize)
            .maximize_with_text(t.zoom)
            .fullscreen_with_text(t.fullscreen)
            .separator()
            .close_window_with_text(t.close_window)
            .build()?;
        let help = SubmenuBuilder::with_id(app, HELP_MENU, t.menu_help).item(&website).item(&source).item(&licenses).build()?;
        Menu::with_items(app, &[&app_menu, &file, &edit, &window, &help])
    }
    #[cfg(not(target_os = "macos"))]
    {
        let file = file
            .item(&settings)
            .separator()
            .close_window_with_text(t.close_window)
            .separator()
            .quit_with_text(t.quit)
            .build()?;
        let help = SubmenuBuilder::new(app, t.menu_help)
            .item(&website)
            .item(&source)
            .item(&licenses)
            .separator()
            .item(&check)
            .separator()
            .item(&about)
            .build()?;
        Menu::with_items(app, &[&file, &edit, &help])
    }
}

/// Put the menu in place in the current language: system-wide on macOS,
/// main window only elsewhere (so the About window doesn't grow a menu bar
/// on Windows).
fn set(app: &AppHandle) -> tauri::Result<()> {
    let menu = build(app, i18n::texts())?;
    #[cfg(target_os = "macos")]
    {
        app.set_menu(menu.clone())?;
        // Register these with AppKit explicitly: it would otherwise only
        // recognize them by their English titles (for the window list and
        // the Help search field).
        if let Some(tauri::menu::MenuItemKind::Submenu(m)) = menu.get(WINDOW_MENU) {
            m.set_as_windows_menu_for_nsapp()?;
        }
        if let Some(tauri::menu::MenuItemKind::Submenu(m)) = menu.get(HELP_MENU) {
            m.set_as_help_menu_for_nsapp()?;
        }
    }
    #[cfg(not(target_os = "macos"))]
    if let Some(main) = app.get_webview_window("main") {
        main.set_menu(menu)?;
    }
    Ok(())
}

/// After a language change: rebuild the menu, retitle the open windows and
/// tell the About window to translate itself.
pub fn apply_language(app: &AppHandle) -> tauri::Result<()> {
    set(app)?;
    let t = i18n::texts();
    if let Some(w) = app.get_webview_window("about") {
        w.set_title(t.about)?;
        let _ = app.emit_to("about", "language-changed", i18n::current().code());
    }
    if let Some(w) = app.get_webview_window("licenses") {
        w.set_title(t.licenses)?;
    }
    Ok(())
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    set(app)?;
    app.on_menu_event(|app, event| {
        let id = event.id().as_ref();
        match id {
            "about" => {
                let _ = open_about(app);
            }
            "licenses" => {
                let _ = open_licenses(app);
            }
            "check_updates" | "add_images" => {
                let _ = app.emit_to("main", "menu", id);
            }
            "settings" => {
                // Settings live in the main window, even when ⌘, is pressed
                // in the About window.
                if let Some(main) = app.get_webview_window("main") {
                    let _ = main.unminimize();
                    let _ = main.show();
                    let _ = main.set_focus();
                }
                let _ = app.emit_to("main", "menu", id);
            }
            "open_folder" => {
                if let Ok(dir) = crate::settings::output_dir(app) {
                    let _ = app.opener().open_path(dir.to_string_lossy(), None::<&str>);
                }
            }
            _ => {
                if let Some(url) = id.strip_prefix("link:").and_then(link_url) {
                    let _ = app.opener().open_url(url, None::<&str>);
                }
            }
        }
    });
    Ok(())
}

/// The bundled third-party license notices (static page; this window has no
/// IPC permissions at all — it isn't listed in any capability).
pub fn open_licenses<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("licenses") {
        w.show()?;
        return w.set_focus();
    }
    WebviewWindowBuilder::new(app, "licenses", WebviewUrl::App("licenses.html".into()))
        .title(i18n::texts().licenses)
        .inner_size(720.0, 760.0)
        .min_inner_size(480.0, 400.0)
        .center()
        .build()?;
    Ok(())
}

pub fn open_about(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("about") {
        w.show()?;
        return w.set_focus();
    }
    let builder = WebviewWindowBuilder::new(app, "about", WebviewUrl::App("about.html".into()))
        .title(i18n::texts().about)
        // Wide enough for the longer translations of the text to fit too.
        .inner_size(500.0, 790.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .center();
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    builder.build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::link_url;

    #[test]
    fn only_allowlisted_links_open() {
        assert_eq!(link_url("sustainablewww"), Some("https://sustainablewww.se"));
        assert!(link_url("github").unwrap().starts_with("https://github.com/Sustainable-WWW/"));
        for bad in ["", "https://evil.example", "file:///etc/passwd", "javascript:alert(1)", "GITHUB"] {
            assert_eq!(link_url(bad), None, "{bad}");
        }
        for name in ["sustainablewww", "michael", "github", "releases"] {
            assert!(link_url(name).unwrap().starts_with("https://"));
        }
    }
}

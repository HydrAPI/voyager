//! Voyager's look: Windows Explorer's. Flat toolbar buttons with a light
//! hover, the address as a bordered field with chevrons between the
//! folders, a navigation pane with rounded, light-blue selected rows and
//! Windows-like tabs and selections. Only shapes and tints: colors come
//! from the GTK theme, so dark themes stay dark.

use gtk::prelude::*;

const CSS: &str = r#"
/* ---- bars */
.voyager-locbar, .voyager-commandbar { background-image: none; background-color: @theme_bg_color; border: none; box-shadow: none; }
.voyager-commandbar { border-bottom: 1px solid @borders; }
.voyager-locbar { padding-top: 2px; padding-bottom: 2px; }

.voyager-locbar button, .voyager-commandbar button, .voyager-commandbar menubutton > button {
    background-image: none; background-color: transparent; border: 1px solid transparent;
    box-shadow: none; border-radius: 4px; padding: 3px 8px; min-height: 22px; min-width: 0;
}
.voyager-locbar button:hover, .voyager-commandbar button:hover, .voyager-commandbar menubutton > button:hover {
    background-color: alpha(@theme_fg_color, 0.08);
}
.voyager-locbar button:active, .voyager-locbar button:checked, .voyager-commandbar button:active, .voyager-commandbar button:checked {
    background-color: alpha(@theme_selected_bg_color, 0.22);
}
.voyager-locbar button:disabled, .voyager-commandbar button:disabled { opacity: 0.4; }
.voyager-commandbar separator { min-width: 1px; margin: 4px 2px; background-color: @borders; }

/* ---- address bar */
scrolledwindow.voyager-address {
    background-color: @theme_base_color; border: 1px solid @borders; border-radius: 4px;
    padding: 0 2px; min-height: 30px;
}
scrolledwindow.voyager-address:hover { border-color: alpha(@theme_fg_color, 0.45); }
scrolledwindow.voyager-address button { padding: 1px 6px; min-height: 20px; margin: 2px 0; }
scrolledwindow.voyager-address button:checked { background-color: transparent; }
scrolledwindow.voyager-address button:checked:hover { background-color: alpha(@theme_fg_color, 0.08); }
.voyager-address .voyager-chevron { margin: 0 -2px; }
.voyager-locbar entry, entry.voyager-search {
    background-image: none; background-color: @theme_base_color; border: 1px solid @borders;
    border-radius: 4px; box-shadow: none; min-height: 30px; padding-top: 0; padding-bottom: 0;
}
.voyager-locbar entry:hover, entry.voyager-search:hover { border-color: alpha(@theme_fg_color, 0.45); }
.voyager-locbar entry:focus, entry.voyager-search:focus {
    border-color: @borders; box-shadow: inset 0 -2px 0 0 @theme_selected_bg_color;
}

/* ---- navigation pane */
list.voyager-sidebar { background-color: @theme_bg_color; }
list.voyager-sidebar row, list.voyager-sidebar row.sidebar-row {
    background-color: transparent; background-image: none; border: none; box-shadow: none; outline: none;
}
list.voyager-sidebar row.sidebar-row {
    border-radius: 4px; margin: 1px 6px; padding: 2px 4px; min-height: 26px;
}
list.voyager-sidebar row.sidebar-row:hover { background-color: alpha(@theme_fg_color, 0.07); }
list.voyager-sidebar row.sidebar-row:selected, list.voyager-sidebar row.sidebar-row:selected:focus {
    background-color: alpha(@theme_selected_bg_color, 0.2); color: @theme_fg_color;
    /* Explorer's short accent bar at the left edge, centred. */
    background-image: linear-gradient(to bottom, @theme_selected_bg_color, @theme_selected_bg_color);
    background-size: 3px 16px; background-position: left center; background-repeat: no-repeat;
}
list.voyager-sidebar row.sidebar-row:selected:hover { background-color: alpha(@theme_selected_bg_color, 0.26); }
list.voyager-sidebar row.sidebar-row:selected label, list.voyager-sidebar row.sidebar-row:selected image { color: @theme_fg_color; }
list.voyager-sidebar row { padding: 0; }
list.voyager-sidebar row:not(.sidebar-row) { margin: 0 6px; }
list.voyager-sidebar label.sidebar-heading { font-weight: normal; }

/* ---- file views */
iconview.view:selected, iconview.view:selected:focus, iconview.view.cell:selected, iconview.view.cell:selected:focus {
    background-image: none; background-color: alpha(@theme_selected_bg_color, 0.2); color: @theme_fg_color;
    border: 1px solid alpha(@theme_selected_bg_color, 0.45); border-radius: 4px;
}
treeview.view:selected, treeview.view:selected:focus {
    background-image: none; background-color: alpha(@theme_selected_bg_color, 0.2); color: @theme_fg_color;
}
treeview.view:hover, iconview.view:hover, iconview.view.cell:hover { background-color: alpha(@theme_selected_bg_color, 0.08); border-radius: 4px; }
treeview.view:selected:hover, iconview.view:selected:hover, iconview.view.cell:selected:hover { background-color: alpha(@theme_selected_bg_color, 0.28); }
treeview.view header button {
    background-image: none; background-color: @theme_base_color; border: none; box-shadow: none;
    border-right: 1px solid transparent; border-radius: 0; padding: 4px 8px; color: alpha(@theme_fg_color, 0.7);
}
treeview.view header button label { color: alpha(@theme_fg_color, 0.7); }
treeview.view header button:hover { background-color: alpha(@theme_fg_color, 0.06); border-right-color: @borders; }

/* ---- This PC */
scrolledwindow.thispc { background-color: @theme_base_color; }
label.thispc-heading { font-size: 1.05em; font-weight: 600; }
expander.thispc-section title { padding: 2px 0; }
flowbox.thispc flowboxchild { border-radius: 4px; padding: 6px 8px; border: 1px solid transparent; }
flowbox.thispc flowboxchild:hover { background-color: alpha(@theme_selected_bg_color, 0.12); border-color: alpha(@theme_selected_bg_color, 0.25); }
flowbox.thispc flowboxchild:selected, flowbox.thispc flowboxchild:selected:focus {
    background-color: alpha(@theme_selected_bg_color, 0.24); border-color: alpha(@theme_selected_bg_color, 0.6); color: @theme_fg_color;
}
progressbar.thispc-bar trough { min-height: 14px; border-radius: 0; background-color: alpha(@theme_fg_color, 0.1); border: 1px solid alpha(@theme_fg_color, 0.3); }
progressbar.thispc-bar progress { min-height: 12px; border-radius: 0; border: none; background-image: none; background-color: #26a0da; }
progressbar.thispc-bar.critical progress { background-color: #da2a1f; }

/* ---- preferences search */
.voyager-search-hit { background-color: alpha(#ffc800, 0.35); border-radius: 3px; }

/* ---- tabs */
/* A slightly darker strip; the selected tab has the toolbar's color and
   rounded top corners, so it merges with the bar under it. */
notebook > header { background-color: mix(@theme_bg_color, @theme_fg_color, 0.06); border-width: 0 0 1px 0; }
notebook > header tabs tab {
    border-radius: 6px 6px 0 0; padding: 4px 10px; background-image: none; background-color: transparent;
    border: 1px solid transparent; border-bottom-width: 0; box-shadow: none; min-height: 24px; margin-top: 4px;
}
notebook > header tabs tab:hover { background-color: alpha(@theme_fg_color, 0.07); }
notebook > header tabs tab:checked {
    background-color: @theme_bg_color; border-color: @borders; border-radius: 8px 8px 0 0; box-shadow: none;
}

/* ---- tabs in the title bar (Explorer's) */
headerbar.voyager-titlebar-tabs {
    background-image: none; background-color: mix(@theme_bg_color, @theme_fg_color, 0.08);
    border: none; box-shadow: none; padding: 6px 6px 0 6px; min-height: 0;
}
headerbar.voyager-titlebar-tabs > box > button.titlebutton { margin-bottom: 6px; }
.voyager-titlebar-tabs scrolledwindow, .voyager-titlebar-tabs scrolledwindow > viewport { background-color: transparent; border: none; }
.voyager-title-tab {
    background-color: transparent; border-radius: 8px 8px 0 0; padding: 4px 6px 6px 10px; margin-right: 2px;
    min-height: 26px;
}
.voyager-title-tab:hover { background-color: alpha(@theme_fg_color, 0.07); }
.voyager-title-tab.voyager-selected { background-color: @theme_bg_color; }
.voyager-title-tab button { padding: 2px; min-height: 16px; min-width: 16px; border-radius: 4px; }
.voyager-title-new-tab { margin-left: 2px; margin-bottom: 4px; border-radius: 4px; }

/* ---- status bar */
statusbar, .voyager-statusbar { border-top: 1px solid @borders; background-color: @theme_bg_color; padding: 0 6px; }
.voyager-statusbar label { font-size: 0.9em; color: alpha(@theme_fg_color, 0.75); }
.voyager-statusbar button { padding: 0 4px; min-height: 20px; min-width: 20px; }

/* ---- menus */
menubar { background-color: @theme_bg_color; }
menubar > menuitem { padding: 3px 8px; }
menuitem:hover { background-color: alpha(@theme_selected_bg_color, 0.24); color: @theme_fg_color; }

/* ---- address field: location icon, chevrons, recent locations */
.voyager-address-icon { margin: 0 4px 0 6px; }
scrolledwindow.voyager-address button.voyager-chevron { padding: 0 1px; min-width: 14px; margin: 2px -1px; }
scrolledwindow.voyager-address button.voyager-chevron image { -gtk-icon-transform: scale(0.75); opacity: 0.6; }
scrolledwindow.voyager-address button.voyager-address-recent { padding: 0 4px; min-width: 16px; }
"#;

/// Puts the look on every window (once, at startup).
pub fn apply() {
    let provider = gtk::CssProvider::new();
    if provider.load_from_data(CSS.as_bytes()).is_err() {
        return;
    }
    if let Some(screen) = gdk::Screen::default() {
        // Below the application level of the settings (backgrounds, row
        // height), so what the user chose still wins.
        gtk::StyleContext::add_provider_for_screen(&screen, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1);
    }
}

thread_local! {
    static SYSTEM_FONT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Applies the font chosen in the preferences ("" for the system's, which
/// GTK takes from the desktop).
pub fn apply_font() {
    let Some(settings) = gtk::Settings::default() else { return };
    SYSTEM_FONT.with(|f| {
        let mut f = f.borrow_mut();
        if f.is_none() {
            *f = settings.gtk_font_name().map(|n| n.to_string());
        }
        let chosen = crate::config::with(|s| s.font.clone());
        let name = if chosen.is_empty() { f.clone() } else { Some(chosen) };
        settings.set_gtk_font_name(name.as_deref());
    });
}

#[cfg(test)]
mod tests {
    use gtk::prelude::*;

    /// The CSS parses without errors or warnings (GTK logs those at
    /// runtime only).
    #[test]
    fn css_parses() {
        let errors = crate::testutil::on_gtk(|| {
            let provider = gtk::CssProvider::new();
            let errors = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
            let e = errors.clone();
            provider.connect_parsing_error(move |_, section, err| {
                e.borrow_mut().push(format!("line {}: {}", section.start_line() + 1, err));
            });
            let loaded = provider.load_from_data(super::CSS.as_bytes());
            let mut out = errors.take();
            if let Err(err) = loaded {
                out.push(err.to_string());
            }
            out
        });
        assert!(errors.is_empty(), "{errors:?}");
    }
}

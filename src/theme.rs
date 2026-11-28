//! Voyager's look: Windows Explorer's. Two of them, chosen in the
//! preferences (the look setting):
//! - "windows11": Windows 11 File Explorer's colors, font and sizes over
//!   the GTK theme (WIN11_CSS), light or dark as the theme is.
//! - "system": the GTK theme's colors with Explorer's shapes (CSS): flat
//!   toolbar buttons with a light hover, the address as a bordered field
//!   with chevrons between the folders, a navigation pane with rounded,
//!   light-blue selected rows and Windows-like tabs and selections.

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
/* The dividers between the groups: a 1px line with space around it, the
   row itself invisible. */
list.voyager-sidebar row.sidebar-divider, list.voyager-sidebar row.sidebar-divider:hover,
list.voyager-sidebar row.sidebar-divider:selected, list.voyager-sidebar row.sidebar-divider:focus {
    background-color: transparent; background-image: none; border: none; border-radius: 0; box-shadow: none; outline: none;
    min-height: 0; margin: 0; padding: 6px 12px;
}
list.voyager-sidebar row.sidebar-divider separator {
    background-color: @borders; background-image: none; border: none; min-height: 1px; margin: 0; padding: 0;
}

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

/// Windows 11 File Explorer's colors, light or dark, as named colors for
/// WIN11_CSS and WIN11_BG_CSS.
fn win11_palette(dark: bool) -> &'static str {
    if dark {
        r#"
@define-color w_strip #202020;
@define-color w_bar #2b2b2b;
@define-color w_content #191919;
@define-color w_text #ffffff;
@define-color w_dim rgba(255,255,255,0.6);
@define-color w_border #3a3a3a;
@define-color w_field #2d2d2d;
@define-color w_field_bottom #9a9a9a;
@define-color w_accent #60cdff;
@define-color w_hover rgba(255,255,255,0.06);
@define-color w_pressed rgba(255,255,255,0.09);
@define-color w_nav_selected rgba(255,255,255,0.06);
@define-color w_item_hover rgba(255,255,255,0.06);
@define-color w_item_selected rgba(96,205,255,0.2);
@define-color w_item_selected_hover rgba(96,205,255,0.26);
@define-color w_item_selected_border #60cdff;
@define-color w_scroll #9f9f9f;
@define-color w_menu #2c2c2c;
@define-color w_menu_border rgba(0,0,0,0.4);
@define-color w_button #373737;
@define-color w_secondary rgba(255,255,255,0.786);
@define-color w_rubberband rgba(0,102,204,0.2);
@define-color w_rubberband_border #0066cc;
"#
    } else {
        r#"
@define-color w_strip #f3f3f3;
@define-color w_bar #f9f9f9;
@define-color w_content #ffffff;
@define-color w_text #1a1a1a;
@define-color w_dim rgba(0,0,0,0.6);
@define-color w_border #e5e5e5;
@define-color w_field #ffffff;
@define-color w_field_bottom #868686;
@define-color w_accent #005fb8;
@define-color w_hover rgba(0,0,0,0.04);
@define-color w_pressed rgba(0,0,0,0.06);
@define-color w_nav_selected rgba(0,0,0,0.06);
@define-color w_item_hover #e5f3ff;
@define-color w_item_selected #cce8ff;
@define-color w_item_selected_hover #cce8ff;
@define-color w_item_selected_border #99d1ff;
@define-color w_scroll #8a8a8a;
@define-color w_menu #f9f9f9;
@define-color w_menu_border rgba(0,0,0,0.1);
@define-color w_button #fbfbfb;
@define-color w_secondary #5d5d5d;
@define-color w_rubberband rgba(0,102,204,0.2);
@define-color w_rubberband_border #0066cc;
"#
    }
}

/// The "windows11" look's backgrounds of the file views and the
/// navigation pane, below the application level so the backgrounds the
/// user drops on them still win.
const WIN11_BG_CSS: &str = r#"
treeview.view, iconview.view, scrolledwindow.thispc, flowbox.thispc { background-color: @w_content; color: @w_text; }
list.voyager-sidebar { background-color: @w_bar; color: @w_text; }
"#;

/// The "windows11" look: Windows 11 File Explorer's colors, sizes and
/// font on top of whatever the GTK theme is (see WIN11_PRIORITY).
const WIN11_CSS: &str = r#"
/* ---- base */
/* Explorer's keyboard focus: a solid 2px rounded line just inside the
   widget (GTK draws it only after keyboard use), not GTK's dashes. */
* { outline-style: solid; outline-width: 2px; outline-offset: -2px; outline-color: alpha(@w_text, 0.9); -gtk-outline-radius: 4px; }
window, window.background, dialog, messagedialog, .background { background-color: @w_bar; color: @w_text; }
label { text-shadow: none; }
.dim-label { color: @w_dim; opacity: 1; }
.view:selected { background-color: @w_item_selected; color: @w_text; }
button {
    background-image: none; background-color: @w_button; color: @w_text; border: 1px solid @w_border;
    border-radius: 4px; box-shadow: none; text-shadow: none; -gtk-icon-shadow: none; outline-color: alpha(@w_text, 0.9);
}
button:hover { background-color: mix(@w_button, @w_text, 0.03); }
button:active, button:checked { background-color: mix(@w_button, @w_text, 0.06); }
button:disabled { background-color: @w_button; color: alpha(@w_text, 0.4); }
button.suggested-action { background-color: @w_accent; border-color: @w_accent; color: @w_content; }
button.flat { background-color: transparent; border-color: transparent; }
button.flat:hover { background-color: @w_hover; }
entry {
    background-image: none; background-color: @w_field; color: @w_text; border: 1px solid @w_border;
    border-bottom-color: @w_field_bottom; border-radius: 4px; box-shadow: none; min-height: 30px;
}
entry:focus { border-bottom-color: @w_accent; box-shadow: inset 0 -1px 0 0 @w_accent; }
entry selection { background-color: @w_accent; color: @w_content; }
checkbutton check, radiobutton radio { background-image: none; background-color: @w_field; border: 1px solid @w_field_bottom; box-shadow: none; color: @w_content; }
checkbutton check:checked, radiobutton radio:checked { background-color: @w_accent; border-color: @w_accent; }
separator { background-color: @w_border; }
paned > separator { background-color: @w_border; background-image: none; min-width: 1px; min-height: 1px; }
notebook > stack:not(:only-child) { background-color: @w_bar; }

/* ---- tab strip (the title bar) */
headerbar.voyager-titlebar-tabs {
    background-image: none; background-color: @w_strip; border: none; box-shadow: none;
    padding: 6px 6px 0 6px; min-height: 34px;
}
headerbar.voyager-titlebar-tabs:backdrop { background-color: @w_strip; }
headerbar.voyager-titlebar-tabs > box > button.titlebutton { margin-bottom: 6px; background-color: transparent; border-color: transparent; }
headerbar.voyager-titlebar-tabs > box > button.titlebutton:hover { background-color: @w_hover; }
.voyager-titlebar-tabs scrolledwindow, .voyager-titlebar-tabs scrolledwindow > viewport { background-color: transparent; border: none; }
.voyager-title-tab {
    background-color: transparent; color: @w_text; border: 1px solid transparent; border-bottom-width: 0;
    border-radius: 8px 8px 0 0; padding: 4px 6px 6px 10px; margin-right: 2px; min-height: 24px;
}
.voyager-title-tab label { color: @w_text; }
.voyager-title-tab:hover { background-color: @w_hover; }
.voyager-title-tab.voyager-selected, .voyager-title-tab.voyager-selected:hover { background-color: @w_bar; border-color: @w_border; }
.voyager-title-tab button { background-color: transparent; border-color: transparent; padding: 2px; min-height: 16px; min-width: 16px; border-radius: 4px; }
.voyager-title-tab button:hover { background-color: @w_hover; }
.voyager-titlebar-tabs button.voyager-title-new-tab { background-color: transparent; border-color: transparent; margin-left: 2px; margin-bottom: 4px; border-radius: 4px; }
.voyager-titlebar-tabs button.voyager-title-new-tab:hover { background-color: @w_hover; }
notebook > header { background-color: @w_strip; border: none; box-shadow: none; }
notebook > header tabs tab {
    background-image: none; background-color: transparent; color: @w_text; border: 1px solid transparent; border-bottom-width: 0;
    border-radius: 8px 8px 0 0; box-shadow: none; padding: 4px 10px; min-height: 24px; margin-top: 4px;
}
notebook > header tabs tab:hover { background-color: @w_hover; }
notebook > header tabs tab:checked { background-color: @w_bar; border-color: @w_border; }

/* ---- address row and command bar */
.voyager-locbar, .voyager-commandbar { background-image: none; background-color: @w_bar; color: @w_text; border: none; box-shadow: none; }
.voyager-commandbar { border-bottom: 1px solid @w_border; }
.voyager-locbar { padding-top: 4px; padding-bottom: 4px; }
.voyager-locbar button, .voyager-commandbar button, .voyager-commandbar menubutton > button {
    background-image: none; background-color: transparent; color: @w_text; border: 1px solid transparent;
    box-shadow: none; border-radius: 4px; padding: 3px 8px; min-height: 24px; min-width: 0;
}
.voyager-locbar button:hover, .voyager-commandbar button:hover, .voyager-commandbar menubutton > button:hover { background-color: @w_hover; }
.voyager-locbar button:active, .voyager-locbar button:checked, .voyager-commandbar button:active, .voyager-commandbar button:checked,
.voyager-commandbar menubutton > button:active, .voyager-commandbar menubutton > button:checked { background-color: @w_pressed; }
.voyager-locbar button:disabled, .voyager-commandbar button:disabled { background-color: transparent; opacity: 0.4; }
.voyager-commandbar separator { min-width: 1px; margin: 6px 4px; background-color: @w_border; }

scrolledwindow.voyager-address {
    background-color: @w_field; border: 1px solid @w_border; border-radius: 4px; padding: 0 2px; min-height: 30px;
}
scrolledwindow.voyager-address button { padding: 1px 6px; min-height: 20px; margin: 2px 0; }
scrolledwindow.voyager-address button:checked { background-color: transparent; }
scrolledwindow.voyager-address button:checked:hover { background-color: @w_hover; }
.voyager-address-icon { margin: 0 4px 0 6px; }
.voyager-address .voyager-chevron { margin: 0 -2px; }
scrolledwindow.voyager-address button.voyager-chevron { padding: 0 1px; min-width: 14px; margin: 2px -1px; }
scrolledwindow.voyager-address button.voyager-chevron image { -gtk-icon-transform: scale(0.75); opacity: 0.6; }
scrolledwindow.voyager-address button.voyager-address-recent { padding: 0 4px; min-width: 16px; }
.voyager-locbar entry, entry.voyager-search {
    background-image: none; background-color: @w_field; color: @w_text; border: 1px solid @w_border;
    border-bottom-color: @w_field_bottom; border-radius: 4px; box-shadow: none; min-height: 30px; padding-top: 0; padding-bottom: 0;
}
.voyager-locbar entry:focus, entry.voyager-search:focus {
    border-color: @w_border; border-bottom-color: @w_accent; box-shadow: inset 0 -1px 0 0 @w_accent;
}

/* ---- navigation pane */
list.voyager-sidebar row, list.voyager-sidebar row.sidebar-row {
    background-color: transparent; background-image: none; color: @w_text; border: none; box-shadow: none; outline: none;
}
list.voyager-sidebar row { padding: 0; }
list.voyager-sidebar row.sidebar-row { border-radius: 4px; margin: 0 4px; padding: 0; min-height: 32px; }
list.voyager-sidebar row:not(.sidebar-row) { margin: 0 4px; border-radius: 4px; min-height: 32px; }
list.voyager-sidebar row:hover, list.voyager-sidebar row.sidebar-row:hover { background-color: @w_hover; }
list.voyager-sidebar row.sidebar-row:selected, list.voyager-sidebar row.sidebar-row:selected:focus,
list.voyager-sidebar row.sidebar-row:selected:hover {
    background-color: @w_nav_selected; color: @w_text;
    /* Explorer's short accent pill at the left edge, centred. */
    background-image: linear-gradient(to bottom, @w_accent, @w_accent);
    background-size: 3px 16px; background-position: left center; background-repeat: no-repeat;
}
list.voyager-sidebar row label, list.voyager-sidebar row.sidebar-row:selected label,
list.voyager-sidebar row.sidebar-row:selected image { color: @w_text; }
list.voyager-sidebar label.sidebar-heading { font-weight: normal; color: @w_text; font-size: 1em; }
list.voyager-sidebar row image.sidebar-pin, list.voyager-sidebar row.sidebar-row:selected image.sidebar-pin { color: @w_secondary; }
/* The dividers between the groups: Explorer's 1px line, 6px space above
   and below and 12px in from the sides, the row itself invisible. */
list.voyager-sidebar row.sidebar-divider, list.voyager-sidebar row.sidebar-divider:hover,
list.voyager-sidebar row.sidebar-divider:selected, list.voyager-sidebar row.sidebar-divider:focus {
    background-color: transparent; background-image: none; border: none; border-radius: 0; box-shadow: none; outline: none;
    min-height: 0; margin: 0; padding: 6px 12px;
}
list.voyager-sidebar row.sidebar-divider separator {
    background-color: @w_border; background-image: none; border: none; min-height: 1px; margin: 0; padding: 0;
}

/* ---- file views */
/* Details rows 28px high (a 16px line, the text cells' 2px padding and
   4px more above and below), the cells 12px in from the column's edge,
   no grid lines. */
treeview.view {
    -GtkTreeView-vertical-separator: 8; -GtkTreeView-horizontal-separator: 24;
    -GtkTreeView-grid-line-width: 0; -GtkTreeView-tree-line-width: 0;
}
rubberband, .rubberband, treeview.view rubberband, iconview.view rubberband, flowbox rubberband {
    background-color: @w_rubberband; border: 1px solid @w_rubberband_border; border-radius: 0;
}
treeview.view:hover, iconview.view:hover, iconview.view.cell:hover { background-color: @w_item_hover; }
treeview.view:hover { border-radius: 0; }
iconview.view:hover, iconview.view.cell:hover { border-radius: 4px; }
treeview.view:selected, treeview.view:selected:focus {
    background-image: none; background-color: @w_item_selected; color: @w_text; border-radius: 0;
}
iconview.view:selected, iconview.view:selected:focus, iconview.view.cell:selected, iconview.view.cell:selected:focus {
    background-image: none; background-color: @w_item_selected; color: @w_text;
    border: 1px solid @w_item_selected_border; border-radius: 4px;
}
treeview.view:selected:hover, iconview.view:selected:hover, iconview.view.cell:selected:hover {
    background-color: @w_item_selected_hover; border-color: @w_item_selected_border;
}
treeview.view.separator { color: @w_border; }
treeview.view header button {
    background-image: none; background-color: @w_content; color: @w_text; border: none; box-shadow: none;
    border-right: 1px solid transparent; border-radius: 0; padding: 4px 12px; min-height: 24px;
}
treeview.view header button label { color: @w_text; font-weight: normal; }
treeview.view header button:hover { background-color: @w_content; border-right-color: @w_border; }
treeview.view header button:active { background-color: @w_pressed; }
/* The sort arrow: Explorer's small chevron, dimmed. */
treeview.view header button image { color: @w_secondary; -gtk-icon-transform: scale(0.75); min-width: 12px; min-height: 12px; }

/* ---- This PC */
label.thispc-heading { font-size: 1.05em; font-weight: 600; color: @w_text; }
expander.thispc-section title { padding: 2px 0; }
flowbox.thispc flowboxchild { border-radius: 4px; padding: 6px 8px; border: 1px solid transparent; }
flowbox.thispc flowboxchild:hover { background-color: @w_item_hover; }
flowbox.thispc flowboxchild:selected, flowbox.thispc flowboxchild:selected:focus {
    background-color: @w_item_selected; border-color: @w_item_selected_border; color: @w_text;
}
progressbar.thispc-bar trough { min-height: 14px; border-radius: 0; background-color: alpha(@w_text, 0.1); border: 1px solid alpha(@w_text, 0.3); }
progressbar.thispc-bar progress { min-height: 12px; border-radius: 0; border: none; background-image: none; background-color: #26a0da; }
progressbar.thispc-bar.critical progress { background-color: #da2a1f; }

/* ---- status bar */
statusbar, .voyager-statusbar { background-color: @w_bar; color: @w_text; border: none; padding: 0 6px 0 12px; min-height: 24px; }
.voyager-statusbar label { color: @w_text; font-size: 1em; }
.voyager-statusbar button { background-color: transparent; border-color: transparent; padding: 0 4px; min-height: 20px; min-width: 20px; }
.voyager-statusbar button:hover { background-color: @w_hover; }
.voyager-statusbar button:checked { background-color: @w_pressed; }

/* ---- scroll bars: thin lines without a trough, wider under the pointer */
scrollbar, scrollbar trough { background-color: transparent; background-image: none; border: none; box-shadow: none; }
scrollbar slider {
    background-color: @w_scroll; border: none; border-radius: 3px; margin: 2px;
    min-width: 2px; min-height: 2px;
}
scrollbar.overlay-indicator:not(.dragging):not(.hovering) slider { background-color: @w_scroll; border: none; margin: 2px; min-width: 2px; min-height: 2px; }
scrollbar.vertical slider { min-height: 24px; }
scrollbar.horizontal slider { min-width: 24px; }
scrollbar:hover slider, scrollbar.hovering slider, scrollbar.dragging slider { min-width: 6px; min-height: 6px; }
scrollbar.vertical:hover slider, scrollbar.vertical.hovering slider, scrollbar.vertical.dragging slider { min-height: 24px; }
scrollbar.horizontal:hover slider, scrollbar.horizontal.hovering slider, scrollbar.horizontal.dragging slider { min-width: 24px; }
scrollbar button { min-width: 0; min-height: 0; padding: 0; border: none; background-color: transparent; }

/* ---- menus and popovers */
menu, .menu, .context-menu, window.popup { background-color: @w_menu; color: @w_text; border-radius: 8px; }
menu, .menu, .context-menu { padding: 4px; border: 1px solid @w_menu_border; }
menuitem { min-height: 28px; padding: 2px 10px; border-radius: 4px; color: @w_text; }
menuitem:hover { background-color: @w_hover; color: @w_text; }
menuitem:disabled { color: alpha(@w_text, 0.4); }
menuitem accelerator { color: @w_dim; }
menubar { background-color: @w_bar; }
menubar > menuitem { padding: 3px 8px; }
popover, popover.background {
    background-image: none; background-color: @w_menu; color: @w_text; border: 1px solid @w_menu_border;
    border-radius: 8px; box-shadow: 0 8px 16px rgba(0,0,0,0.14);
}
popover modelbutton, popover button.model { min-height: 32px; padding: 0 10px; border-radius: 4px; background-color: transparent; color: @w_text; }
popover modelbutton:hover, popover button.model:hover { background-color: @w_hover; }
tooltip, tooltip.background {
    background-image: none; background-color: @w_menu; color: @w_text; border: 1px solid @w_border; border-radius: 4px;
    padding: 4px 8px; box-shadow: none; text-shadow: none;
}
tooltip * { padding: 0; }
tooltip label { color: @w_text; }

/* ---- preferences search */
.voyager-search-hit { background-color: alpha(#ffc800, 0.35); border-radius: 3px; }
/* ---- chrome: title bar, address row, command bar (Explorer 23H2 sizes) */
headerbar.voyager-titlebar-tabs { padding: 0 0 0 8px; min-height: 48px; }
.voyager-captions button.voyager-caption {
    background-image: none; background-color: transparent; border: none; border-radius: 0; box-shadow: none;
    min-width: 46px; min-height: 32px; padding: 0; margin: 0; color: @w_text;
}
.voyager-captions button.voyager-caption image { color: @w_text; }
.voyager-captions button.voyager-caption:hover { background-color: @w_hover; }
.voyager-captions button.voyager-caption:active { background-color: @w_pressed; }
.voyager-captions button.voyager-caption.close:hover { background-color: #c42b1c; }
.voyager-captions button.voyager-caption.close:active { background-color: alpha(#c42b1c, 0.9); }
.voyager-captions button.voyager-caption.close:hover image, .voyager-captions button.voyager-caption.close:active image { color: #ffffff; }
.voyager-captions button.voyager-caption:backdrop image { color: @w_dim; }
.voyager-title-tab {
    border: none; border-radius: 8px 8px 0 0; padding: 0 6px 0 12px; margin: 0; min-height: 40px;
}
.voyager-title-tab label { color: @w_text; font-size: 9pt; }
.voyager-title-tab:hover { background-color: @w_hover; }
.voyager-title-tab.voyager-selected, .voyager-title-tab.voyager-selected:hover { background-color: @w_bar; }
.voyager-title-tab button {
    background-color: transparent; border: none; border-radius: 4px; padding: 0; min-width: 24px; min-height: 24px;
}
.voyager-title-tab button:hover { background-color: @w_hover; }
.voyager-title-tab:not(.voyager-selected):not(:hover) button { opacity: 0; }
.voyager-titlebar-tabs button.voyager-title-new-tab {
    border: none; padding: 0; margin: 0 0 0 4px; min-width: 32px; min-height: 32px; border-radius: 4px;
}
.voyager-locbar { padding: 4px 8px; min-height: 40px; }
.voyager-nav button { padding: 0; min-width: 30px; min-height: 30px; }
.voyager-commandbar { padding: 8px; min-height: 32px; }
.voyager-commandbar button { padding: 0 8px; min-height: 30px; }
.voyager-commandbar button.voyager-icon-button { padding: 0; min-width: 30px; }
.voyager-commandbar label { color: @w_text; font-size: 9pt; }
.voyager-commandbar separator { min-width: 1px; min-height: 20px; margin: 6px 4px; background-color: @w_border; }
.voyager-locbar button:disabled, .voyager-commandbar button:disabled { opacity: 0.36; }
/* ---- end chrome */

/* ---- This PC, Windows 11 23H2 layout (thispc.rs, look "windows11") */
scrolledwindow.thispc-w11 label.thispc-heading { font-size: 9pt; font-weight: 600; color: @w_text; }
scrolledwindow.thispc-w11 .thispc-chevron { color: @w_text; -gtk-icon-style: symbolic; }
flowbox.thispc-w11 flowboxchild { padding: 3px 5px; border: 1px solid transparent; border-radius: 4px; background-color: transparent; }
flowbox.thispc-w11 flowboxchild:hover { background-color: @w_hover; }
flowbox.thispc-w11 flowboxchild:selected, flowbox.thispc-w11 flowboxchild:selected:focus,
flowbox.thispc-w11 flowboxchild:selected:hover {
    background-color: @w_item_selected; border-color: @w_item_selected_border; color: @w_text;
}
flowbox.thispc-w11 label.thispc-name { color: @w_text; }
flowbox.thispc-w11 label.thispc-free { color: mix(@w_text, @w_content, 0.293); }
flowbox.thispc-w11 progressbar.thispc-bar trough {
    min-height: 12px; min-width: 178px; border-radius: 0; background-image: none;
    background-color: mix(@w_content, @w_text, 0.109); border: 1px solid mix(@w_content, @w_text, 0.293);
}
flowbox.thispc-w11 progressbar.thispc-bar progress {
    min-height: 12px; border-radius: 0; border: none; box-shadow: none; background-image: none; background-color: #26a0da;
}
flowbox.thispc-w11 progressbar.thispc-bar.critical progress { background-color: #da2626; }
/* ---- end of This PC, Windows 11 layout */

/* ---- context menu (Windows 11's: window/menus.rs, win11_context_menu) */
menu.voyager-ctx { min-width: 260px; padding: 4px; border-radius: 8px; background-color: @w_menu; border: 1px solid @w_menu_border; }
.csd.popup decoration { border-radius: 8px; box-shadow: 0 8px 16px rgba(0,0,0,0.14), 0 0 2px rgba(0,0,0,0.1); }
menu.voyager-ctx menuitem { min-height: 32px; padding: 0 8px 0 0; border-radius: 4px; font-size: 9pt; }
menu.voyager-ctx menuitem:hover { background-color: @w_hover; }
menu.voyager-ctx menuitem image.voyager-ctx-icon { min-width: 32px; margin-right: 4px; }
menu.voyager-ctx menuitem.voyager-ctx-button { min-width: 32px; min-height: 32px; padding: 0; margin: 0 2px 4px 0; }
menu.voyager-ctx menuitem.voyager-ctx-button image { min-width: 32px; }
menu.voyager-ctx menuitem arrow { min-width: 16px; min-height: 16px; margin-right: 4px; }
menu.voyager-ctx separator { margin: 4px -4px; min-height: 1px; background-color: @w_border; }
/* ---- end of the context menu */

/* ---- home page (src/home.rs) */
scrolledwindow.voyager-home, scrolledwindow.voyager-home viewport, flowbox.voyager-home-tiles, treeview.voyager-home-recent { background-color: @w_content; color: @w_text; }
button.voyager-home-heading { padding: 2px 4px; min-height: 0; background-color: transparent; border-color: transparent; }
button.voyager-home-heading:hover { background-color: @w_hover; }
label.voyager-home-title { font-size: 9pt; font-weight: 600; color: @w_text; }
flowbox.voyager-home-tiles flowboxchild { border-radius: 4px; padding: 0 8px; border: 1px solid transparent; }
flowbox.voyager-home-tiles flowboxchild:hover { background-color: @w_item_hover; }
flowbox.voyager-home-tiles flowboxchild:selected, flowbox.voyager-home-tiles flowboxchild:selected:focus { background-color: @w_item_selected; color: @w_text; }
/* #5d5d5d in the light palette, its match in the dark one. */
.voyager-home-sub { color: mix(@w_text, @w_content, 0.293); }
"#;

/// Over the application level, so it beats Voyager's own per-widget CSS
/// that still assumes the GTK theme's look.
const WIN11_PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1;

/// The "windows11" look's whole CSS: the palette, the font (Segoe UI,
/// else Selawik, else `system_family`) unless the user chose one
/// (`font` is None then), and the rules.
fn win11_css(dark: bool, font: Option<&str>) -> String {
    let mut css = String::from(win11_palette(dark));
    if let Some(system_family) = font {
        let family = system_family.replace(['"', '\\', ';', '{', '}'], "");
        let fallback = if family.is_empty() { String::new() } else { format!(", \"{family}\"") };
        css.push_str(&format!(
            "window, popover, menu, tooltip {{ font-family: \"Segoe UI\", \"Selawik\"{fallback}, sans-serif; font-size: 9pt; }}\n"
        ));
    }
    css.push_str(WIN11_CSS);
    css
}

/// Whether a GTK theme is a dark one: the desktop prefers dark, or the
/// theme's name says so ("Adwaita-dark", GTK_THEME's "Adwaita:dark").
fn dark_theme(name: &str, prefer_dark: bool) -> bool {
    let name = name.to_ascii_lowercase();
    prefer_dark || name.ends_with("-dark") || name.ends_with(":dark") || name.ends_with("_dark")
}

/// Whether the current GTK theme is dark.
pub fn is_dark() -> bool {
    let Some(settings) = gtk::Settings::default() else { return false };
    let name = std::env::var("GTK_THEME")
        .ok()
        .filter(|t| !t.is_empty())
        .or_else(|| settings.gtk_theme_name().map(|n| n.to_string()))
        .unwrap_or_default();
    dark_theme(&name, settings.is_gtk_application_prefer_dark_theme())
}

struct Providers {
    system: gtk::CssProvider,
    win11: gtk::CssProvider,
    win11_bg: gtk::CssProvider,
    /// What's on the screen: None before the first apply_look.
    current: Option<bool>,
}

thread_local! {
    static PROVIDERS: std::cell::RefCell<Option<Providers>> = const { std::cell::RefCell::new(None) };
}

/// The system font's family (the desktop's, not the one chosen in the
/// preferences).
fn system_family() -> String {
    let name = SYSTEM_FONT
        .with(|f| f.borrow().clone())
        .or_else(|| gtk::Settings::default().and_then(|s| s.gtk_font_name()).map(|n| n.to_string()))
        .unwrap_or_default();
    gtk::pango::FontDescription::from_string(&name).family().map(|f| f.to_string()).unwrap_or_default()
}

/// Puts the look chosen in the preferences on every window: "windows11"
/// (Explorer's, over the GTK theme) or "system" (the GTK theme's colors
/// with Explorer's shapes). Again when the setting, the font or the
/// theme changes.
pub fn apply_look() {
    let Some(screen) = gdk::Screen::default() else { return };
    let win11 = crate::config::with(|s| s.look != "system");
    PROVIDERS.with(|p| {
        let mut p = p.borrow_mut();
        let first = p.is_none();
        let p = p.get_or_insert_with(|| {
            let system = gtk::CssProvider::new();
            let _ = system.load_from_data(CSS.as_bytes());
            Providers { system, win11: gtk::CssProvider::new(), win11_bg: gtk::CssProvider::new(), current: None }
        });
        if win11 {
            let dark = is_dark();
            let font = crate::config::with(|s| s.font.is_empty()).then(system_family);
            let _ = p.win11.load_from_data(win11_css(dark, font.as_deref()).as_bytes());
            let _ = p.win11_bg.load_from_data(format!("{}{}", win11_palette(dark), WIN11_BG_CSS).as_bytes());
        }
        if p.current != Some(win11) {
            if p.current.is_some() {
                gtk::StyleContext::remove_provider_for_screen(&screen, &p.system);
                gtk::StyleContext::remove_provider_for_screen(&screen, &p.win11);
                gtk::StyleContext::remove_provider_for_screen(&screen, &p.win11_bg);
            }
            if win11 {
                gtk::StyleContext::add_provider_for_screen(&screen, &p.win11, WIN11_PRIORITY);
                gtk::StyleContext::add_provider_for_screen(&screen, &p.win11_bg, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1);
            } else {
                // Below the application level of the settings (backgrounds,
                // row height), so what the user chose still wins.
                gtk::StyleContext::add_provider_for_screen(&screen, &p.system, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1);
            }
            p.current = Some(win11);
        }
        if first {
            if let Some(settings) = gtk::Settings::default() {
                // Light or dark follows the desktop's theme.
                settings.connect_gtk_theme_name_notify(|_| {
                    glib::idle_add_local_once(apply_look);
                });
                settings.connect_gtk_application_prefer_dark_theme_notify(|_| {
                    glib::idle_add_local_once(apply_look);
                });
            }
        }
    });
    // The Win11 icon theme's light or dark variant with it.
    crate::icons::follow_dark();
}

/// Puts the look on every window (once, at startup).
pub fn apply() {
    apply_look();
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
    // The "windows11" look sets Explorer's font unless one was chosen.
    if PROVIDERS.with(|p| p.borrow().is_some()) {
        apply_look();
    }
}

#[cfg(test)]
mod tests {
    use gtk::prelude::*;

    /// The errors and warnings GTK has with a style sheet (it logs those
    /// at runtime only).
    fn css_errors(css: &str) -> Vec<String> {
        let css = css.to_string();
        crate::testutil::on_gtk(move || {
            let provider = gtk::CssProvider::new();
            let errors = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
            let e = errors.clone();
            provider.connect_parsing_error(move |_, section, err| {
                e.borrow_mut().push(format!("line {}: {}", section.start_line() + 1, err));
            });
            let loaded = provider.load_from_data(css.as_bytes());
            let mut out = errors.take();
            if let Err(err) = loaded {
                out.push(err.to_string());
            }
            out
        })
    }

    /// The "system" look's CSS parses without errors or warnings.
    #[test]
    fn css_parses() {
        let errors = css_errors(super::CSS);
        assert!(errors.is_empty(), "{errors:?}");
    }

    /// The same for the "windows11" look, light and dark, with Explorer's
    /// font and with the user's, and its backgrounds.
    #[test]
    fn windows11_css_parses() {
        for dark in [false, true] {
            for font in [Some("Cantarell"), Some(""), None] {
                let errors = css_errors(&super::win11_css(dark, font));
                assert!(errors.is_empty(), "dark {dark}, font {font:?}: {errors:?}");
            }
            let errors = css_errors(&format!("{}{}", super::win11_palette(dark), super::WIN11_BG_CSS));
            assert!(errors.is_empty(), "backgrounds, dark {dark}: {errors:?}");
        }
    }

    /// Each palette defines the same colors, so neither look refers to
    /// one the other lacks.
    #[test]
    fn windows11_palettes_match() {
        let names = |dark| {
            super::win11_palette(dark)
                .lines()
                .filter_map(|l| l.strip_prefix("@define-color ")?.split_whitespace().next().map(str::to_string))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(false), names(true));
        assert!(names(false).contains(&"w_accent".to_string()));
    }

    /// Explorer's sizes: 32 px navigation rows 4 px from the pane's
    /// sides, 28 px details rows (16 px line, 2 + 4 px above and below),
    /// a 24 + 8 px header, the 240 px pane.
    #[test]
    fn windows11_sizes() {
        let css = super::win11_css(false, None);
        assert!(css.contains("list.voyager-sidebar row.sidebar-row { border-radius: 4px; margin: 0 4px; padding: 0; min-height: 32px; }"));
        assert!(css.contains("-GtkTreeView-vertical-separator: 8;"));
        assert!(css.contains("padding: 4px 12px; min-height: 24px;"));
        assert!(css.contains("outline-style: solid; outline-width: 2px; outline-offset: -2px;"));
        assert_eq!(crate::config::Settings::default().sidebar_width, 240);
    }

    /// Explorer's font comes first, the system's after it; none when the
    /// user chose one.
    #[test]
    fn windows11_font() {
        let css = super::win11_css(false, Some("Noto Sans"));
        assert!(css.contains(r#"font-family: "Segoe UI", "Selawik", "Noto Sans", sans-serif; font-size: 9pt;"#), "{css}");
        assert!(!super::win11_css(false, None).contains("font-family"));
        assert!(super::win11_css(true, Some("")).contains(r#""Selawik", sans-serif"#));
    }

    /// Dark when the desktop prefers it or the theme's name says so.
    #[test]
    fn dark_themes() {
        assert!(!super::dark_theme("Adwaita", false));
        assert!(super::dark_theme("Adwaita", true));
        assert!(super::dark_theme("Adwaita-dark", false));
        assert!(super::dark_theme("Yaru-Dark", false));
        assert!(super::dark_theme("Adwaita:dark", false));
        assert!(!super::dark_theme("Darkish", false));
        assert!(super::win11_palette(true).contains("#191919"));
        assert!(super::win11_palette(false).contains("#005fb8"));
    }
}

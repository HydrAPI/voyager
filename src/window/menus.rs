//! The menu bar and the context menus.

use super::*;

/// Arrange Items' sort orders: the name and the first three details (the
/// usual ones), or (`more`) the others there are menu items for.
pub(super) fn sort_section(more: bool) -> gio::Menu {
    let menu = gio::Menu::new();
    if !more {
        menu.append(Some(&tr("By _Name")), Some("win.sort-by::name"));
    }
    for (i, d) in crate::details::DETAILS.iter().enumerate() {
        if let Some(label) = d.menu.filter(|_| (i >= 3) == more) {
            menu.append(Some(&tr(label)), Some(&format!("win.sort-by::{}", d.id)));
        }
    }
    menu
}

/// The columns of Windows 11's context menu: its icon buttons take one
/// each, the entries below span them all.
const CTX_COLUMNS: u32 = 8;

/// An entry of Windows 11's context menu: the icon in a column of its
/// own, then the label; `action` (None for a submenu) sets whether it's
/// enabled.
fn ctx_item(icon: &str, label: &str, action: Option<&str>) -> gtk::MenuItem {
    let item = gtk::MenuItem::new();
    let bx = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let img = gtk::Image::from_icon_name(Some(icon), gtk::IconSize::Menu);
    img.set_pixel_size(16);
    img.style_context().add_class("voyager-ctx-icon");
    bx.pack_start(&img, false, false, 0);
    let text = gtk::Label::new(Some(label));
    text.set_xalign(0.0);
    bx.pack_start(&text, true, true, 0);
    item.add(&bx);
    if action.is_some() {
        item.set_action_name(action);
    }
    item
}

/// What "Copy as path" puts on the clipboard: each item's full path (its
/// address if it has none) in double quotes, one per line, as Explorer.
fn paths_text(uris: &[String]) -> String {
    uris.iter()
        .map(|u| {
            let path = gio::File::for_uri(u).path().map_or_else(|| u.clone(), |p| p.to_string_lossy().into_owned());
            format!("\"{path}\"")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl AppWindow {
    pub(super) fn build_menubar(&self, bar: &gio::Menu) {
        let section = |items: &[(&str, &str)]| {
            let m = gio::Menu::new();
            for (label, action) in items {
                m.append(Some(&tr(label)), Some(action));
            }
            m
        };
        let file = gio::Menu::new();
        file.append_section(None, &section(&[(n_("New _Tab"), "win.new-tab"), (n_("New _Window"), "win.new-window")]));
        let create = gio::Menu::new();
        create.append(Some(&tr("Create _Folder")), Some("win.new-folder"));
        create.append_submenu(Some(&tr("Create _Document")), &self.templates_menu);
        file.append_section(None, &create);
        file.append_section(None, &section(&[(n_("Map Network _Drive…"), "win.map-drive"), (n_("Connect to _Server…"), "win.connect-server")]));
        file.append_section(None, &section(&[(n_("Open in _Terminal"), "win.terminal"), (n_("_Properties"), "win.properties")]));
        file.append_section(None, &section(&[(n_("_Empty Trash"), "win.empty-trash")]));
        file.append_section(None, &section(&[(n_("Move Tab _Left"), "win.tab-left"), (n_("Move Tab Ri_ght"), "win.tab-right")]));
        file.append_section(None, &section(&[(n_("_Close Tab"), "win.close-tab"), (n_("_Reopen Closed Tab"), "win.reopen-tab"), (n_("Close _Window"), "win.close-window"), (n_("Close _All Windows"), "win.close-all-windows"), (n_("_Quit"), "app.quit")]));
        bar.append_submenu(Some(&tr("_File")), &file);

        let edit = gio::Menu::new();
        self.undo_menu.append(Some(&tr("_Undo")), Some("win.undo"));
        self.undo_menu.append(Some(&tr("_Redo")), Some("win.redo"));
        edit.append_section(None, &self.undo_menu);
        edit.append_section(None, &section(&[(n_("Cu_t"), "win.cut"), (n_("_Copy"), "win.copy"), (n_("_Paste"), "win.paste"), (n_("Paste and C_heck"), "win.paste-check"), (n_("Paste _Into Folder"), "win.paste-into")]));
        edit.append_section(None, &section(&[(n_("Select _All"), "win.select-all"), (n_("Select I_tems Matching…"), "win.select-pattern"), (n_("_Invert Selection"), "win.invert-selection")]));
        edit.append_section(None, &section(&[(n_("Dup_licate"), "win.duplicate"), (n_("Ma_ke Link"), "win.make-link"), (n_("_Rename…"), "win.rename"), (n_("Copy T_o…"), "win.copy-to"), (n_("_Move To…"), "win.move-to")]));
        edit.append_section(None, &section(&[(n_("Copy to Other _Pane"), "win.copy-to-pane"), (n_("Move to Other Pa_ne"), "win.move-to-pane")]));
        edit.append_section(None, &section(&[(n_("Mo_ve to Trash"), "win.trash"), (n_("_Delete"), "win.delete"), (n_("_Restore"), "win.restore")]));
        edit.append_section(None, &section(&[(n_("_Backgrounds and Emblems…"), "win.backgrounds"), (n_("Pr_eferences"), "win.preferences")]));
        bar.append_submenu(Some(&tr("_Edit")), &edit);

        let view = gio::Menu::new();
        view.append_section(None, &section(&[(n_("_Reload"), "win.reload"), (n_("Sto_p"), "win.stop")]));
        view.append_section(None, &section(&[(n_("_Icons"), "win.view-mode::icon"), (n_("_List"), "win.view-mode::list"), (n_("_Compact"), "win.view-mode::compact"), (n_("C_olumns"), "win.view-mode::columns")]));
        view.append_section(None, &section(&[(n_("Show _Hidden Files"), "win.show-hidden"), (n_("_Side Pane"), "win.show-sidebar"), (n_("E_xtra Pane"), "win.split-view"), (n_("St_atusbar"), "win.show-statusbar"), (n_("_Info Panel"), "win.info-panel")]));
        view.append_section(None, &section(&[(n_("Swap Pa_nes"), "win.swap-panes"), (n_("S_witch to Other Pane"), "win.switch-pane"), (n_("Same Location as O_ther Pane"), "win.same-location")]));
        view.append_section(None, &section(&[(n_("_Menu Bar"), "win.show-menubar"), (n_("_Main Toolbar"), "win.show-toolbar"), (n_("Location _Bar"), "win.show-locbar")]));
        let sort = gio::Menu::new();
        sort.append_section(None, &sort_section(false));
        sort.append_section(None, &sort_section(true));
        sort.append_section(None, &section(&[(n_("_Reversed Order"), "win.sort-desc"), (n_("_Folders Before Files"), "win.folders-first")]));
        view.append_submenu(Some(&tr("Arrange _Items")), &sort);
        view.append_section(None, &section(&[(n_("_Visible Columns…"), "win.visible-columns")]));
        view.append_section(None, &section(&[(n_("Reset View to _Defaults"), "win.reset-view")]));
        view.append_section(None, &section(&[(n_("Zoom _In"), "win.zoom-in"), (n_("Zoom _Out"), "win.zoom-out"), (n_("Normal Si_ze"), "win.zoom-normal")]));
        view.append_section(None, &section(&[(n_("Loc_k Toolbar"), "win.lock-bar")]));
        bar.append_submenu(Some(&tr("_View")), &view);

        let go = gio::Menu::new();
        go.append_section(None, &section(&[(n_("_Back"), "win.back"), (n_("_Forward"), "win.forward"), (n_("_Open Parent"), "win.up")]));
        go.append_section(None, &section(&[(n_("_Home Folder"), "win.home"), (n_("_Desktop"), "win.go-desktop"), (n_("File _System"), "win.go-root"), (n_("_Trash"), "win.go-trash")]));
        go.append_section(None, &section(&[(n_("_Location…"), "win.location"), (n_("_Filter…"), "win.filter")]));
        go.append_section(None, &section(&[(n_("Clea_r History"), "win.clear-history")]));
        bar.append_submenu(Some(&tr("_Go")), &go);

        let bm = gio::Menu::new();
        bm.append_section(None, &section(&[(n_("_Add Bookmark"), "win.add-bookmark"), (n_("_Edit Bookmarks…"), "win.edit-bookmarks")]));
        bm.append_section(None, &self.bookmarks_menu);
        bar.append_submenu(Some(&tr("_Bookmarks")), &bm);

        let help = gio::Menu::new();
        help.append(Some(&tr("_Manual")), Some("win.manual"));
        help.append(Some(&tr("_Keyboard Shortcuts")), Some("win.shortcuts"));
        help.append(Some(&tr("_About")), Some("win.about"));
        bar.append_submenu(Some(&tr("_Help")), &help);
    }

    pub(super) fn refresh_bookmarks(&self) {
        self.bookmarks_menu.remove_all();
        for (uri, label) in util::read_bookmarks() {
            let item = gio::MenuItem::new(Some(&label.replace('_', "__")), None);
            item.set_action_and_target_value(Some("win.go-uri"), Some(&uri.to_variant()));
            self.bookmarks_menu.append_item(&item);
        }
        self.sidebar.refresh();
    }

    pub(super) fn refresh_templates(&self) {
        self.templates_menu.remove_all();
        let empty = gio::Menu::new();
        empty.append(Some(&tr("_Empty Document")), Some("win.new-file"));
        self.templates_menu.append_section(None, &empty);
        let tm = gio::Menu::new();
        if let Some(dir) = glib::user_special_dir(glib::UserDirectory::Templates) {
            if dir != glib::home_dir() {
                if let Ok(rd) = std::fs::read_dir(&dir) {
                    let mut names: Vec<_> = rd.flatten().filter(|e| e.path().is_file()).map(|e| e.path()).collect();
                    names.sort();
                    for p in names {
                        let label = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        let item = gio::MenuItem::new(Some(&label.replace('_', "__")), None);
                        item.set_action_and_target_value(Some("win.new-from-template"), Some(&p.to_string_lossy().to_string().to_variant()));
                        tm.append_item(&item);
                    }
                }
            }
        }
        self.templates_menu.append_section(None, &tm);
    }

    pub(super) fn open_with_menu(&self, sel: &[crate::pane::RowInfo]) -> gio::Menu {
        let m = gio::Menu::new();
        if let Some(first) = sel.first() {
            let same_type = sel.iter().all(|r| r.ctype == first.ctype);
            if same_type {
                let apps = gio::AppInfo::all_for_type(&first.ctype);
                let default = gio::AppInfo::default_for_type(&first.ctype, false);
                let mut seen = std::collections::HashSet::new();
                for app in default.into_iter().chain(apps) {
                    let Some(id) = app.id() else { continue };
                    if !seen.insert(id.to_string()) {
                        continue;
                    }
                    let item = gio::MenuItem::new(Some(&app.display_name().replace('_', "__")), None);
                    item.set_action_and_target_value(Some("win.open-with"), Some(&id.to_string().to_variant()));
                    m.append_item(&item);
                }
            }
        }
        let other = gio::Menu::new();
        other.append(Some(&tr("Other _Application…")), Some("win.open-with-other"));
        m.append_section(None, &other);
        m
    }

    /// The context menu of the selection (`on_item`) or of the folder's
    /// empty space: Windows 11's in the Windows 11 look (not in the trash),
    /// else the classic one.
    pub(super) fn context_menu(self: &Rc<Self>, pane: &Rc<Pane>, event: Option<gdk::Event>, on_item: bool) {
        if config::with(|s| s.look != "system") && !pane.is_trash() {
            self.win11_context_menu(pane, event, on_item);
        } else {
            self.classic_context_menu(pane, event, on_item);
        }
    }

    /// Voyager's full menu (Windows 11's "Show more options"), with every
    /// entry and the custom actions, in the order set in the preferences.
    pub(super) fn classic_context_menu(self: &Rc<Self>, pane: &Rc<Pane>, event: Option<gdk::Event>, on_item: bool) {
        let menu = gio::Menu::new();
        let cfg = config::get();
        let shown = |key: &str| !cfg.hidden_menu_items.iter().any(|h| h == key);
        let sec = |items: &[(&str, &str, &str)]| {
            let m = gio::Menu::new();
            for (k, l, a) in items {
                if shown(k) {
                    m.append(Some(&tr(l)), Some(a));
                }
            }
            m
        };
        let sel = pane.selected();
        let in_trash = pane.is_trash();
        let on_sel = on_item && !sel.is_empty();
        // Every entry that applies here, by key; the order set in the
        // preferences (actions::menu_order) then lays them out.
        let mut entries: std::collections::HashMap<String, gio::MenuItem> = Default::default();
        let mut add = |k: &str, label: &str, action: &str| {
            entries.insert(k.to_string(), gio::MenuItem::new(Some(&tr(label)), Some(action)));
        };
        let mut submenus: Vec<(&str, &str, gio::Menu)> = vec![];
        if on_sel {
            let all_dirs = sel.iter().all(|r| r.is_dir);
            if in_trash {
                add("restore", n_("_Restore"), "win.restore");
                add("cut", n_("Cu_t"), "win.cut");
                add("copy", n_("_Copy"), "win.copy");
                add("delete", n_("_Delete Permanently"), "win.delete");
            } else {
                if all_dirs {
                    add("open", n_("_Open"), "win.open");
                    add("open-new-tab", n_("Open in New _Tab"), "win.open-new-tab");
                    add("open-new-window", n_("Open in New _Window"), "win.open-new-window");
                } else {
                    let label = gio::AppInfo::default_for_type(&sel[0].ctype, false)
                        .filter(|_| sel.iter().all(|r| r.ctype == sel[0].ctype))
                        .map(|a| fill(&tr("_Open With {program}"), &[("program", &a.display_name().replace('_', "__"))]))
                        .unwrap_or_else(|| n_("_Open").into());
                    add("open", &label, "win.open");
                }
                // Caja's entry in search results.
                if pane.is_searching() && sel.len() == 1 {
                    add("open-parent", n_("Open parent location"), "win.open-parent");
                }
                if shown("open-with") {
                    submenus.push(("open-with", n_("Open Wit_h"), self.open_with_menu(&sel)));
                }
                add("cut", n_("Cu_t"), "win.cut");
                add("copy", n_("_Copy"), "win.copy");
                if sel.len() == 1 && all_dirs {
                    add("paste-into", n_("Paste _Into Folder"), "win.paste-into");
                }
                add("duplicate", n_("D_uplicate"), "win.duplicate");
                add("make-link", n_("Ma_ke Link"), "win.make-link");
                add("rename", n_("_Rename…"), "win.rename");
                // The bulk rename window: "Rename All…" for several items
                // (as in Caja's caja-rename), "Advanced Rename…" for one.
                add("rename-all", if sel.len() > 1 { n_("Rename _All…") } else { n_("Advanced Re_name…") }, "win.rename-all");
                add("copy-to", n_("Copy T_o…"), "win.copy-to");
                add("move-to", n_("_Move To…"), "win.move-to");
                add("trash", n_("Mo_ve to Trash"), "win.trash");
                add("delete", n_("_Delete"), "win.delete");
                if util::archiver_command().is_some() {
                    if sel.iter().all(|r| util::is_archive(&r.ctype)) {
                        add("extract", n_("E_xtract Here"), "win.extract");
                    }
                    add("compress", n_("_Compress…"), "win.compress");
                }
                if sel.len() == 1 && all_dirs {
                    add("terminal", n_("Open in _Terminal"), "win.terminal");
                }
            }
            add("properties", n_("_Properties"), "win.properties");
        } else {
            if in_trash {
                add("bg:empty-trash", n_("_Empty Trash"), "win.empty-trash");
            } else {
                add("bg:new-folder", n_("Create _Folder"), "win.new-folder");
                if shown("bg:new-document") {
                    submenus.push(("bg:new-document", n_("Create _Document"), self.templates_menu.clone()));
                }
                add("bg:terminal", n_("Open in _Terminal"), "win.terminal");
                add("bg:paste", n_("_Paste"), "win.paste");
                add("bg:paste-check", n_("Paste and C_heck"), "win.paste-check");
                // The menu bar's View menu without Reload, zooming and
                // Arrange Items (their own entries); each entry can be hidden.
                if shown("bg:view") {
                    let sub = gio::Menu::new();
                    sub.append_section(None, &sec(&[("bg:view-icons", n_("_Icons"), "win.view-mode::icon"), ("bg:view-list", n_("_List"), "win.view-mode::list"), ("bg:view-compact", n_("_Compact"), "win.view-mode::compact"), ("bg:view-columns", n_("C_olumns"), "win.view-mode::columns")]));
                    sub.append_section(None, &sec(&[("bg:show-hidden", n_("Show _Hidden Files"), "win.show-hidden"), ("bg:view-sidepane", n_("_Side Pane"), "win.show-sidebar"), ("bg:view-extrapane", n_("E_xtra Pane"), "win.split-view"), ("bg:view-statusbar", n_("St_atusbar"), "win.show-statusbar")]));
                    // Left out if every entry in it is hidden.
                    if (0..sub.n_items()).any(|i| sub.item_link(i, "section").is_some_and(|m| m.n_items() > 0)) {
                        submenus.push(("bg:view", n_("_View"), sub));
                    }
                }
                if shown("bg:arrange") {
                    let arrange = gio::Menu::new();
                    arrange.append_section(None, &sort_section(false));
                    arrange.append_section(None, &sort_section(true));
                    let more = gio::Menu::new();
                    more.append(Some(&tr("_Reversed Order")), Some("win.sort-desc"));
                    more.append(Some(&tr("_Folders Before Files")), Some("win.folders-first"));
                    arrange.append_section(None, &more);
                    submenus.push(("bg:arrange", n_("Arrange _Items"), arrange));
                }
                add("bg:add-bookmark", n_("Add _Bookmark"), "win.add-bookmark");
            }
            add("bg:select-all", n_("Select _All"), "win.select-all");
            add("bg:reload", n_("_Reload"), "win.reload");
            add("bg:properties", n_("_Properties"), "win.properties");
        }
        for (k, label, sub) in submenus {
            entries.insert(k.to_string(), gio::MenuItem::new_submenu(Some(&tr(label)), &sub));
        }
        // Custom actions, only for local folders: their commands get paths.
        let custom = actions::load();
        if !in_trash && pane.current().path().is_some() && sel.iter().all(|r| !on_sel || gio::File::for_uri(&r.uri).path().is_some()) {
            let picked: Vec<(String, bool, String)> = if on_sel { sel.iter().map(|r| (r.name.clone(), r.is_dir, r.ctype.clone())).collect() } else { vec![] };
            for (i, a) in custom.iter().enumerate() {
                if actions::applies(a, &picked) {
                    let target = format!("{i}{}", if on_sel { "" } else { "/bg" });
                    let item = gio::MenuItem::new(Some(&a.name.replace('_', "__")), None);
                    item.set_action_and_target_value(Some("win.custom-action"), Some(&target.to_variant()));
                    entries.insert(actions::custom_key(a), item);
                }
            }
        }
        let order = if on_sel {
            let keys: Vec<String> = custom.iter().filter(|a| a.files || a.folders).map(actions::custom_key).collect();
            actions::menu_order(&cfg.menu_order, actions::ITEM_ORDER, &keys)
        } else {
            let keys: Vec<String> = custom.iter().filter(|a| a.background).map(actions::custom_key).collect();
            actions::menu_order(&cfg.menu_order_bg, actions::BACKGROUND_ORDER, &keys)
        };
        // Sections between separators; empty ones vanish, so separators
        // around entries that don't apply here never double up.
        let mut section = gio::Menu::new();
        for k in &order {
            if k == actions::SEPARATOR {
                if section.n_items() > 0 {
                    menu.append_section(None, &section);
                    section = gio::Menu::new();
                }
            } else if shown(k) {
                if let Some(item) = entries.remove(k) {
                    section.append_item(&item);
                }
            }
        }
        if section.n_items() > 0 {
            menu.append_section(None, &section);
        }
        self.update_action_states();
        let m = gtk::Menu::from_model(&menu);
        popup_context(&m, pane, event);
    }

    /// Windows 11 File Explorer's context menu: for items, a row of
    /// icon buttons (Cut, Copy, Rename, Delete) above the common entries;
    /// for the empty space, Explorer's View, Sort by, Refresh, Paste,
    /// Undo, New and Properties. "Show more options" opens the classic one.
    fn win11_context_menu(self: &Rc<Self>, pane: &Rc<Pane>, event: Option<gdk::Event>, on_item: bool) {
        self.add_win11_menu_actions();
        let sel = pane.selected();
        let on_sel = on_item && !sel.is_empty();
        let m = gtk::Menu::new();
        m.style_context().add_class("voyager-ctx");
        let mut row = 0;
        let put = |row: &mut u32, w: &gtk::MenuItem| {
            m.attach(w, 0, CTX_COLUMNS, *row, *row + 1);
            *row += 1;
        };
        let sep = || gtk::SeparatorMenuItem::new().upcast::<gtk::MenuItem>();
        let icon = crate::icons::own_or;
        if on_sel {
            for (i, (own, system, tip, action)) in [
                ("voyager-cut-symbolic", "edit-cut-symbolic", tr("Cut"), "win.cut"),
                ("voyager-copy-symbolic", "edit-copy-symbolic", tr("Copy"), "win.copy"),
                ("voyager-rename-symbolic", "document-edit-symbolic", tr("Rename"), "win.rename"),
                ("voyager-delete-symbolic", "user-trash-symbolic", tr("Delete"), "win.trash"),
            ]
            .into_iter()
            .enumerate()
            {
                let item = gtk::MenuItem::new();
                item.style_context().add_class("voyager-ctx-button");
                let img = gtk::Image::from_icon_name(Some(icon(own, system)), gtk::IconSize::Menu);
                img.set_pixel_size(16);
                item.add(&img);
                item.set_tooltip_text(Some(tip.as_str()));
                item.set_action_name(Some(action));
                m.attach(&item, i as u32, i as u32 + 1, 0, 1);
            }
            row = 1;
            let all_dirs = sel.iter().all(|r| r.is_dir);
            if all_dirs {
                put(&mut row, &ctx_item(icon("voyager-new-tab-symbolic", "tab-new-symbolic"), &tr("Open in new tab"), Some("win.open-new-tab")));
                put(&mut row, &ctx_item(icon("voyager-new-window-symbolic", "window-new-symbolic"), &tr("Open in new window"), Some("win.open-new-window")));
                if let [r] = sel.as_slice() {
                    let pinned = util::read_bookmarks().iter().any(|(u, _)| *u == r.uri);
                    let (own, label) = if pinned { ("voyager-unpin-symbolic", tr("Unpin from Quick access")) } else { ("voyager-pin-symbolic", tr("Pin to Quick access")) };
                    put(&mut row, &ctx_item(icon(own, "view-pin-symbolic"), &label, Some("win.toggle-pin")));
                }
            } else {
                put(&mut row, &ctx_item(icon("voyager-open-symbolic", "document-open-symbolic"), &tr("Open"), Some("win.open")));
                let with = ctx_item(icon("voyager-open-with-symbolic", "system-run-symbolic"), &tr("Open with"), None);
                with.set_submenu(Some(&gtk::Menu::from_model(&self.open_with_menu(&sel))));
                put(&mut row, &with);
            }
            if util::archiver_command().is_some() {
                if sel.iter().all(|r| util::is_archive(&r.ctype)) {
                    put(&mut row, &ctx_item(icon("voyager-extract-symbolic", "package-x-generic-symbolic"), &tr("Extract All…"), Some("win.extract")));
                }
                put(&mut row, &ctx_item(icon("voyager-compress-symbolic", "package-x-generic-symbolic"), &tr("Compress to ZIP file"), Some("win.compress")));
            }
            put(&mut row, &ctx_item(icon("voyager-copy-path-symbolic", "edit-copy-symbolic"), &tr("Copy as path"), Some("win.copy-as-path")));
            put(&mut row, &ctx_item(icon("voyager-properties-symbolic", "document-properties-symbolic"), &tr("Properties"), Some("win.properties")));
            if all_dirs && sel.len() == 1 {
                put(&mut row, &ctx_item(icon("voyager-terminal-symbolic", "utilities-terminal-symbolic"), &tr("Open in Terminal"), Some("win.terminal")));
            }
        } else {
            let view = gio::Menu::new();
            for (label, action) in [
                (n_("E_xtra Large Icons"), "win.explorer-view::xl"),
                (n_("_Large Icons"), "win.explorer-view::l"),
                (n_("_Medium Icons"), "win.explorer-view::m"),
                (n_("_Small Icons"), "win.explorer-view::s"),
                (n_("L_ist"), "win.explorer-view::list"),
                (n_("_Details"), "win.explorer-view::details"),
            ] {
                view.append(Some(&tr(label)), Some(action));
            }
            let sort = gio::Menu::new();
            sort.append_section(None, &sort_section(false));
            sort.append_section(None, &sort_section(true));
            let order = gio::Menu::new();
            order.append(Some(&tr("_Reversed Order")), Some("win.sort-desc"));
            order.append(Some(&tr("_Folders Before Files")), Some("win.folders-first"));
            sort.append_section(None, &order);
            let new = gio::Menu::new();
            let folder = gio::Menu::new();
            folder.append(Some(&tr("_Folder")), Some("win.new-folder"));
            new.append_section(None, &folder);
            new.append_section(None, &self.templates_menu);
            for (own, system, label, sub) in [
                ("voyager-view-symbolic", "view-grid-symbolic", tr("View"), view),
                ("voyager-sort-symbolic", "view-sort-ascending-symbolic", tr("Sort by"), sort),
            ] {
                let item = ctx_item(icon(own, system), &label, None);
                item.set_submenu(Some(&gtk::Menu::from_model(&sub)));
                put(&mut row, &item);
            }
            put(&mut row, &ctx_item(icon("voyager-refresh-symbolic", "view-refresh-symbolic"), &tr("Refresh"), Some("win.reload")));
            put(&mut row, &sep());
            put(&mut row, &ctx_item(icon("voyager-paste-symbolic", "edit-paste-symbolic"), &tr("Paste"), Some("win.paste")));
            put(&mut row, &ctx_item(icon("voyager-undo-symbolic", "edit-undo-symbolic"), &tr("Undo"), Some("win.undo")));
            put(&mut row, &sep());
            let item = ctx_item(icon("voyager-new-symbolic", "list-add-symbolic"), &tr("New"), None);
            item.set_submenu(Some(&gtk::Menu::from_model(&new)));
            put(&mut row, &item);
            put(&mut row, &sep());
            put(&mut row, &ctx_item(icon("voyager-properties-symbolic", "document-properties-symbolic"), &tr("Properties"), Some("win.properties")));
        }
        put(&mut row, &sep());
        let more = ctx_item(icon("voyager-more-symbolic", "view-more-symbolic"), &tr("Show more options"), None);
        {
            let w = Rc::downgrade(self);
            let pane = pane.clone();
            let event = event.clone();
            more.connect_activate(move |_| {
                let (w, pane, event) = (w.clone(), pane.clone(), event.clone());
                // Once this menu has let go of the pointer.
                glib::idle_add_local_once(move || {
                    if let Some(w) = w.upgrade() {
                        w.classic_context_menu(&pane, event, on_item);
                    }
                });
            });
        }
        put(&mut row, &more);
        self.update_action_states();
        popup_context(&m, pane, event);
    }

    /// The actions only Windows 11's menu has: Copy as path and Pin to
    /// (or Unpin from) Quick access. Added the first time it opens.
    fn add_win11_menu_actions(self: &Rc<Self>) {
        if self.window.lookup_action("copy-as-path").is_some() {
            return;
        }
        self.add("copy-as-path", |w| {
            let Some(p) = w.current_pane() else { return };
            let text = paths_text(&p.selected_uris());
            if !text.is_empty() {
                gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&text);
            }
        });
        // The selected folder (else the open one) in or out of the
        // bookmarks, which are Quick access in the navigation pane.
        self.add("toggle-pin", |w| {
            let Some(p) = w.current_pane() else { return };
            let uri = match p.selected().as_slice() {
                [r] if r.is_dir => r.uri.clone(),
                _ => p.current().uri().to_string(),
            };
            let pinned = util::read_bookmarks().iter().any(|(u, _)| *u == uri);
            let done = if pinned { util::edit_bookmarks(|b| b.retain(|(u, _)| *u != uri)) } else { util::add_bookmark(&uri).map(|_| ()) };
            if let Err(e) = done {
                util::error_dialog(Some(w.window.upcast_ref()), &tr("Could not change Quick access"), &e.to_string());
            }
        });
    }

    /// Runs custom action `target` ("index", or "index/bg" for the menu of the
    /// folder's empty space) on the current tab's selection.
    pub(super) fn run_custom_action(self: &Rc<Self>, target: &str) {
        let (idx, bg) = match target.strip_suffix("/bg") {
            Some(i) => (i, true),
            None => (target, false),
        };
        let (Some(a), Some(p)) = (idx.parse::<usize>().ok().and_then(|i| actions::load().into_iter().nth(i)), self.current_pane()) else { return };
        let Some(dir) = p.current().path() else { return };
        let sel: Vec<std::path::PathBuf> = if bg { vec![] } else { p.selected_files().iter().filter_map(|f| f.path()).collect() };
        let cmd = actions::expand(&a.command, &sel, &dir);
        if let Err(e) = util::spawn_in_dir(&[actions::shell().into(), std::ffi::OsString::from("-c"), cmd], Some(&dir)) {
            util::error_dialog(Some(self.window.upcast_ref()), &fill(&tr("Could not run “{name}”"), &[("name", &a.name)]), &e);
        }
    }
}

/// Opens context menu `m` for `pane`'s view: at the click `event`, or
/// (from the keyboard) over the view.
fn popup_context(m: &gtk::Menu, pane: &Rc<Pane>, event: Option<gdk::Event>) {
    m.set_attach_widget(Some(&pane.active_view()));
    m.show_all();
    match event {
        // A right-click in a column of the columns view that's gone
        // since (it led to another folder): at the pointer, in the view.
        Some(e) if e.window().is_some_and(|w| w.is_destroyed()) => {
            let view = pane.active_view();
            let pointer = view.display().default_seat().and_then(|s| s.pointer());
            match (view.window(), pointer) {
                (Some(win), Some(ptr)) if e.event_type() == gdk::EventType::ButtonPress => {
                    // The same click, moved to the view (GTK wants the
                    // click that opened a menu).
                    let (_, x, y, _) = win.device_position(&ptr);
                    let mut click = e.clone();
                    unsafe {
                        let b = glib::translate::ToGlibPtrMut::<*mut gdk::ffi::GdkEvent>::to_glib_none_mut(&mut click).0 as *mut gdk::ffi::GdkEventButton;
                        if !(*b).window.is_null() {
                            glib::gobject_ffi::g_object_unref((*b).window as *mut _);
                        }
                        (*b).window = glib::translate::ToGlibPtr::<*mut gdk::ffi::GdkWindow>::to_glib_full(&win);
                        (*b).x = x as f64;
                        (*b).y = y as f64;
                    }
                    m.popup_at_pointer(Some(&click));
                }
                _ => m.popup_at_widget(&view, gdk::Gravity::Center, gdk::Gravity::NorthWest, None),
            }
        }
        Some(e) => m.popup_at_pointer(Some(&e)),
        None => m.popup_at_widget(&pane.active_view(), gdk::Gravity::Center, gdk::Gravity::NorthWest, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_as_path_quotes_each_path_on_its_own_line() {
        let uris = ["file:///home/me/a%20b.txt".to_string(), "file:///tmp/dir".to_string(), "smb://server/share/x".to_string()];
        assert_eq!(paths_text(&uris), "\"/home/me/a b.txt\"\n\"/tmp/dir\"\n\"smb://server/share/x\"");
        assert_eq!(paths_text(&[]), "");
    }
}

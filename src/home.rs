//! Windows 11 Explorer's Home page, opened from Home in the navigation
//! pane: Quick access (the pinned folders as tiles) and Recent (the files
//! used last, from GTK's recent files list, as a Details list).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gio::prelude::*;
use gtk::prelude::*;

use crate::config;
use crate::i18n::tr;
use crate::sidebar::QuickItem;
use crate::util;

/// The Home page's location, handled inside Voyager as computer:/// is.
pub const HOME_PAGE_URI: &str = "voyager-home:///";

/// How many recent files the page lists, as Explorer.
const MAX_RECENT: usize = 20;

/// Whether Home in the navigation pane opens the Home page: Windows 11's
/// look with the explorer layout (else it opens the home folder).
pub fn enabled() -> bool {
    crate::sidebar::explorer_layout() && config::with(|s| s.look != "system")
}

pub fn is_home_page(f: &gio::File) -> bool {
    f.uri() == HOME_PAGE_URI
}

/// What the page asks of its pane.
pub enum Request {
    /// Go to a folder.
    Open(gio::File),
    OpenTab(gio::File),
    /// Open a file with its default application.
    Launch(crate::pane::RowInfo),
    /// Go to a file's folder and select it.
    Reveal(gio::File),
}

type Handler = Rc<dyn Fn(Request)>;

// The recent list's columns.
const C_ICON: u32 = 0;
const C_NAME: u32 = 1;
const C_DATE: u32 = 2;
const C_LOCATION: u32 = 3;
const C_URI: u32 = 4;
const C_TYPE: u32 = 5;

/// A recent file, as the page lists it.
#[derive(Clone, Debug, PartialEq)]
struct Recent {
    uri: String,
    name: String,
    ctype: String,
    /// When it was used last (seconds since 1970).
    used: i64,
}

/// The recent files to list: newest first, each once, at most MAX_RECENT
/// of those `keep` says yes to (local files that still exist).
fn pick_recent(mut all: Vec<Recent>, keep: impl Fn(&Recent) -> bool) -> Vec<Recent> {
    all.sort_by_key(|r| std::cmp::Reverse(r.used));
    let mut out: Vec<Recent> = vec![];
    for r in all {
        if out.len() == MAX_RECENT {
            break;
        }
        if out.iter().any(|o| o.uri == r.uri) || !keep(&r) {
            continue;
        }
        out.push(r);
    }
    out
}

/// A file's folder as the File location column shows it: the home
/// folder as "~".
fn location_text(folder: &std::path::Path, home: &std::path::Path) -> String {
    match folder.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.to_string_lossy()),
        Err(_) => folder.to_string_lossy().to_string(),
    }
}

pub struct HomePage {
    pub widget: gtk::ScrolledWindow,
    handler: RefCell<Option<Handler>>,
    quick: gtk::FlowBox,
    quick_items: RefCell<Vec<QuickItem>>,
    recent: gtk::ListStore,
    recent_view: gtk::TreeView,
    count: Cell<usize>,
}

impl HomePage {
    pub fn new() -> Rc<Self> {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.set_border_width(12);
        let widget = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        widget.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        widget.style_context().add_class("voyager-home");
        widget.add(&content);

        let quick = gtk::FlowBox::new();
        quick.style_context().add_class("voyager-home-tiles");
        quick.set_selection_mode(gtk::SelectionMode::Single);
        quick.set_activate_on_single_click(false);
        quick.set_homogeneous(true);
        quick.set_min_children_per_line(1);
        quick.set_max_children_per_line(40);
        quick.set_column_spacing(4);
        quick.set_row_spacing(4);
        quick.set_halign(gtk::Align::Start);
        quick.set_valign(gtk::Align::Start);
        content.pack_start(&group(&tr("Quick access"), &quick), false, false, 0);

        let recent = gtk::ListStore::new(&[gio::Icon::static_type(), String::static_type(), String::static_type(), String::static_type(), String::static_type(), String::static_type()]);
        let recent_view = gtk::TreeView::with_model(&recent);
        recent_view.style_context().add_class("voyager-home-recent");
        recent_view.set_headers_visible(true);
        recent_view.set_enable_search(false);
        recent_view.set_hexpand(true);
        {
            let col = gtk::TreeViewColumn::new();
            col.set_title(&tr("Name"));
            col.set_resizable(true);
            col.set_expand(true);
            col.set_min_width(240);
            let pix = gtk::CellRendererPixbuf::new();
            pix.set_padding(4, 0);
            CellLayoutExt::pack_start(&col, &pix, false);
            CellLayoutExt::add_attribute(&col, &pix, "gicon", C_ICON as i32);
            let text = gtk::CellRendererText::new();
            text.set_ellipsize(pango::EllipsizeMode::End);
            CellLayoutExt::pack_start(&col, &text, true);
            CellLayoutExt::add_attribute(&col, &text, "text", C_NAME as i32);
            recent_view.append_column(&col);
        }
        // TRANSLATORS: a column of the Home page's Recent list, as in Windows Explorer.
        for (title, c, width) in [(tr("Date accessed"), C_DATE, 150), (tr("File location"), C_LOCATION, 280)] {
            let text = gtk::CellRendererText::new();
            text.set_ellipsize(pango::EllipsizeMode::End);
            let col = gtk::TreeViewColumn::new();
            col.set_title(&title);
            col.set_resizable(true);
            col.set_min_width(width);
            CellLayoutExt::pack_start(&col, &text, true);
            CellLayoutExt::add_attribute(&col, &text, "text", c as i32);
            recent_view.append_column(&col);
        }
        content.pack_start(&group(&tr("Recent"), &recent_view), false, false, 0);

        let this = Rc::new(HomePage { widget, handler: RefCell::new(None), quick, quick_items: RefCell::new(vec![]), recent, recent_view, count: Cell::new(0) });
        this.connect_quick();
        this.connect_recent();
        if let Some(m) = gtk::RecentManager::default() {
            let w = Rc::downgrade(&this);
            m.connect_changed(move |_| {
                if let Some(s) = w.upgrade() {
                    if s.widget.is_mapped() {
                        s.refresh_recent();
                    }
                }
            });
        }
        this.widget.show_all();
        this
    }

    pub fn set_handler(&self, f: impl Fn(Request) + 'static) {
        *self.handler.borrow_mut() = Some(Rc::new(f));
    }

    fn request(&self, r: Request) {
        let h = self.handler.borrow().clone();
        if let Some(h) = h {
            h(r);
        }
    }

    /// How many items it shows (the status bar's number).
    pub fn count(&self) -> usize {
        self.count.get()
    }

    pub fn refresh(self: &Rc<Self>) {
        self.refresh_quick();
        self.refresh_recent();
    }

    fn update_count(&self) {
        self.count.set(self.quick_items.borrow().len() + self.recent.iter_n_children(None) as usize);
    }

    fn window(&self) -> Option<gtk::Window> {
        self.widget.toplevel().and_downcast::<gtk::Window>()
    }

    fn properties(&self, f: gio::File) {
        if let Some(w) = self.window() {
            crate::props::show(&w, vec![f]);
        }
    }

    // ------------------------------------------------------------ quick access

    fn refresh_quick(&self) {
        for c in self.quick.children() {
            self.quick.remove(&c);
        }
        let items = crate::sidebar::quick_access();
        for item in &items {
            self.quick.add(&tile(item));
        }
        *self.quick_items.borrow_mut() = items;
        self.quick.show_all();
        self.update_count();
    }

    fn quick_file(&self, child: &gtk::FlowBoxChild) -> Option<(gio::File, Option<String>)> {
        self.quick_items.borrow().get(child.index() as usize).map(|i| (i.file.clone(), i.bookmark.clone()))
    }

    fn connect_quick(self: &Rc<Self>) {
        let w = Rc::downgrade(self);
        self.quick.connect_child_activated(move |_, child| {
            let Some(s) = w.upgrade() else { return };
            if let Some((f, _)) = s.quick_file(child) {
                s.request(Request::Open(f));
            }
        });
        let w = Rc::downgrade(self);
        self.quick.connect_button_press_event(move |fb, e| {
            if e.button() != 3 {
                return glib::Propagation::Proceed;
            }
            let (x, y) = e.position();
            let Some(child) = fb.child_at_pos(x as i32, y as i32) else { return glib::Propagation::Proceed };
            fb.select_child(&child);
            let Some(s) = w.upgrade() else { return glib::Propagation::Proceed };
            let Some((f, bookmark)) = s.quick_file(&child) else { return glib::Propagation::Proceed };
            let menu = gtk::Menu::new();
            let add = |label: &str, act: Box<dyn Fn()>| {
                let item = gtk::MenuItem::with_mnemonic(&tr(label));
                item.connect_activate(move |_| act());
                menu.append(&item);
            };
            let (s1, f1) = (s.clone(), f.clone());
            add("_Open", Box::new(move || s1.request(Request::Open(f1.clone()))));
            let (s1, f1) = (s.clone(), f.clone());
            add("Open in New _Tab", Box::new(move || s1.request(Request::OpenTab(f1.clone()))));
            if let Some(uri) = bookmark {
                menu.append(&gtk::SeparatorMenuItem::new());
                let s1 = Rc::downgrade(&s);
                add(
                    "Unpin from _Quick access",
                    Box::new(move || {
                        let _ = util::edit_bookmarks(|b| b.retain(|(u, _)| *u != uri));
                        crate::sidebar::refresh_all();
                        if let Some(s) = s1.upgrade() {
                            s.refresh_quick();
                        }
                    }),
                );
            }
            menu.append(&gtk::SeparatorMenuItem::new());
            let (s1, f1) = (s.clone(), f.clone());
            add("_Properties", Box::new(move || s1.properties(f1.clone())));
            menu.show_all();
            menu.popup_at_pointer(Some(e));
            glib::Propagation::Stop
        });
    }

    // ------------------------------------------------------------------ recent

    fn refresh_recent(&self) {
        let all: Vec<Recent> = gtk::RecentManager::default()
            .map(|m| m.items())
            .unwrap_or_default()
            .into_iter()
            .filter(|i| i.is_local())
            .map(|i| {
                let visited = i.visited();
                Recent { uri: i.uri().map(|s| s.to_string()).unwrap_or_default(), name: i.display_name().map(|s| s.to_string()).unwrap_or_default(), ctype: i.mime_type().map(|s| s.to_string()).unwrap_or_default(), used: if visited > 0 { visited } else { i.modified() } }
            })
            .collect();
        let picked = pick_recent(all, |r| gio::File::for_uri(&r.uri).path().is_some_and(|p| p.exists()));
        let home = glib::home_dir();
        self.recent.clear();
        for r in picked {
            let f = gio::File::for_uri(&r.uri);
            let folder = f.path().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default();
            let ctype = gio::content_type_from_mime_type(&r.ctype).map(|c| c.to_string()).unwrap_or_else(|| r.ctype.clone());
            let icon = crate::icons::styled_icon(&gio::content_type_get_icon(&ctype));
            let name = if r.name.is_empty() { util::display_name(&f) } else { r.name.clone() };
            self.recent.insert_with_values(
                None,
                &[(C_ICON, &icon), (C_NAME, &name), (C_DATE, &util::format_time_windows(r.used)), (C_LOCATION, &location_text(&folder, &home)), (C_URI, &r.uri), (C_TYPE, &ctype)],
            );
        }
        self.update_count();
    }

    fn recent_at(&self, path: &gtk::TreePath) -> Option<(String, String)> {
        let it = self.recent.iter(path)?;
        let uri = self.recent.value(&it, C_URI as i32).get::<String>().unwrap_or_default();
        let ctype = self.recent.value(&it, C_TYPE as i32).get::<String>().unwrap_or_default();
        Some((uri, ctype))
    }

    fn launch(&self, uri: &str, ctype: &str) {
        let f = gio::File::for_uri(uri);
        let size = f.query_info("standard::size", gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE).map(|i| i.size() as u64).unwrap_or(0);
        self.request(Request::Launch(crate::pane::RowInfo { uri: uri.to_string(), name: util::display_name(&f), is_dir: false, ctype: ctype.to_string(), size, orig: String::new() }));
    }

    fn connect_recent(self: &Rc<Self>) {
        let w = Rc::downgrade(self);
        self.recent_view.connect_row_activated(move |_, path, _| {
            let Some(s) = w.upgrade() else { return };
            if let Some((uri, ctype)) = s.recent_at(path) {
                s.launch(&uri, &ctype);
            }
        });
        let w = Rc::downgrade(self);
        self.recent_view.connect_button_press_event(move |view, e| {
            if e.button() != 3 {
                return glib::Propagation::Proceed;
            }
            let (x, y) = e.position();
            let Some((Some(path), _, _, _)) = view.path_at_pos(x as i32, y as i32) else { return glib::Propagation::Proceed };
            view.selection().select_path(&path);
            let Some(s) = w.upgrade() else { return glib::Propagation::Proceed };
            let Some((uri, ctype)) = s.recent_at(&path) else { return glib::Propagation::Proceed };
            let menu = gtk::Menu::new();
            let add = |label: &str, act: Box<dyn Fn()>| {
                let item = gtk::MenuItem::with_mnemonic(&tr(label));
                item.connect_activate(move |_| act());
                menu.append(&item);
            };
            let (s1, u1, c1) = (s.clone(), uri.clone(), ctype.clone());
            add("_Open", Box::new(move || s1.launch(&u1, &c1)));
            let (s1, u1) = (s.clone(), uri.clone());
            add("Open file _location", Box::new(move || s1.request(Request::Reveal(gio::File::for_uri(&u1)))));
            menu.append(&gtk::SeparatorMenuItem::new());
            let (s1, u1) = (Rc::downgrade(&s), uri.clone());
            add(
                "Remove from _list",
                Box::new(move || {
                    let _ = gtk::RecentManager::default().map(|m| m.remove_item(&u1));
                    if let Some(s) = s1.upgrade() {
                        s.refresh_recent();
                    }
                }),
            );
            menu.append(&gtk::SeparatorMenuItem::new());
            let (s1, u1) = (s.clone(), uri.clone());
            add("_Properties", Box::new(move || s1.properties(gio::File::for_uri(&u1))));
            menu.show_all();
            menu.popup_at_pointer(Some(e));
            glib::Propagation::Stop
        });
    }
}

/// A group of the page with Explorer's heading: a chevron and the title,
/// clicked to fold the group.
fn group(title: &str, body: &impl IsA<gtk::Widget>) -> gtk::Box {
    let bx = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let head = gtk::Button::new();
    head.set_relief(gtk::ReliefStyle::None);
    head.set_focus_on_click(false);
    head.set_halign(gtk::Align::Start);
    head.style_context().add_class("voyager-home-heading");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let chevron = gtk::Image::from_icon_name(Some(crate::icons::styled("pan-down-symbolic")), gtk::IconSize::Menu);
    chevron.set_pixel_size(12);
    row.pack_start(&chevron, false, false, 0);
    let label = gtk::Label::new(Some(title));
    label.style_context().add_class("voyager-home-title");
    row.pack_start(&label, false, false, 0);
    head.add(&row);
    let revealer = gtk::Revealer::new();
    revealer.set_transition_type(gtk::RevealerTransitionType::None);
    revealer.set_reveal_child(true);
    revealer.add(body);
    {
        let revealer = revealer.clone();
        head.connect_clicked(move |_| {
            let open = !revealer.reveals_child();
            revealer.set_reveal_child(open);
            chevron.set_from_icon_name(Some(crate::icons::styled(if open { "pan-down-symbolic" } else { "pan-end-symbolic" })), gtk::IconSize::Menu);
            chevron.set_pixel_size(12);
        });
    }
    bx.pack_start(&head, false, false, 0);
    bx.pack_start(&revealer, false, false, 0);
    bx
}

/// A Quick access tile: the folder's icon, its name, and "Stored locally"
/// with the pin.
fn tile(item: &QuickItem) -> gtk::Box {
    let tile = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    tile.set_size_request(230, 64);
    tile.style_context().add_class("voyager-home-tile");
    let icon = item.file.query_info("standard::icon", gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE).ok().and_then(|i| i.icon());
    let img = match icon {
        Some(i) => gtk::Image::from_gicon(&crate::icons::styled_icon(&i), gtk::IconSize::Dialog),
        None => gtk::Image::from_icon_name(Some(crate::icons::styled("folder")), gtk::IconSize::Dialog),
    };
    img.set_pixel_size(48);
    img.set_valign(gtk::Align::Center);
    tile.pack_start(&img, false, false, 0);
    let col = gtk::Box::new(gtk::Orientation::Vertical, 2);
    col.set_valign(gtk::Align::Center);
    let name = gtk::Label::new(Some(&item.label));
    name.set_xalign(0.0);
    name.set_ellipsize(pango::EllipsizeMode::End);
    col.pack_start(&name, false, false, 0);
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let where_ = if item.file.is_native() { tr("Stored locally") } else { util::pretty_location(&item.file) };
    let sub = gtk::Label::new(Some(&where_));
    sub.set_xalign(0.0);
    sub.set_ellipsize(pango::EllipsizeMode::End);
    sub.style_context().add_class("voyager-home-sub");
    line.pack_start(&sub, false, false, 0);
    let pin = gtk::Image::from_icon_name(Some(crate::icons::styled("view-pin-symbolic")), gtk::IconSize::Menu);
    pin.set_pixel_size(12);
    pin.style_context().add_class("voyager-home-sub");
    line.pack_start(&pin, false, false, 0);
    col.pack_start(&line, false, false, 0);
    tile.pack_start(&col, true, true, 0);
    tile.set_tooltip_text(Some(&util::pretty_location(&item.file)));
    tile
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(uri: &str, used: i64) -> Recent {
        Recent { uri: uri.into(), name: String::new(), ctype: String::new(), used }
    }

    #[test]
    fn recent_newest_first_each_once_at_most_twenty() {
        let got = pick_recent(vec![r("file:///a", 1), r("file:///b", 3), r("file:///a", 2)], |_| true);
        assert_eq!(got.iter().map(|r| r.uri.as_str()).collect::<Vec<_>>(), ["file:///b", "file:///a"]);
        assert_eq!(got[1].used, 2);
        let many: Vec<Recent> = (0..30).map(|i| r(&format!("file:///{i}"), i)).collect();
        let got = pick_recent(many, |r| r.uri != "file:///29");
        assert_eq!(got.len(), MAX_RECENT);
        assert_eq!(got[0].uri, "file:///28");
    }

    #[test]
    fn locations_under_home_start_with_a_tilde() {
        let home = std::path::Path::new("/home/u");
        assert_eq!(location_text(std::path::Path::new("/home/u"), home), "~");
        assert_eq!(location_text(std::path::Path::new("/home/u/Downloads"), home), "~/Downloads");
        assert_eq!(location_text(std::path::Path::new("/etc"), home), "/etc");
    }

    #[test]
    fn home_page_is_its_own_location() {
        assert!(is_home_page(&gio::File::for_uri(HOME_PAGE_URI)));
        assert!(!is_home_page(&gio::File::for_path(glib::home_dir())));
    }
}

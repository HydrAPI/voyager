//! The folder tree of Explorer's navigation pane: drives, File System and
//! network places under This PC and Network open like folders, and so do
//! the folders in them, to any depth.
//!
//! What's open is kept for the session, for every window at once. A
//! folder's subfolders are read in the background the first time it's
//! opened, and kept up to date with a file monitor while it stays open.
//! Until a folder has been read it shows a chevron; once it's known to
//! have no subfolders the chevron goes.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gio::prelude::*;

/// At most this many subfolders are listed under a folder, then a "…" row.
pub const MAX_CHILDREN: usize = 500;

/// Entries read from a folder at most, folders or not: a folder with a
/// hundred thousand files doesn't stall the tree.
const MAX_READ: usize = 20_000;

/// A subfolder, as read from its parent.
#[derive(Clone, Debug, PartialEq)]
pub struct Child {
    pub name: String,
    pub uri: String,
    pub hidden: bool,
}

/// The subfolders to list: hidden ones only if hidden files are shown,
/// sorted by name ignoring case, at most `MAX_CHILDREN` of them. The flag
/// says whether some were left out.
pub fn visible_children(all: &[Child], show_hidden: bool) -> (Vec<Child>, bool) {
    let mut v: Vec<Child> = all.iter().filter(|c| show_hidden || !c.hidden).cloned().collect();
    v.sort_by_cached_key(|c| (c.name.to_lowercase(), c.name.clone()));
    let more = v.len() > MAX_CHILDREN;
    v.truncate(MAX_CHILDREN);
    (v, more)
}

/// Whether `uri` is `parent` or somewhere inside it.
fn is_under(uri: &str, parent: &str) -> bool {
    if uri == parent {
        return true;
    }
    if parent.ends_with('/') {
        uri.starts_with(parent)
    } else {
        uri.strip_prefix(parent).is_some_and(|rest| rest.starts_with('/'))
    }
}

/// The open folders of the tree.
#[derive(Default, Debug)]
pub struct Expanded(HashSet<String>);

impl Expanded {
    pub fn is_open(&self, uri: &str) -> bool {
        self.0.contains(uri)
    }

    pub fn open(&mut self, uri: &str) {
        self.0.insert(uri.to_string());
    }

    /// Folds `uri` and every open folder inside it (they're out of sight),
    /// and returns them all.
    pub fn close(&mut self, uri: &str) -> Vec<String> {
        let gone: Vec<String> = self.0.iter().filter(|u| is_under(u, uri)).cloned().collect();
        for u in &gone {
            self.0.remove(u);
        }
        gone
    }

    /// Opens or folds `uri`; true if it's open now.
    pub fn toggle(&mut self, uri: &str) -> bool {
        if self.is_open(uri) {
            self.close(uri);
            false
        } else {
            self.open(uri);
            true
        }
    }
}

#[derive(Default)]
struct State {
    expanded: Expanded,
    /// The subfolders read so far, by folder.
    children: HashMap<String, Vec<Child>>,
    /// Folders being read, and whether they changed meanwhile (read again).
    loading: HashMap<String, bool>,
    /// Folders known to have no subfolders.
    empty: HashSet<String>,
    monitors: HashMap<String, gio::FileMonitor>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn is_open(uri: &str) -> bool {
    STATE.with(|s| s.borrow().expanded.is_open(uri))
}

/// False once the folder was read and has no subfolders.
pub fn may_have_children(uri: &str) -> bool {
    STATE.with(|s| !s.borrow().empty.contains(uri))
}

/// The folder's subfolders, if they've been read; if not, they're read
/// now (and the side panes refreshed when they're in).
pub fn children(uri: &str) -> Option<Vec<Child>> {
    let have = STATE.with(|s| s.borrow().children.get(uri).cloned());
    if have.is_none() {
        load(uri);
    }
    have
}

/// Opens or folds a folder of the tree, in every window.
pub fn toggle(uri: &str) {
    let open = STATE.with(|s| s.borrow_mut().expanded.toggle(uri));
    if open {
        load(uri);
    } else {
        forget_closed();
    }
    super::refresh_all();
}

/// Drops what's kept for folders that aren't open any more: their
/// monitors, and their subfolders (read afresh when opened again).
fn forget_closed() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { expanded, children, monitors, .. } = &mut *s;
        children.retain(|u, _| expanded.is_open(u));
        monitors.retain(|u, _| expanded.is_open(u));
    });
}

/// Reads the folder's subfolders in the background.
fn load(uri: &str) {
    let busy = STATE.with(|s| {
        let mut s = s.borrow_mut();
        match s.loading.get_mut(uri) {
            Some(dirty) => {
                *dirty = true;
                true
            }
            None => {
                s.loading.insert(uri.to_string(), false);
                false
            }
        }
    });
    if busy {
        return;
    }
    let uri = uri.to_string();
    let attrs = "standard::name,standard::type,standard::is-hidden,standard::is-backup";
    gio::File::for_uri(&uri).enumerate_children_async(
        attrs,
        gio::FileQueryInfoFlags::NONE,
        glib::Priority::LOW,
        gio::Cancellable::NONE,
        move |r| match r {
            Ok(en) => next_batch(uri, en, vec![], 0),
            // A share that isn't mounted yet may well have folders.
            Err(e) => loaded(&uri, vec![], !e.matches(gio::IOErrorEnum::NotMounted)),
        },
    );
}

fn next_batch(uri: String, en: gio::FileEnumerator, mut acc: Vec<Child>, read: usize) {
    let en2 = en.clone();
    en.next_files_async(200, glib::Priority::LOW, gio::Cancellable::NONE, move |r| {
        let infos = r.unwrap_or_default();
        let done = infos.is_empty() || read + infos.len() >= MAX_READ;
        let n = infos.len();
        for info in infos {
            if info.file_type() != gio::FileType::Directory {
                continue;
            }
            let name = info.name().to_string_lossy().to_string();
            let hidden = info.is_hidden() || info.is_backup() || name.starts_with('.');
            let uri = en2.child(&info).uri().to_string();
            acc.push(Child { name: info.display_name().to_string(), uri, hidden });
        }
        if done {
            en2.close_async(glib::Priority::LOW, gio::Cancellable::NONE, |_| {});
            loaded(&uri, acc, true);
        } else {
            next_batch(uri, en2, acc, read + n);
        }
    });
}

/// The folder's subfolders are in: shown, watched while it's open, and
/// read again if it changed meanwhile.
fn loaded(uri: &str, kids: Vec<Child>, known: bool) {
    let again = STATE.with(|s| {
        let mut s = s.borrow_mut();
        if kids.is_empty() && known {
            s.empty.insert(uri.to_string());
        } else {
            s.empty.remove(uri);
        }
        let open = s.expanded.is_open(uri);
        if open {
            s.children.insert(uri.to_string(), kids);
        }
        let dirty = s.loading.remove(uri).unwrap_or(false);
        if open && !s.monitors.contains_key(uri) {
            if let Ok(m) = gio::File::for_uri(uri).monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE) {
                let u = uri.to_string();
                m.connect_changed(move |_, _, _, ev| {
                    use gio::FileMonitorEvent as E;
                    if matches!(ev, E::Created | E::Deleted | E::MovedIn | E::MovedOut | E::Renamed) && is_open(&u) {
                        load(&u);
                    }
                });
                s.monitors.insert(uri.to_string(), m);
            }
        }
        dirty && open
    });
    if again {
        load(uri);
    }
    super::refresh_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child(name: &str, hidden: bool) -> Child {
        Child { name: name.into(), uri: format!("file:///x/{name}"), hidden }
    }

    #[test]
    fn children_sorted_ignoring_case() {
        let all = vec![child("beta", false), child("Alpha", false), child("gamma", false), child("Beta2", false)];
        let (v, more) = visible_children(&all, false);
        let names: Vec<&str> = v.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "beta", "Beta2", "gamma"]);
        assert!(!more);
    }

    #[test]
    fn hidden_children_only_when_shown() {
        let all = vec![child(".config", true), child("Documents", false)];
        let (v, _) = visible_children(&all, false);
        assert_eq!(v.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Documents"]);
        let (v, _) = visible_children(&all, true);
        assert_eq!(v.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), [".config", "Documents"]);
    }

    #[test]
    fn children_capped() {
        let all: Vec<Child> = (0..MAX_CHILDREN + 3).map(|i| child(&format!("d{i:04}"), false)).collect();
        let (v, more) = visible_children(&all, false);
        assert_eq!(v.len(), MAX_CHILDREN);
        assert!(more);
        assert_eq!(v[0].name, "d0000");
        let (v, more) = visible_children(&all[..MAX_CHILDREN], false);
        assert_eq!(v.len(), MAX_CHILDREN);
        assert!(!more);
    }

    #[test]
    fn closing_folds_the_folders_inside_only() {
        let mut e = Expanded::default();
        for u in ["file:///home", "file:///home/a", "file:///home/a/b", "file:///homework", "file:///srv"] {
            e.open(u);
        }
        let mut gone = e.close("file:///home");
        gone.sort();
        assert_eq!(gone, ["file:///home", "file:///home/a", "file:///home/a/b"]);
        assert!(e.is_open("file:///homework"));
        assert!(e.is_open("file:///srv"));
        assert!(!e.is_open("file:///home/a"));
    }

    #[test]
    fn closing_the_root_folds_everything_under_it() {
        let mut e = Expanded::default();
        e.open("file:///");
        e.open("file:///usr");
        e.open("smb://server/share");
        e.close("file:///");
        assert!(!e.is_open("file:///usr"));
        assert!(e.is_open("smb://server/share"));
    }

    #[test]
    fn toggle_opens_then_folds() {
        let mut e = Expanded::default();
        assert!(e.toggle("file:///a"));
        assert!(e.is_open("file:///a"));
        e.open("file:///a/b");
        assert!(!e.toggle("file:///a"));
        assert!(!e.is_open("file:///a"));
        assert!(!e.is_open("file:///a/b"));
    }
}

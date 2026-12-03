//! The member list: virtualised rows, authorized-first ordering, search, and the
//! switch that the toggle acts on.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

use crate::models::Member;

type Toggle = Box<dyn Fn(gtk::Switch, Member, bool)>;

/// How the member list is ordered. Authorization is deliberately not a key:
/// sorting by it made rows jump out from under the cursor on every toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMode {
    #[default]
    Name,
    Ip,
    LastSeen,
}

impl SortMode {
    fn compare(self, a: &Member, b: &Member) -> std::cmp::Ordering {
        let by_name = || {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
                .then_with(|| a.node_id().cmp(b.node_id()))
        };
        match self {
            Self::Name => by_name(),
            Self::Ip => match (first_ip(a), first_ip(b)) {
                (Some(a), Some(b)) => a.cmp(&b).then_with(by_name),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => by_name(),
            },
            Self::LastSeen => b
                .last_seen_millis()
                .unwrap_or(0)
                .cmp(&a.last_seen_millis().unwrap_or(0))
                .then_with(by_name),
        }
    }
}

fn first_ip(member: &Member) -> Option<std::net::IpAddr> {
    member
        .ip_assignments()
        .iter()
        .find_map(|address| address.parse().ok())
}
type Copy = Box<dyn Fn(String)>;

pub struct MemberList {
    scrolled: gtk::ScrolledWindow,
    store: gio::ListStore,
    search: gtk::SearchEntry,
    search_bar: gtk::SearchBar,
    search_button: gtk::ToggleButton,
    filter: gtk::CustomFilter,
    sorter: gtk::CustomSorter,
    sort_mode: Rc<std::cell::Cell<SortMode>>,
    on_toggle: Rc<RefCell<Option<Toggle>>>,
    on_copy: Rc<RefCell<Option<Copy>>>,
}

impl Default for MemberList {
    fn default() -> Self {
        Self::new()
    }
}

impl MemberList {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let query: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

        let filter = {
            let query = query.clone();
            gtk::CustomFilter::new(move |object| {
                let needle = query.borrow().trim().to_lowercase();
                if needle.is_empty() {
                    return true;
                }
                match member_of(object) {
                    Some(member) => {
                        member.display_name().to_lowercase().contains(&needle)
                            || member.node_id().to_lowercase().contains(&needle)
                    }
                    None => false,
                }
            })
        };

        let sort_mode: Rc<std::cell::Cell<SortMode>> =
            Rc::new(std::cell::Cell::new(SortMode::default()));
        let sorter = {
            let sort_mode = sort_mode.clone();
            gtk::CustomSorter::new(move |a, b| {
                let (Some(a), Some(b)) = (member_of(a), member_of(b)) else {
                    return gtk::Ordering::Equal;
                };
                match sort_mode.get().compare(&a, &b) {
                    std::cmp::Ordering::Less => gtk::Ordering::Smaller,
                    std::cmp::Ordering::Equal => gtk::Ordering::Equal,
                    std::cmp::Ordering::Greater => gtk::Ordering::Larger,
                }
            })
        };

        let filtered = gtk::FilterListModel::new(Some(store.clone()), Some(filter.clone()));
        let sorted = gtk::SortListModel::new(Some(filtered), Some(sorter.clone()));
        let selection = gtk::NoSelection::new(Some(sorted));

        let on_toggle: Rc<RefCell<Option<Toggle>>> = Rc::new(RefCell::new(None));
        let on_copy: Rc<RefCell<Option<Copy>>> = Rc::new(RefCell::new(None));

        let factory = gtk::SignalListItemFactory::new();
        {
            let on_toggle = on_toggle.clone();
            let on_copy = on_copy.clone();
            factory.connect_bind(move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                    return;
                };
                let Some(object) = item.item() else { return };
                let Some(member) = member_of(&object) else {
                    return;
                };

                let row = build_row(&member, on_toggle.clone(), on_copy.clone());
                item.set_child(Some(&row));
            });
        }

        let list_view = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .show_separators(false)
            .single_click_activate(false)
            .build();

        let scrolled = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&list_view)
            .build();

        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some("Search members"));
        search.set_hexpand(true);

        let search_bar = gtk::SearchBar::new();
        search_bar.set_child(Some(&search));
        search_bar.connect_entry(&search);
        search_bar.set_search_mode(false);

        let search_button = gtk::ToggleButton::builder()
            .icon_name("system-search-symbolic")
            .tooltip_text("Search members")
            .build();
        search_button.add_css_class("flat");
        search_button
            .bind_property("active", &search_bar, "search-mode-enabled")
            .flags(glib::BindingFlags::BIDIRECTIONAL | glib::BindingFlags::SYNC_CREATE)
            .build();

        {
            let query = query.clone();
            let filter = filter.clone();
            let search_bar = search_bar.clone();
            search.connect_search_changed(move |entry| {
                *query.borrow_mut() = entry.text().to_string();
                filter.changed(gtk::FilterChange::Different);
                search_bar.set_search_mode(!entry.text().is_empty());
            });
        }

        Self {
            scrolled,
            store,
            search,
            search_bar,
            search_button,
            filter,
            sorter,
            sort_mode,
            on_toggle,
            on_copy,
        }
    }

    pub fn widget(&self) -> gtk::ScrolledWindow {
        self.scrolled.clone()
    }

    pub fn search_bar(&self) -> gtk::SearchBar {
        self.search_bar.clone()
    }

    pub fn search_button(&self) -> gtk::ToggleButton {
        self.search_button.clone()
    }

    pub fn search_entry(&self) -> gtk::SearchEntry {
        self.search.clone()
    }

    pub fn len(&self) -> usize {
        self.store.n_items() as usize
    }

    pub fn is_empty(&self) -> bool {
        self.store.n_items() == 0
    }

    pub fn on_toggle(&self, callback: impl Fn(gtk::Switch, Member, bool) + 'static) {
        *self.on_toggle.borrow_mut() = Some(Box::new(callback));
    }

    pub fn set_sort_mode(&self, mode: SortMode) {
        self.sort_mode.set(mode);
        self.sorter.changed(gtk::SorterChange::Different);
    }

    /// Called with the copied address, for user feedback.
    pub fn on_copy(&self, callback: impl Fn(String) + 'static) {
        *self.on_copy.borrow_mut() = Some(Box::new(callback));
    }

    pub fn set_members(&self, members: Vec<Member>) {
        self.store.remove_all();
        for member in members {
            self.store.append(&glib::BoxedAnyObject::new(member));
        }
        self.filter.changed(gtk::FilterChange::Different);
    }

    /// Re-render from the server's copy after a successful toggle.
    pub fn replace(&self, member: &Member) {
        for index in 0..self.store.n_items() {
            let Some(object) = self.store.item(index) else {
                continue;
            };
            let same = member_of(&object)
                .map(|existing| existing.node_id() == member.node_id())
                .unwrap_or(false);
            if same {
                self.store
                    .splice(index, 1, &[glib::BoxedAnyObject::new(member.clone())]);
                return;
            }
        }
    }
}

fn member_of(object: &glib::Object) -> Option<Member> {
    object
        .downcast_ref::<glib::BoxedAnyObject>()
        .map(|boxed| boxed.borrow::<Member>().clone())
}

fn build_row(
    member: &Member,
    on_toggle: Rc<RefCell<Option<Toggle>>>,
    on_copy: Rc<RefCell<Option<Copy>>>,
) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.set_margin_top(8);
    row.set_margin_bottom(8);
    row.set_margin_start(12);
    row.set_margin_end(12);

    let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
    text.set_hexpand(true);
    text.set_valign(gtk::Align::Center);

    let title = gtk::Label::new(Some(member.display_name()));
    title.set_xalign(0.0);
    title.add_css_class("heading");
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);

    let subtitle = gtk::Label::new(Some(&meta_line(member)));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("dim-label");
    subtitle.add_css_class("caption");
    subtitle.set_ellipsize(gtk::pango::EllipsizeMode::End);

    text.append(&title);
    text.append(&subtitle);
    text.append(&ip_line(member, on_copy));

    row.append(&text);

    let switch = gtk::Switch::new();
    switch.set_active(member.is_authorized().unwrap_or(false));
    switch.set_valign(gtk::Align::Center);
    switch.set_tooltip_text(Some(&format!("Authorize {}", member.display_name())));
    switch.update_property(&[gtk::accessible::Property::Label(&format!(
        "Authorize {}",
        member.display_name()
    ))]);

    {
        let member = member.clone();
        switch.connect_state_set(move |switch, state| {
            if let Some(callback) = on_toggle.borrow().as_ref() {
                callback(switch.clone(), member.clone(), state);
            }
            // The switch only moves once the server has confirmed.
            glib::Propagation::Stop
        });
    }

    row.append(&switch);
    row
}

/// Central already sends `clientVersion` as `v1.16.2`; add a `v` only when the
/// string does not carry one, so it never renders as `vv1.16.2`.
fn version_label(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with('v') || trimmed.starts_with('V') {
        trimmed.to_string()
    } else {
        format!("v{trimmed}")
    }
}

fn meta_line(member: &Member) -> String {
    let mut parts = vec![format!("node {}", member.node_id())];
    if let Some(version) = member.client_version.as_deref() {
        let label = version_label(version);
        if !label.is_empty() {
            parts.push(label);
        }
    }
    if let Some(millis) = member.last_seen_millis() {
        parts.push(format!("seen {}", relative_time(millis)));
    }
    parts.join(" · ")
}

/// One selectable address per assignment, each with its own copy button.
fn ip_line(member: &Member, on_copy: Rc<RefCell<Option<Copy>>>) -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    line.set_halign(gtk::Align::Start);
    line.set_visible(!member.ip_assignments().is_empty());

    for address in member.ip_assignments() {
        let label = gtk::Label::new(Some(address));
        label.set_xalign(0.0);
        label.add_css_class("dim-label");
        label.add_css_class("caption");
        label.add_css_class("monospace");

        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text(format!("Copy {address}"))
            .build();
        copy.add_css_class("flat");
        copy.set_valign(gtk::Align::Center);
        copy.update_property(&[gtk::accessible::Property::Label(&format!("Copy {address}"))]);

        {
            let address = address.clone();
            let on_copy = on_copy.clone();
            copy.connect_clicked(move |button| {
                button.clipboard().set_text(&address);
                if let Some(callback) = on_copy.borrow().as_ref() {
                    callback(address.clone());
                }
            });
        }

        line.append(&label);
        line.append(&copy);
    }

    line
}

/// Coarse, dependency-free relative time: "just now", "5m ago", "3h ago", "2d ago".
pub fn relative_time(millis: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0);
    let seconds = ((now - millis).max(0)) / 1000;
    match seconds {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{}m ago", seconds / 60),
        3600..=86_399 => format!("{}h ago", seconds / 3600),
        _ => format!("{}d ago", seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MemberConfig;

    fn member(name: &str, node: &str, authorized: bool, ips: &[&str], seen: i64) -> Member {
        Member {
            node_id: Some(node.to_string()),
            name: Some(name.to_string()),
            config: MemberConfig {
                authorized: Some(authorized),
                ip_assignments: ips.iter().map(|ip| ip.to_string()).collect(),
            },
            last_seen: Some(seen),
            client_version: None,
        }
    }

    #[test]
    fn version_is_never_double_prefixed() {
        assert_eq!(version_label("v1.16.2"), "v1.16.2");
        assert_eq!(version_label("V1.16.2"), "V1.16.2");
        assert_eq!(version_label("1.16.2"), "v1.16.2");
        assert_eq!(version_label("  1.16.2 "), "v1.16.2");
        assert_eq!(version_label(""), "");
        assert_eq!(version_label("   "), "");
    }

    #[test]
    fn meta_line_shows_the_version_once() {
        let mut member = member("laptop", "abcdef0123", true, &["10.0.0.2"], 0);
        member.client_version = Some("v1.16.2".to_string());
        assert!(meta_line(&member).contains("v1.16.2"));
        assert!(!meta_line(&member).contains("vv1.16.2"));
    }

    #[test]
    fn name_sort_is_case_insensitive() {
        let a = member("alpha", "0000000001", false, &[], 0);
        let b = member("Beta", "0000000002", false, &[], 0);
        assert_eq!(SortMode::Name.compare(&a, &b), std::cmp::Ordering::Less);
    }

    /// The reported bug: toggling authorization must not move a row.
    #[test]
    fn authorizing_does_not_change_name_order() {
        let before = member("laptop", "abcdef0123", false, &["10.0.0.2"], 0);
        let after = member("laptop", "abcdef0123", true, &["10.0.0.2"], 0);
        let other = member("nas", "abcdef0124", true, &["10.0.0.3"], 0);

        assert_eq!(
            SortMode::Name.compare(&before, &other),
            SortMode::Name.compare(&after, &other)
        );
        assert_eq!(
            SortMode::Name.compare(&other, &before),
            SortMode::Name.compare(&other, &after)
        );
    }

    #[test]
    fn ip_sort_is_numeric_and_puts_missing_addresses_last() {
        let ten = member("b", "0000000002", false, &["10.0.0.2"], 0);
        let nine = member("a", "0000000001", false, &["9.0.0.9"], 0);
        let none = member("c", "0000000003", false, &[], 0);

        assert_eq!(SortMode::Ip.compare(&nine, &ten), std::cmp::Ordering::Less);
        assert_eq!(SortMode::Ip.compare(&ten, &none), std::cmp::Ordering::Less);
        assert_eq!(
            SortMode::Ip.compare(&none, &ten),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn last_seen_sort_is_newest_first() {
        let new = member("new", "0000000001", false, &[], 2_000);
        let old = member("old", "0000000002", false, &[], 1_000);
        assert_eq!(
            SortMode::LastSeen.compare(&new, &old),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn relative_time_is_coarse_and_never_negative() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        assert_eq!(relative_time(now), "just now");
        assert_eq!(relative_time(now - 5 * 60 * 1000), "5m ago");
        assert_eq!(relative_time(now - 3 * 3_600 * 1000), "3h ago");
        assert_eq!(relative_time(now - 2 * 86_400 * 1000), "2d ago");
        assert_eq!(relative_time(now + 60_000), "just now");
    }
}

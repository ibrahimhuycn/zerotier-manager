//! The network sidebar: one row per network, counts, menu button, empty/error state.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::models::Network;

type Activate = Box<dyn Fn(String, String)>;

pub struct NetworkList {
    root: adw::ToolbarView,
    stack: gtk::Stack,
    list: gtk::ListBox,
    message: adw::StatusPage,
    header: adw::HeaderBar,
    networks: Rc<RefCell<Vec<Network>>>,
    on_activate: Rc<RefCell<Option<Activate>>>,
}

impl Default for NetworkList {
    fn default() -> Self {
        Self::new()
    }
}

impl NetworkList {
    pub fn new() -> Self {
        let list = gtk::ListBox::new();
        list.add_css_class("navigation-sidebar");
        list.set_selection_mode(gtk::SelectionMode::Single);

        let scrolled = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&list)
            .build();

        let message = adw::StatusPage::builder()
            .icon_name("network-wired-symbolic")
            .title("Loading networks…")
            .build();

        let stack = gtk::Stack::new();
        stack.add_named(&scrolled, Some("list"));
        stack.add_named(&message, Some("message"));
        stack.set_visible_child_name("message");

        let header = adw::HeaderBar::new();
        header.set_title_widget(Some(&gtk::Label::new(Some("Networks"))));

        let root = adw::ToolbarView::new();
        root.add_top_bar(&header);
        root.set_content(Some(&stack));

        let networks: Rc<RefCell<Vec<Network>>> = Rc::new(RefCell::new(Vec::new()));
        let on_activate: Rc<RefCell<Option<Activate>>> = Rc::new(RefCell::new(None));

        {
            let networks = networks.clone();
            let on_activate = on_activate.clone();
            list.connect_row_activated(move |_, row| {
                let index = row.index().max(0) as usize;
                let selected = networks
                    .borrow()
                    .get(index)
                    .map(|network| (network.id.clone(), network.display_name().to_string()));
                if let Some((id, name)) = selected {
                    if let Some(callback) = on_activate.borrow().as_ref() {
                        callback(id, name);
                    }
                }
            });
        }

        Self {
            root,
            stack,
            list,
            message,
            header,
            networks,
            on_activate,
        }
    }

    pub fn widget(&self) -> adw::ToolbarView {
        self.root.clone()
    }

    pub fn on_activate(&self, callback: impl Fn(String, String) + 'static) {
        *self.on_activate.borrow_mut() = Some(Box::new(callback));
    }

    pub fn set_menu_button(&self, button: &gtk::MenuButton) {
        self.header.pack_end(button);
    }

    pub fn set_message(&self, text: &str) {
        self.message.set_title(text);
        self.stack.set_visible_child_name("message");
    }

    pub fn set_networks(&self, mut networks: Vec<Network>) {
        networks.sort_by(|a, b| {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
                .then_with(|| a.id.cmp(&b.id))
        });

        while let Some(row) = self.list.row_at_index(0) {
            self.list.remove(&row);
        }

        for network in &networks {
            let row = adw::ActionRow::builder()
                .title(network.display_name())
                .build();
            if let Some(summary) = network.member_summary() {
                row.set_subtitle(&summary);
            }
            row.set_activatable(true);
            self.list.append(&row);
        }

        *self.networks.borrow_mut() = networks;
        self.stack.set_visible_child_name("list");
    }
}

//! Small status-page helpers so every surface has the same empty/error shape.

use adw::prelude::*;

pub struct StatusPage {
    widget: adw::StatusPage,
    action: gtk::Button,
}

impl StatusPage {
    pub fn new(icon: &str, title: &str, description: &str) -> Self {
        let widget = adw::StatusPage::builder()
            .icon_name(icon)
            .title(title)
            .description(description)
            .build();

        let action = gtk::Button::with_label("Retry");
        action.add_css_class("pill");
        action.set_halign(gtk::Align::Center);
        action.set_visible(false);
        widget.set_child(Some(&action));

        Self { widget, action }
    }

    pub fn widget(&self) -> adw::StatusPage {
        self.widget.clone()
    }

    pub fn set_description(&self, description: &str) {
        self.widget.set_description(Some(description));
    }

    pub fn on_retry(&self, callback: impl Fn() + 'static) {
        self.action.set_visible(true);
        self.action.connect_clicked(move |_| callback());
    }
}

pub fn centered(child: &impl IsA<gtk::Widget>) -> gtk::Widget {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 0);
    container.set_halign(gtk::Align::Center);
    container.set_valign(gtk::Align::Center);
    container.set_vexpand(true);
    container.append(child);
    container.upcast()
}

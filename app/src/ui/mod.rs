//! The window: token gate, network sidebar, member list, and the toggle.

pub mod member_list;
pub mod network_list;
pub mod status_page;
pub mod token_dialog;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use adw::prelude::*;
use gtk::{gio, glib, Orientation};

use crate::api::{ApiClient, ApiError};
use crate::config::Config;
use crate::models::Member;
use crate::secret::{Oo7Store, SecretError, SecretStore, Token};

pub fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

/// Run `future` on the tokio runtime, then hand the result back to the GTK loop.
pub fn run_async<T, F, Done>(future: F, done: Done)
where
    T: Send + 'static,
    F: std::future::Future<Output = T> + Send + 'static,
    Done: FnOnce(T) + 'static,
{
    let (sender, receiver) = async_channel::bounded(1);
    runtime().spawn(async move {
        let _ = sender.send(future.await).await;
    });
    glib::spawn_future_local(async move {
        if let Ok(value) = receiver.recv().await {
            done(value);
        }
    });
}

#[derive(Debug, thiserror::Error)]
pub enum UiError {
    #[error("{0}")]
    Api(#[from] ApiError),
    #[error("{0}")]
    Secret(#[from] SecretError),
    #[error("no API token is stored")]
    NoToken,
}

impl UiError {
    fn message(&self) -> String {
        match self {
            Self::Api(error) => api_message(error),
            Self::Secret(error) if error.is_environmental() => {
                "The keyring is unavailable. Install `gnome-keyring` and unlock it, then retry."
                    .to_string()
            }
            Self::Secret(_) => "The keyring could not be used.".to_string(),
            Self::NoToken => "No API token is stored.".to_string(),
        }
    }
}

fn api_message(error: &ApiError) -> String {
    match error {
        ApiError::Unauthorized => "The token was rejected. Replace it to continue.".into(),
        ApiError::Forbidden => {
            "This token can't authorize members on this network (needs the authorize permission)."
                .into()
        }
        ApiError::NotFound => "This member no longer exists.".into(),
        ApiError::RateLimited => "Rate limited by ZeroTier — try again in a moment.".into(),
        ApiError::Server(code) => format!("ZeroTier returned an error ({code})."),
        ApiError::Network(_) => "No connection to ZeroTier.".into(),
        ApiError::InvalidBaseUrl(url) => format!("Invalid API base URL: {url}"),
    }
}

async fn load_token(store: Arc<dyn SecretStore>) -> Result<Token, UiError> {
    match store.load().await? {
        Some(raw) if !raw.trim().is_empty() => Ok(Token::new(raw)),
        _ => Err(UiError::NoToken),
    }
}

pub struct Ui {
    api: ApiClient,
    store: Arc<dyn SecretStore>,
    config: RefCell<Config>,
    config_path: PathBuf,
    window: adw::ApplicationWindow,
    toast: adw::ToastOverlay,
    banner: adw::Banner,
    networks: network_list::NetworkList,
    members: member_list::MemberList,
    member_stack: gtk::Stack,
    member_title: adw::WindowTitle,
    spinner: gtk::Spinner,
    member_error: status_page::StatusPage,
    current: RefCell<Option<String>>,
}

impl Ui {
    fn toast(&self, message: &str) {
        self.toast.add_toast(adw::Toast::new(message));
    }

    fn set_loading(&self) {
        self.spinner.start();
        self.member_stack.set_visible_child_name("loading");
    }

    fn set_members(&self, network_name: &str, members: Vec<Member>) {
        self.spinner.stop();
        self.member_title.set_title(network_name);
        let count = members.len();
        self.member_title.set_subtitle(&format!(
            "{count} member{}",
            if count == 1 { "" } else { "s" }
        ));
        self.members.set_members(members);
        self.member_stack
            .set_visible_child_name(if count == 0 { "empty" } else { "list" });
    }

    fn show_load_error(&self, message: &str) {
        self.spinner.stop();
        self.member_error.set_description(message);
        self.member_stack.set_visible_child_name("error");
    }

    fn refresh_networks(self: &Rc<Self>) {
        self.networks.set_message("Loading networks…");
        let api = self.api.clone();
        let store = self.store.clone();
        let weak = Rc::downgrade(self);
        run_async(
            async move {
                let token = load_token(store).await?;
                Ok::<_, UiError>(api.list_networks(token.expose()).await?)
            },
            move |result| {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(networks) if networks.is_empty() => {
                        ui.networks
                            .set_message("No networks — this token can't see any.");
                    }
                    Ok(networks) => {
                        let restore = ui.config.borrow().last_network_id.clone().and_then(|id| {
                            networks
                                .iter()
                                .find(|network| network.id == id)
                                .map(|network| {
                                    (network.id.clone(), network.display_name().to_string())
                                })
                        });
                        ui.networks.set_networks(networks);
                        if let Some((id, name)) = restore {
                            ui.open_network(id, name);
                        }
                    }
                    Err(error) => {
                        ui.networks.set_message(&error.message());
                        if matches!(error, UiError::Api(ApiError::Unauthorized)) {
                            ui.banner.set_revealed(true);
                        }
                    }
                }
            },
        );
    }

    fn open_network(self: &Rc<Self>, network_id: String, network_name: String) {
        *self.current.borrow_mut() = Some(network_id.clone());
        {
            let mut config = self.config.borrow_mut();
            if config.last_network_id.as_deref() != Some(network_id.as_str()) {
                config.last_network_id = Some(network_id.clone());
                let _ = config.save_to(&self.config_path);
            }
        }
        self.member_title.set_title(&network_name);
        self.member_title.set_subtitle("");
        self.set_loading();

        let api = self.api.clone();
        let store = self.store.clone();
        let weak = Rc::downgrade(self);
        run_async(
            async move {
                let token = load_token(store).await?;
                Ok::<_, UiError>(api.list_members(token.expose(), &network_id).await?)
            },
            move |result| {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(members) => ui.set_members(&network_name, members),
                    Err(error) => {
                        ui.show_load_error(&error.message());
                        if matches!(error, UiError::Api(ApiError::Unauthorized)) {
                            ui.banner.set_revealed(true);
                        }
                    }
                }
            },
        );
    }

    fn reload_members(self: &Rc<Self>) {
        if let Some(network_id) = self.current.borrow().clone() {
            let title = self.member_title.title().to_string();
            self.open_network(network_id, title);
        }
    }

    fn handle_call_error(self: &Rc<Self>, error: UiError) {
        match error {
            UiError::Api(ApiError::Unauthorized) => self.banner.set_revealed(true),
            UiError::Api(ApiError::NotFound) => {
                self.toast("This member no longer exists.");
                self.reload_members();
            }
            other => self.toast(&other.message()),
        }
    }

    /// Pessimistic commit: the switch only moves once the server answers.
    fn toggle(self: &Rc<Self>, switch: gtk::Switch, member: Member, authorized: bool) {
        let Some(network_id) = self.current.borrow().clone() else {
            return;
        };
        switch.set_sensitive(false);

        let api = self.api.clone();
        let store = self.store.clone();
        let weak = Rc::downgrade(self);
        run_async(
            async move {
                let token = load_token(store).await?;
                Ok::<_, UiError>(
                    api.set_authorized(token.expose(), &network_id, member.node_id(), authorized)
                        .await?,
                )
            },
            move |result| {
                let Some(ui) = weak.upgrade() else { return };
                switch.set_sensitive(true);
                match result {
                    Ok(updated) => {
                        let actual = updated.is_authorized().unwrap_or(authorized);
                        // Re-rendering the row is what moves the switch.
                        ui.members.replace(&updated);
                        if actual != authorized {
                            ui.toast("ZeroTier did not apply that change.");
                        }
                    }
                    Err(error) => {
                        switch.set_sensitive(true);
                        ui.handle_call_error(error);
                    }
                }
            },
        );
    }

    fn remove_token(self: &Rc<Self>) {
        let store = self.store.clone();
        let weak = Rc::downgrade(self);
        run_async(async move { store.delete().await }, move |result| {
            let Some(ui) = weak.upgrade() else { return };
            match result {
                Ok(()) => {
                    ui.networks.set_message("Enter an API token to begin.");
                    ui.members.set_members(Vec::new());
                    ui.member_stack.set_visible_child_name("empty");
                    ui.show_token_dialog(true);
                }
                Err(error) => ui.toast(&UiError::Secret(error).message()),
            }
        });
    }

    fn start(self: &Rc<Self>) {
        let store = self.store.clone();
        let weak = Rc::downgrade(self);
        run_async(
            async move { store.load().await },
            move |result: Result<Option<String>, SecretError>| {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(Some(_)) => ui.refresh_networks(),
                    Ok(None) => {
                        ui.networks.set_message("Enter an API token to begin.");
                        ui.show_token_dialog(true);
                    }
                    Err(error) if error.is_environmental() => ui.show_keyring_error(&error),
                    Err(error) => ui.toast(&UiError::Secret(error).message()),
                }
            },
        );
    }

    fn show_keyring_error(self: &Rc<Self>, error: &SecretError) {
        let dialog = adw::Dialog::builder()
            .title("Keyring unavailable")
            .content_width(460)
            .build();

        let content = gtk::Box::new(Orientation::Vertical, 12);
        content.set_margin_top(18);
        content.set_margin_bottom(18);
        content.set_margin_start(18);
        content.set_margin_end(18);

        let page = adw::StatusPage::builder()
            .icon_name("dialog-password-symbolic")
            .title("The keyring is not available")
            .description(error.to_string())
            .build();

        let hint = gtk::Label::new(Some(
            "Install it with: sudo dnf install gnome-keyring — then unlock it and retry.",
        ));
        hint.set_wrap(true);
        hint.add_css_class("dim-label");

        let retry = gtk::Button::with_label("Retry");
        retry.add_css_class("pill");
        retry.set_halign(gtk::Align::Center);

        content.append(&page);
        content.append(&hint);
        content.append(&retry);
        dialog.set_child(Some(&content));

        {
            let dialog = dialog.clone();
            let handle = self.clone();
            retry.connect_clicked(move |_| {
                dialog.close();
                handle.start();
            });
        }

        dialog.present(Some(&self.window));
    }

    fn show_token_dialog(self: &Rc<Self>, first_run: bool) {
        let weak = Rc::downgrade(self);
        token_dialog::present(
            &self.window,
            self.api.clone(),
            self.store.clone(),
            first_run,
            move || {
                if let Some(ui) = weak.upgrade() {
                    ui.banner.set_revealed(false);
                    ui.refresh_networks();
                }
            },
        );
    }
}

pub fn build(app: &adw::Application) {
    // Launching again activates this instance: raise the existing window rather
    // than building a second UI on top of the first.
    if let Some(window) = app
        .active_window()
        .or_else(|| app.windows().first().cloned())
    {
        window.present();
        return;
    }

    let config_path = Config::default_path();
    let config = Config::load_from(&config_path).unwrap_or_default();

    let api = match ApiClient::from_env() {
        Ok(api) => api,
        Err(error) => {
            eprintln!("{}", api_message(&error));
            return;
        }
    };

    let banner = adw::Banner::new("The token was rejected.");
    banner.set_button_label(Some("Fix"));
    banner.set_revealed(false);

    let toast = adw::ToastOverlay::new();
    // The window content is a vertical Box (banner + overlay); without this the
    // split view only gets its natural height and the lower half stays empty.
    toast.set_vexpand(true);

    let networks = network_list::NetworkList::new();
    let members = member_list::MemberList::new();

    let member_title = adw::WindowTitle::new("Members", "");
    let spinner = gtk::Spinner::new();
    spinner.set_size_request(32, 32);

    let loading = status_page::centered(&spinner);
    let empty = status_page::StatusPage::new(
        "network-offline-symbolic",
        "No members yet",
        "A member appears here after its node first contacts the network controller.",
    );
    let member_error =
        status_page::StatusPage::new("dialog-error-symbolic", "Could not load members", "");

    let stack = gtk::Stack::new();
    stack.add_named(&loading, Some("loading"));
    stack.add_named(&empty.widget(), Some("empty"));
    stack.add_named(&member_error.widget(), Some("error"));
    stack.add_named(&members.widget(), Some("list"));
    stack.set_visible_child_name("loading");

    let member_header = adw::HeaderBar::new();
    member_header.set_title_widget(Some(&member_title));
    member_header.pack_end(&members.search_button());

    let member_toolbar = adw::ToolbarView::new();
    member_toolbar.add_top_bar(&member_header);
    member_toolbar.add_top_bar(&members.search_bar());
    member_toolbar.set_content(Some(&stack));

    let network_page = adw::NavigationPage::new(&networks.widget(), "Networks");
    let member_page = adw::NavigationPage::new(&member_toolbar, "Members");

    let split = adw::NavigationSplitView::new();
    split.set_sidebar(Some(&network_page));
    split.set_content(Some(&member_page));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("ZeroTier Manager")
        .default_width(980)
        .default_height(680)
        .build();

    if config.window.is_set() {
        window.set_default_size(config.window.width, config.window.height);
    }

    let layout = gtk::Box::new(Orientation::Vertical, 0);
    layout.append(&banner);
    layout.append(&toast);
    toast.set_child(Some(&split));
    window.set_content(Some(&layout));

    let ui = Rc::new(Ui {
        api,
        store: Arc::new(KeyringStore),
        config: RefCell::new(config),
        config_path,
        window: window.clone(),
        toast,
        banner,
        networks,
        members,
        member_stack: stack,
        member_title,
        spinner,
        member_error,
        current: RefCell::new(None),
    });

    {
        let handle = ui.clone();
        let sort = gtk::DropDown::from_strings(&["Name", "IP address", "Last seen"]);
        sort.set_tooltip_text(Some("Sort members"));
        sort.set_valign(gtk::Align::Center);
        sort.connect_selected_notify(move |dropdown| {
            let mode = match dropdown.selected() {
                1 => member_list::SortMode::Ip,
                2 => member_list::SortMode::LastSeen,
                _ => member_list::SortMode::Name,
            };
            handle.members.set_sort_mode(mode);
        });
        member_header.pack_end(&sort);
    }
    {
        let handle = ui.clone();
        ui.networks
            .on_activate(move |id, name| handle.open_network(id, name));
    }
    {
        let handle = ui.clone();
        ui.members
            .on_toggle(move |switch, member, authorized| handle.toggle(switch, member, authorized));
    }
    {
        let handle = ui.clone();
        ui.banner
            .connect_button_clicked(move |_| handle.show_token_dialog(false));
    }
    {
        let handle = ui.clone();
        ui.member_error.on_retry(move || handle.reload_members());
    }
    {
        let handle = ui.clone();
        ui.members.on_copy(move |address| {
            handle.toast(&format!("Copied {address}"));
        });
    }

    add_actions(&ui);
    window.present();

    // First run: gate the app behind a token that actually works.
    ui.start();

    let weak = Rc::downgrade(&ui);
    ui.window.connect_close_request(move |window| {
        if let Some(ui) = weak.upgrade() {
            let mut config = ui.config.borrow_mut();
            config.window.width = window.width();
            config.window.height = window.height();
            let _ = config.save_to(&ui.config_path);
        }
        glib::Propagation::Proceed
    });
}

/// Opens the Secret Service on first use, inside the tokio runtime.
struct KeyringStore;

impl SecretStore for KeyringStore {
    fn load<'a>(&'a self) -> crate::secret::SecretFuture<'a, Result<Option<String>, SecretError>> {
        Box::pin(async move { Oo7Store::open().await?.load().await })
    }

    fn store<'a>(
        &'a self,
        token: &'a str,
    ) -> crate::secret::SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move { Oo7Store::open().await?.store(token).await })
    }

    fn delete<'a>(&'a self) -> crate::secret::SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move { Oo7Store::open().await?.delete().await })
    }
}

/// Name, version, licence, and the trademark disclaimer for the icon.
fn show_about(parent: &adw::ApplicationWindow) {
    let about = adw::AboutDialog::new();
    about.set_application_name("ZeroTier Manager");
    about.set_application_icon("io.github.ibrahim.ZerotierManager");
    about.set_version(env!("CARGO_PKG_VERSION"));
    about.set_developer_name("Ibrahim Hussain");
    about.set_developers(&["Ibrahim Hussain"]);
    about.set_copyright("© 2026 Ibrahim Hussain");
    about.set_comments(
        "List your ZeroTier networks, list a network's members, and toggle one member's authorization.\n\n\
         Unofficial client: not affiliated with, endorsed by, or sponsored by ZeroTier, Inc. \
         ZeroTier and the ZeroTier logo are trademarks of ZeroTier, Inc. The application icon \
         comes from the ZeroTier media kit and is used only to identify the service this client \
         talks to.",
    );
    about.set_license_type(gtk::License::Gpl30);
    about.set_website("https://github.com/ibrahimhuycn/zerotier-manager");
    about.set_issue_url("https://github.com/ibrahimhuycn/zerotier-manager/issues");
    about.set_support_url("https://github.com/ibrahimhuycn/zerotier-manager/issues");
    about.add_link("ZeroTier media kit", "https://www.zerotier.com/media-kit/");
    about.present(Some(parent));
}

fn add_actions(ui: &Rc<Ui>) {
    let replace = gio::SimpleAction::new("replace-token", None);
    {
        let ui = ui.clone();
        replace.connect_activate(move |_, _| ui.show_token_dialog(false));
    }
    ui.window.add_action(&replace);

    let remove = gio::SimpleAction::new("remove-token", None);
    {
        let ui = ui.clone();
        remove.connect_activate(move |_, _| ui.remove_token());
    }
    ui.window.add_action(&remove);

    let about = gio::SimpleAction::new("about", None);
    {
        let weak = Rc::downgrade(ui);
        about.connect_activate(move |_, _| {
            if let Some(ui) = weak.upgrade() {
                show_about(&ui.window);
            }
        });
    }
    ui.window.add_action(&about);

    let refresh = gio::SimpleAction::new("refresh", None);
    {
        let ui = ui.clone();
        refresh.connect_activate(move |_, _| ui.refresh_networks());
    }
    ui.window.add_action(&refresh);

    let menu = gio::Menu::new();
    menu.append(Some("Refresh networks"), Some("win.refresh"));
    menu.append(Some("Replace token…"), Some("win.replace-token"));
    menu.append(Some("Remove token"), Some("win.remove-token"));
    menu.append(Some("About ZeroTier Manager"), Some("win.about"));

    let button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();
    ui.networks.set_menu_button(&button);
}

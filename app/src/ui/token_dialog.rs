//! First-run / replace-token dialog: validate against `GET /status` before storing.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use adw::prelude::*;

use crate::api::ApiClient;
use crate::secret::{SecretStore, Token};
use crate::ui::{run_async, UiError};

type Success = Box<dyn Fn()>;
type Say = Rc<dyn Fn(&str, bool)>;

pub fn present(
    parent: &adw::ApplicationWindow,
    api: ApiClient,
    store: Arc<dyn SecretStore>,
    first_run: bool,
    on_success: impl Fn() + 'static,
) {
    let dialog = adw::Dialog::builder()
        .title("ZeroTier API token")
        .content_width(460)
        .build();
    dialog.set_can_close(!first_run);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);

    let description = gtk::Label::new(Some(
        "Paste a token from ZeroTier Central → Account → API tokens. \
         It is kept in your login keyring, never in a file.",
    ));
    description.set_wrap(true);
    description.set_xalign(0.0);
    description.add_css_class("dim-label");

    let entry = gtk::PasswordEntry::new();
    entry.set_show_peek_icon(true);
    entry.set_placeholder_text(Some("32+ character token"));

    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_visible(false);

    let spinner = gtk::Spinner::new();
    spinner.set_visible(false);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);

    // First run cannot be dismissed into the app (there is no token), so the
    // secondary button is an explicit way out rather than a Cancel.
    let cancel = gtk::Button::with_label(if first_run { "Quit" } else { "Cancel" });
    cancel.set_tooltip_text(Some(if first_run {
        "Exit ZeroTier Manager"
    } else {
        "Close without replacing the token"
    }));

    let test = gtk::Button::with_label("Test token");
    test.add_css_class("suggested-action");

    let save = gtk::Button::with_label("Store");
    save.set_sensitive(false);

    buttons.append(&spinner);
    buttons.append(&cancel);
    buttons.append(&test);
    buttons.append(&save);

    content.append(&description);
    content.append(&entry);
    content.append(&status);
    content.append(&buttons);
    dialog.set_child(Some(&content));

    let validated: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let success: Rc<RefCell<Option<Success>>> = Rc::new(RefCell::new(Some(Box::new(on_success))));

    let say: Say = {
        let status = status.clone();
        Rc::new(move |message: &str, good: bool| {
            status.set_text(message);
            status.set_visible(!message.is_empty());
            if good {
                status.remove_css_class("error");
                status.add_css_class("success");
            } else {
                status.remove_css_class("success");
                status.add_css_class("error");
            }
        })
    };

    {
        let save = save.clone();
        let say = say.clone();
        entry.connect_changed(move |_| {
            save.set_sensitive(false);
            say("", false);
        });
    }

    let run_test: Rc<dyn Fn()> = {
        let api = api.clone();
        let entry = entry.clone();
        let spinner = spinner.clone();
        let test = test.clone();
        let save = save.clone();
        let say = say.clone();
        let validated = validated.clone();

        Rc::new(move || {
            let raw = entry.text().to_string();
            if !Token::new(raw.clone()).looks_valid() {
                say(
                    "That does not look like a token: 32+ characters, no spaces.",
                    false,
                );
                return;
            }

            test.set_sensitive(false);
            save.set_sensitive(false);
            spinner.set_visible(true);
            spinner.start();
            say("Checking with ZeroTier…", true);

            let api = api.clone();
            let spinner = spinner.clone();
            let test = test.clone();
            let save = save.clone();
            let say = say.clone();
            let validated = validated.clone();
            let raw_for_check = raw.clone();

            run_async(
                async move { api.validate_token(&raw_for_check).await },
                move |result| {
                    spinner.stop();
                    spinner.set_visible(false);
                    test.set_sensitive(true);
                    match result {
                        Ok(validation) => {
                            // No fallback identity: without an email we simply
                            // do not claim one.
                            let who = validation
                                .email
                                .as_deref()
                                .map(|email| format!(" as {email}"))
                                .unwrap_or_default();
                            let networks = match validation.networks {
                                1 => "1 network".to_string(),
                                count => format!("{count} networks"),
                            };
                            say(&format!("Connected{who} — {networks}"), true);
                            *validated.borrow_mut() = Some(raw);
                            save.set_sensitive(true);
                        }
                        Err(error) => {
                            say(&UiError::Api(error).message(), false);
                            save.set_sensitive(false);
                        }
                    }
                },
            );
        })
    };

    {
        let run_test = run_test.clone();
        test.connect_clicked(move |_| run_test());
    }
    {
        let run_test = run_test.clone();
        entry.connect_activate(move |_| run_test());
    }

    {
        let store = store.clone();
        let dialog = dialog.clone();
        let say = say.clone();
        let validated = validated.clone();
        let success = success.clone();

        save.connect_clicked(move |_| {
            let Some(raw) = validated.borrow().clone() else {
                return;
            };
            let store = store.clone();
            let dialog = dialog.clone();
            let say = say.clone();
            let success = success.clone();

            run_async(
                async move {
                    let token = Token::new(raw);
                    store.store(token.expose()).await
                },
                move |result| match result {
                    Ok(()) => {
                        // On first run can-close is false, and adw::Dialog::close()
                        // is refused (returns false) while it is. Lift it first.
                        dialog.set_can_close(true);
                        dialog.close();
                        if let Some(callback) = success.borrow_mut().take() {
                            callback();
                        }
                    }
                    Err(error) => say(&UiError::Secret(error).message(), false),
                },
            );
        });
    }

    {
        let dialog = dialog.clone();
        let application = parent.application();
        cancel.connect_clicked(move |_| {
            if first_run {
                if let Some(application) = application.as_ref() {
                    application.quit();
                }
            } else {
                dialog.close();
            }
        });
    }

    dialog.present(Some(parent));
}

use libadwaita as adw;

fn main() -> gtk4::glib::ExitCode {
    use gtk4::prelude::*;

    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .try_init();

    let app = adw::Application::builder()
        .application_id("io.github.ibrahim.ZerotierManager")
        .build();

    app.connect_activate(zerotier_manager::ui::build);
    app.run()
}

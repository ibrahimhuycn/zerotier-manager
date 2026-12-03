pub mod api;
pub mod config;
pub mod models;
pub mod secret;

// The `gtk4` package's modules are conventionally reached as `gtk`.
#[cfg(feature = "gui")]
extern crate gtk4 as gtk;
#[cfg(feature = "gui")]
extern crate libadwaita as adw;

#[cfg(feature = "gui")]
pub mod ui;

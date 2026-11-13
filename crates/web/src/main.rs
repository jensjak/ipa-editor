//! IPA-Editor: Oberfläche. Läuft als WebAssembly im Browser und in der Tauri-Hülle.
#![recursion_limit = "512"]

mod app;
mod dom;
mod editor;
mod icons;
mod palette;
mod panels;
mod store;
mod texts;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}

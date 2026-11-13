//! Native Hülle für den IPA-Editor. Die ganze Anwendung steckt im
//! WebAssembly-Bündel (`../dist`), das fest in die Programmdatei eingebaut
//! wird; hier kommen nur die Brücken zum System dazu: Dateidialog,
//! Schreiben der gewählten Datei und Öffnen von Links im Browser.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("IPA-Editor konnte nicht gestartet werden");
}

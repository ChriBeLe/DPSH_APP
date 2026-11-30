#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default();
    // Aggiornamento automatico e riavvio: solo sul PC (su Android/iOS i plugin non ci sono).
    #[cfg(desktop)]
    let b = b
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    b.run(tauri::generate_context!())
        .expect("errore nell'avvio di DPSH");
}

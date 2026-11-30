#[cfg(desktop)]
mod google;

/// Accesso con Google (solo PC): token d'accesso, con login nel browser di sistema se `interattivo`.
#[cfg(desktop)]
#[tauri::command]
async fn google_token(app: tauri::AppHandle, interattivo: bool, hint: Option<String>) -> Result<serde_json::Value, String> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let r = tauri::async_runtime::spawn_blocking(move || google::token(&dir, interattivo, hint)).await.map_err(|e| e.to_string())?;
    // Dopo il login nel browser, la finestra di DPSH torna davanti.
    if interattivo && r.is_ok() {
        if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }
    }
    r
}

#[cfg(desktop)]
#[tauri::command]
async fn google_esci(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || google::esci(&dir)).await.map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default();
    // Aggiornamento automatico, riavvio e accesso Google: solo sul PC (su Android/iOS non ci sono).
    #[cfg(desktop)]
    let b = b
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![google_token, google_esci]);
    b.run(tauri::generate_context!())
        .expect("errore nell'avvio di DPSH");
}

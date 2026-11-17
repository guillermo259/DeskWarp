mod metadata;
mod models;
mod paths;
mod shortcuts;
mod store;
mod webapps;

use tauri::Manager;

#[tauri::command]
async fn fetch_site_metadata(url: String) -> Result<metadata::SiteMetadata, String> {
    metadata::fetch_metadata(url).await
}

fn app_id_from_args() -> Option<String> {
    std::env::args()
        .skip(1)
        .find_map(|argument| argument.strip_prefix("--app-id=").map(str::to_string))
}

fn open_dashboard(app: &tauri::AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }

    tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
        .title("DeskWarp")
        .inner_size(1160.0, 760.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let _ = paths::ensure();
            let handle = app.handle().clone();
            let app_id = app_id_from_args();

            match app_id.as_deref() {
                Some(id) => {
                    if let Err(error) = webapps::launch_by_id(&handle, id) {
                        eprintln!("DeskWarp: no se pudo abrir la WebApp solicitada: {error}");
                        open_dashboard(&handle)?;
                    }
                }
                None => {
                    open_dashboard(&handle)?;
                }
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            fetch_site_metadata,
            webapps::create_desktop_shortcut,
            webapps::delete_webapp,
            webapps::import_icon,
            webapps::launch_webapp,
            webapps::list_webapps,
            webapps::open_data_dir,
            webapps::save_webapp,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar DeskWarp");
}

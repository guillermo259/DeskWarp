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

/// Abre la WebApp pedida en la instancia que ya está en marcha, o el dashboard
/// si la llamada no traía id.
fn focus_or_open(app: &tauri::AppHandle, app_id: Option<String>) {
    if let Some(id) = app_id {
        if let Err(error) = webapps::launch_by_id(app, &id) {
            eprintln!("DeskWarp: no se pudo abrir la WebApp solicitada: {error}");
            let _ = open_dashboard(app);
        }
    } else if let Err(error) = open_dashboard(app) {
        eprintln!("DeskWarp: no se pudo abrir el dashboard: {error}");
    }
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
        // Tiene que ir el primero: la segunda instancia se detecta y sale antes
        // de crear ventanas o abrir perfiles.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let app = app.clone();
            let app_id = webapps::app_id_from(&argv);
            // En Windows el callback corre en el hilo del bucle de eventos y
            // crear un webview ahí lo bloquea; en un hilo aparte es seguro.
            std::thread::spawn(move || focus_or_open(&app, app_id));
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let _ = paths::ensure();
            let handle = app.handle().clone();
            let args: Vec<String> = std::env::args().collect();
            let app_id = webapps::app_id_from(&args);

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

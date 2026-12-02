mod debug;
mod metadata;
mod models;
mod paths;
mod shortcuts;
mod store;
#[cfg(test)]
mod test_support;
mod webapps;

use tauri::Manager;

#[tauri::command]
async fn fetch_site_metadata(url: String) -> Result<metadata::SiteMetadata, String> {
    let detected = metadata::fetch_metadata(url).await?;
    // El icono se descarga ya, para que guardar la WebApp no espere a la red.
    if let Ok(icons_dir) = paths::icons_dir() {
        webapps::prefetch_icon(&detected.icon_url, &icons_dir).await;
    }
    Ok(detected)
}

/// Abre la WebApp pedida o, si la llamada no traía id, el dashboard. Si la
/// WebApp ya no existe, avisa y abre el dashboard.
fn open_initial(app: &tauri::AppHandle, app_id: Option<&str>) -> tauri::Result<()> {
    if let Some(id) = app_id {
        if let Err(error) = webapps::launch_by_id(app, id) {
            eprintln!("DeskWarp: no se pudo abrir la WebApp solicitada: {error}");
            return open_dashboard(app);
        }
        return Ok(());
    }

    open_dashboard(app)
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
        // El binario incluye las herramientas para poder depurar, pero sin
        // modo debug no se pueden abrir.
        .devtools(debug::enabled())
        .build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    debug::prepare();

    tauri::Builder::default()
        // Tiene que ir el primero: la segunda instancia se detecta y sale antes
        // de crear ventanas o abrir perfiles.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let app = app.clone();
            let app_id = webapps::app_id_from(&argv);
            // En Windows el callback corre en el hilo del bucle de eventos y
            // crear un webview ahí lo bloquea; en un hilo aparte es seguro.
            std::thread::spawn(move || {
                let _ = open_initial(&app, app_id.as_deref());
            });
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let _ = paths::ensure();
            if let Ok(icons_dir) = paths::icons_dir() {
                // Los iconos pendientes de una sesión anterior ya no sirven a nadie.
                webapps::clear_pending_icons(&icons_dir);
            }
            let handle = app.handle().clone();
            let args: Vec<String> = std::env::args().collect();
            let app_id = webapps::app_id_from(&args);

            open_initial(&handle, app_id.as_deref())?;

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

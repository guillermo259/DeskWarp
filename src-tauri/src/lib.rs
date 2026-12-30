mod debug;
mod metadata;
mod models;
#[cfg(target_os = "linux")]
mod paste_image;
mod paths;
mod shortcuts;
mod store;
#[cfg(test)]
mod test_support;
mod updates;
mod webapps;
mod window_icon;

use std::sync::Arc;
use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Manager, WebviewWindow};

#[tauri::command]
async fn fetch_site_metadata(url: String) -> Result<metadata::SiteMetadata, String> {
    let detected = metadata::fetch_metadata(url).await?;
    // El icono se descarga ya, para que guardar la WebApp no espere a la red.
    if let Ok(icons_dir) = paths::icons_dir() {
        webapps::prefetch_icon(&detected.icon_url, &icons_dir).await;
    }
    Ok(detected)
}

#[tauri::command]
fn close_dashboard(window: WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        window.close().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn focus_existing(app: &AppHandle, label: &str) -> tauri::Result<bool> {
    let Some(window) = app.get_webview_window(label) else {
        return Ok(false);
    };
    window.unminimize()?;
    window.show()?;
    window.set_focus()?;
    Ok(true)
}

#[cfg(target_os = "linux")]
fn configure_cache(window: &WebviewWindow) {
    use webkit2gtk::{CacheModel, SettingsExt, WebContextExt, WebViewExt};

    let dashboard = window.label() == "main";
    if let Err(error) = window.with_webview(move |webview| {
        let view = webview.inner();
        if let Some(context) = view.context() {
            context.set_cache_model(if dashboard {
                CacheModel::DocumentViewer
            } else {
                CacheModel::DocumentBrowser
            });
        }
        // Avoid retaining complete documents when navigating within a WebApp.
        if let Some(settings) = view.settings() {
            settings.set_enable_page_cache(false);
        }
    }) {
        eprintln!("DeskWarp: no se pudo ajustar la caché de WebKit: {error}");
    }
}

#[cfg(windows)]
fn configure_cache(window: &WebviewWindow) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    let reduced = AtomicBool::new(false);
    window.on_window_event(move |event| {
        if !matches!(
            event,
            tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Focused(_)
        ) {
            return;
        }
        let Some(window) = app.get_webview_window(&label) else {
            return;
        };
        let Ok(minimized) = window.is_minimized() else {
            return;
        };
        if reduced.swap(minimized, Ordering::Relaxed) == minimized {
            return;
        }
        let _ = window.with_webview(move |view| {
            // SAFETY: Tauri invokes this closure on the controller's UI thread.
            // Older WebView2 runtimes may not expose ICoreWebView2_19.
            unsafe {
                if let Ok(core) = view
                    .controller()
                    .CoreWebView2()
                    .and_then(|core| core.cast::<ICoreWebView2_19>())
                {
                    let _ = core.SetMemoryUsageTargetLevel(if minimized {
                        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                    } else {
                        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                    });
                }
            }
        });
    });
}

#[cfg(not(any(target_os = "linux", windows)))]
fn configure_cache(_: &WebviewWindow) {}

fn open_dashboard(app: &AppHandle) -> tauri::Result<()> {
    if focus_existing(app, "main")? {
        return Ok(());
    }

    let window =
        tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
            .title("DeskWarp")
            .visible(!cfg!(target_os = "linux"))
            .inner_size(1160.0, 760.0)
            .min_inner_size(900.0, 600.0)
            .center()
            // El binario incluye las herramientas para poder depurar, pero sin
            // modo debug no se pueden abrir.
            .devtools(debug::enabled())
            .build()?;
    configure_cache(&window);
    #[cfg(target_os = "linux")]
    {
        window_icon::identify(&window, &shortcuts::desktop_id(None, false))?;
        window.show()?;
    }
    Ok(())
}

fn open_requested(app: &AppHandle, id: Option<String>) -> tauri::Result<()> {
    if let Some(id) = id {
        match webapps::launch_by_id(app, &id) {
            Ok(()) => return Ok(()),
            Err(error) => eprintln!("DeskWarp: no se pudo abrir la WebApp solicitada: {error}"),
        }
    }
    open_dashboard(app)
}

// Only workers wait for other launches. Never block the event loop that builds WebView2.
struct LaunchQueue(Arc<Mutex<()>>);

fn queue_launch<T: Send + 'static>(
    app: AppHandle,
    launch: impl FnOnce(&AppHandle) -> T + Send + 'static,
) -> tauri::async_runtime::JoinHandle<T> {
    tauri::async_runtime::spawn(async move {
        let _guard = app.state::<LaunchQueue>().0.clone().lock_owned().await;
        launch(&app)
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    debug::prepare();

    let queue = Arc::new(Mutex::new(()));
    // Shortcuts can arrive as soon as the plugin registers, even before setup.
    let startup = queue.clone().try_lock_owned().expect("new launch queue");
    tauri::Builder::default()
        .manage(LaunchQueue(queue))
        // Tiene que ir el primero: la segunda instancia se detecta y sale antes
        // de crear ventanas o abrir perfiles.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            let id = webapps::app_id_from(&args);
            queue_launch(app.clone(), move |app| {
                if let Err(error) = open_requested(app, id) {
                    eprintln!("DeskWarp: no se pudo abrir el panel: {error}");
                }
            });
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            if let Ok(icons_dir) = paths::icons_dir() {
                // Los iconos pendientes de una sesión anterior ya no sirven a nadie.
                webapps::clear_pending_icons(&icons_dir);
            }
            let args: Vec<String> = std::env::args().collect();
            open_requested(app.handle(), webapps::app_id_from(&args))?;
            drop(startup);
            // Después de abrir las ventanas: así sabe si hay panel donde avisar.
            updates::watch(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            close_dashboard,
            fetch_site_metadata,
            webapps::create_desktop_shortcut,
            webapps::delete_webapp,
            webapps::import_icon,
            webapps::launch_webapp,
            webapps::list_webapps,
            webapps::open_data_dir,
            webapps::save_webapp,
            updates::open_release_page,
            updates::set_update_notices,
            updates::update_status,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar DeskWarp");
}

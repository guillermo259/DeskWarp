use crate::debug;
use crate::metadata;
use crate::models::{WebAppConfig, WebAppInput};
use crate::paths;
use crate::shortcuts;
use crate::store;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::webview::{DownloadEvent, PageLoadEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;
use url::Url;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn transliterate(character: char) -> char {
    match character {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        other => other,
    }
}

fn slugify(name: &str) -> String {
    let mut output = String::new();
    let mut last_was_dash = false;

    for character in name.chars() {
        let mapped = transliterate(character);
        if mapped.is_ascii_alphanumeric() {
            output.push(mapped.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash && !output.is_empty() {
            output.push('-');
            last_was_dash = true;
        }
    }

    while output.ends_with('-') {
        output.pop();
    }
    output.truncate(48);
    while output.ends_with('-') {
        output.pop();
    }

    if output.is_empty() {
        "webapp".to_string()
    } else {
        output
    }
}

fn unique_id(base: &str, apps: &[WebAppConfig]) -> String {
    if !apps.iter().any(|app| app.id == base) {
        return base.to_string();
    }

    for suffix in 2..1000 {
        let candidate = format!("{base}-{suffix}");
        if !apps.iter().any(|app| app.id == candidate) {
            return candidate;
        }
    }

    format!("{base}-{}", now_ms())
}

pub fn sanitize_token(input: &str) -> String {
    let mut output = String::new();
    for character in input.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            output.push(character.to_ascii_lowercase());
        }
    }
    output.truncate(64);
    output
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}

fn icon_extension(content_type: &str, bytes: &[u8]) -> Option<&'static str> {
    if content_type.contains("image/png") || bytes.starts_with(b"\x89PNG") {
        return Some("png");
    }
    if content_type.contains("image/x-icon")
        || content_type.contains("image/vnd.microsoft.icon")
        || bytes.starts_with(&[0x00, 0x00, 0x01, 0x00])
    {
        return Some("ico");
    }
    if content_type.contains("image/jpeg") || bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if content_type.contains("image/webp")
        || (bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
    {
        return Some("webp");
    }
    if content_type.contains("image/svg") || starts_with_svg(bytes) {
        return Some("svg");
    }
    None
}

fn starts_with_svg(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(512)];
    let text = String::from_utf8_lossy(head);
    let lower = text.trim_start().to_ascii_lowercase();
    lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg"))
}

async fn download_icon(source: &str, id: &str, directory: &Path) -> Result<String, String> {
    let parsed = Url::parse(source).map_err(|_| "La URL del icono no es válida.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("El icono debe usar http o https.".to_string());
    }

    let response = metadata::http_client()?
        .get(parsed)
        // Un icono que tarda más no compensa esperarlo ni al detectar ni al guardar.
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .map_err(|_| "No se pudo descargar el icono.".to_string())?;

    if !response.status().is_success() {
        return Err("El sitio no devolvió el icono.".to_string());
    }

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let bytes = read_icon(response).await?;
    let extension = icon_extension(&content_type, &bytes)
        .ok_or_else(|| "Formato de icono no compatible.".to_string())?;
    fs::create_dir_all(directory)
        .map_err(|error| format!("No se pudo crear la carpeta de iconos: {error}"))?;
    let path = directory.join(format!("{}.{}", sanitize_token(id), extension));
    fs::write(&path, &bytes).map_err(|error| format!("No se pudo guardar el icono: {error}"))?;

    Ok(path.to_string_lossy().to_string())
}

pub(crate) const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;

async fn read_icon(mut response: reqwest::Response) -> Result<Vec<u8>, String> {
    const OVERSIZED: &str = "El icono supera los 2 MB.";
    if response
        .content_length()
        .is_some_and(|len| len > MAX_ICON_BYTES as u64)
    {
        return Err(OVERSIZED.into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "No se pudo leer el icono.".to_string())?
    {
        if chunk.len() > MAX_ICON_BYTES - bytes.len() {
            return Err(OVERSIZED.into());
        }
        bytes.extend_from_slice(&chunk);
    }

    Ok(bytes)
}

/// Los iconos detectados esperan aquí hasta que se guardan con su WebApp.
fn pending_icons_dir(icons_dir: &Path) -> PathBuf {
    icons_dir.join("pending")
}

fn hash_url(value: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Descarga el icono del sitio mientras el usuario rellena el formulario, para
/// que guardar no espere a la red. Se nombra por su URL para encontrarlo luego.
pub async fn prefetch_icon(source: &str, icons_dir: &Path) {
    let stem = format!("{:016x}", hash_url(source));
    let _ = download_icon(source, &stem, &pending_icons_dir(icons_dir)).await;
}

/// Los iconos pendientes de una sesión anterior ya no sirven a nadie.
pub fn clear_pending_icons(icons_dir: &Path) {
    let _ = fs::remove_dir_all(pending_icons_dir(icons_dir));
}

/// Copia el icono detectado con el nombre definitivo de la WebApp.
fn take_pending_icon(source: &str, id: &str, icons_dir: &Path) -> Option<String> {
    let prefix = format!("{:016x}.", hash_url(source));
    let pending = fs::read_dir(pending_icons_dir(icons_dir))
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))?;
    let extension = pending.path().extension()?.to_string_lossy().to_string();
    let destination = icons_dir.join(format!("{}.{}", sanitize_token(id), extension));
    fs::copy(pending.path(), &destination).ok()?;
    let _ = fs::remove_file(pending.path());

    Some(destination.to_string_lossy().to_string())
}

fn remove_icon_from(path: &str, directory: &Path) {
    let candidate = Path::new(path);
    if candidate.starts_with(directory) {
        let _ = fs::remove_file(candidate);
    }
}

fn remove_icon(path: &str) {
    if let Ok(directory) = paths::icons_dir() {
        remove_icon_from(path, &directory);
    }
}

fn injection_script(config: &WebAppConfig) -> String {
    let mut script = String::new();

    if let Some(css) = config
        .inject_css
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let encoded = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_string());
        script.push_str(&format!(
            "(function(){{var css={encoded};function inject(){{var style=document.createElement('style');style.setAttribute('data-deskwarp','css');style.textContent=css;(document.head||document.documentElement).appendChild(style);}}if(document.readyState==='loading'){{document.addEventListener('DOMContentLoaded',inject,{{once:true}});}}else{{inject();}}}})();\n"
        ));
    }

    if let Some(js) = config
        .inject_js
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        script.push_str(js);
        script.push_str("\n;\n");
    }

    script
}

/// Hosts de inicio de sesión que deben abrirse dentro de la app.
///
/// Un popup de OAuth necesita conservar `window.opener` para devolver el
/// token; si lo mandamos al navegador, el inicio de sesión se pierde.
const AUTH_HOSTS: &[&str] = &[
    "accounts.google.com",
    "accounts.youtube.com",
    "login.microsoftonline.com",
    "login.live.com",
    "appleid.apple.com",
];

/// Decide si una ventana nueva se abre dentro de la app o en el navegador.
fn opens_inside_app(app_host: &str, target: &Url) -> bool {
    if target.as_str() == "about:blank" {
        return true;
    }
    // `blob:https://sitio/…` lo ha creado una página: cuenta su origen. El
    // navegador del sistema no podría abrirlo.
    if target.scheme() == "blob" {
        return Url::parse(target.path())
            .is_ok_and(|origin| origin.scheme() != "blob" && opens_inside_app(app_host, &origin));
    }

    let Some(target_host) = target.host_str() else {
        return false;
    };
    let target_host = target_host.to_ascii_lowercase();
    let app_host = app_host.to_ascii_lowercase();

    let inside_app = !app_host.is_empty()
        && (target_host == app_host || target_host.ends_with(&format!(".{app_host}")));
    inside_app
        || AUTH_HOSTS.iter().any(|host| {
            target_host == *host || target_host.ends_with(&format!(".{host}"))
        })
}

pub(crate) fn open_in_browser(url: &Url) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    };

    command
        .arg(url.as_str())
        .spawn()
        .map(|_| ())
        .map_err(|_| format!("No se pudo abrir {url} en el navegador."))
}

/// Guarda que manda al navegador los enlaces que cambiarían de sitio en la
/// misma ventana.
///
/// Solo reacciona a clics en enlaces, así que los formularios, los scripts y
/// las redirecciones siguen su curso y los inicios de sesión que dependen de
/// ellos no se rompen.
const EXTERNAL_LINK_GUARD: &str = include_str!("external_link_guard.js");

/// Atajos Alt+Izquierda y Alt+Derecha para volver y avanzar en el historial de
/// la ventana.
const NAVIGATION_SHORTCUTS: &str = include_str!("navigation_shortcuts.js");

fn external_link_guard(app_host: &str) -> String {
    if app_host.is_empty() {
        return String::new();
    }

    let auth_hosts = serde_json::to_string(AUTH_HOSTS).unwrap_or_else(|_| "[]".to_string());

    EXTERNAL_LINK_GUARD
        .replace("__APP_HOST__", &json_string(app_host))
        .replace("__AUTH_HOSTS__", &auth_hosts)
}

/// Tiempo que esperamos antes de ofrecer reintentar cuando la ventana sigue
/// sin terminar de cargar.
const LOAD_TIMEOUT: Duration = Duration::from_secs(25);
/// Tope para enseñar la ventana aunque el sitio no termine de cargar.
const REVEAL_FALLBACK: Duration = Duration::from_millis(1500);
const ERROR_OVERLAY_ID: &str = "deskwarp-error";
const ERROR_OVERLAY: &str = include_str!("error_overlay.js");

fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

fn error_overlay_script(name: &str, url: &str) -> String {
    // Los valores van en una configuración aparte para que un nombre con
    // marcas de plantilla no pueda alterar el script.
    format!(
        "window.__deskwarpErrorConfig = {{ id: {}, name: {}, url: {} }};\n{ERROR_OVERLAY}",
        json_string(ERROR_OVERLAY_ID),
        json_string(name),
        json_string(url)
    )
}

fn remove_error_overlay_script() -> String {
    format!(
        r#"(function () {{
  var overlay = document.getElementById("{ERROR_OVERLAY_ID}");
  if (overlay) overlay.remove();
}})();"#
    )
}

fn downloads_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .download_dir()
        .unwrap_or_else(|_| paths::data_dir().unwrap_or_default().join("downloads"))
}

const MAX_NAME_BYTES: usize = 200;

/// Deja un nombre que propone un sitio remoto en algo seguro para cualquier
/// disco, conservando acentos, espacios y la extensión.
fn safe_file_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        // Las marcas de dirección permiten disfrazar la extensión.
        .filter(|c| !matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'))
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    let cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if cleaned.is_empty() {
        return None;
    }
    let (stem, extension) = match cleaned.rsplit_once('.') {
        Some((stem, extension)) if extension.len() <= 16 => (stem, format!(".{extension}")),
        _ => (cleaned, String::new()),
    };
    let mut end = stem.len().min(MAX_NAME_BYTES - extension.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    let stem = &stem[..end];
    // Windows reserva estos nombres con cualquier extensión.
    let device = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (device.len() == 4
            && (device.starts_with("COM") || device.starts_with("LPT"))
            && device.ends_with(|c: char| c.is_ascii_digit()));
    let prefix = if reserved { "_" } else { "" };
    Some(format!("{prefix}{stem}{extension}"))
}

/// Destino de una descarga: el nombre que propone el sitio (atributo `download`
/// o cabecera), que llega en `suggested`; si no hay, el de la URL. Nunca pisa
/// un archivo existente.
fn download_destination(dir: &Path, url: &Url, suggested: &Path) -> PathBuf {
    let from_site = (suggested != dir)
        .then(|| suggested.file_name().and_then(|name| name.to_str()))
        .flatten()
        .and_then(safe_file_name);
    let from_url = || {
        url.path_segments()
            .and_then(|segments| segments.last())
            .and_then(safe_file_name)
    };
    let base = from_site
        .or_else(from_url)
        .unwrap_or_else(|| "descarga".to_string());

    let candidate = dir.join(&base);
    if !candidate.exists() {
        return candidate;
    }

    let (stem, extension) = match base.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() && !extension.is_empty() => {
            (stem.to_string(), format!(".{extension}"))
        }
        _ => (base.clone(), String::new()),
    };
    for index in 1..1000 {
        let candidate = dir.join(format!("{stem} ({index}){extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}-{}{extension}", now_ms()))
}

/// La ventana no muestra nada al descargar: sin este aviso parece que no pasa
/// nada y se repite la descarga.
fn announce_download(app: &AppHandle, path: Option<&Path>, success: bool) {
    let (title, body) = match path.and_then(Path::file_name) {
        Some(name) if success => (
            "Descarga completada",
            format!("{} está en tu carpeta de descargas.", name.to_string_lossy()),
        ),
        _ if success => ("Descarga completada", "Está en tu carpeta de descargas.".into()),
        _ => (
            "No se pudo descargar el archivo",
            "Inténtalo de nuevo desde la WebApp.".into(),
        ),
    };
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("DeskWarp: no se pudo avisar de la descarga: {error}");
    }
}

fn open_window(app: &AppHandle, config: &WebAppConfig) -> Result<(), String> {
    let label = format!("webapp_{}", config.id);

    let url = metadata::normalize_and_validate(&config.url)?;
    let app_host = url.host_str().unwrap_or_default().to_string();
    let guard = external_link_guard(&app_host);
    let app_url = url.as_str().to_string();
    let overlay = error_overlay_script(&config.name, &app_url);
    let downloads = downloads_dir(app);
    let notifier = app.clone();
    let loaded = Arc::new(AtomicBool::new(false));
    let showing_error = Arc::new(AtomicBool::new(false));
    let profile = paths::profiles_dir()?.join(sanitize_token(&config.id));
    fs::create_dir_all(&profile)
        .map_err(|error| format!("No se pudo crear el perfil aislado: {error}"))?;

    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .title(config.name.clone())
        .inner_size(1200.0, 800.0)
        .min_inner_size(480.0, 360.0)
        .center()
        // Sin modo debug las herramientas de desarrollo quedan deshabilitadas.
        .devtools(debug::enabled())
        // La ventana se enseña al terminar la carga para no mostrar un lienzo
        // en blanco; el hilo de carga la enseña igualmente si el sitio tarda.
        .visible(false)
        .data_directory(profile)
        .on_download(move |_webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                if let Err(error) = fs::create_dir_all(&downloads) {
                    eprintln!("DeskWarp: no se pudo crear la carpeta de descargas: {error}");
                    return false;
                }
                // El motor propone en `destination` el nombre que indica el sitio.
                *destination = download_destination(&downloads, &url, destination);
                true
            }
            DownloadEvent::Finished { url, path, success } => {
                announce_download(&notifier, path.as_deref(), success);
                if !success {
                    eprintln!("DeskWarp: la descarga de {url} falló");
                } else if let Some(path) = path {
                    eprintln!("DeskWarp: descarga guardada en {}", path.display());
                }
                true
            }
            _ => true,
        })
        .on_page_load({
            let loaded = Arc::clone(&loaded);
            let showing_error = Arc::clone(&showing_error);
            move |window, payload| {
                if !matches!(payload.event(), PageLoadEvent::Finished) {
                    return;
                }
                // Solo la primera carga enseña y enfoca: las navegaciones
                // posteriores no deben robar el foco a otra ventana.
                if !loaded.swap(true, Ordering::Relaxed) {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                if showing_error.swap(false, Ordering::Relaxed) {
                    let _ = window.eval(&remove_error_overlay_script());
                }
            }
        })
        .on_new_window({
            let showing_error = Arc::clone(&showing_error);
            move |target, _features| {
                // Con la página de error en pantalla, cualquier enlace se manda
                // al navegador: el botón de abrir ahí debe funcionar aunque el
                // destino sea el propio sitio.
                if !showing_error.load(Ordering::Relaxed) && opens_inside_app(&app_host, &target) {
                    tauri::webview::NewWindowResponse::Allow
                } else {
                    if let Err(error) = open_in_browser(&target) {
                        eprintln!("DeskWarp: {error}");
                    }
                    tauri::webview::NewWindowResponse::Deny
                }
            }
        });

    if let Some(user_agent) = config
        .user_agent
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        builder = builder.user_agent(user_agent);
    }

    if !guard.is_empty() {
        builder = builder.initialization_script(guard);
    }
    builder = builder.initialization_script(NAVIGATION_SHORTCUTS);

    let icon = crate::window_icon::load(Path::new(&config.icon_path));
    #[cfg(target_os = "linux")]
    let desktop_id = shortcuts::desktop_id(Some(config), icon.is_some());
    if let Some(icon) = icon {
        builder = builder.icon(icon).map_err(|error| error.to_string())?;
    }

    let script = injection_script(config);
    if !script.is_empty() {
        builder = builder.initialization_script(script);
    }

    let window = builder
        .build()
        .map_err(|error| format!("No se pudo abrir la ventana: {error}"))?;
    crate::configure_cache(&window);
    #[cfg(target_os = "linux")]
    crate::window_icon::identify(&window, &desktop_id).map_err(|error| error.to_string())?;
    #[cfg(target_os = "linux")]
    if crate::paste_image::needed() {
        window
            .with_webview(|webview| crate::paste_image::install(&webview.inner()))
            .map_err(|error| error.to_string())?;
    }

    // Al cerrar la ventana el aviso ya no tiene sentido; se marca como cargada
    // para que el vigilante no evalúe nada en un webview destruido.
    {
        let loaded = Arc::clone(&loaded);
        window.on_window_event(move |event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                loaded.store(true, Ordering::Relaxed);
            }
        });
    }

    // Si el sitio tarda en cargar, la ventana se enseña a los pocos segundos; y
    // pasado el tiempo de espera, se muestra una página con reintentar y abrir
    // en el navegador. Si el sitio termina de cargar después, se retira sola.
    std::thread::spawn(move || {
        std::thread::sleep(REVEAL_FALLBACK);
        if loaded.load(Ordering::Relaxed) {
            return;
        }
        let _ = window.show();
        let _ = window.set_focus();

        std::thread::sleep(LOAD_TIMEOUT.saturating_sub(REVEAL_FALLBACK));
        if loaded.load(Ordering::Relaxed) {
            return;
        }
        showing_error.store(true, Ordering::Relaxed);
        if let Err(error) = window.eval(&overlay) {
            eprintln!("DeskWarp: no se pudo mostrar el aviso de carga: {error}");
        }
    });

    Ok(())
}

/// Extrae el `--app-id=<id>` con el que los accesos directos piden una WebApp.
pub fn app_id_from(argv: &[String]) -> Option<String> {
    argv.iter()
        .skip(1)
        .find_map(|argument| argument.strip_prefix("--app-id="))
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

pub fn launch_by_id(app: &AppHandle, id: &str) -> Result<(), String> {
    if crate::focus_existing(app, &format!("webapp_{id}")).map_err(|error| error.to_string())? {
        return Ok(());
    }
    let apps = store::load_all()?;
    let config = apps
        .iter()
        .find(|app| app.id == id)
        .ok_or_else(|| "La aplicación ya no existe.".to_string())?;
    open_window(app, config)
}

#[tauri::command]
pub fn list_webapps() -> Result<Vec<WebAppConfig>, String> {
    store::load_all()
}

#[tauri::command]
pub async fn save_webapp(input: WebAppInput) -> Result<WebAppConfig, String> {
    let apps_file = paths::apps_file()?;
    let icons_dir = paths::icons_dir()?;
    let config = save_webapp_to(input, &apps_file, &icons_dir).await?;

    // Editar no crea accesos directos nuevos: solo actualiza el que ya exista.
    if let Err(error) = shortcuts::sync(&config) {
        eprintln!("DeskWarp: no se pudo actualizar el acceso directo: {error}");
    }

    Ok(config)
}

async fn save_webapp_to(
    input: WebAppInput,
    apps_file: &Path,
    icons_dir: &Path,
) -> Result<WebAppConfig, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("El nombre de la aplicación es obligatorio.".to_string());
    }

    let url = metadata::normalize_and_validate(&input.url)?.to_string();
    let mut apps = store::load_from(apps_file);

    // Normalizar antes de buscar: un id con mayúsculas o con caracteres
    // descartados debe editar la WebApp existente en lugar de duplicarla.
    let requested_id = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(sanitize_token);

    let id = match requested_id {
        Some(id) if id.is_empty() => {
            return Err("No se pudo generar un identificador para la aplicación.".to_string())
        }
        Some(id) => id,
        None => unique_id(&slugify(&name), &apps),
    };

    let existing_index = apps.iter().position(|app| app.id == id);
    let previous = existing_index.map(|index| apps[index].clone());

    let mut icon_path = input.icon_path.unwrap_or_default();
    if !icon_path.is_empty() {
        let within_icons = Path::new(&icon_path).starts_with(icons_dir);
        if !within_icons || !Path::new(&icon_path).is_file() {
            icon_path.clear();
        }
    }
    if icon_path.is_empty() {
        if let Some(source) = input
            .icon_source_url
            .as_deref()
            .map(str::trim)
            .filter(|source| !source.is_empty())
        {
            // El icono detectado ya está descargado; si no, se descarga ahora.
            icon_path = match take_pending_icon(source, &id, icons_dir) {
                Some(path) => path,
                None => download_icon(source, &id, icons_dir)
                    .await
                    .unwrap_or_default(),
            };
        }
    }

    let timestamp = now_ms();
    let config = WebAppConfig {
        id: id.clone(),
        name,
        url,
        icon_path,
        user_agent: clean(input.user_agent),
        inject_css: clean(input.inject_css),
        inject_js: clean(input.inject_js),
        created_at: previous
            .as_ref()
            .map(|item| item.created_at)
            .unwrap_or(timestamp),
        updated_at: timestamp,
    };

    if let Some(index) = existing_index {
        apps[index] = config.clone();
    } else {
        apps.push(config.clone());
    }
    apps.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
    store::save_to(apps_file, &apps)?;

    if let Some(previous) = previous {
        if !previous.icon_path.is_empty() && previous.icon_path != config.icon_path {
            remove_icon_from(&previous.icon_path, icons_dir);
        }
    }

    Ok(config)
}

fn remove_webapp_record(id: &str) -> Result<Option<WebAppConfig>, String> {
    remove_webapp_record_from(id, &paths::apps_file()?)
}

fn remove_webapp_record_from(id: &str, apps_file: &Path) -> Result<Option<WebAppConfig>, String> {
    let mut apps = store::load_from(apps_file);
    let Some(index) = apps.iter().position(|app| app.id == id) else {
        return Ok(None);
    };
    let removed = apps.remove(index);
    store::save_to(apps_file, &apps)?;
    Ok(Some(removed))
}

#[tauri::command]
pub fn delete_webapp(app: AppHandle, id: String) -> Result<(), String> {
    let Some(removed) = remove_webapp_record(&id)? else {
        return Ok(());
    };

    let label = format!("webapp_{}", removed.id);
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.close();
    }
    if let Err(error) = shortcuts::remove(&removed.id) {
        eprintln!("DeskWarp: no se pudo eliminar el acceso directo: {error}");
    }
    if !removed.icon_path.is_empty() {
        remove_icon(&removed.icon_path);
    }
    if let Ok(profiles) = paths::profiles_dir() {
        schedule_profile_removal(app, label, profiles, removed.id);
    }

    Ok(())
}

/// Borra `profiles/<id>` sin tocar nada fuera de la carpeta de perfiles.
fn remove_profile_dir(profiles: &Path, id: &str) -> Result<(), String> {
    if id.is_empty() || sanitize_token(id) != id {
        return Err("El identificador de la aplicación no es válido.".to_string());
    }

    match fs::remove_dir_all(profiles.join(id)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("No se pudo borrar el perfil: {error}")),
    }
}

/// WebKit reescribe la caché del perfil mientras la ventana se cierra, así que
/// esperamos a que la ventana desaparezca antes de borrar el directorio.
fn schedule_profile_removal(app: AppHandle, label: String, profiles: PathBuf, id: String) {
    std::thread::spawn(move || {
        for _ in 0..50 {
            if app.get_webview_window(&label).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        if let Err(error) = remove_profile_dir(&profiles, &id) {
            eprintln!("DeskWarp: no se pudo borrar el perfil de la WebApp: {error}");
        }
    });
}

#[tauri::command]
pub async fn launch_webapp(app: AppHandle, id: String) -> Result<(), String> {
    // Creating a WebView2 window in a synchronous command can deadlock on Windows.
    crate::queue_launch(app, move |app| launch_by_id(app, &id))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn import_icon(source_path: String, token: String) -> Result<String, String> {
    let source = PathBuf::from(&source_path);
    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .ok_or_else(|| "El archivo seleccionado no tiene extensión.".to_string())?;

    if !["png", "ico", "jpg", "jpeg", "webp", "svg"].contains(&extension.as_str()) {
        return Err("Formato de icono no compatible.".to_string());
    }

    let info = fs::metadata(&source)
        .map_err(|_| "No se pudo leer el archivo seleccionado.".to_string())?;
    if !info.is_file() {
        return Err("El archivo seleccionado no es válido.".to_string());
    }
    if info.len() > MAX_ICON_BYTES as u64 {
        return Err("El icono no puede superar los 2 MB.".to_string());
    }

    let directory = paths::icons_dir()?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("No se pudo crear la carpeta de iconos: {error}"))?;

    let token = sanitize_token(&token);
    if token.is_empty() {
        return Err("No se pudo preparar el icono.".to_string());
    }

    let destination = directory.join(format!("{token}.{extension}"));
    fs::copy(&source, &destination)
        .map_err(|error| format!("No se pudo copiar el icono: {error}"))?;

    Ok(destination.to_string_lossy().to_string())
}

#[tauri::command]
pub fn create_desktop_shortcut(id: String) -> Result<String, String> {
    let apps = store::load_all()?;
    let config = apps
        .iter()
        .find(|app| app.id == id)
        .ok_or_else(|| "La aplicación ya no existe.".to_string())?;
    let path = shortcuts::create(config)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn open_data_dir() -> Result<(), String> {
    let directory = paths::data_dir()?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("No se pudo crear la carpeta de datos: {error}"))?;

    #[cfg(target_os = "linux")]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = std::process::Command::new("explorer");

    command
        .arg(&directory)
        .spawn()
        .map_err(|_| "No se pudo abrir la carpeta de datos.".to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_icons_at_the_limit_and_rejects_larger_ones() {
        for size in [MAX_ICON_BYTES, MAX_ICON_BYTES + 1] {
            let response = tauri::http::Response::new(vec![0u8; size]);
            let result = tauri::async_runtime::block_on(read_icon(response.into()));
            assert_eq!(result.is_ok(), size == MAX_ICON_BYTES);
        }
    }

    use crate::test_support::{webapp, TestDir};

    fn test_input(name: &str, url: &str, id: Option<&str>) -> WebAppInput {
        WebAppInput {
            id: id.map(str::to_string),
            name: name.to_string(),
            url: url.to_string(),
            icon_path: None,
            icon_source_url: None,
            user_agent: None,
            inject_css: None,
            inject_js: None,
        }
    }

    #[test]
    fn phase1_create_edit_reload_delete() {
        let sandbox = TestDir::new("phase1");
        let apps_file = sandbox.path.join("config/apps.json");
        let icons_dir = sandbox.path.join("data/icons");

        let created = tauri::async_runtime::block_on(save_webapp_to(
            test_input("Phase1 Local", "http://127.0.0.1:18080/", None),
            &apps_file,
            &icons_dir,
        ))
        .expect("create");
        assert_eq!(created.id, "phase1-local");
        assert_eq!(created.name, "Phase1 Local");
        assert_eq!(created.url, "http://127.0.0.1:18080/");

        let listed = store::load_from(&apps_file);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);

        let edited = tauri::async_runtime::block_on(save_webapp_to(
            test_input(
                "Phase1 Editada",
                "https://example.com/edited",
                Some(&created.id),
            ),
            &apps_file,
            &icons_dir,
        ))
        .expect("edit");
        assert_eq!(edited.id, created.id);
        assert_eq!(edited.created_at, created.created_at);
        assert!(edited.updated_at >= created.updated_at);
        assert_eq!(edited.name, "Phase1 Editada");
        assert_eq!(edited.url, "https://example.com/edited");

        let reloaded = store::load_from(&apps_file);
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].name, "Phase1 Editada");
        assert_eq!(reloaded[0].url, "https://example.com/edited");

        let removed = remove_webapp_record_from(&edited.id, &apps_file)
            .expect("delete")
            .expect("existing app");
        assert_eq!(removed.id, edited.id);
        assert!(store::load_from(&apps_file).is_empty());
        assert!(remove_webapp_record_from(&edited.id, &apps_file)
            .expect("idempotent delete")
            .is_none());
    }

    #[test]
    fn slugifies_names_and_accents() {
        assert_eq!(slugify("WhatsApp Personal"), "whatsapp-personal");
        assert_eq!(slugify("Notión Ñandú"), "notion-nandu");
        assert_eq!(slugify("  ¿??  "), "webapp");
    }

    #[test]
    fn creates_unique_identifiers() {
        let apps = vec![webapp("correo", "Correo")];

        assert_eq!(unique_id("correo", &apps), "correo-2");
        assert_eq!(unique_id("otra", &apps), "otra");
    }

    #[test]
    fn sanitized_ids_edit_the_existing_webapp() {
        let sandbox = TestDir::new("edit-id");
        let apps_file = sandbox.path.join("config/apps.json");
        let icons_dir = sandbox.path.join("data/icons");

        let created = tauri::async_runtime::block_on(save_webapp_to(
            test_input("Correo", "https://example.com/", None),
            &apps_file,
            &icons_dir,
        ))
        .expect("create");
        assert_eq!(created.id, "correo");

        let edited = tauri::async_runtime::block_on(save_webapp_to(
            test_input("Correo Web", "https://example.com/mail", Some("CORREO")),
            &apps_file,
            &icons_dir,
        ))
        .expect("edit with a normalized id");
        assert_eq!(edited.id, "correo");
        assert_eq!(edited.created_at, created.created_at);

        let stored = store::load_from(&apps_file);
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, "correo");
        assert_eq!(stored[0].name, "Correo Web");
    }

    #[test]
    fn rejects_ids_that_normalize_to_nothing() {
        let sandbox = TestDir::new("empty-id");
        let apps_file = sandbox.path.join("config/apps.json");
        let icons_dir = sandbox.path.join("data/icons");

        let result = tauri::async_runtime::block_on(save_webapp_to(
            test_input("Correo", "https://example.com/", Some("###")),
            &apps_file,
            &icons_dir,
        ));

        assert!(result.is_err());
        assert!(store::load_from(&apps_file).is_empty());
    }

    #[test]
    fn keeps_site_and_login_popups_inside_the_app() {
        let url = |value: &str| Url::parse(value).expect("url");

        assert!(opens_inside_app("web.whatsapp.com", &url("about:blank")));
        assert!(opens_inside_app(
            "web.whatsapp.com",
            &url("https://web.whatsapp.com/login")
        ));
        assert!(opens_inside_app(
            "whatsapp.com",
            &url("https://web.whatsapp.com/")
        ));
        assert!(opens_inside_app(
            "web.whatsapp.com",
            &url("https://accounts.google.com/signin")
        ));

        assert!(!opens_inside_app(
            "web.whatsapp.com",
            &url("https://example.com/")
        ));
        assert!(!opens_inside_app(
            "example.com",
            &url("https://example.com.evil.com/")
        ));
        assert!(!opens_inside_app(
            "example.com",
            &url("https://notexample.com/")
        ));
        assert!(!opens_inside_app("example.com", &url("data:text/html,hola")));
    }

    #[test]
    fn removes_the_profile_directory_of_a_deleted_webapp() {
        let sandbox = TestDir::new("profile");
        let profiles = sandbox.path.join("data/profiles");
        let cache = profiles.join("correo/cache");
        fs::create_dir_all(&cache).expect("profile cache");
        fs::write(cache.join("datos"), b"sesion").expect("profile data");

        remove_profile_dir(&profiles, "correo").expect("remove profile");
        assert!(!profiles.join("correo").exists());
        remove_profile_dir(&profiles, "correo").expect("idempotent remove");

        // Un identificador vacío o sin normalizar no puede borrar otros perfiles.
        assert!(remove_profile_dir(&profiles, "").is_err());
        assert!(remove_profile_dir(&profiles, "CORREO").is_err());
        assert!(profiles.is_dir());
    }

    #[test]
    fn takes_the_prefetched_icon_with_the_webapp_name() {
        let sandbox = TestDir::new("pending-icon");
        let icons = sandbox.path.join("data/icons");
        let pending = pending_icons_dir(&icons);
        fs::create_dir_all(&pending).expect("pending dir");
        let url = "https://example.com/apple.png";
        fs::write(
            pending.join(format!("{:016x}.png", hash_url(url))),
            b"\x89PNG",
        )
        .expect("pending icon");

        let adopted = take_pending_icon(url, "correo", &icons).expect("adopted icon");
        assert_eq!(Path::new(&adopted).file_name().unwrap(), "correo.png");
        assert!(Path::new(&adopted).is_file());

        // El pendiente se consume: la próxima vez se descarga de nuevo.
        assert!(take_pending_icon(url, "otra", &icons).is_none());
    }

    #[test]
    fn the_link_guard_targets_this_site_and_the_login_hosts() {
        let guard = external_link_guard("example.com");
        assert!(guard.contains("\"example.com\""));
        assert!(guard.contains("\"accounts.google.com\""));
        assert!(guard.contains("\"appleid.apple.com\""));
        assert!(!guard.contains("__APP_HOST__"));
        assert!(!guard.contains("__AUTH_HOSTS__"));

        // Sin host no hay nada que comparar y no se inyecta nada.
        assert!(external_link_guard("").is_empty());
    }

    #[test]
    fn the_navigation_shortcuts_walk_the_history() {
        assert!(NAVIGATION_SHORTCUTS.contains("ArrowLeft"));
        assert!(NAVIGATION_SHORTCUTS.contains("ArrowRight"));
        assert!(NAVIGATION_SHORTCUTS.contains("history.back()"));
        assert!(NAVIGATION_SHORTCUTS.contains("history.forward()"));
    }

    /// Ruta que propone el motor: la carpeta de descargas y el nombre del sitio.
    fn download_path(dir: &Path, url: &str, name: &str) -> PathBuf {
        download_destination(dir, &Url::parse(url).expect("url"), &dir.join(name))
    }

    #[test]
    fn downloads_keep_the_name_the_site_proposes() {
        let sandbox = TestDir::new("download-names");
        let dir = &sandbox.path;
        // Los chats descargan desde una URL `blob:` que no tiene nombre.
        let blob = "blob:https://web.whatsapp.com/2f1c9a0e-1b2d-4c3e-9f00-aaaabbbbcccc";
        let path = download_path(dir, blob, "Canción número 1 (final).pdf");
        assert_eq!(path, dir.join("Canción número 1 (final).pdf"));
        fs::write(&path, b"%PDF").expect("existing download");
        assert_eq!(
            download_path(dir, blob, "Canción número 1 (final).pdf"),
            dir.join("Canción número 1 (final) (1).pdf")
        );
    }

    #[test]
    fn downloads_without_a_proposed_name_use_the_url() {
        let sandbox = TestDir::new("download-fallback");
        let dir = &sandbox.path;
        let url = "https://example.com/informes/final.pdf?token=1";
        assert_eq!(download_path(dir, url, ""), dir.join("final.pdf"));
        assert_eq!(
            download_path(dir, "https://example.com/", ""),
            dir.join("descarga")
        );
        assert_eq!(
            download_path(dir, "blob:https://example.com/", ""),
            dir.join("descarga")
        );
    }

    #[test]
    fn downloads_cannot_leave_the_folder_or_disguise_themselves() {
        let sandbox = TestDir::new("download-safety");
        let dir = &sandbox.path;
        let url = "blob:https://example.com/";
        for name in [
            "../../.bashrc",
            "..\\..\\autorun.inf",
            "/etc/passwd",
            "a\nb\u{0}.txt",
            "factura\u{202E}fdp.exe",
        ] {
            let path = download_destination(dir, &Url::parse(url).unwrap(), Path::new(name));
            assert_eq!(path.parent(), Some(dir.as_path()), "{name:?}");
            let saved = path.file_name().unwrap().to_string_lossy().to_string();
            assert!(!saved.starts_with('.'), "{saved:?}");
            assert!(!saved.contains(|c: char| c.is_control() || c == '\\' || c == '\u{202E}'));
        }
        assert_eq!(safe_file_name("CON.txt").unwrap(), "_CON.txt");
        assert_eq!(safe_file_name("com1").unwrap(), "_com1");
        assert_eq!(safe_file_name("contrato.txt").unwrap(), "contrato.txt");
        assert_eq!(safe_file_name(" ... "), None);
        let long = safe_file_name(&format!("{}.pdf", "ñ".repeat(300))).unwrap();
        assert!(long.len() <= MAX_NAME_BYTES && long.ends_with("ñ.pdf"));
    }

    #[test]
    fn blob_windows_follow_the_origin_that_created_them() {
        let blob = |origin: &str| Url::parse(&format!("blob:{origin}/2f1c9a0e")).unwrap();
        assert!(opens_inside_app("web.whatsapp.com", &blob("https://web.whatsapp.com")));
        assert!(!opens_inside_app("web.whatsapp.com", &blob("https://evil.example")));
        assert!(!opens_inside_app("web.whatsapp.com", &Url::parse("blob:null/2f1c").unwrap()));
    }

    #[test]
    fn the_error_overlay_escapes_the_app_name() {
        let script = error_overlay_script("Correo \"raro\"", "https://example.com/a?b=1");
        assert!(script.contains(r#"id: "deskwarp-error""#));
        assert!(script.contains(r#"name: "Correo \"raro\""#));
        assert!(script.contains(r#"url: "https://example.com/a?b=1""#));
        assert!(remove_error_overlay_script().contains(ERROR_OVERLAY_ID));

        // Un nombre con marcas de plantilla no puede cambiar el script.
        let tricky = error_overlay_script("__APP_URL__", "https://example.com/");
        assert!(tricky.contains(r#"name: "__APP_URL__""#));
        assert!(tricky.contains(r#"url: "https://example.com/""#));
    }

    #[test]
    fn reads_the_app_id_from_the_launch_arguments() {
        let args = |values: &[&str]| {
            values
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
        };

        assert_eq!(
            app_id_from(&args(&["deskwarp", "--app-id=correo"])),
            Some("correo".to_string())
        );
        assert_eq!(
            app_id_from(&args(&["deskwarp", "--app-id=correo", "--app-id=otra"])),
            Some("correo".to_string())
        );
        assert_eq!(app_id_from(&args(&["deskwarp"])), None);
        assert_eq!(app_id_from(&args(&["deskwarp", "--app-id="])), None);
    }
}

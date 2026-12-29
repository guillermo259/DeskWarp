use crate::metadata;
use crate::models::{WebAppConfig, WebAppInput};
use crate::paths;
use crate::shortcuts;
use crate::store;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use url::Url;

pub fn now_ms() -> i64 {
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

pub fn slugify(name: &str) -> String {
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
        .timeout(Duration::from_secs(10))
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

fn open_window(app: &AppHandle, config: &WebAppConfig) -> Result<(), String> {
    let label = format!("webapp_{}", config.id);

    let url = metadata::normalize_and_validate(&config.url)?;
    let profile = paths::profiles_dir()?.join(sanitize_token(&config.id));
    fs::create_dir_all(&profile)
        .map_err(|error| format!("No se pudo crear el perfil aislado: {error}"))?;

    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .title(config.name.clone())
        .visible(!cfg!(target_os = "linux"))
        .inner_size(1200.0, 800.0)
        .min_inner_size(480.0, 360.0)
        .center()
        .data_directory(profile);

    if let Some(user_agent) = config
        .user_agent
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        builder = builder.user_agent(user_agent);
    }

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
    crate::window_icon::show(&window, &desktop_id).map_err(|error| error.to_string())?;

    Ok(())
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
    save_webapp_to(input, &apps_file, &icons_dir).await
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

    let existing_index = input
        .id
        .as_ref()
        .and_then(|id| apps.iter().position(|app| &app.id == id));
    let previous = existing_index.map(|index| apps[index].clone());

    let id = match input
        .id
        .as_ref()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
    {
        Some(id) => sanitize_token(id),
        None => unique_id(&slugify(&name), &apps),
    };
    if id.is_empty() {
        return Err("No se pudo generar un identificador para la aplicación.".to_string());
    }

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
            if let Ok(downloaded) = download_icon(source, &id, icons_dir).await {
                icon_path = downloaded;
            }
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
        minimize_to_tray: previous
            .as_ref()
            .map(|item| item.minimize_to_tray)
            .unwrap_or(false),
        enable_notifications: previous
            .as_ref()
            .map(|item| item.enable_notifications)
            .unwrap_or(false),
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

    if let Some(window) = app.get_webview_window(&format!("webapp_{}", removed.id)) {
        let _ = window.close();
    }
    #[cfg(target_os = "linux")]
    shortcuts::remove(&removed.id);
    if !removed.icon_path.is_empty() {
        remove_icon(&removed.icon_path);
    }

    Ok(())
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

    let metadata = fs::metadata(&source)
        .map_err(|_| "No se pudo leer el archivo seleccionado.".to_string())?;
    if !metadata.is_file() {
        return Err("El archivo seleccionado no es válido.".to_string());
    }
    if metadata.len() > MAX_ICON_BYTES as u64 {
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

    struct TestSandbox {
        root: PathBuf,
    }

    impl TestSandbox {
        fn new(label: &str) -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let root = std::env::temp_dir()
                .join(format!("deskwarp-{label}-{}-{stamp}", std::process::id()));
            fs::create_dir(&root).expect("sandbox root");
            Self { root }
        }
    }

    impl Drop for TestSandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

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
        let sandbox = TestSandbox::new("phase1");
        let apps_file = sandbox.root.join("config/apps.json");
        let icons_dir = sandbox.root.join("data/icons");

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
        let apps = vec![WebAppConfig {
            id: "correo".to_string(),
            name: "Correo".to_string(),
            url: "https://example.com".to_string(),
            icon_path: String::new(),
            user_agent: None,
            inject_css: None,
            inject_js: None,
            minimize_to_tray: false,
            enable_notifications: false,
            created_at: 0,
            updated_at: 0,
        }];

        assert_eq!(unique_id("correo", &apps), "correo-2");
        assert_eq!(unique_id("otra", &apps), "otra");
    }
}

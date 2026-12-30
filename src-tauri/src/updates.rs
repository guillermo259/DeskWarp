//! Aviso de versiones nuevas publicadas en GitHub. Solo consulta y avisa: la
//! descarga y la instalación las hace el usuario.

use crate::{metadata, paths, webapps};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use url::Url;

const REPOSITORY: &str = "https://github.com/guillermo259/DeskWarp";
const RELEASES_API: &str =
    "https://api.github.com/repos/guillermo259/DeskWarp/releases?per_page=20";
/// GitHub se consulta como mucho una vez al día, aunque la app se reinicie.
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// Cada cuánto mira una instancia abierta durante días si ya toca consultar.
const WAKE_EVERY: Duration = Duration::from_secs(60 * 60);

/// Serializa las lecturas y escrituras de `updates.json`.
static LOCK: tauri::async_runtime::Mutex<()> = tauri::async_runtime::Mutex::const_new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct State {
    enabled: bool,
    checked_at: u64,
    latest: Option<String>,
    notified: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            enabled: true,
            checked_at: 0,
            latest: None,
            notified: None,
        }
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    current: String,
    enabled: bool,
    available: Option<String>,
}

/// Quien usa una versión estable solo recibe estables; quien usa una beta, todas.
fn eligible(current: &Version, version: &Version) -> bool {
    !current.pre.is_empty() || version.pre.is_empty()
}

fn highest(current: &Version, releases: &[Release]) -> Option<Version> {
    releases
        .iter()
        .filter(|release| !release.draft && (!current.pre.is_empty() || !release.prerelease))
        .filter_map(|release| Version::parse(release.tag_name.trim_start_matches('v')).ok())
        .filter(|version| eligible(current, version))
        .max()
}

fn newer(current: &Version, latest: Option<&str>) -> Option<String> {
    Version::parse(latest?)
        .ok()
        .filter(|version| version > current && eligible(current, version))
        .map(|version| version.to_string())
}

fn is_due(state: &State, now: u64) -> bool {
    // Un reloj que retrocede no debe dejar la consulta bloqueada en el futuro.
    now < state.checked_at || now - state.checked_at >= CHECK_EVERY.as_secs()
}

fn state_path() -> Result<PathBuf, String> {
    Ok(paths::config_dir()?.join("updates.json"))
}

fn load(path: &Path) -> State {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(path: &Path, state: &State) -> Result<(), String> {
    let error = |error| format!("No se pudo guardar el estado de actualizaciones: {error}");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(error)?;
    }
    let json = serde_json::to_vec_pretty(state).map_err(|cause| cause.to_string())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json).map_err(error)?;
    fs::rename(&temporary, path).map_err(error)
}

async fn fetch_releases() -> Result<Vec<Release>, String> {
    const UNREACHABLE: &str = "No se pudo conectar con GitHub.";
    let response = metadata::http_client()?
        .get(RELEASES_API)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| UNREACHABLE.to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub respondió con el código {}.",
            response.status().as_u16()
        ));
    }
    let body = response
        .bytes()
        .await
        .map_err(|_| UNREACHABLE.to_string())?;
    serde_json::from_slice(&body).map_err(|_| "GitHub devolvió una respuesta inesperada.".into())
}

/// Devuelve el estado, consultando GitHub si toca o si se pide expresamente.
async fn refresh(current: &Version, force: bool, path: &Path) -> Result<State, String> {
    let _guard = LOCK.lock().await;
    let mut state = load(path);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    if force || (state.enabled && is_due(&state, now)) {
        match fetch_releases().await {
            Ok(releases) => {
                state.checked_at = now;
                state.latest = highest(current, &releases).map(|version| version.to_string());
                save(path, &state)?;
            }
            // Sin red, la comprobación automática se calla y reintenta después.
            Err(error) if force => return Err(error),
            Err(error) => eprintln!("DeskWarp: {error}"),
        }
    }
    Ok(state)
}

fn status(current: &Version, state: &State, asked: bool) -> UpdateStatus {
    UpdateStatus {
        current: current.to_string(),
        enabled: state.enabled,
        available: (state.enabled || asked)
            .then(|| newer(current, state.latest.as_deref()))
            .flatten(),
    }
}

#[tauri::command]
pub async fn update_status(app: AppHandle, force: bool) -> Result<UpdateStatus, String> {
    let current = app.package_info().version.clone();
    let state = refresh(&current, force, &state_path()?).await?;
    Ok(status(&current, &state, force))
}

#[tauri::command]
pub async fn set_update_notices(enabled: bool) -> Result<(), String> {
    let _guard = LOCK.lock().await;
    let path = state_path()?;
    let mut state = load(&path);
    state.enabled = enabled;
    save(&path, &state)
}

/// La URL se construye aquí a partir de una versión válida: el panel no puede
/// pedir que se abra otra cosa.
fn release_url(version: &str) -> Result<Url, String> {
    let version = Version::parse(version).map_err(|_| "La versión no es válida.".to_string())?;
    Url::parse(&format!("{REPOSITORY}/releases/tag/v{version}"))
        .map_err(|_| "La versión no es válida.".to_string())
}

#[tauri::command]
pub fn open_release_page(version: String) -> Result<(), String> {
    webapps::open_in_browser(&release_url(&version)?)
}

/// Con el panel abierto el aviso lo pinta la interfaz. Si solo hay WebApps, se
/// envía una notificación del sistema, una vez por versión.
async fn notify(app: &AppHandle) -> Result<(), String> {
    let current = app.package_info().version.clone();
    let path = state_path()?;
    let state = refresh(&current, false, &path).await?;
    let Some(version) = status(&current, &state, false).available else {
        return Ok(());
    };
    if state.notified.as_deref() == Some(version.as_str())
        || app.get_webview_window("main").is_some()
    {
        return Ok(());
    }
    app.notification()
        .builder()
        .title("Nueva versión de DeskWarp")
        .body(format!(
            "Ya está disponible la {version}. Abre DeskWarp para descargarla."
        ))
        .show()
        .map_err(|error| format!("No se pudo mostrar el aviso: {error}"))?;
    let _guard = LOCK.lock().await;
    let mut state = load(&path);
    state.notified = Some(version);
    save(&path, &state)
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || loop {
        if let Err(error) = tauri::async_runtime::block_on(notify(&app)) {
            eprintln!("DeskWarp: {error}");
        }
        std::thread::sleep(WAKE_EVERY);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestDir;

    fn version(text: &str) -> Version {
        Version::parse(text).expect("version")
    }

    /// Misma forma que la respuesta de GitHub, con campos que se ignoran.
    fn releases() -> Vec<Release> {
        serde_json::from_str(
            r#"[
              {"tag_name":"v2.0.0","draft":true,"prerelease":false,"id":1},
              {"tag_name":"v1.1.0-beta","draft":false,"prerelease":true,"assets":[]},
              {"tag_name":"v1.0.1","draft":false,"prerelease":false},
              {"tag_name":"v1.0.0","draft":false,"prerelease":false},
              {"tag_name":"nightly","draft":false,"prerelease":false}
            ]"#,
        )
        .expect("releases")
    }

    #[test]
    fn stable_users_only_hear_about_stable_releases() {
        assert_eq!(
            highest(&version("1.0.0"), &releases()),
            Some(version("1.0.1"))
        );
        assert_eq!(newer(&version("1.0.0"), Some("1.1.0-beta")), None);
    }

    #[test]
    fn beta_users_also_hear_about_betas() {
        assert_eq!(
            highest(&version("1.0.0-beta"), &releases()),
            Some(version("1.1.0-beta"))
        );
        assert_eq!(
            newer(&version("1.0.0-beta"), Some("1.0.0")),
            Some("1.0.0".into())
        );
    }

    #[test]
    fn only_a_higher_version_is_announced() {
        let current = version("1.0.0");
        assert_eq!(newer(&current, Some("1.0.0")), None);
        assert_eq!(newer(&current, Some("0.9.0")), None);
        assert_eq!(newer(&current, Some("1.2.0")), Some("1.2.0".into()));
        assert_eq!(newer(&current, None), None);
    }

    #[test]
    fn disabled_notices_stay_quiet_unless_asked() {
        let state = State {
            enabled: false,
            latest: Some("1.2.0".into()),
            ..State::default()
        };
        assert_eq!(status(&version("1.0.0"), &state, false).available, None);
        assert_eq!(
            status(&version("1.0.0"), &state, true).available,
            Some("1.2.0".into())
        );
    }

    #[test]
    fn checks_once_a_day() {
        let state = State {
            checked_at: 1_000_000,
            ..State::default()
        };
        assert!(!is_due(&state, 1_000_000 + CHECK_EVERY.as_secs() - 1));
        assert!(is_due(&state, 1_000_000 + CHECK_EVERY.as_secs()));
        assert!(is_due(&state, 999_999));
    }

    #[test]
    fn remembers_preferences_and_survives_a_broken_file() {
        let root = TestDir::new("updates");
        let path = root.path.join("updates.json");
        assert!(load(&path).enabled);
        save(
            &path,
            &State {
                enabled: false,
                ..State::default()
            },
        )
        .expect("save");
        assert!(!load(&path).enabled);
        fs::write(&path, "{").expect("corrupt");
        assert!(load(&path).enabled);
    }

    #[test]
    fn only_opens_release_pages_of_this_project() {
        assert_eq!(
            release_url("1.2.0").expect("url").as_str(),
            "https://github.com/guillermo259/DeskWarp/releases/tag/v1.2.0"
        );
        assert!(release_url("1.2.0/../../x").is_err());
        assert!(release_url("https://example.com").is_err());
    }
}

use crate::models::WebAppConfig;
use crate::paths;
use std::fs;
use std::path::Path;

pub fn load_from(path: &Path) -> Vec<WebAppConfig> {
    let Ok(contents) = fs::read_to_string(path) else {
        return Vec::new();
    };

    match serde_json::from_str::<Vec<WebAppConfig>>(&contents) {
        Ok(mut apps) => {
            apps.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
            apps
        }
        Err(_) => {
            let _ = fs::rename(path, path.with_extension("json.corrupt"));
            Vec::new()
        }
    }
}

pub fn load_all() -> Result<Vec<WebAppConfig>, String> {
    Ok(load_from(&paths::apps_file()?))
}

pub fn save_to(path: &Path, apps: &[WebAppConfig]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("No se pudo crear la carpeta de configuración: {error}"))?;
    }

    let json = serde_json::to_string_pretty(apps)
        .map_err(|error| format!("No se pudo serializar la configuración: {error}"))?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json)
        .map_err(|error| format!("No se pudo escribir la configuración: {error}"))?;
    fs::rename(&temporary, path)
        .map_err(|error| format!("No se pudo guardar la configuración: {error}"))?;
    Ok(())
}

pub fn save_all(apps: &[WebAppConfig]) -> Result<(), String> {
    save_to(&paths::apps_file()?, apps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str, updated_at: i64) -> WebAppConfig {
        WebAppConfig {
            id: id.to_string(),
            name: format!("App {id}"),
            url: "https://example.com".to_string(),
            icon_path: String::new(),
            user_agent: None,
            inject_css: None,
            inject_js: None,
            minimize_to_tray: false,
            enable_notifications: false,
            created_at: updated_at,
            updated_at,
        }
    }

    fn temporary_dir(label: &str) -> std::path::PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let directory =
            std::env::temp_dir().join(format!("deskwarp-{label}-{}-{stamp}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("temporary directory");
        directory
    }

    #[test]
    fn round_trips_and_sorts_by_recent_update() {
        let directory = temporary_dir("store");
        let file = directory.join("apps.json");
        let apps = vec![sample("uno", 1), sample("dos", 2)];

        save_to(&file, &apps).expect("save");
        let loaded = load_from(&file);

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, "dos");
        assert_eq!(loaded[1].id, "uno");

        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn backs_up_corrupted_files() {
        let directory = temporary_dir("corrupt");
        let file = directory.join("apps.json");
        fs::write(&file, "{ esto no es json").expect("write corrupt file");

        let loaded = load_from(&file);

        assert!(loaded.is_empty());
        assert!(!file.exists());
        assert!(directory.join("apps.json.corrupt").exists());

        let _ = fs::remove_dir_all(directory);
    }
}

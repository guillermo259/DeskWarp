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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{webapp, TestDir};

    #[test]
    fn round_trips_and_sorts_by_recent_update() {
        let dir = TestDir::new("store");
        let file = dir.path.join("apps.json");
        let mut older = webapp("uno", "App uno");
        older.updated_at = 1;
        let mut newer = webapp("dos", "App dos");
        newer.updated_at = 2;

        save_to(&file, &[older, newer]).expect("save");
        let loaded = load_from(&file);

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, "dos");
        assert_eq!(loaded[1].id, "uno");
    }

    #[test]
    fn backs_up_corrupted_files() {
        let dir = TestDir::new("corrupt");
        let file = dir.path.join("apps.json");
        fs::write(&file, "{ esto no es json").expect("write corrupt file");

        let loaded = load_from(&file);

        assert!(loaded.is_empty());
        assert!(!file.exists());
        assert!(dir.path.join("apps.json.corrupt").exists());
    }
}

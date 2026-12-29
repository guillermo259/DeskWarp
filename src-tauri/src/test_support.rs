//! Andamiaje compartido por los tests de módulo.

use crate::models::WebAppConfig;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Carpeta temporal propia de cada test. Se borra al soltarla.
pub struct TestDir {
    pub path: PathBuf,
}

impl TestDir {
    pub fn new(label: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("deskwarp-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).expect("carpeta temporal de test");
        Self { path }
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// WebApp mínima para los tests: sin icono, sin inyecciones y con marcas de
/// tiempo a cero.
pub fn webapp(id: &str, name: &str) -> WebAppConfig {
    WebAppConfig {
        id: id.to_string(),
        name: name.to_string(),
        url: "https://example.com".to_string(),
        icon_path: String::new(),
        user_agent: None,
        inject_css: None,
        inject_js: None,
        created_at: 0,
        updated_at: 0,
    }
}

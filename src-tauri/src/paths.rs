use std::path::PathBuf;

fn base_dir(getter: fn() -> Option<PathBuf>, label: &str) -> Result<PathBuf, String> {
    getter()
        .map(|path| path.join("deskwarp"))
        .ok_or_else(|| format!("No se pudo localizar el directorio {label}."))
}

pub fn config_dir() -> Result<PathBuf, String> {
    base_dir(dirs::config_dir, "de configuración")
}

pub fn data_dir() -> Result<PathBuf, String> {
    base_dir(dirs::data_dir, "de datos")
}

pub fn apps_file() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("apps.json"))
}

pub fn icons_dir() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("icons"))
}

pub fn profiles_dir() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("profiles"))
}

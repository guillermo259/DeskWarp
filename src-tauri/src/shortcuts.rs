use crate::models::WebAppConfig;
use std::fs;
use std::path::PathBuf;

pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))?;
    let applications = dirs::data_dir()
        .ok_or_else(|| "No se pudo localizar el directorio de aplicaciones.".to_string())?
        .join("applications");

    fs::create_dir_all(&applications)
        .map_err(|error| format!("No se pudo crear el directorio de aplicaciones: {error}"))?;

    let icon_line = if config.icon_path.is_empty() {
        String::new()
    } else {
        format!("Icon={}\n", config.icon_path)
    };
    let name = config.name.replace('\n', " ").replace('\r', " ");

    let content = format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name={name}\n\
         Comment=WebApp creada con DeskWarp\n\
         Exec=\"{}\" --app-id={}\n\
         {icon_line}\
         Terminal=false\n\
         Categories=Network;Utility;\n\
         StartupWMClass=DeskWarp\n",
        executable.to_string_lossy(),
        config.id
    );

    let path = applications.join(format!("deskwarp-{}.desktop", config.id));
    fs::write(&path, content)
        .map_err(|error| format!("No se pudo escribir el acceso directo: {error}"))?;

    Ok(path)
}

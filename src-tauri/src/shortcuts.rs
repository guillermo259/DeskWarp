#[cfg(target_os = "linux")]
pub use platform::{desktop_id, remove};

use crate::models::WebAppConfig;
use std::path::PathBuf;

fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() || crate::webapps::sanitize_token(id) != id {
        return Err("El identificador de la aplicación no es válido.".to_string());
    }
    Ok(())
}

pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
    validate_id(&config.id)?;
    platform::create(config)
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::fs;
    use std::path::Path;

    const OWNER: &str = "X-DeskWarp-Managed=true";
    const PANEL: &str = "app.deskwarp.Panel";

    pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
        let valid_icon = crate::window_icon::load(Path::new(&config.icon_path)).is_some();
        register(Some(config), true, valid_icon).map(|(_, path)| path)
    }

    // Wayland looks up the icon by desktop file ID, including for windows
    // opened from the panel without a user-created launcher.
    pub fn desktop_id(config: Option<&WebAppConfig>, valid_icon: bool) -> String {
        if config.is_none() && Path::new("/usr/share/applications/DeskWarp.desktop").is_file() {
            return "DeskWarp".into();
        }
        match register(config, false, valid_icon) {
            Ok((id, _)) => id,
            Err(error) => {
                eprintln!("DeskWarp: {error}");
                "DeskWarp".into()
            }
        }
    }

    fn register(
        config: Option<&WebAppConfig>,
        visible: bool,
        valid_icon: bool,
    ) -> Result<(String, PathBuf), String> {
        if let Some(app) = config {
            validate_id(&app.id)?;
        }
        let executable = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .map(Ok)
            .unwrap_or_else(std::env::current_exe)
            .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))?;
        let data = dirs::data_dir()
            .ok_or_else(|| "No se pudo localizar el directorio de aplicaciones.".to_string())?;
        create_in(config, &executable, &data, visible, valid_icon)
            .map_err(|error| format!("No se pudo registrar el icono de la ventana: {error}"))
    }

    fn owned(content: &str, id: &str) -> bool {
        content.lines().any(|line| line == OWNER)
            || (content
                .lines()
                .any(|line| line == "Comment=WebApp creada con DeskWarp")
                && content.lines().any(|line| {
                    line.starts_with("Exec=") && line.ends_with(&format!(" --app-id={id}"))
                }))
    }

    pub fn remove(id: &str) {
        if validate_id(id).is_err() {
            return;
        }
        if let Some(data) = dirs::data_dir() {
            let path = data.join(format!("applications/deskwarp-{id}.desktop"));
            if fs::read_to_string(&path).is_ok_and(|entry| owned(&entry, id)) {
                let _ = fs::remove_file(path);
            }
        }
    }

    fn create_in(
        config: Option<&WebAppConfig>,
        executable: &Path,
        data: &Path,
        visible: bool,
        valid_icon: bool,
    ) -> std::io::Result<(String, PathBuf)> {
        use std::io::{Error, ErrorKind};
        let applications = data.join("applications");
        fs::create_dir_all(&applications)?;
        let (desktop_id, name, argument) = match config {
            Some(app) => (
                format!("deskwarp-{}", app.id),
                app.name.as_str(),
                format!(" --app-id={}", app.id),
            ),
            None => (PANEL.to_string(), "DeskWarp", String::new()),
        };
        let path = applications.join(format!("{desktop_id}.desktop"));
        let previous = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => {
                let entry = fs::read_to_string(&path)?;
                if !owned(&entry, config.map_or("", |app| &app.id)) {
                    return Err(Error::new(
                        ErrorKind::AlreadyExists,
                        "El acceso pertenece a otra aplicación",
                    ));
                }
                Some(entry)
            }
            Ok(_) => {
                return Err(Error::new(
                    ErrorKind::AlreadyExists,
                    "Ruta de acceso ocupada",
                ))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let hidden = !visible
            && previous
                .as_ref()
                .is_none_or(|entry| entry.lines().any(|line| line == "NoDisplay=true"));
        let icon = if let Some(app) = config.filter(|app| {
            valid_icon || (app.icon_path.ends_with(".svg") && Path::new(&app.icon_path).is_file())
        }) {
            escape_value(&app.icon_path)
        } else {
            let logo = data.join("deskwarp/brand.png");
            write_changed(&logo, include_bytes!("../icons/128x128.png"))?;
            escape_value(&logo.to_string_lossy())
        };
        let name = escape_value(&name.replace(['\n', '\r'], " "));
        let executable = executable.to_string_lossy();
        if executable.contains('=') || executable.chars().any(char::is_control) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "Ruta de ejecutable no compatible",
            ));
        }
        // Exec quoting is applied after desktop-value unescaping, so each
        // backslash generated by quoting must also be escaped as a value.
        let executable = executable
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('`', "\\`")
            .replace('$', "\\$")
            .replace('%', "%%")
            .replace('\\', "\\\\");

        let content = format!(
            "[Desktop Entry]\n\
             Version=1.0\n\
             Type=Application\n\
             Name={name}\n\
             {OWNER}\n\
             Exec=\"{executable}\"{argument}\n\
             Icon={icon}\n\
             NoDisplay={hidden}\n\
             Terminal=false\n\
             Categories=Network;\n\
             StartupWMClass={desktop_id}\n"
        );
        if previous.as_deref() != Some(&content) {
            fs::write(&path, content)?;
        }
        Ok((desktop_id, path))
    }

    fn write_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        if fs::read(path).as_deref().ok() != Some(bytes) {
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, bytes)?;
        }
        Ok(())
    }

    fn escape_value(value: &str) -> String {
        value
            .replace('\\', "\\\\")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::models::WebAppConfig;
        use std::time::{SystemTime, UNIX_EPOCH};

        #[test]
        fn shortcut_uses_the_supplied_executable_and_app_id() {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("deskwarp-shortcut-{}-{stamp}", std::process::id()));
            let executable = root.join("Desk Warp/test$`\"\\%version.AppImage");
            let config = WebAppConfig {
                id: "prueba".into(),
                name: "Prueba Linux".into(),
                url: "https://example.com".into(),
                icon_path: String::new(),
                user_agent: None,
                inject_css: None,
                inject_js: None,
                minimize_to_tray: false,
                enable_notifications: false,
                created_at: 0,
                updated_at: 0,
            };

            let (id, path) =
                create_in(Some(&config), &executable, &root, false, false).expect("register");
            assert_eq!(id, "deskwarp-prueba");
            let hidden = fs::read_to_string(&path).unwrap();
            assert!(hidden.contains("NoDisplay=true\n"));
            assert!(hidden.contains("StartupWMClass=deskwarp-prueba\n"));
            assert!(root.join("deskwarp/brand.png").is_file());
            create_in(Some(&config), &executable, &root, true, false).expect("shortcut");
            create_in(Some(&config), &executable, &root, false, false).expect("reopen");
            let contents = fs::read_to_string(&path).expect("read shortcut");
            assert!(contents.contains("NoDisplay=false\n"));
            assert!(contents.contains("Name=Prueba Linux\n"));
            assert!(contents.contains("%%version.AppImage\" --app-id=prueba\n"));
            if let Ok(result) = std::process::Command::new("desktop-file-validate")
                .arg(&path)
                .output()
            {
                assert!(
                    result.status.success(),
                    "{}",
                    String::from_utf8_lossy(&result.stderr)
                );
            }
            fs::remove_dir_all(root).expect("remove temporary shortcut");
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::ffi::{OsStr, OsString};
    use std::fs;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::Path;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        FOLDERID_Programs, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
    };

    pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
        let executable = std::env::current_exe()
            .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))?;
        let applications = programs_dir()?.join("DeskWarp");
        create_in(config, &executable, &applications)
    }

    fn programs_dir() -> Result<PathBuf, String> {
        // Windows owns this buffer until it is released with CoTaskMemFree.
        unsafe {
            let raw = SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None).map_err(
                |error| format!("No se pudo localizar el menú de aplicaciones: {error}"),
            )?;
            let mut length = 0;
            while *raw.0.add(length) != 0 {
                length += 1;
            }
            let path = PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(
                raw.0, length,
            )));
            CoTaskMemFree(Some(raw.0.cast()));
            Ok(path)
        }
    }

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    fn shortcut_filename(config: &WebAppConfig) -> String {
        let cleaned: String = config
            .name
            .chars()
            .take(80)
            .map(|character| {
                if character.is_control()
                    || matches!(
                        character,
                        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                    )
                {
                    ' '
                } else {
                    character
                }
            })
            .collect();
        let cleaned = cleaned.trim().trim_end_matches('.').trim();
        let name = if cleaned.is_empty() {
            "WebApp"
        } else {
            cleaned
        };
        format!("{name} - {}.lnk", config.id)
    }

    struct ComApartment;

    impl Drop for ComApartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }

    // COM is initialized on a dedicated thread so this works regardless of the
    // apartment type already used by Tauri's event loop.
    fn run_in_sta<T: Send, F: FnOnce() -> Result<T, String> + Send>(work: F) -> Result<T, String> {
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() }
                        .map_err(|error| format!("No se pudo iniciar Windows COM: {error}"))?;
                    let _apartment = ComApartment;
                    work()
                })
                .join()
                .map_err(|_| "No se pudo crear el acceso directo de Windows.".to_string())?
        })
    }

    fn create_in(
        config: &WebAppConfig,
        executable: &Path,
        applications: &Path,
    ) -> Result<PathBuf, String> {
        fs::create_dir_all(applications)
            .map_err(|error| format!("No se pudo crear el directorio de aplicaciones: {error}"))?;
        let path = applications.join(shortcut_filename(config));

        run_in_sta(|| {
            let executable_wide = wide(executable.as_os_str());
            let arguments_wide = wide(OsStr::new(&format!("--app-id={}", config.id)));
            let description_wide = wide(OsStr::new(&config.name));
            let shortcut_wide = wide(path.as_os_str());

            unsafe {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                    .map_err(|error| format!("No se pudo crear el acceso directo: {error}"))?;
                link.SetPath(PCWSTR(executable_wide.as_ptr()))
                    .and_then(|_| link.SetArguments(PCWSTR(arguments_wide.as_ptr())))
                    .and_then(|_| link.SetDescription(PCWSTR(description_wide.as_ptr())))
                    .map_err(|error| format!("No se pudo configurar el acceso directo: {error}"))?;

                let icon = Path::new(&config.icon_path);
                if icon.is_file()
                    && icon
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("ico"))
                {
                    let icon_wide = wide(icon.as_os_str());
                    link.SetIconLocation(PCWSTR(icon_wide.as_ptr()), 0)
                        .map_err(|error| {
                            format!("No se pudo configurar el icono del acceso directo: {error}")
                        })?;
                }

                let persist: IPersistFile = link
                    .cast()
                    .map_err(|error| format!("No se pudo preparar el acceso directo: {error}"))?;
                persist
                    .Save(PCWSTR(shortcut_wide.as_ptr()), true)
                    .map_err(|error| format!("No se pudo guardar el acceso directo: {error}"))?;
            }
            Ok(())
        })?;
        Ok(path)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{SystemTime, UNIX_EPOCH};
        use windows::Win32::System::Com::STGM_READ;
        use windows::Win32::UI::Shell::SLGP_RAWPATH;

        #[test]
        fn shortcut_contains_app_id_and_supports_unicode_paths() {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("deskwarp-shortcut-{}-{stamp}", std::process::id()));
            let executable = root.join("Espacio y acento").join("deskwarp.exe");
            fs::create_dir_all(executable.parent().unwrap()).unwrap();
            fs::write(&executable, []).unwrap();
            let config = WebAppConfig {
                id: "prueba".into(),
                name: "Prueba: sesión".into(),
                url: "https://example.com".into(),
                icon_path: String::new(),
                user_agent: None,
                inject_css: None,
                inject_js: None,
                minimize_to_tray: false,
                enable_notifications: false,
                created_at: 0,
                updated_at: 0,
            };
            let path = create_in(&config, &executable, &root).expect("create shortcut");
            assert!(path.is_file());
            assert_eq!(path.file_name().unwrap(), "Prueba  sesión - prueba.lnk");

            let (arguments, target) = run_in_sta(|| unsafe {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                    .map_err(|error| error.to_string())?;
                let persist: IPersistFile = link.cast().map_err(|error| error.to_string())?;
                let path_wide = wide(path.as_os_str());
                persist
                    .Load(PCWSTR(path_wide.as_ptr()), STGM_READ)
                    .map_err(|error| error.to_string())?;
                let mut buffer = [0_u16; 256];
                link.GetArguments(&mut buffer)
                    .map_err(|error| error.to_string())?;
                let length = buffer
                    .iter()
                    .position(|character| *character == 0)
                    .unwrap_or(buffer.len());
                let arguments = String::from_utf16_lossy(&buffer[..length]);
                let mut target = [0_u16; 1024];
                link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
                    .map_err(|error| error.to_string())?;
                let length = target
                    .iter()
                    .position(|character| *character == 0)
                    .unwrap_or(target.len());
                Ok((
                    arguments,
                    PathBuf::from(OsString::from_wide(&target[..length])),
                ))
            })
            .expect("read shortcut arguments");
            assert_eq!(arguments, "--app-id=prueba");
            // The Windows shell may expand an 8.3 path such as RUNNER~1 to
            // its long form; compare the resolved files instead of the text.
            assert_eq!(
                fs::canonicalize(&target).expect("resolve shortcut target"),
                fs::canonicalize(&executable).expect("resolve expected executable")
            );
            fs::remove_dir_all(root).unwrap();
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod platform {
    use super::*;

    pub fn create(_config: &WebAppConfig) -> Result<PathBuf, String> {
        Err("Los accesos directos no están disponibles en este sistema.".to_string())
    }
}

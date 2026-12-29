#[cfg(target_os = "linux")]
pub use platform::desktop_id;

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

/// Mantiene sincronizado el acceso directo de una WebApp editada.
///
/// Si el usuario nunca creó un acceso directo no se crea uno nuevo: solo se
/// actualiza el que ya existía, incluido el renombrado del archivo `.lnk`.
pub fn sync(config: &WebAppConfig) -> Result<(), String> {
    validate_id(&config.id)?;
    platform::sync(config)
}

/// Elimina los accesos directos que apunten a la WebApp indicada.
pub fn remove(id: &str) -> Result<(), String> {
    validate_id(id)?;
    platform::remove(id)
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::fs;
    use std::io::{Error, ErrorKind};
    use std::path::Path;

    const OWNER: &str = "X-DeskWarp-Managed=true";
    const PANEL: &str = "app.deskwarp.Panel";

    fn executable_path() -> Result<PathBuf, String> {
        // The running AppImage binary is mounted temporarily; its launcher must
        // point to the original AppImage so it still works after the app exits.
        std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .map(Ok)
            .unwrap_or_else(std::env::current_exe)
            .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))
    }

    fn data_dir() -> Result<PathBuf, String> {
        dirs::data_dir()
            .ok_or_else(|| "No se pudo localizar el directorio de aplicaciones.".to_string())
    }

    fn shortcut_path_in(data: &Path, id: &str) -> PathBuf {
        data.join("applications")
            .join(format!("deskwarp-{id}.desktop"))
    }

    fn has_native_icon(config: &WebAppConfig) -> bool {
        crate::window_icon::load(Path::new(&config.icon_path)).is_some()
    }

    pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
        register(Some(config), true, has_native_icon(config)).map(|(_, path)| path)
    }

    pub fn sync(config: &WebAppConfig) -> Result<(), String> {
        sync_in(
            config,
            &executable_path()?,
            &data_dir()?,
            has_native_icon(config),
        )
    }

    pub fn remove(id: &str) -> Result<(), String> {
        remove_in(id, &data_dir()?)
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
        create_in(
            config,
            &executable_path()?,
            &data_dir()?,
            visible,
            valid_icon,
        )
        .map_err(|error| format!("No se pudo registrar el acceso: {error}"))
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

    /// Actualiza la entrada que ya exista y conserva si estaba oculta o visible.
    fn sync_in(
        config: &WebAppConfig,
        executable: &Path,
        data: &Path,
        valid_icon: bool,
    ) -> Result<(), String> {
        if !shortcut_path_in(data, &config.id).is_file() {
            return Ok(());
        }
        create_in(Some(config), executable, data, false, valid_icon)
            .map(|_| ())
            .map_err(|error| format!("No se pudo escribir el acceso directo: {error}"))
    }

    /// Borra la entrada de la WebApp solo si la creó DeskWarp.
    fn remove_in(id: &str, data: &Path) -> Result<(), String> {
        let path = shortcut_path_in(data, id);
        let result = match fs::read_to_string(&path) {
            Ok(entry) if owned(&entry, id) => fs::remove_file(&path),
            Ok(_) => Ok(()),
            Err(error) => Err(error),
        };
        match result {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(format!("No se pudo eliminar el acceso directo: {error}"))
            }
            _ => Ok(()),
        }
    }

    fn create_in(
        config: Option<&WebAppConfig>,
        executable: &Path,
        data: &Path,
        visible: bool,
        valid_icon: bool,
    ) -> std::io::Result<(String, PathBuf)> {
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
        use crate::test_support::{webapp, TestDir};

        fn create_visible(config: &WebAppConfig, executable: &Path, data: &Path) -> PathBuf {
            create_in(Some(config), executable, data, true, false)
                .expect("shortcut")
                .1
        }

        #[test]
        fn shortcut_uses_the_supplied_executable_and_app_id() {
            let root = TestDir::new("shortcut-content");
            let executable = root.path.join("Desk Warp/test$`\\\"\\\\%version.AppImage");
            let config = webapp("prueba", "Prueba Linux");

            let path = create_visible(&config, &executable, &root.path);
            let contents = fs::read_to_string(&path).expect("read shortcut");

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
        }

        #[test]
        fn window_registration_stays_hidden_until_the_user_creates_a_shortcut() {
            let root = TestDir::new("shortcut-hidden");
            let executable = root.path.join("deskwarp");
            let config = webapp("prueba", "Prueba Linux");

            let (id, path) = create_in(Some(&config), &executable, &root.path, false, false)
                .expect("register");
            assert_eq!(id, "deskwarp-prueba");
            let hidden = fs::read_to_string(&path).expect("read entry");
            assert!(hidden.contains("NoDisplay=true\n"));
            assert!(hidden.contains("StartupWMClass=deskwarp-prueba\n"));
            assert!(root.path.join("deskwarp/brand.png").is_file());

            create_visible(&config, &executable, &root.path);
            create_in(Some(&config), &executable, &root.path, false, false).expect("reopen");
            let contents = fs::read_to_string(&path).expect("read shortcut");
            assert!(contents.contains("NoDisplay=false\n"));
        }

        #[test]
        fn refreshes_an_existing_shortcut_but_does_not_create_one() {
            let root = TestDir::new("shortcut-sync");
            let executable = root.path.join("deskwarp");
            let mut config = webapp("prueba", "Prueba Linux");

            // Editar una WebApp que nunca tuvo acceso directo no debe crearlo.
            sync_in(&config, &executable, &root.path, false).expect("sync without shortcut");
            assert!(!shortcut_path_in(&root.path, &config.id).exists());

            let path = create_visible(&config, &executable, &root.path);
            let icon = root.path.join("icons/prueba.png");
            fs::create_dir_all(icon.parent().unwrap()).expect("icon directory");
            fs::write(&icon, []).expect("icon file");

            config.name = "Prueba Renombrada".into();
            config.icon_path = icon.to_string_lossy().to_string();
            sync_in(&config, &executable, &root.path, true).expect("sync existing shortcut");

            let contents = fs::read_to_string(&path).expect("read shortcut");
            assert!(contents.contains("Name=Prueba Renombrada\n"));
            assert!(contents.contains(&format!("Icon={}\n", icon.display())));
            assert!(contents.contains("NoDisplay=false\n"));
            assert_eq!(
                fs::read_dir(root.path.join("applications"))
                    .expect("applications")
                    .count(),
                1
            );
        }

        #[test]
        fn removes_the_shortcut_of_a_deleted_webapp() {
            let root = TestDir::new("shortcut-remove");
            let executable = root.path.join("deskwarp");
            let config = webapp("prueba", "Prueba Linux");

            let path = create_visible(&config, &executable, &root.path);
            remove_in(&config.id, &root.path).expect("remove shortcut");
            assert!(!path.exists());
            remove_in(&config.id, &root.path).expect("idempotent remove");
        }

        #[test]
        fn leaves_entries_it_did_not_create() {
            let root = TestDir::new("shortcut-foreign");
            let executable = root.path.join("deskwarp");
            let config = webapp("prueba", "Prueba Linux");
            let path = shortcut_path_in(&root.path, &config.id);
            fs::create_dir_all(path.parent().unwrap()).expect("applications");
            fs::write(&path, "[Desktop Entry]\nName=Ajeno\n").expect("foreign entry");

            assert!(create_in(Some(&config), &executable, &root.path, true, false).is_err());
            remove_in(&config.id, &root.path).expect("remove is a no-op");
            assert!(path.is_file());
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

    fn executable_path() -> Result<PathBuf, String> {
        std::env::current_exe()
            .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))
    }

    fn applications_dir() -> Result<PathBuf, String> {
        Ok(programs_dir()?.join("DeskWarp"))
    }

    pub fn create(config: &WebAppConfig) -> Result<PathBuf, String> {
        let executable = executable_path()?;
        let applications = applications_dir()?;
        create_in(config, &executable, &applications)
    }

    pub fn sync(config: &WebAppConfig) -> Result<(), String> {
        let executable = executable_path()?;
        let applications = applications_dir()?;
        sync_in(config, &executable, &applications)
    }

    pub fn remove(id: &str) -> Result<(), String> {
        let applications = applications_dir()?;
        remove_in(id, &applications)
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

    /// Accesos directos creados por DeskWarp para una WebApp. El nombre del
    /// archivo incluye el nombre visible, así que hay que buscar por sufijo.
    fn matching_shortcuts(applications: &Path, id: &str) -> Vec<PathBuf> {
        let suffix = format!(" - {id}.lnk");
        let Ok(entries) = fs::read_dir(applications) else {
            return Vec::new();
        };
        entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().ends_with(&suffix))
                    .unwrap_or(false)
            })
            .collect()
    }

    fn sync_in(
        config: &WebAppConfig,
        executable: &Path,
        applications: &Path,
    ) -> Result<(), String> {
        let existing = matching_shortcuts(applications, &config.id);
        if existing.is_empty() {
            return Ok(());
        }

        let current = applications.join(shortcut_filename(config));
        for path in existing {
            if path != current {
                fs::remove_file(&path)
                    .map_err(|error| format!("No se pudo actualizar el acceso directo: {error}"))?;
            }
        }

        create_in(config, executable, applications)?;
        Ok(())
    }

    fn remove_in(id: &str, applications: &Path) -> Result<(), String> {
        for path in matching_shortcuts(applications, id) {
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("No se pudo eliminar el acceso directo: {error}"))
                }
            }
        }
        Ok(())
    }

    struct ComApartment;

    impl Drop for ComApartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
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
        use crate::test_support::{webapp, TestDir};
        use windows::Win32::System::Com::STGM_READ;
        use windows::Win32::UI::Shell::SLGP_RAWPATH;

        #[test]
        fn shortcut_contains_app_id_and_supports_unicode_paths() {
            let root = TestDir::new("shortcut-content");
            let executable = root.path.join("Espacio y acento").join("deskwarp.exe");
            fs::create_dir_all(executable.parent().unwrap()).unwrap();
            fs::write(&executable, []).unwrap();
            let applications = root.path.join("programs");
            let config = webapp("prueba", "Prueba: sesión");

            let path = create_in(&config, &executable, &applications).expect("create shortcut");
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
        }

        #[test]
        fn renames_and_removes_the_shortcut_of_an_edited_webapp() {
            let root = TestDir::new("shortcut-sync");
            let executable = root.path.join("deskwarp.exe");
            fs::write(&executable, []).unwrap();
            let applications = root.path.join("programs");
            let mut config = webapp("prueba", "Prueba: sesión");

            // Sin acceso directo previo, editar no debe crear uno.
            sync_in(&config, &executable, &applications).expect("sync without shortcut");
            assert!(!applications.exists());

            let original = create_in(&config, &executable, &applications).expect("create");

            config.name = "Prueba Renombrada".into();
            sync_in(&config, &executable, &applications).expect("sync renamed shortcut");

            assert!(!original.exists());
            assert_eq!(matching_shortcuts(&applications, &config.id).len(), 1);
            let renamed = applications.join("Prueba Renombrada - prueba.lnk");
            assert!(renamed.is_file());

            remove_in(&config.id, &applications).expect("remove shortcut");
            assert!(!renamed.exists());
            assert!(matching_shortcuts(&applications, &config.id).is_empty());
            remove_in(&config.id, &applications).expect("idempotent remove");
        }

        #[test]
        fn start_menu_shortcut_round_trip() {
            // Escribe en el menú Inicio real: solo en GitHub Actions, donde el
            // runner es desechable. En local se omite para no tocar los accesos
            // del usuario.
            if std::env::var_os("GITHUB_ACTIONS").is_none() {
                eprintln!("omitido: el round-trip del menú Inicio solo se ejecuta en GitHub Actions");
                return;
            }

            let id = format!("ci-{}", std::process::id());
            let applications = programs_dir().expect("programs dir").join("DeskWarp");
            let mut config = webapp(&id, "DeskWarp CI");
            config.icon_path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("icons/icon.ico")
                .to_string_lossy()
                .to_string();
            assert!(Path::new(&config.icon_path).is_file());

            struct Cleanup(String);

            impl Drop for Cleanup {
                fn drop(&mut self) {
                    let _ = remove(&self.0);
                }
            }
            let _cleanup = Cleanup(id.clone());

            let path = create(&config).expect("create start menu shortcut");
            assert!(path.is_file());
            assert!(path.starts_with(&applications));

            let arguments = run_in_sta(|| unsafe {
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
                Ok(String::from_utf16_lossy(&buffer[..length]))
            })
            .expect("read shortcut");
            assert_eq!(arguments, format!("--app-id={id}"));

            config.name = "DeskWarp CI Renombrado".into();
            sync(&config).expect("sync renamed shortcut");
            assert!(!path.exists());

            let renamed = applications.join(format!("DeskWarp CI Renombrado - {id}.lnk"));
            assert!(renamed.is_file());

            remove(&id).expect("remove shortcut");
            assert!(!renamed.exists());
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod platform {
    use super::*;

    pub fn create(_config: &WebAppConfig) -> Result<PathBuf, String> {
        Err("Los accesos directos no están disponibles en este sistema.".to_string())
    }

    pub fn sync(_config: &WebAppConfig) -> Result<(), String> {
        Ok(())
    }

    pub fn remove(_id: &str) -> Result<(), String> {
        Ok(())
    }
}

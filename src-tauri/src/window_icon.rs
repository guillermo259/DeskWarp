use image::{ImageReader, Limits};
use std::path::Path;
use tauri::image::Image;

// Icons can come from untrusted sites. Keep decode costs bounded, even for
// small compressed files. None lets Tauri use the bundled DeskWarp icon.
pub fn load(path: &Path) -> Option<Image<'static>> {
    let metadata = path.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > crate::webapps::MAX_ICON_BYTES as u64 {
        return None;
    }
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let image = if image.width().max(image.height()) > 128 {
        image.thumbnail(128, 128)
    } else {
        image
    };
    let (width, height) = (image.width(), image.height());
    Some(Image::new_owned(
        image.into_rgba8().into_raw(),
        width,
        height,
    ))
}

/// Asigna a la ventana su identificador de escritorio. No la muestra: hay que
/// llamarlo antes del primer `show()`.
#[cfg(target_os = "linux")]
pub fn identify(window: &tauri::WebviewWindow, desktop_id: &str) -> tauri::Result<()> {
    use gtk::{glib::object::ObjectType, prelude::*};
    use std::ffi::{c_char, CString};

    // GDK declares this as void, unlike the older generated Rust bindings.
    extern "C" {
        fn gdk_wayland_window_set_application_id(
            window: *mut gtk::gdk::ffi::GdkWindow,
            application_id: *const c_char,
        );
    }

    let handle = window.clone();
    let Ok(id) = CString::new(desktop_id) else {
        return Ok(());
    };
    window.run_on_main_thread(move || {
        let Ok(native) = handle.gtk_window() else {
            return;
        };
        if !native.is_realized() {
            // SAFETY: GTK owns this live window on its UI thread and copies the
            // strings. X11 needs WM_CLASS before the window is realized.
            unsafe {
                gtk::ffi::gtk_window_set_wmclass(native.as_ptr().cast(), id.as_ptr(), id.as_ptr());
            }
        }
        // The Wayland toplevel only exists after mapping. Reapply on remap.
        native.connect_map(move |widget| {
            if let Some(surface) = widget.window() {
                if surface.type_().name() == "GdkWaylandWindow" {
                    // SAFETY: checked the GDK backend and both arguments stay alive
                    // until GDK has copied the desktop ID.
                    unsafe { gdk_wayland_window_set_application_id(surface.as_ptr(), id.as_ptr()) };
                }
            }
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_icons_are_bounded_and_keep_transparency() {
        for name in ["icon.png", "icon.ico", "32x32.png"] {
            let icon = load(&Path::new("icons").join(name)).expect("desktop icon");
            assert!(icon.width() <= 128 && icon.height() <= 128);
            assert_eq!(icon.rgba()[3], 0);
            assert!(icon.rgba().chunks_exact(4).any(|pixel| pixel[3] == 255));
        }
        assert!(load(Path::new("Cargo.toml")).is_none());
        assert!(load(Path::new("")).is_none());
    }
}

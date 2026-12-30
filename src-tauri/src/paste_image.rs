//! WebKitGTK anterior a 2.54 no entrega a la página las imágenes copiadas
//! (error 325114 de WebKit). Al pulsar Ctrl+V con solo una imagen en el
//! portapapeles, se la damos como un evento `paste`.
//!
//! La página nunca puede pedir el portapapeles: solo recibe la imagen cuando el
//! usuario pulsa las teclas, igual que en un pegado normal.

use gtk::{gdk, glib, prelude::*};
use webkit2gtk::{WebView, WebViewExt};

const SCRIPT: &str = include_str!("paste_image.js");
const MAX_PNG_BYTES: usize = 32 * 1024 * 1024;

/// Solo las versiones con el fallo: en las corregidas pegaría la imagen dos veces.
pub fn needed() -> bool {
    // SAFETY: funciones de WebKitGTK sin argumentos ni estado.
    let version = unsafe {
        (
            webkit2gtk::ffi::webkit_get_major_version(),
            webkit2gtk::ffi::webkit_get_minor_version(),
        )
    };
    version < (2, 54)
}

fn is_paste(state: gdk::ModifierType, key: Option<char>) -> bool {
    state.contains(gdk::ModifierType::CONTROL_MASK)
        && !state.intersects(gdk::ModifierType::SHIFT_MASK | gdk::ModifierType::MOD1_MASK)
        && matches!(key, Some('v' | 'V'))
}

fn deliver(view: &WebView, png: &[u8]) {
    let script = SCRIPT.replace("__PNG__", &glib::base64_encode(png));
    view.evaluate_javascript(&script, None, None, gtk::gio::Cancellable::NONE, |result| {
        if let Err(error) = result {
            eprintln!("DeskWarp: no se pudo pegar la imagen: {error}");
        }
    });
}

pub fn install(view: &WebView) {
    view.connect_key_press_event(|view, event| {
        if !is_paste(event.state(), event.keyval().to_unicode()) {
            return glib::Propagation::Proceed;
        }
        let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
        // Con texto en el portapapeles, el pegado nativo funciona: no se toca.
        if clipboard.wait_is_text_available() || !clipboard.wait_is_image_available() {
            return glib::Propagation::Proceed;
        }
        let view = view.clone();
        clipboard.request_image(move |_, image| {
            let png = image.and_then(|image| image.save_to_bufferv("png", &[]).ok());
            match png {
                Some(png) if png.len() <= MAX_PNG_BYTES => deliver(&view, &png),
                _ => eprintln!("DeskWarp: la imagen copiada no se pudo leer o es demasiado grande"),
            }
        });
        glib::Propagation::Stop
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::gdk_pixbuf::{Colorspace, Pixbuf};
    use gtk::glib::translate::{ToGlibPtr, ToGlibPtrMut};
    use std::time::{Duration, Instant};

    #[test]
    fn only_plain_ctrl_v_is_a_paste() {
        let control = gdk::ModifierType::CONTROL_MASK;
        assert!(is_paste(control, Some('v')));
        assert!(is_paste(control, Some('V')));
        assert!(!is_paste(control | gdk::ModifierType::SHIFT_MASK, Some('v')));
        assert!(!is_paste(control | gdk::ModifierType::MOD1_MASK, Some('v')));
        assert!(!is_paste(gdk::ModifierType::empty(), Some('v')));
        assert!(!is_paste(control, Some('c')));
    }

    fn pump_until(mut done: impl FnMut() -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            while gtk::events_pending() {
                gtk::main_iteration();
            }
            if done() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// Deja trabajar al bucle de GTK y a WebKit durante `wait`.
    fn settle(wait: Duration) {
        let start = Instant::now();
        pump_until(|| start.elapsed() >= wait);
    }

    fn press_ctrl_v(view: &WebView) {
        let mut event = gdk::Event::new(gdk::EventType::KeyPress);
        // SAFETY: el evento es de tipo KeyPress, así que su contenido es un
        // GdkEventKey; la ventana se entrega con una referencia propia.
        unsafe {
            let raw: *mut gdk::ffi::GdkEvent = ToGlibPtrMut::to_glib_none_mut(&mut event).0;
            let key = raw.cast::<gdk::ffi::GdkEventKey>();
            let window = view.window().expect("realized");
            (*key).window = ToGlibPtr::<*mut gdk::ffi::GdkWindow>::to_glib_full(&window);
            (*key).keyval = *gdk::keys::constants::v;
            (*key).state = gdk::ffi::GDK_CONTROL_MASK;
        }
        view.event(&event);
    }

    fn run(view: &WebView, script: &str) {
        view.evaluate_javascript(script, None, None, gtk::gio::Cancellable::NONE, |_| {});
    }

    #[test]
    #[ignore = "necesita una pantalla: cargo test -- --ignored"]
    fn ctrl_v_delivers_a_copied_image_to_the_page() {
        gtk::init().expect("display");
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        let view = WebView::new();
        window.add(&view);
        window.show_all();
        install(&view);
        view.load_html(
            r#"<div id="chat" contenteditable></div><div id="editor" contenteditable></div>
            <script>
              chat.addEventListener('paste', (event) => {
                event.preventDefault();
                const data = event.clipboardData;
                const file = data.files[0];
                document.title = 'chat ' + data.files.length + ' ' + (file ? file.type : '-')
                  + ' ' + data.getData('text/plain');
              });
            </script>"#,
            Some("https://example.invalid/"),
        );
        let title = || view.title().map(|title| title.to_string()).unwrap_or_default();
        assert!(pump_until(|| !view.is_loading()), "page load");
        let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
        let pixels = Pixbuf::new(Colorspace::Rgb, true, 8, 40, 30).expect("pixbuf");
        pixels.fill(0x25D3_66FF);

        // Una página que recoge el pegado, como un chat.
        clipboard.set_image(&pixels);
        run(&view, "chat.focus()");
        settle(Duration::from_millis(300));
        press_ctrl_v(&view);
        assert!(pump_until(|| title().starts_with("chat ")), "paste event");
        assert_eq!(title().trim_end(), "chat 1 image/png");

        // Un editor que confía en el comportamiento del navegador.
        run(&view, "editor.focus()");
        settle(Duration::from_millis(300));
        press_ctrl_v(&view);
        settle(Duration::from_millis(500));
        run(&view, "document.title = 'editor ' + editor.querySelectorAll('img').length");
        assert!(pump_until(|| title().starts_with("editor ")), "inserted image");
        assert_eq!(title(), "editor 1");
    }
}

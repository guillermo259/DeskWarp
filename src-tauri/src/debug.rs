//! Modo de depuración para diagnosticar fallos, sobre todo en Windows.
//!
//! El binario de Windows se enlaza como aplicación de ventana, así que no hay
//! consola y todo lo que se escribe con `eprintln!` se pierde. Con `--debug` (o
//! `DESKWARP_DEBUG=1`) se abre una consola para leerlo y las ventanas habilitan
//! sus herramientas de desarrollo, que WebView2 abre con F12 o desde el menú
//! contextual.

use std::sync::OnceLock;

const FLAG: &str = "--debug";
const ENV: &str = "DESKWARP_DEBUG";

/// El modo se pide con `--debug` entre los argumentos o con la variable de
/// entorno en `1` o `true`. La bandera tiene que coincidir entera: `--debug=1`
/// no la activa.
pub fn requested(args: &[String], environment: Option<&str>) -> bool {
    let flag = args.iter().skip(1).any(|argument| argument == FLAG);
    let variable = environment
        .map(|value| matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true"))
        .unwrap_or(false);

    flag || variable
}

static ENABLED: OnceLock<bool> = OnceLock::new();

pub fn enabled() -> bool {
    *ENABLED.get_or_init(|| {
        let environment = std::env::var(ENV).ok();
        requested(
            &std::env::args().collect::<Vec<_>>(),
            environment.as_deref(),
        )
    })
}

/// Abre la consola y anuncia el modo. Se llama al arrancar, antes de crear
/// ventanas, para no perder ningún mensaje.
pub fn prepare() {
    if !enabled() {
        return;
    }

    attach_console();

    eprintln!(
        "DeskWarp {} en modo debug: herramientas de desarrollo activas (F12 o clic derecho > Inspeccionar).",
        env!("CARGO_PKG_VERSION")
    );
}

/// En Windows la aplicación no tiene consola, así que se crea una. Si el
/// proceso ya la tiene (por ejemplo con `cargo run`) la llamada falla sin
/// consecuencias y los mensajes siguen saliendo en la que ya había.
fn attach_console() {
    #[cfg(target_os = "windows")]
    unsafe {
        let _ = windows::Win32::System::Console::AllocConsole();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn detects_the_debug_flag_and_the_environment_variable() {
        assert!(requested(&args(&["deskwarp", "--debug"]), None));
        assert!(requested(
            &args(&["deskwarp", "--app-id=correo", "--debug"]),
            None
        ));
        assert!(requested(&args(&["deskwarp"]), Some("1")));
        assert!(requested(&args(&["deskwarp"]), Some(" TRUE ")));

        assert!(!requested(&args(&["deskwarp"]), None));
        assert!(!requested(&args(&["deskwarp"]), Some("0")));
        assert!(!requested(&args(&["deskwarp"]), Some("")));
        assert!(!requested(&args(&["deskwarp", "--debug=true"]), None));
        assert!(!requested(&args(&["deskwarp", "--nodebug"]), None));
    }
}

# DeskWarp

DeskWarp convierte sitios web en aplicaciones de escritorio independientes. Cada WebApp se abre en su propia ventana y tiene configurado un directorio de datos propio para su navegación. El proyecto usa Tauri 2 y Rust para la aplicación de escritorio, y React, TypeScript y Tailwind CSS para el dashboard.

## Estado del proyecto

DeskWarp está en desarrollo. El MVP se validará en **Linux y Windows** usando la misma versión: el propietario del proyecto probará Linux y un amigo probará Windows.

El código ya incluye el dashboard, la gestión de WebApps, la detección de título e icono, los perfiles por aplicación y el lanzamiento independiente. La experiencia de Linux tiene pruebas registradas; la compilación de Windows, su instalador `.exe` y el acceso directo nativo `.lnk` aún deben validarse en Windows.

Los resultados existentes y las tareas pendientes están en el [informe de QA](.documents/QA_FASE1_E2E.md) y el [roadmap de métricas y validación](.documents/ROADMAP_QA_METRICAS_DESKWARP.md). La última QA documentada (11/11/2026) registra 14 pruebas Rust aprobadas y pruebas de interfaz en navegador; la edición y el borrado desde la UI nativa aún no estaban verificados. También queda por reproducir una pantalla blanca observada en X11/XWayland.

## Qué permite hacer

- Crear, editar, buscar, abrir y eliminar WebApps desde un dashboard en cuadrícula o lista.
- Detectar el título y el favicon de un sitio y elegir un icono personalizado.
- Ajustar el User-Agent e inyectar CSS o JavaScript personalizados.
- Configurar un directorio de datos por WebApp para cookies, almacenamiento web y caché; el aislamiento efectivo aún debe confirmarse con pruebas nativas.
- Crear accesos `.desktop` en Linux y `.lnk` en Windows, y lanzar una WebApp con `--app-id=<id>`. Los accesos existentes se actualizan al editar la WebApp y se eliminan al borrarla. La implementación de Windows está pendiente de validación nativa.
- Descargar archivos a la carpeta de descargas del sistema, con un nombre seguro y único.
- Volver y avanzar con Alt+Izquierda y Alt+Derecha dentro de una WebApp.
- Ver una página de error con Reintentar y Abrir en el navegador cuando el sitio no termina de cargar.
- Reutilizar la instancia que ya está abierta: lanzar una WebApp desde su acceso directo abre su ventana en ese mismo proceso, en lugar de arrancar otra copia de GTK y WebKit.
- Abrir las ventanas nuevas de un sitio dentro de la app o en el navegador según el dominio y el flujo de inicio de sesión.

El contenido de cada WebApp lo sirve el sitio web remoto dentro de la vista web nativa del sistema. Las opciones de JavaScript personalizado ejecutan código en ese sitio; úsalas solo con sitios de confianza. DeskWarp no necesita una cuenta ni un servicio remoto propio para guardar la configuración.

## Cómo reducir el consumo

Para trabajar con una sola WebApp, usa su acceso directo. DeskWarp abre el sitio sin cargar el panel. Si eliges la aplicación desde el panel, este se cierra al abrirla. Para mantenerlo abierto, desactiva **Cerrar panel al abrir una WebApp** en la barra inferior; la preferencia se guarda en el equipo. Al volver a ejecutar DeskWarp puedes recuperar el panel sin cerrar el sitio.

Los accesos directos envían la solicitud a la instancia abierta. Volver a abrir la misma WebApp recupera su ventana y cada aplicación distinta conserva su propio perfil. En Linux esta coordinación necesita el bus de sesión D-Bus. Sin él pueden iniciarse copias independientes.

En Linux se limita la caché de WebKit y se evita guardar páginas completas en el historial de navegación. Volver atrás puede requerir recargar contenido. En Windows, si WebView2 admite el ajuste, DeskWarp solicita menos memoria cuando minimizas la ventana y restablece el nivel normal cuando la recuperas. El ahorro depende del contenido y del motor.

## Tecnologías

- **Escritorio y backend:** Tauri 2, Rust y WebView nativo del sistema.
- **Interfaz:** React 18, TypeScript, Vite, Tailwind CSS y Lucide.
- **Configuración:** archivo JSON local con `serde`.
- **Plataformas del MVP:** Linux y Windows. macOS no forma parte de esta entrega.

## Requisitos para desarrollar

- Node.js 20 o posterior y npm.
- Rust estable reciente y Cargo. Tauri y el complemento de instancia única requieren al menos Rust 1.90.
- En Linux, bibliotecas de desarrollo de WebKitGTK, GTK, libsoup, Ayatana AppIndicator, librsvg y libxdo, además de OpenSSL, `pkg-config` y `patchelf`.
- En Windows, para compilar localmente: Rust para MSVC, Microsoft C++ Build Tools con **Desktop development with C++**, y WebView2. También se puede compilar Windows en un runner de CI; consulta el [roadmap Linux y Windows](.documents/ROADMAP_MVP_LINUX_WINDOWS.md).

### Preparar Linux en Ubuntu o Debian

```bash
sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
  libsoup-3.0-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libxdo-dev libssl-dev pkg-config patchelf
```

Instala las dependencias de JavaScript y abre la aplicación de escritorio:

```bash
npm ci
PKG_CONFIG=/usr/bin/pkg-config npm run tauri:dev
```

Si `pkg-config` ya apunta a las bibliotecas del sistema, puedes ejecutar `npm run tauri:dev` directamente. En Linux, el comando explícito `PKG_CONFIG=/usr/bin/pkg-config` ayuda cuando el `pkg-config` de Homebrew no encuentra los paquetes del sistema.

Para compilar solo la interfaz web:

```bash
npm run build
```

Para crear los paquetes de escritorio Linux:

```bash
PKG_CONFIG=/usr/bin/pkg-config npm run tauri:build
```

Los artefactos se guardan bajo `src-tauri/target/release/bundle/`. Según el entorno de compilación y Tauri, pueden incluir `.deb`, `.rpm` o AppImage.

### Compilar para Windows

La compilación de Windows debe ejecutarse en un equipo Windows o en un runner de Windows de CI. El [roadmap Linux y Windows](.documents/ROADMAP_MVP_LINUX_WINDOWS.md) describe el instalador NSIS, las tareas pendientes y los criterios para entregar una alpha. Para desarrollo local, Tauri requiere las herramientas C++ de Microsoft y WebView2; el probador solo necesita recibir el instalador generado.

El instalador Windows `.exe` todavía no se ha generado ni validado. Las builds de prueba podrían mostrar un aviso de SmartScreen si no están firmadas.

### Compilación en GitHub Actions

El flujo [Build Linux and Windows](.github/workflows/build.yml) prepara un paquete `.deb` de Linux y un instalador `.exe` de Windows desde el mismo commit. Se ejecuta al subir cambios o abrir una solicitud de cambios hacia `main` o `develop`. También se puede iniciar manualmente desde **Actions** cuando el archivo del flujo está presente en la rama predeterminada del repositorio. Cada trabajo ejecuta las pruebas Rust y guarda su paquete con un SHA-256 como artefacto durante 14 días. La primera ejecución generó el paquete Linux; la compilación de Windows sigue pendiente de confirmarse.

## Dónde se guardan los datos

La configuración y los perfiles se guardan localmente, en directorios determinados por el sistema operativo:

| Datos | Linux | Windows |
|---|---|---|
| Configuración | `~/.config/deskwarp/apps.json` | `%APPDATA%\deskwarp\apps.json` |
| Perfiles | `~/.local/share/deskwarp/profiles/<id>` | `%APPDATA%\deskwarp\profiles\<id>` |
| Iconos | `~/.local/share/deskwarp/icons` | `%APPDATA%\deskwarp\icons` |
| Accesos directos | `~/.local/share/applications/deskwarp-<id>.desktop` | Carpeta `DeskWarp` dentro del menú Inicio del usuario; pendiente de validación nativa |
| Descargas | Carpeta de descargas del sistema | Carpeta de descargas del sistema |

Eliminar una WebApp quita su configuración, su icono, su acceso directo y su perfil de navegación (`profiles/<id>`), de modo que una WebApp nueva no hereda cookies ni sesiones antiguas.

Las ventanas aceptan iconos PNG, ICO, JPEG y WebP de hasta 2 MiB y 2048 × 2048 píxeles. Si falta el archivo o falla la decodificación, la ventana usa el logo de DeskWarp.

En Linux, cada WebApp tiene un identificador de ventana propio. Al abrirla, DeskWarp actualiza su archivo `.desktop` para que el escritorio encuentre el icono, incluido SVG si el entorno lo admite. La entrada queda oculta en el menú hasta que elijas crear el acceso directo. Al borrar la WebApp se elimina su entrada administrada.

En Windows, el acceso del menú Inicio requiere un archivo `.ico` para mostrar el icono personalizado. Con otros formatos utiliza el de DeskWarp. La actualización y la eliminación de los accesos ya creados están implementadas y pendientes de validación nativa en Windows.

Compartir proceso no significa compartir sesión: cada ventana sigue abriéndose con su propio `profiles/<id>`, así que dos WebApps en la misma instancia mantienen cookies, almacenamiento y caché separados. La instancia única solo evita arrancar otra copia de GTK y WebKit.

## Popups y enlaces externos

Cuando un sitio abre una ventana nueva (`window.open`, enlaces con `target="_blank"`), DeskWarp decide dónde mostrarla:

| Caso | Dónde se abre |
|---|---|
| El mismo dominio de la WebApp o un subdominio | Dentro de la app, en una ventana nueva |
| `about:blank` (los flujos de OAuth suelen abrir primero una ventana vacía) | Dentro de la app |
| Inicio de sesión de Google, Microsoft o Apple | Dentro de la app |
| Cualquier otro dominio | En el navegador del sistema |

Los inicios de sesión se quedan dentro de la app porque necesitan conservar `window.opener` para devolver el token; si se abrieran en el navegador, el login terminaría fuera y la WebApp seguiría sin sesión.

Con la ventana enfocada, **Alt+Izquierda** vuelve y **Alt+Derecha** avanza en el historial; sirve para deshacer una redirección de inicio de sesión que dejó la ventana fuera del sitio.

Los enlaces que no piden una ventana nueva y apuntan a otro dominio se abren en el navegador del sistema, así que ya no te sacan de la WebApp. La guarda solo actúa sobre clics en enlaces: los formularios, los scripts y las redirecciones no se tocan, de modo que los inicios de sesión que dependen de una redirección siguen funcionando. Si un sitio usa un proveedor de identidad distinto de los tres anteriores (Okta, Auth0, un SSO propio), su popup se abrirá en el navegador y puede que el inicio de sesión no vuelva a la app.

### Qué esperar en cada sistema

- **Windows (WebView2):** al permitir la ventana nueva, WebView2 la abre con el mismo entorno que la WebApp. Lo esperado es que comparta el perfil y la sesión, pero está pendiente de validación nativa: al probar, anota si el popup de login reutiliza las cuentas ya abiertas o las vuelve a pedir.
- **Linux (WebKitGTK):** los popups se crean con el contexto por defecto de WebKit, **no** con el `data_directory` de la WebApp. Al probar, esto significa que:
  - El popup no comparte cookies ni sesión con la ventana principal, así que puede pedir las credenciales otra vez aunque ya estuvieras dentro.
  - Dos WebApps del mismo sitio podrían compartir cookies **entre sus popups** (nunca en sus ventanas principales). Es una limitación de wry 0.57; la ventana principal de cada WebApp sigue usando su perfil aislado.

## Descargas y errores de carga

Las descargas se guardan en la carpeta de descargas del sistema, con un nombre seguro y único (`informe.pdf`, `informe (1).pdf`).

Si una WebApp sigue sin terminar de cargar a los 25 segundos, la ventana muestra una página de error con **Reintentar** y **Abrir en el navegador**. Si el sitio termina de cargar después, el aviso se retira solo. En Windows, WebView2 suele mostrar además su propia página de error cuando la conexión falla de inmediato.

No hay notificaciones del sistema: el ajuste `enableNotifications` nunca llegó a implementarse y se retiró del modelo para no arrastrar estado muerto.

## Modo debug

Para diagnosticar un fallo de arranque o de una ventana, arranca DeskWarp con `--debug` o con la variable `DESKWARP_DEBUG=1`. En Windows se abre una consola con los mensajes del proceso (el binario normal no tiene ninguna) y las ventanas habilitan sus herramientas de desarrollo, que se abren con **F12**, **Ctrl+Shift+I** o clic derecho > **Inspeccionar**.

```powershell
"C:\ruta\a\deskwarp.exe" --debug
```

Cierra primero cualquier DeskWarp abierto: la instancia única reenvía los argumentos a la copia que ya está en marcha y el modo no cambia. Sin modo debug las herramientas de desarrollo quedan deshabilitadas aunque el binario las incluya.

## Medir memoria y arranque

`scripts/memory-baseline.sh` mide el PSS por proceso y el tiempo hasta el primer `WebProcess` en tres escenarios: dashboard solo, una WebApp y tres WebApps. Usa el binario release y necesita una sesión gráfica; cierra antes cualquier DeskWarp abierto.

```bash
npm run tauri:build -- --no-bundle
scripts/memory-baseline.sh --apps 3
```

`scripts/startup-baseline.sh` mide el arranque en frío (tiempo hasta el primer `WebProcess` y hasta la primera ventana visible, con `xdotool`) y el lanzamiento en caliente por instancia única. No vacía la caché del sistema, así que las repeticiones no son tan frías como la primera.

```bash
scripts/startup-baseline.sh --runs 5
```

## Pruebas manuales

La próxima alpha se probará en ambos sistemas y sobre la misma fuente y versión:

- El propietario prueba Linux con la [guía Linux](.documents/PRUEBAS_LINUX.md).
- Su amigo prueba Windows con el instalador y la [guía Windows](.documents/PRUEBAS_WINDOWS.md).

Los dos informes deben aprobar los flujos esenciales para dar por cerrado el MVP. Las guías incluyen creación, edición, persistencia, ventanas, accesos directos, sesiones separadas y reporte de incidencias.

## Documentación del proyecto

- [Roadmap para cerrar el MVP Linux y Windows](.documents/ROADMAP_MVP_LINUX_WINDOWS.md)
- [Roadmap de métricas y QA](.documents/ROADMAP_QA_METRICAS_DESKWARP.md)
- [Informe de QA Fase 1](.documents/QA_FASE1_E2E.md)
- [Requisitos de producto (PRD)](.documents/prd_deskwarp_espa_ol.md)
- [Requisitos técnicos (TRD)](.documents/trd_deskwarp_espa_ol.md)
- [Changelog](CHANGELOG.md)

## Alcance posterior

La bandeja del sistema, las notificaciones nativas, la sincronización, las actualizaciones automáticas y los benchmarks completos se dejan para después del MVP. Las metas de rendimiento del PRD aún deben medirse; no se consideran resultados alcanzados.

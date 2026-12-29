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
- Crear accesos `.desktop` en Linux y `.lnk` en Windows, y lanzar una WebApp con `--app-id=<id>`. La implementación de Windows está pendiente de validación nativa.

El contenido de cada WebApp lo sirve el sitio web remoto dentro de la vista web nativa del sistema. Las opciones de JavaScript personalizado ejecutan código en ese sitio; úsalas solo con sitios de confianza. DeskWarp no necesita una cuenta ni un servicio remoto propio para guardar la configuración.

## Cómo reducir el consumo

Para trabajar con una sola WebApp, usa su acceso directo. DeskWarp abre el sitio sin cargar el panel. Si prefieres elegir la aplicación desde el panel, activa **Cerrar panel al abrir una WebApp** en la barra inferior. La preferencia se guarda en el equipo y viene desactivada. Al volver a ejecutar DeskWarp puedes recuperar el panel sin cerrar el sitio.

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

Eliminar una WebApp quita su configuración y su icono. El perfil se conserva; su eliminación y la prevención de reutilizar sesiones antiguas están descritas como tareas en el roadmap.

Las ventanas aceptan iconos PNG, ICO, JPEG y WebP de hasta 2 MiB y 2048 × 2048 píxeles. Si falta el archivo o falla la decodificación, la ventana usa el logo de DeskWarp.

En Linux, cada WebApp tiene un identificador de ventana propio. Al abrirla, DeskWarp actualiza su archivo `.desktop` para que el escritorio encuentre el icono, incluido SVG si el entorno lo admite. La entrada queda oculta en el menú hasta que elijas crear el acceso directo. Al borrar la WebApp se elimina su entrada administrada.

En Windows, el acceso del menú Inicio requiere un archivo `.ico` para mostrar el icono personalizado. Con otros formatos utiliza el de DeskWarp. La actualización y eliminación automática de accesos de Windows sigue pendiente.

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

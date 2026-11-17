# Changelog

Cambios destacados de DeskWarp. Este registro separa la funcionalidad que ya estaba en el código de la documentación preparada para cerrar el MVP. Las entradas de QA reflejan el informe señalado; no implican que se hayan vuelto a ejecutar en esta actualización.

## [Unreleased] — 2026-11-17

### Documentación

- Revisamos el código y los documentos existentes para distinguir las funciones implementadas de las que ya cuentan con validación nativa.
- Acordamos el objetivo del MVP en Linux y Windows: el propietario del proyecto prueba Linux y su amigo prueba Windows sobre la misma versión.
- Preparamos el [roadmap de cierre del MVP](.documents/ROADMAP_MVP_LINUX_WINDOWS.md), con fases, tareas pendientes, criterios de aceptación y el plan para generar el instalador Windows `.exe`.
- Preparamos las guías paralelas de pruebas para [Linux](.documents/PRUEBAS_LINUX.md) y [Windows](.documents/PRUEBAS_WINDOWS.md), con casos equivalentes y plantillas para reportar incidencias.
- Reescribimos el README para presentar el producto, el estado actual, los requisitos de desarrollo, la persistencia local y los enlaces a la documentación.

### Pendiente

- No se generó ni se validó un instalador Windows en esta actualización.
- No se añadieron cambios funcionales al código de la aplicación.
- La siguiente etapa es compilar una versión Linux y Windows desde la misma fuente, probar ambas y corregir los bloqueantes reportados.

## Base existente — versión 0.1.0

Esta sección describe la base del proyecto que encontramos al revisar el código; no constituye una afirmación de que todas estas funciones hayan sido probadas en Linux y Windows.

### Funcionalidad presente en el código

- Dashboard React para crear, editar, buscar, abrir y eliminar WebApps.
- Backend Tauri/Rust con almacenamiento JSON local, validación de URL y lectura de metadatos del sitio.
- Detección y descarga de favicon, importación de iconos, User-Agent y campos para CSS/JavaScript personalizados.
- Ventanas Tauri con una ruta de datos configurada por WebApp y lanzamiento `--app-id=<id>`.
- Creación de accesos `.desktop` para Linux.

### QA registrada

- El informe de QA del 11/11/2026 registra 14 pruebas unitarias Rust aprobadas, un flujo E2E de interfaz en navegador con IPC simulado y un reinicio nativo confirmado en Wayland.
- La edición y el borrado desde la UI nativa quedaron sin verificar en ese informe. X11/XWayland también quedó pendiente de reproducir tras observarse una pantalla blanca.
- El aislamiento efectivo de perfiles y los accesos directos en Windows aún requieren pruebas nativas.

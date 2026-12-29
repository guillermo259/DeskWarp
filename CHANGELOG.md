# Changelog

Cambios destacados de DeskWarp. Este registro separa la funcionalidad que ya estaba en el código de la documentación preparada para cerrar el MVP. Las entradas de QA reflejan el informe señalado; no implican que se hayan vuelto a ejecutar en esta actualización.

## [Unreleased] — 2026-11-17

### Rendimiento

- Los accesos directos reutilizan la instancia abierta y recuperan la ventana de una WebApp que ya está en uso. Las solicitudes simultáneas se coordinan durante el arranque.
- Añadimos la opción **Cerrar panel al abrir una WebApp** para liberar el panel después de abrir la ventana. Se puede recuperar ejecutando DeskWarp de nuevo.
- En Linux ajustamos la caché de WebKit. En Windows se solicita un menor uso de memoria a WebView2 durante la minimización, pendiente de validación nativa.
- La detección de metadatos lee hasta el cierre de la cabecera HTML o 400 000 bytes. Los iconos remotos tienen un máximo de 2 MiB que se comprueba durante la descarga. Ambas operaciones reutilizan el cliente HTTP.
- El panel reutiliza el índice de búsqueda.

### Logo e iconos

- El panel, el favicon y los paquetes de escritorio usan la «W» con flecha verde sobre fondo transparente.
- Las ventanas de las WebApps usan su propio icono cuando está disponible. DeskWarp limita el tamaño de las imágenes al decodificarlas y utiliza su logo como respaldo.
- En Linux, las ventanas y sus accesos usan identificadores individuales para evitar que el escritorio confunda una WebApp con otra. Las entradas generadas se actualizan al abrir la WebApp y se retiran al borrarla.

### Compatibilidad y compilación

- Cambiamos la apertura de WebApps desde el dashboard a un comando asíncrono para evitar un posible bloqueo de WebView2 en Windows. Pendiente de confirmación con una prueba en Windows.
- Corregimos la prueba del acceso de Windows para resolver ambas rutas antes de compararlas; el runner de GitHub usa tanto nombres cortos como largos para una misma carpeta. El arreglo está pendiente de verificarse con una nueva ejecución en Windows.
- Actualizamos las acciones de checkout, Node y subida de artefactos a sus versiones 6, que utilizan el runtime Node 24 de los runners actuales.
- Adaptamos la prueba de creación, edición y borrado para usar rutas temporales propias en Linux y Windows, sin depender de variables XDG ni de los datos reales del usuario.
- Añadimos la creación de accesos `.lnk` mediante las API nativas de Windows. Su compilación y comportamiento aún deben validarse en Windows; los iconos personalizados del acceso requieren formato `.ico`.
- Ajustamos los accesos `.desktop` de Linux para conservar la ruta original de una AppImage y manejar caracteres especiales en la ruta del ejecutable.
- Añadimos la configuración del instalador NSIS para el usuario actual y un flujo de GitHub Actions para generar un `.deb` Linux y un `.exe` Windows con sus checksums.
- Generamos el paquete Linux `DeskWarp_0.1.0_amd64.deb`; en este entorno pasaron la compilación del frontend y 15 pruebas Rust. La instalación y el recorrido visual siguen pendientes.

### Documentación

- Revisamos el código y los documentos existentes para distinguir las funciones implementadas de las que ya cuentan con validación nativa.
- Acordamos el objetivo del MVP en Linux y Windows: el propietario del proyecto prueba Linux y su amigo prueba Windows sobre la misma versión.
- Preparamos el [roadmap de cierre del MVP](.documents/ROADMAP_MVP_LINUX_WINDOWS.md), con fases, tareas pendientes, criterios de aceptación y el plan para generar el instalador Windows `.exe`.
- Preparamos las guías paralelas de pruebas para [Linux](.documents/PRUEBAS_LINUX.md) y [Windows](.documents/PRUEBAS_WINDOWS.md), con casos equivalentes y plantillas para reportar incidencias.
- Reescribimos el README para presentar el producto, el estado actual, los requisitos de desarrollo, la persistencia local y los enlaces a la documentación.

### Pendiente

- No se generó ni se validó un instalador Windows en esta actualización.
- El flujo de GitHub Actions aún no se ha ejecutado y los accesos de Windows aún no se han validado en ese sistema.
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

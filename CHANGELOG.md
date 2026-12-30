# Changelog

Cambios destacados de DeskWarp. Este registro separa la funcionalidad que ya estaba en el código de la documentación preparada para cerrar el MVP. Las entradas de QA reflejan el informe señalado; no implican que se hayan vuelto a ejecutar en esta actualización.

## [1.0.1] — 2026-12-29

### Correcciones

- Las descargas conservan el nombre y la extensión que indica el sitio. Antes, los archivos de chats como WhatsApp se guardaban como `descarga`, sin extensión.
- Al terminar una descarga aparece una notificación con el nombre del archivo, o el aviso de que falló.
- En Linux se puede volver a pegar imágenes con Ctrl+V, por ejemplo una captura de pantalla en WhatsApp. WebKitGTK anterior a 2.54 no entrega las imágenes copiadas a la página; DeskWarp lo hace al pulsar las teclas. El menú contextual y arrastrar archivos siguen sin funcionar: usa el botón de adjuntar del sitio.

## [1.0.0] — 2026-12-29

### Novedades

- DeskWarp avisa cuando hay una versión nueva en GitHub: un aviso en el panel y, si solo tienes WebApps abiertas, una notificación del sistema una vez por versión. Se consulta como mucho una vez al día y se puede desactivar. El botón con la versión en la barra inferior busca al momento. No descarga ni instala nada por su cuenta.
- Publicamos el proyecto con licencia MIT.
- README en inglés con capturas, instalación desde los releases y mediciones frente a Chrome.

### Correcciones

- En KDE, las ventanas de las WebApps vuelven a mostrar su nombre e icono en la barra de tareas al instalar el `.deb`. El lanzador de DeskWarp ya no declara `StartupWMClass`.

## [1.0.0-beta] — 2026-12-29

### Rendimiento

- Los accesos directos reutilizan la instancia abierta y recuperan la ventana de una WebApp que ya está en uso. Las solicitudes simultáneas se coordinan durante el arranque.
- Añadimos la opción **Cerrar panel al abrir una WebApp**, activada por defecto. Al desactivarla el panel sigue abierto; si se cerró, se recupera ejecutando DeskWarp de nuevo.
- En Linux ajustamos la caché de WebKit. En Windows se solicita un menor uso de memoria a WebView2 durante la minimización, pendiente de validación nativa.
- La detección de metadatos lee hasta el cierre de la cabecera HTML o 400 000 bytes. Los iconos remotos tienen un máximo de 2 MiB que se comprueba durante la descarga. Ambas operaciones reutilizan el cliente HTTP.
- El panel reutiliza el índice de búsqueda.

### Logo e iconos

- El panel, el favicon y los paquetes de escritorio usan la «W» con flecha verde sobre fondo transparente.
- Las ventanas de las WebApps usan su propio icono cuando está disponible. DeskWarp limita el tamaño de las imágenes al decodificarlas y utiliza su logo como respaldo.
- En Linux, las ventanas y sus accesos usan identificadores individuales para evitar que el escritorio confunda una WebApp con otra. Las entradas generadas se actualizan al abrir la WebApp y se retiran al borrarla.

### Correcciones

- El job de publicación encuentra los instaladores y marca como preliminar el release de una versión beta.
- El paquete `.deb` de una beta usa `~` en su versión, para que `apt` la considere anterior a la versión final.
- La prueba de Windows abre el puerto de depuración mediante una política del registro, porque WebView2 ignora las variables de entorno en procesos elevados.

## [0.3.0] — 2026-11-18

### Compatibilidad y compilación

- Cambiamos la apertura de WebApps desde el dashboard a un comando asíncrono para evitar un posible bloqueo de WebView2 en Windows. Pendiente de confirmación con una prueba en Windows.
- Corregimos la prueba del acceso de Windows para resolver ambas rutas antes de compararlas; el runner de GitHub usa tanto nombres cortos como largos para una misma carpeta. El arreglo está pendiente de verificarse con una nueva ejecución en Windows.
- Actualizamos las acciones de checkout, Node y subida de artefactos a sus versiones 6, que utilizan el runtime Node 24 de los runners actuales.
- Adaptamos la prueba de creación, edición y borrado para usar rutas temporales propias en Linux y Windows, sin depender de variables XDG ni de los datos reales del usuario.
- Añadimos la creación de accesos `.lnk` mediante las API nativas de Windows. Su compilación y comportamiento aún deben validarse en Windows; los iconos personalizados del acceso requieren formato `.ico`.
- Ajustamos los accesos `.desktop` de Linux para conservar la ruta original de una AppImage y manejar caracteres especiales en la ruta del ejecutable.
- Añadimos la configuración del instalador NSIS para el usuario actual y un flujo de GitHub Actions para generar un `.deb` Linux y un `.exe` Windows con sus checksums.
- Generamos el paquete Linux `DeskWarp_0.1.0_amd64.deb`; en este entorno pasaron la compilación del frontend y 15 pruebas Rust. La instalación y el recorrido visual siguen pendientes.
- Añadimos los metadatos de empaquetado que faltaban: categoría `Utility`, descripción corta y larga, `Homepage` y `Section: utils`. CI extrae el `.desktop` del `.deb`, publica el archivo y el control en el registro y lo valida con `desktop-file-validate`.

### Correcciones de WebApps y accesos

- Actualizamos el acceso directo existente al editar una WebApp, incluido el renombrado del archivo `.lnk` en Windows, y lo eliminamos al borrar la WebApp.
- Normalizamos el identificador antes de buscar la WebApp existente; editar con mayúsculas o con caracteres descartados ya no crea una segunda entrada con el mismo id.
- Borrar una WebApp elimina también su perfil de navegación (`profiles/<id>`) después de cerrar la ventana, para que una WebApp nueva no reutilice cookies ni sesiones antiguas.
- Añadimos pruebas Rust para la actualización y eliminación de accesos directos, la normalización del id y el borrado del perfil.

- El diálogo de borrado avisa de que, además de la WebApp, se eliminan su acceso directo y su perfil de navegación (cookies y sesión guardada).

### Ventanas nuevas y popups

- Las ventanas que abre un sitio se quedan dentro de la WebApp cuando son de su dominio, `about:blank` o un inicio de sesión conocido de Google, Microsoft o Apple; el resto se abre en el navegador del sistema.
- Los enlaces de otro dominio que se abrían en la misma ventana pasan al navegador del sistema. Solo se interceptan clics en enlaces, así que los formularios y las redirecciones no cambian y los inicios de sesión por redirección siguen funcionando.
- Alt+Izquierda y Alt+Derecha retroceden y avanzan en el historial de la WebApp, útil para salir de una redirección de inicio de sesión.
- Añadimos pruebas en Node para la guarda de enlaces y los atajos de navegación, y las ejecutamos en CI.
- Añadimos una prueba de Windows que crea, lee, renombra y elimina un acceso real en el menú Inicio; se ejecuta en GitHub Actions.

### Descargas, carga y memoria

- Las descargas se guardan en la carpeta de descargas del sistema con un nombre seguro y sin colisiones.
- Si una ventana sigue sin cargar a los 25 s, mostramos una página con Reintentar y Abrir en el navegador; se retira sola si el sitio acaba de cargar.
- Abrir una WebApp desde el dashboard cierra el dashboard para liberar su WebProcess y su NetworkProcess.
- Retiramos `enableNotifications`, que nunca se implementó y solo añadía estado muerto.
- Añadimos `scripts/memory-baseline.sh` para medir PSS y arranque del dashboard y de una o tres WebApps.

### Instancia única

- Los accesos directos reutilizan la instancia que ya está abierta: la segunda ejecución pasa el `--app-id` al proceso en marcha y sale, y la ventana se abre allí. Cada WebApp conserva su propio perfil de navegación.

### Documentación

- Documentamos en el README qué ocurre con los popups y los enlaces externos, incluida la diferencia de contexto entre Linux y Windows.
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

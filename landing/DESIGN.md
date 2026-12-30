# Landing de DeskWarp

Se publica en https://lab.ggermo.dev/deskwarp/

- **Idea:** una pestaña sale del navegador y se vuelve una ventana.
- **Momento principal:** pulsar una pestaña de la demo. Con teclado el cambio es instantáneo (emil-design-eng).
- **Color:** los tokens de `src/tokens/colors.ts`. **Tipografía:** Inter, la misma de la app.
- **Movimiento:** solo `transform` y `opacity`, curva `cubic-bezier(.23,1,.32,1)`.
- **Decisiones frente a la skill awwwards:** HTML, CSS y JS sin dependencias, como el resto del lab.
  Sin loader, WebGL, scroll suave ni movimiento en reposo. El 404 es el del dominio.

## Editar y publicar

Los textos están en `build.mjs`. Ejecuta `node build.mjs` y copia `index.html`, `es/`, `style.css`,
`app.js` y `assets/` a la carpeta `deskwarp/` de `guillermo259/guillermo259.github.io`.
La ruta `/deskwarp` va en minúsculas y GitHub Pages distingue mayúsculas, así que no se puede
publicar desde este repositorio (sería `/DeskWarp/`).

## Probar

`python3 -m http.server -d landing 8080`

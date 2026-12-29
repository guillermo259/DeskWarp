// Aviso que se inyecta cuando la ventana sigue sin cargar pasado el tiempo de
// espera. Reintentar vuelve a pedir el sitio en esta ventana; abrir en el
// navegador lanza window.open, que pasa por on_new_window y acaba en el
// navegador del sistema.
(function () {
  var config = window.__deskwarpErrorConfig;
  var id = config.id;
  if (document.getElementById(id)) return;

  var root = document.createElement("div");
  root.id = id;
  root.style.cssText =
    "position:fixed;inset:0;z-index:2147483647;display:flex;align-items:center;" +
    "justify-content:center;padding:32px;background:#0b0b0f;color:#f5f5f7;" +
    "font:16px/1.5 system-ui,-apple-system,'Segoe UI',sans-serif;";

  var box = document.createElement("div");
  box.style.cssText = "max-width:520px;text-align:center;";

  var title = document.createElement("h1");
  title.textContent = "No pudimos cargar " + config.name;
  title.style.cssText = "font-size:22px;margin:0 0 8px;";

  var text = document.createElement("p");
  text.textContent =
    "El sitio no respondió a tiempo. Comprueba tu conexión o ábrelo en el navegador.";
  text.style.cssText = "margin:0 0 20px;color:#a1a1aa;";

  var retry = document.createElement("button");
  retry.textContent = "Reintentar";
  retry.style.cssText =
    "margin:0 8px;padding:10px 18px;border:0;border-radius:8px;" +
    "background:#6366f1;color:#fff;font:inherit;cursor:pointer;";
  retry.addEventListener("click", function () {
    location.href = config.url;
  });

  var external = document.createElement("button");
  external.textContent = "Abrir en el navegador";
  external.style.cssText =
    "margin:0 8px;padding:10px 18px;border:1px solid #3f3f46;border-radius:8px;" +
    "background:transparent;color:inherit;font:inherit;cursor:pointer;";
  external.addEventListener("click", function () {
    window.open(config.url, "_blank");
  });

  box.appendChild(title);
  box.appendChild(text);
  box.appendChild(retry);
  box.appendChild(external);
  root.appendChild(box);
  (document.body || document.documentElement).appendChild(root);
})();

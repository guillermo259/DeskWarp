// Alt+Izquierda y Alt+Derecha retroceden y avanzan en el historial de la
// ventana. Sirve para salir de una redirección de inicio de sesión que dejó la
// ventana fuera del sitio, sin tocar el flujo de la redirección.
(function () {
  // En un iframe el historial es el suyo, no el de la ventana: la tecla se
  // queda con la ventana principal.
  if (window.top !== window) return;

  document.addEventListener(
    "keydown",
    function (event) {
      if (!event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      if (event.defaultPrevented) return;

      if (event.key === "ArrowLeft") {
        event.preventDefault();
        event.stopPropagation();
        history.back();
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        event.stopPropagation();
        history.forward();
      }
    },
    true
  );
})();

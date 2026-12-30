// Entrega a la página la imagen copiada, como haría el motor al pegar.
(() => {
  const encoded = "__PNG__";
  const bytes = Uint8Array.from(atob(encoded), (char) => char.charCodeAt(0));
  const data = new DataTransfer();
  data.items.add(new File([bytes], "image.png", { type: "image/png" }));

  // El foco puede estar dentro de un shadow root o de un iframe del mismo origen.
  let target = document.activeElement || document.body;
  for (;;) {
    const inner = target.shadowRoot?.activeElement || target.contentDocument?.activeElement;
    if (!inner) break;
    target = inner;
  }

  const paste = new ClipboardEvent("paste", {
    clipboardData: data,
    bubbles: true,
    cancelable: true,
    composed: true,
  });
  // Si la página no la recoge, se inserta en el editor como en el pegado nativo.
  if (target.dispatchEvent(paste) && target.isContentEditable) {
    target.ownerDocument.execCommand("insertImage", false, "data:image/png;base64," + encoded);
  }
})();

// Los enlaces que cambiarían de sitio en la misma ventana se abren en el
// navegador del sistema. Solo se interceptan clics en enlaces: los formularios,
// los scripts y las redirecciones no pasan por aquí, así que los inicios de
// sesión que dependen de una redirección siguen funcionando.
(function () {
  var appHost = __APP_HOST__;
  var authHosts = __AUTH_HOSTS__;

  function isWithin(host, base) {
    return host === base || host.slice(-(base.length + 1)) === "." + base;
  }

  function externalHref(event) {
    if (event.defaultPrevented || event.button !== 0) return null;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return null;

    var path = typeof event.composedPath === "function" ? event.composedPath() : [];
    var anchor = null;
    for (var index = 0; index < path.length; index += 1) {
      var node = path[index];
      if (node && node.tagName === "A") {
        anchor = node;
        break;
      }
    }
    if (!anchor || !anchor.getAttribute("href")) return null;
    if (anchor.hasAttribute("download")) return null;

    var target = anchor.getAttribute("target");
    if (target && target !== "_self") return null;

    var url;
    try {
      url = new URL(anchor.href, location.href);
    } catch (error) {
      return null;
    }
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    if (isWithin(url.hostname, appHost)) return null;
    if (
      authHosts.some(function (host) {
        return isWithin(url.hostname, host);
      })
    ) {
      return null;
    }

    return url.href;
  }

  document.addEventListener(
    "click",
    function (event) {
      var href = externalHref(event);
      if (!href) return;
      event.preventDefault();
      event.stopPropagation();
      window.open(href, "_blank");
    },
    true
  );
})();

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const SOURCE = new URL("../src-tauri/src/", import.meta.url);
const LOGIN_HOSTS = '["accounts.google.com", "appleid.apple.com"]';

function load(file, { replacements = [], frame = "main" } = {}) {
  let source = readFileSync(new URL(file, SOURCE), "utf8");
  for (const [placeholder, value] of replacements) {
    source = source.replace(placeholder, value);
  }

  const listeners = {};
  const opened = [];
  const history = [];
  const window = {
    open(href) {
      opened.push(href);
    },
  };
  window.top = frame === "main" ? window : {};

  const sandbox = {
    URL,
    location: { href: "https://example.com/inicio" },
    document: {
      addEventListener(type, handler) {
        listeners[type] = handler;
      },
    },
    history: {
      back: () => history.push("back"),
      forward: () => history.push("forward"),
    },
    window,
  };

  vm.createContext(sandbox);
  vm.runInContext(source, sandbox);

  return { listeners, opened, history };
}

function linkGuard() {
  return load("external_link_guard.js", {
    replacements: [
      ["__APP_HOST__", '"example.com"'],
      ["__AUTH_HOSTS__", LOGIN_HOSTS],
    ],
  });
}

function click({ listeners, opened }, url, options = {}) {
  const anchor = {
    tagName: "A",
    href: url,
    getAttribute(name) {
      if (name === "href") return url;
      if (name === "target") return options.target ?? null;
      return null;
    },
    hasAttribute(name) {
      return name === "download" && Boolean(options.download);
    },
  };

  let prevented = false;
  const event = {
    defaultPrevented: false,
    button: options.button ?? 0,
    metaKey: Boolean(options.metaKey),
    ctrlKey: Boolean(options.ctrlKey),
    shiftKey: Boolean(options.shiftKey),
    altKey: Boolean(options.altKey),
    composedPath: () => [anchor],
    preventDefault() {
      prevented = true;
    },
    stopPropagation() {},
  };

  const before = opened.length;
  listeners.click(event);

  return { handled: prevented, opened: opened.slice(before) };
}

function press({ listeners, history }, key, options = {}) {
  let prevented = false;
  const event = {
    key,
    altKey: options.altKey ?? true,
    ctrlKey: Boolean(options.ctrlKey),
    metaKey: Boolean(options.metaKey),
    shiftKey: Boolean(options.shiftKey),
    defaultPrevented: Boolean(options.defaultPrevented),
    preventDefault() {
      prevented = true;
    },
    stopPropagation() {},
  };

  const before = history.length;
  listeners.keydown(event);

  return { handled: prevented, history: history.slice(before) };
}

test("los enlaces del propio sitio y de los logins se quedan dentro", () => {
  const guard = linkGuard();

  assert.equal(click(guard, "https://example.com/otra").handled, false);
  assert.equal(click(guard, "https://docs.example.com/x").handled, false);
  assert.equal(click(guard, "https://accounts.google.com/o/oauth2").handled, false);
  assert.equal(click(guard, "https://login.accounts.google.com/x").handled, false);
  assert.deepEqual(guard.opened, []);
});

test("los enlaces de otro dominio se abren en el navegador", () => {
  const guard = linkGuard();

  for (const url of [
    "https://otro.com/x",
    "https://example.com.evil.com/x",
    "https://notexample.com/x",
  ]) {
    const result = click(guard, url);
    assert.equal(result.handled, true, url);
    assert.deepEqual(result.opened, [url], url);
  }
});

test("los clics que ya abren otra ventana o descargan no se tocan", () => {
  const guard = linkGuard();

  assert.equal(click(guard, "https://otro.com/x", { target: "_blank" }).handled, false);
  assert.equal(click(guard, "https://otro.com/x", { ctrlKey: true }).handled, false);
  assert.equal(click(guard, "https://otro.com/x", { button: 1 }).handled, false);
  assert.equal(click(guard, "https://otro.com/x", { download: true }).handled, false);
  assert.equal(click(guard, "mailto:hola@example.com").handled, false);
  assert.equal(click(guard, "https://otro.com/x", { target: "_self" }).handled, true);
});

test("Alt+Izquierda y Alt+Derecha recorren el historial", () => {
  const navigation = load("navigation_shortcuts.js");

  const back = press(navigation, "ArrowLeft");
  assert.equal(back.handled, true);
  assert.deepEqual(back.history, ["back"]);

  const forward = press(navigation, "ArrowRight");
  assert.equal(forward.handled, true);
  assert.deepEqual(forward.history, ["forward"]);
});

test("los atajos no secuestran otras teclas ni combinaciones", () => {
  const navigation = load("navigation_shortcuts.js");

  assert.equal(press(navigation, "ArrowLeft", { altKey: false }).handled, false);
  assert.equal(press(navigation, "ArrowLeft", { shiftKey: true }).handled, false);
  assert.equal(press(navigation, "ArrowLeft", { ctrlKey: true }).handled, false);
  assert.equal(press(navigation, "ArrowUp").handled, false);
  assert.equal(press(navigation, "ArrowLeft", { defaultPrevented: true }).handled, false);
});

test("los atajos solo se registran en la ventana principal", () => {
  const navigation = load("navigation_shortcuts.js", { frame: "iframe" });

  assert.equal(navigation.listeners.keydown, undefined);
});

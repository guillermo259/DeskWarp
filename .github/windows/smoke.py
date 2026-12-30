"""Exercise the installed DeskWarp on a disposable GitHub-hosted Windows runner."""
import ctypes as ct
from ctypes import wintypes as wt
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
from subprocess import Popen
import threading
import time
from urllib.request import urlopen
import winreg

from PIL import ImageGrab
import websocket

OUT = Path("evidence")
OUT.mkdir(exist_ok=True)
START = time.monotonic()
USER = ct.WinDLL("user32", use_last_error=True)
USER.SetProcessDPIAware()
USER.GetWindowThreadProcessId.argtypes = (wt.HWND, ct.POINTER(wt.DWORD))
USER.GetWindowTextW.argtypes = (wt.HWND, wt.LPWSTR, ct.c_int)
USER.IsWindowVisible.argtypes = (wt.HWND,)
USER.GetWindowRect.argtypes = (wt.HWND, ct.POINTER(wt.RECT))
USER.PostMessageW.argtypes = (wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM)
CALLBACK = ct.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
pending = threading.Event()
painted = threading.Event()
release = threading.Event()
POLICY = r"SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments"
APP_ID = "deskwarp.exe"
NEWER = "99.0.0"
UPDATES = Path(os.environ.get("APPDATA", ".")) / "deskwarp" / "updates.json"
BANNER = json.dumps('[aria-label="Versión nueva disponible"]')


def log(message):
    line = f"{time.monotonic() - START:7.2f}s  {message}"
    print(line)
    with (OUT / "events.log").open("a", encoding="utf-8") as stream:
        print(line, file=stream)


class Site(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/pending":
            pending.set()
            release.wait(45)
            return
        if self.path == "/painted":
            painted.set()
            self.send_response(204)
            self.end_headers()
            return
        if self.path != "/ready":
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(b"""<!doctype html><title>DeskWarp QA</title>
          <style>body{background:linear-gradient(90deg,#1237be 50%,#0ac987 50%);
          margin:0;height:100vh;display:grid;place-items:center;color:white;
          font: bold 36px system-ui}</style><main>DeskWarp / WebView2</main>
          <script>requestAnimationFrame(()=>requestAnimationFrame(()=>fetch('/painted')))</script>""")


def windows(pid):
    found = {}

    @CALLBACK
    def visit(hwnd, _):
        owner = wt.DWORD()
        USER.GetWindowThreadProcessId(hwnd, ct.byref(owner))
        if owner.value == pid and USER.IsWindowVisible(hwnd):
            title = ct.create_unicode_buffer(512)
            USER.GetWindowTextW(hwnd, title, len(title))
            if title.value:
                found[title.value] = hwnd
        return True

    USER.EnumWindows(visit, 0)
    return found


def capture(hwnd, label):
    rect = wt.RECT()
    if not USER.GetWindowRect(hwnd, ct.byref(rect)):
        raise ct.WinError(ct.get_last_error())
    image = ImageGrab.grab(bbox=(rect.left, rect.top, rect.right, rect.bottom),
                           all_screens=True)
    image.save(OUT / f"{label}.png")
    return image


def visible_content(hwnd, label):
    image = capture(hwnd, label).convert("RGB").resize((40, 40))
    def matches(x, expected):
        return sum(max(abs(a-b) for a, b in zip(image.getpixel((x, y)), expected)) < 25
                   for y in range(10, 30)) >= 15
    return matches(10, (18, 55, 190)) and matches(30, (10, 201, 135))


def set_debug_port(port):
    """Open (or, with None, close) the CDP port of the next DeskWarp launch.

    WebView2 ignores WEBVIEW2_* environment variables in elevated processes, and
    hosted runners are elevated. The machine-wide policy is still honoured.
    """
    access = winreg.KEY_SET_VALUE | winreg.KEY_WOW64_64KEY
    with winreg.CreateKeyEx(winreg.HKEY_LOCAL_MACHINE, POLICY, 0, access) as key:
        if port is not None:
            winreg.SetValueEx(key, APP_ID, 0, winreg.REG_SZ,
                              f"--remote-debugging-port={port}")
            return
        try:
            winreg.DeleteValue(key, APP_ID)
        except FileNotFoundError:
            pass


def dashboard_targets(port):
    # Windows takes about 2 s to refuse a closed local port, so wait longer than
    # that: a port that never opened is then reported as refused.
    with urlopen(f"http://127.0.0.1:{port}/json/list", timeout=5) as response:
        targets = json.load(response)
    return [target for target in targets
            if target["type"] == "page" and "tauri.localhost" in target["url"]]


def evaluate(port, script):
    # Only the dashboard is driven via CDP. Check the WebApp on the desktop,
    # independently of its separate WebView2 process and browser profile.
    for target in dashboard_targets(port):
        ws = websocket.create_connection(target["webSocketDebuggerUrl"],
                                         suppress_origin=True, timeout=3)
        try:
            ws.send(json.dumps({"id": 1, "method": "Runtime.evaluate",
                                "params": {"expression": script, "returnByValue": True}}))
            while True:
                msg = json.loads(ws.recv())
                if msg.get("id") == 1:
                    return msg["result"]["result"].get("value", False)
        finally:
            ws.close(timeout=1)
    return False


def find_button(name, then):
    selector = json.dumps('button[aria-label="Abrir ' + name + '"]')
    return ("(() => {const b = document.querySelector(" + selector +
            "); if (!b || !b.getClientRects().length) return false;" +
            then + "return true;})()")


def has_button(port, name):
    return evaluate(port, find_button(name, ""))


def click_open(port, name):
    return evaluate(port, find_button(name, "setTimeout(() => b.click(), 50);"))


def wait_for(process, description, check, seconds=30):
    deadline = time.monotonic() + seconds
    last = None
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"DeskWarp exited early ({process.returncode}): {description}")
        try:
            result = check()
            if result:
                log(description)
                return result
        except (OSError, websocket.WebSocketException, ValueError) as exc:
            last = exc
        time.sleep(0.25)
    raise TimeoutError(f"Timed out waiting for '{description}': {last}; "
                       f"visible windows: {windows(process.pid)}")


def exercise(name, case, direct=False):
    import socket
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    args = [os.environ["DESKWARP_EXE"]]
    if direct:
        args.append("--app-id=ready")
    set_debug_port(None if direct else port)
    painted.clear()
    process = Popen(args)
    log(f"{case}: started PID {process.pid}")
    try:
        if not direct:
            panel = wait_for(process, "Dashboard visible",
                             lambda: windows(process.pid).get("DeskWarp"))
            wait_for(process, "Dashboard reachable through the debugging port",
                     lambda: dashboard_targets(port))
            wait_for(process, f"Abrir {name} button rendered",
                     lambda: has_button(port, name))
            wait_for(process, "Dashboard announces the new version", lambda: evaluate(
                port, f"!!document.querySelector({BANNER})?.textContent.includes('{NEWER}')"))
            capture(panel, case + "-dashboard")
            wait_for(process, f"Clicked Abrir {name}", lambda: click_open(port, name))
        hwnd = wait_for(process, f"{name} visible",
                        lambda: windows(process.pid).get(name))
        if not direct:
            wait_for(process, "Dashboard closed after launching",
                     lambda: "DeskWarp" not in windows(process.pid), 10)
        if case == "loading":
            wait_for(process, "HTTP request still pending", pending.is_set, 5)
            capture(hwnd, case)
        else:
            wait_for(process, "JavaScript ran after animation frames", painted.is_set, 12)
            wait_for(process, "Both expected colors visible on screen",
                     lambda: visible_content(hwnd, case), 10)
        if direct:
            wait_for(process, "System notification sent for the new version",
                     lambda: json.loads(UPDATES.read_text(encoding="utf-8")).get("notified") == NEWER, 15)
        if not USER.PostMessageW(hwnd, 0x0010, 0, 0):  # WM_CLOSE
            raise ct.WinError(ct.get_last_error())
        log(f"{case}: requested normal close")
        if process.wait(timeout=10) != 0:
            raise RuntimeError(f"Unexpected exit code: {process.returncode}")
        log(f"PASS {case}: normal exit")
    finally:
        if process.poll() is None:
            log(f"FAIL {case}: windows at cleanup: {windows(process.pid)}")
            for i, hwnd in enumerate(windows(process.pid).values()):
                try:
                    capture(hwnd, f"{case}-failure-{i}")
                except OSError as exc:
                    log(str(exc))
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)
        set_debug_port(None)


if __name__ == "__main__":
    if os.getenv("RUNNER_ENVIRONMENT") != "github-hosted" or os.getenv("GITHUB_ACTIONS") != "true":
        raise RuntimeError("Only for disposable GitHub-hosted Windows runners")
    with ThreadingHTTPServer(("127.0.0.1", 0), Site) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        config = Path(os.environ["APPDATA"]) / "deskwarp" / "apps.json"
        config.parent.mkdir(exist_ok=True)
        apps = [{"id": key, "name": name, "url": f"http://127.0.0.1:{server.server_port}/{key}"}
                for key, name in [("ready", "Cuentas"), ("pending", "Espera")]]
        with config.open("x", encoding="utf-8") as stream:
            json.dump(apps, stream)
        # A recent check that found a newer version: no network is needed to see
        # the notice in the dashboard and the system notification without it.
        UPDATES.write_text(json.dumps(
            {"enabled": True, "checkedAt": int(time.time()), "latest": NEWER}), encoding="utf-8")
        failures = []
        for name, case in [("Cuentas", "dashboard"), ("Cuentas", "direct"), ("Espera", "loading")]:
            try:
                exercise(name, case, direct=case == "direct")
            except Exception as exc:
                log(f"FAIL {case}: {exc!r}")
                failures.append(case)
            finally:
                if case == "loading":
                    release.set()
        server.shutdown()
        if failures:
            raise SystemExit("Failed: " + ", ".join(failures))

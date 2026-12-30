<!-- Improved compatibility of back to top link -->
<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<!-- PROJECT LOGO -->
<br />
<div align="center">
  <a href="https://github.com/guillermo259/DeskWarp">
    <img src="images/logo.png" alt="DeskWarp logo" width="80">
  </a>

  <h3 align="center">DeskWarp</h3>

  <p align="center">
    Turn any website into a standalone desktop app, each with its own window, icon and browsing profile.
    <br />
    <a href="https://github.com/guillermo259/DeskWarp"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/guillermo259/DeskWarp/releases/latest">Download</a>
    &middot;
    <a href="https://github.com/guillermo259/DeskWarp/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/guillermo259/DeskWarp/issues/new?labels=enhancement">Request Feature</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Table of Contents</summary>
  <ol>
    <li><a href="#about-the-project">About The Project</a>
      <ul><li><a href="#built-with">Built With</a></li></ul>
    </li>
    <li><a href="#getting-started">Getting Started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#performance">Performance</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

## About The Project

[![DeskWarp dashboard][product-screenshot]](https://github.com/guillermo259/DeskWarp/releases/latest)

Web apps that live in browser tabs get lost among other tabs, share cookies with everything else and need the whole browser running. DeskWarp gives each site its own window, taskbar icon, menu shortcut and data folder, using the web view that ships with your system instead of bundling a browser.

- Create, edit, search and delete WebApps from a grid or list dashboard.
- Detect the site title and icon, or pick your own.
- Keep cookies, storage and cache separate per WebApp, so two accounts of the same service can stay signed in.
- Add menu shortcuts that open a WebApp directly, without loading the dashboard.
- Set a custom User-Agent and inject your own CSS or JavaScript.
- Get told when a new DeskWarp version is published.

Linux and Windows are supported. The interface is currently in Spanish.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

### Built With

[![Tauri][tauri-shield]][tauri-url]
[![Rust][rust-shield]][rust-url]
[![React][react-shield]][react-url]
[![TypeScript][typescript-shield]][typescript-url]
[![Vite][vite-shield]][vite-url]
[![Tailwind CSS][tailwind-shield]][tailwind-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Getting Started

Most people only need the installer from the [latest release](https://github.com/guillermo259/DeskWarp/releases/latest). Build from source if you want to change the code.

### Prerequisites

To **run** DeskWarp:

- **Linux:** a 64-bit Debian or Ubuntu based distribution. `apt` installs WebKitGTK and GTK for you.
- **Windows:** 64-bit Windows with the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which recent versions of Windows already include.

To **build** DeskWarp:

- Node.js 20 or later and npm.
- A recent stable Rust toolchain (1.90 or later).
- On Ubuntu or Debian:

  ```bash
  sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
    libsoup-3.0-dev libgtk-3-dev libayatana-appindicator3-dev \
    librsvg2-dev libxdo-dev libssl-dev pkg-config patchelf
  ```

- On Windows: Rust for MSVC, Microsoft C++ Build Tools with **Desktop development with C++**, and WebView2.

### Installation

**From a release**

1. Download the installer and `SHA256SUMS.txt` from the [latest release](https://github.com/guillermo259/DeskWarp/releases/latest).
2. Check the download (Linux):

   ```bash
   sha256sum -c --ignore-missing SHA256SUMS.txt
   ```

3. Install it.
   - Linux: `sudo apt install ./DeskWarp_*_amd64.deb`
   - Windows: run `DeskWarp_*_x64-setup.exe`. The installer is not code-signed, so SmartScreen may show a warning.

**From source**

1. Clone the repository.

   ```bash
   git clone https://github.com/guillermo259/DeskWarp.git
   cd DeskWarp
   ```

2. Install the JavaScript dependencies.

   ```bash
   npm ci
   ```

3. Run the app in development mode.

   ```bash
   npm run tauri:dev
   ```

4. Or build the installers. They are written to `src-tauri/target/release/bundle/`.

   ```bash
   npm run tauri:build
   ```

If Homebrew's `pkg-config` cannot find the system libraries on Linux, prefix the commands with `PKG_CONFIG=/usr/bin/pkg-config`. No API keys or environment variables are needed.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Usage

1. Open DeskWarp and click **Nueva WebApp** (or press `Ctrl+N`).
2. Type the address. DeskWarp fills in the name and icon when it can.
3. Click **Abrir** to launch it, or use the card menu to create a shortcut.

<div align="center">
  <img src="images/new-webapp.png" alt="New WebApp dialog" width="720">
</div>

A shortcut runs DeskWarp with the WebApp id, which you can also do from a terminal:

```bash
deskwarp --app-id=whatsapp
```

If DeskWarp is already running, the command opens the window in that same process.

WebApps load remote sites inside your system's web view. Custom JavaScript runs inside that site, so only add it to sites you trust. DeskWarp needs no account and stores its configuration on your computer.

<details>
<summary><strong>Where your data is stored</strong></summary>

| Data | Linux | Windows |
|---|---|---|
| Configuration | `~/.config/deskwarp/apps.json` | `%APPDATA%\deskwarp\apps.json` |
| Profiles | `~/.local/share/deskwarp/profiles/<id>` | `%APPDATA%\deskwarp\profiles\<id>` |
| Icons | `~/.local/share/deskwarp/icons` | `%APPDATA%\deskwarp\icons` |
| Shortcuts | `~/.local/share/applications/deskwarp-<id>.desktop` | `DeskWarp` folder in the user's Start menu |
| Downloads | System downloads folder | System downloads folder |

Deleting a WebApp removes its configuration, icon, shortcut and profile, so a new WebApp never inherits old cookies or sessions.

Window icons can be PNG, ICO, JPEG or WebP, up to 2 MiB and 2048 × 2048 pixels. If a file is missing or cannot be decoded, the window uses the DeskWarp logo. On Linux each WebApp has its own window identifier and `.desktop` entry, which stays hidden in the menu until you create a shortcut. On Windows the Start menu shortcut needs an `.ico` file to show a custom icon.

WebApps share one DeskWarp process but not a session: every window uses its own profile folder.

</details>

<details>
<summary><strong>Pop-ups and external links</strong></summary>

When a site opens a new window (`window.open` or `target="_blank"`), DeskWarp decides where it goes:

| Case | Opens in |
|---|---|
| The WebApp's domain or a subdomain | A new window inside the app |
| `about:blank` (OAuth flows often start with an empty window) | Inside the app |
| Google, Microsoft or Apple sign-in | Inside the app |
| Any other domain | Your default browser |

Sign-in windows stay inside the app because they need `window.opener` to return the token. Links to other domains in the same window also open in the browser. Forms, scripts and redirects are left alone, so redirect-based sign-ins keep working. Pop-ups from other identity providers (Okta, Auth0, your own SSO) open in the browser and may not return to the app.

`Alt+Left` and `Alt+Right` go back and forward in a WebApp window.

On **Linux**, pop-ups use WebKit's default context, not the WebApp's profile. A sign-in pop-up may ask for your credentials again, and two WebApps of the same site could share cookies between their pop-ups (never between their main windows). On **Windows**, pop-ups are expected to share the WebApp's profile; this has not been verified on real hardware yet.

</details>

<details>
<summary><strong>Downloads and loading errors</strong></summary>

Downloads go to the system downloads folder under the name the site proposes, without ever overwriting a file (`report.pdf`, `report (1).pdf`). A system notification tells you when each one finishes or fails.

If a WebApp has not finished loading after 25 seconds, the window offers **Reintentar** (retry) and **Abrir en el navegador** (open in browser). The message goes away if the site finishes loading later.

</details>

<details>
<summary><strong>Pasting images on Linux</strong></summary>

WebKitGTK versions before 2.54 do not pass copied images to web pages. DeskWarp does it for them when you press `Ctrl+V`, so a page only receives the clipboard when you ask for it. Pasting from the right-click menu and dragging files into a window do not work on those versions: use the site's attach button.

</details>

<details>
<summary><strong>Using less memory</strong></summary>

For a single WebApp, use its shortcut: the dashboard is never loaded. When you open a WebApp from the dashboard, the dashboard closes. To keep it open, turn off **Cerrar panel al abrir una WebApp** in the bottom bar.

On Linux DeskWarp limits the WebKit cache and does not keep whole pages in the back-forward history, so going back may reload content. On Windows it asks WebView2 to use less memory while a window is minimized; the saving has not been measured.

</details>

<details>
<summary><strong>Update notices</strong></summary>

DeskWarp asks GitHub for new releases at most once a day. It shows a banner in the dashboard or, if only WebApps are open, one system notification per version. Nothing is downloaded or installed automatically.

Turn it off with **Avisar de versiones nuevas** in the bottom bar. The version button next to it checks right away. Stable versions are only told about other stable versions.

</details>

<details>
<summary><strong>Debug mode</strong></summary>

Start DeskWarp with `--debug` or `DESKWARP_DEBUG=1` to enable developer tools (`F12`, `Ctrl+Shift+I` or right click > Inspect). On Windows it also opens a console with the process messages.

Close any running DeskWarp first: a second launch hands its arguments to the running copy, which keeps its mode.

</details>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Performance

WhatsApp Web as a DeskWarp WebApp compared with the same site installed as a Chrome app, measured on 29 December 2026.

| Measure | DeskWarp | Chrome app |
|---|---|---|
| RAM (PSS) | **1.0 GB** | 1.4 GB |
| Idle CPU (% of one core) | 17–34 % | **9–17 %** |
| CPU time in the first minute | **50 s** | 83 s |
| Window appears | 1.8 s | 1.9 s |
| Loading settles | **20 s** | 27 s |
| Application on disk | **11 MB** plus the system WebKitGTK | 470 MB |
| WhatsApp data on disk | **235 MB** | 677 MB |
| Processes | **4** | 21–24 |

> [!IMPORTANT]
> The RAM figure assumes Chrome is closed. In Chrome the WhatsApp page itself used about 0.6 GB; the rest was the browser and its extensions. If you already browse with Chrome, adding WhatsApp to it will likely cost less memory than DeskWarp. This is an estimate from the per-process figures, not a separate measurement.

<details>
<summary><strong>How it was measured</strong></summary>

- AMD Ryzen 5 PRO 3400G (8 threads), 29 GB RAM, Ubuntu 26.04 with KDE Plasma on Wayland.
- DeskWarp 1.0.0-beta with WebKitGTK 2.52.6, and Google Chrome 159 with an everyday profile and its extensions.
- Both signed in to WhatsApp, started cold with Chrome closed.
- RAM and idle CPU: 5 runs. First-minute CPU: 3 runs. Window and loading times: 2 to 5 runs.
- "Loading settles" is when CPU use drops below 60 % of one core for 5 seconds. It is not the moment the chat list appears.
- Chrome's data includes 511 MB of cache built up over time.

This is one machine and one site, so treat the numbers as a reference. `scripts/memory-baseline.sh` and `scripts/startup-baseline.sh` let you measure your own setup on Linux:

```bash
npm run tauri:build -- --no-bundle
scripts/memory-baseline.sh --apps 3
scripts/startup-baseline.sh --runs 5
```

</details>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Roadmap

- [x] Dashboard to create, edit, search and delete WebApps
- [x] Isolated profile per WebApp
- [x] Menu shortcuts on Linux and Windows
- [x] Single instance and per-window icons
- [x] Pop-up, external link, download and load error handling
- [x] `.deb` and Windows installers built, tested and published by CI
- [x] New version notices
- [ ] Manual validation on real Windows hardware (shortcuts, pop-up sessions, memory saving)

The changes in each version are in the [changelog](CHANGELOG.md) (Spanish). See the [open issues](https://github.com/guillermo259/DeskWarp/issues) for proposed features and known problems.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Contributing

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request against `develop`

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## License

Distributed under the MIT License. See [`LICENSE.txt`](LICENSE.txt) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Contact

Guillermo Hernandez ([@guillermo259](https://github.com/guillermo259))

Project Link: [https://github.com/guillermo259/DeskWarp](https://github.com/guillermo259/DeskWarp)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Acknowledgments

* [Tauri](https://tauri.app)
* [Choose an Open Source License](https://choosealicense.com)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[contributors-shield]: https://img.shields.io/github/contributors/guillermo259/DeskWarp.svg?style=for-the-badge
[contributors-url]: https://github.com/guillermo259/DeskWarp/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/guillermo259/DeskWarp.svg?style=for-the-badge
[forks-url]: https://github.com/guillermo259/DeskWarp/network/members
[stars-shield]: https://img.shields.io/github/stars/guillermo259/DeskWarp.svg?style=for-the-badge
[stars-url]: https://github.com/guillermo259/DeskWarp/stargazers
[issues-shield]: https://img.shields.io/github/issues/guillermo259/DeskWarp.svg?style=for-the-badge
[issues-url]: https://github.com/guillermo259/DeskWarp/issues
[license-shield]: https://img.shields.io/github/license/guillermo259/DeskWarp.svg?style=for-the-badge
[license-url]: https://github.com/guillermo259/DeskWarp/blob/main/LICENSE.txt
[product-screenshot]: images/dashboard.png
[tauri-shield]: https://img.shields.io/badge/Tauri_2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white
[tauri-url]: https://tauri.app
[rust-shield]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[rust-url]: https://www.rust-lang.org
[react-shield]: https://img.shields.io/badge/React-20232A?style=for-the-badge&logo=react&logoColor=61DAFB
[react-url]: https://react.dev
[typescript-shield]: https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white
[typescript-url]: https://www.typescriptlang.org
[vite-shield]: https://img.shields.io/badge/Vite-646CFF?style=for-the-badge&logo=vite&logoColor=white
[vite-url]: https://vite.dev
[tailwind-shield]: https://img.shields.io/badge/Tailwind_CSS-06B6D4?style=for-the-badge&logo=tailwindcss&logoColor=white
[tailwind-url]: https://tailwindcss.com

// Genera index.html (inglés) y es/index.html (español). Uso: node build.mjs
import { mkdirSync, writeFileSync } from 'node:fs';

const URL = 'https://lab.ggermo.dev/deskwarp/';
const REPO = 'https://github.com/guillermo259/DeskWarp';
const DL = `${REPO}/releases/latest`;
const APPS = [['gmail', 'Gmail', '#c5362c'], ['whatsapp', 'WhatsApp', '#0f7a55'], ['calendar', 'Calendar', '#1d5fd0'],
  ['notion', 'Notion', '#55575e'], ['github', 'GitHub', '#6e40c9'], ['youtube', 'YouTube', '#b00020']];
const OPEN = 'whatsapp';

const T = {
  en: {
    path: '', other: ['es/', 'es', 'Español'], skip: 'Skip to content', home: 'DeskWarp, home',
    title: 'DeskWarp: turn any website into a desktop app',
    desc: 'Free, open source app for Linux and Windows. Each website gets its own window, taskbar icon and separate browsing profile.',
    h1: 'Give that tab its own <em>window.</em>',
    lead: 'DeskWarp turns any website into a desktop app for Linux and Windows, with its own icon and its own sign&#8209;in.',
    download: 'Download', code: 'View the code',
    demo: 'Interactive demo', tabs: 'Browser tabs', close: 'Close', empty: 'Press a tab to give it a window.',
    note: 'A simplified demo: press any tab. The interface of DeskWarp is in Spanish.',
    opened: '% now has its own window.', closed: '% went back to the tabs.',
    h2a: 'What each site gets when it leaves the browser',
    rows: [
      ['Its own window and icon', 'It shows up on the taskbar as a separate app, so you stop hunting for it among tabs.'],
      ['Its own profile', 'Cookies, storage and cache stay apart. Two accounts of the same service can stay signed in. On Linux, sign-in pop-ups are the exception and may share cookies.'],
      ['A shortcut in your menu', 'Open the site directly, without loading the DeskWarp dashboard first.'],
      ['Your CSS and JavaScript', 'Change how a site looks or behaves, and set a custom User-Agent. Only add scripts to sites you trust.'],
    ],
    h2b: 'One dashboard for all of them', shotsP: 'Type an address and DeskWarp fills in the name and icon when it can.',
    alt1: 'DeskWarp dashboard with six web apps in a grid', cap1: 'The dashboard: create, search, edit and delete.',
    alt2: 'DeskWarp dialog for creating a new web app', cap2: 'A new web app takes a name and an address.',
    h2c: 'WhatsApp Web, measured both ways', perfP: 'The same site as a DeskWarp app and as an installed Chrome app, on one Linux machine.',
    head: ['Measure', 'DeskWarp', 'Chrome app'],
    perf: [['RAM (PSS)', '1.0 GB', '1.4 GB', 0], ['Idle CPU, % of one core', '17–34 %', '9–17 %', 1], ['CPU time, first minute', '50 s', '83 s', 0], ['App on disk', '11 MB', '470 MB', 0], ['WhatsApp data on disk', '235 MB', '677 MB', 0]],
    fine: `Measured on 29 December 2026 with DeskWarp 1.0.0-beta. DeskWarp also uses the WebKitGTK already on your system. The RAM figure assumes Chrome is closed: if you already browse with it, adding WhatsApp there will likely cost less memory. <a href="${REPO}#performance">How it was measured</a>`,
    h2d: 'Install it', getP: 'Free and MIT licensed. No account.',
    linux: 'For 64-bit Debian and Ubuntu based systems.', linuxBtn: 'Download the .deb',
    win: 'For 64-bit Windows with WebView2. The installer is not code-signed, so SmartScreen may warn you. Not yet checked by hand on real Windows hardware.', winBtn: 'Download the installer',
    back: 'More projects at ./lab', lab: '/', author: 'By Guillermo Hernández',
  },
  es: {
    path: 'es/', other: ['../', 'en', 'English'], skip: 'Saltar al contenido', home: 'DeskWarp, inicio',
    title: 'DeskWarp: convierte cualquier web en una app de escritorio',
    desc: 'App libre para Linux y Windows. Cada sitio web tiene su propia ventana, su icono en la barra de tareas y un perfil de navegación aparte.',
    h1: 'Dale a esa pestaña su propia <em>ventana.</em>',
    lead: 'DeskWarp convierte cualquier web en una app de escritorio para Linux y Windows, con su icono y su sesión.',
    download: 'Descargar', code: 'Ver el código',
    demo: 'Demostración interactiva', tabs: 'Pestañas del navegador', close: 'Cerrar', empty: 'Pulsa una pestaña para darle una ventana.',
    note: 'Demostración simplificada: pulsa cualquier pestaña.',
    opened: '% ya tiene su propia ventana.', closed: '% volvió a las pestañas.',
    h2a: 'Lo que gana cada sitio al salir del navegador',
    rows: [
      ['Su propia ventana y su icono', 'Aparece en la barra de tareas como una app más y dejas de buscarlo entre pestañas.'],
      ['Su propio perfil', 'Cookies, almacenamiento y caché van aparte. Dos cuentas del mismo servicio pueden seguir abiertas. En Linux, las ventanas emergentes de inicio de sesión son la excepción y pueden compartir cookies.'],
      ['Un acceso en tu menú', 'Abre el sitio directamente, sin cargar antes el panel de DeskWarp.'],
      ['Tu CSS y tu JavaScript', 'Cambia el aspecto o el comportamiento de un sitio y define tu User-Agent. Añade scripts solo a sitios de confianza.'],
    ],
    h2b: 'Un panel para todas', shotsP: 'Escribe la dirección y DeskWarp completa el nombre y el icono cuando puede.',
    alt1: 'Panel de DeskWarp con seis WebApps en cuadrícula', cap1: 'El panel: crear, buscar, editar y borrar.',
    alt2: 'Diálogo de DeskWarp para crear una WebApp', cap2: 'Una WebApp nueva pide un nombre y una dirección.',
    h2c: 'WhatsApp Web, medido de las dos formas', perfP: 'El mismo sitio como app de DeskWarp y como app de Chrome, en un equipo con Linux.',
    head: ['Medida', 'DeskWarp', 'App de Chrome'],
    perf: [['RAM (PSS)', '1,0 GB', '1,4 GB', 0], ['CPU en reposo, % de un núcleo', '17–34 %', '9–17 %', 1], ['Tiempo de CPU, primer minuto', '50 s', '83 s', 0], ['Aplicación en disco', '11 MB', '470 MB', 0], ['Datos de WhatsApp en disco', '235 MB', '677 MB', 0]],
    fine: `Medido el 29 de diciembre de 2026 con DeskWarp 1.0.0-beta. DeskWarp usa además el WebKitGTK del sistema. La cifra de RAM supone Chrome cerrado: si ya navegas con él, añadir ahí WhatsApp probablemente gaste menos memoria. <a href="${REPO}#performance">Cómo se midió</a> (en inglés)`,
    h2d: 'Instálalo', getP: 'Gratis y con licencia MIT. Sin cuenta.',
    linux: 'Para sistemas de 64 bits basados en Debian y Ubuntu.', linuxBtn: 'Descargar el .deb',
    win: 'Para Windows de 64 bits con WebView2. El instalador no está firmado, así que SmartScreen puede avisarte. Falta probarlo a mano en un equipo Windows real.', winBtn: 'Descargar el instalador',
    back: 'Más proyectos en ./lab', lab: '/es/', author: 'De Guillermo Hernández',
  },
};

const btn = (href, text, cls = '') => `<a class="btn ${cls}" href="${href}">${text} <span aria-hidden="true"><svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M2 10 10 2M3.5 2H10v6.5"/></svg></span></a>`;

function page(lang, t) {
  const a = t.path ? '../' : '';
  const ld = { '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'DeskWarp', description: t.desc, url: URL + t.path, inLanguage: lang,
    operatingSystem: 'Linux, Windows', applicationCategory: 'UtilitiesApplication', offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    codeRepository: REPO, downloadUrl: DL, author: { '@type': 'Person', name: 'Guillermo Hernández', url: 'https://ggermo.dev/' } };
  return `<!doctype html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${t.title}</title>
<meta name="description" content="${t.desc}">
<link rel="canonical" href="${URL}${t.path}">
<link rel="alternate" hreflang="en" href="${URL}">
<link rel="alternate" hreflang="es" href="${URL}es/">
<link rel="alternate" hreflang="x-default" href="${URL}">
<meta name="theme-color" content="#0E0F12">
<meta property="og:type" content="website">
<meta property="og:url" content="${URL}${t.path}">
<meta property="og:title" content="${t.title}">
<meta property="og:description" content="${t.desc}">
<meta property="og:image" content="${URL}assets/og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" type="image/png" href="${a}assets/favicon.png">
<link rel="preload" href="${a}assets/inter.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${a}style.css">
<script src="${a}app.js" defer></script>
<script type="application/ld+json">${JSON.stringify(ld)}</script>
</head>
<body>
<a class="skip" href="#main">${t.skip}</a>
<header class="wrap">
  <a class="brand" href="./" aria-label="${t.home}"><img src="${a}assets/logo.webp" alt="" width="32" height="30">DeskWarp</a>
  <a href="${t.other[0]}" hreflang="${t.other[1]}" lang="${t.other[1]}">${t.other[2]}</a>
  <a href="${REPO}">GitHub</a>
</header>
<main id="main" tabindex="-1">
<div class="wrap hero">
  <h1>${t.h1}</h1>
  <div class="lead">
    <p>${t.lead}</p>
    <div class="actions">${btn('#install', t.download, 'primary')}${btn(REPO, t.code)}</div>
  </div>
  <div class="demo" role="group" aria-label="${t.demo}">
    <div class="tabs" role="group" aria-label="${t.tabs}">
${APPS.map(([id, n, c]) => `      <button type="button" class="tab" data-app="${id}" data-name="${n}" style="--c:${c}" aria-pressed="${id === OPEN}" disabled><i aria-hidden="true">${n[0]}</i>${n}</button>`).join('\n')}
    </div>
    <div class="desk">
      <p class="empty" hidden>${t.empty}</p>
${APPS.map(([id, n, c], i) => `      <div class="win${id === OPEN ? ' open' : ''}" data-app="${id}" style="--c:${c};--i:${i};--row:${i % 2 ? 1 : 0}"><div class="bar"><i aria-hidden="true">${n[0]}</i>${n}<button type="button" aria-label="${t.close} ${n}">×</button></div><div class="body" aria-hidden="true"><s></s><s style="--w:${80 - i * 4}%"></s><s style="--w:${55 + i * 5}%"></s><s style="--w:70%"></s><s style="--w:40%"></s></div></div>`).join('\n')}
    </div>
    <div class="dock" aria-hidden="true"><img src="${a}assets/logo.webp" alt="" width="32" height="30">${APPS.map(([id, n, c]) => `<i class="${id === OPEN ? 'open' : ''}" data-app="${id}" style="--c:${c}">${n[0]}</i>`).join('')}</div>
    <p role="status" class="skip" data-open="${t.opened}" data-closed="${t.closed}"></p>
  </div>
  <p class="note">${t.note}</p>
</div>
<section><div class="wrap">
  <h2>${t.h2a}</h2>
  <ul class="rows">
${t.rows.map(([h, p]) => `    <li><h3>${h}</h3><p>${p}</p></li>`).join('\n')}
  </ul>
</div></section>
<section><div class="wrap">
  <h2>${t.h2b}</h2><p>${t.shotsP}</p>
  <div class="shots">
    <figure><img src="${a}assets/dashboard.webp" alt="${t.alt1}" width="1160" height="760" loading="lazy"><figcaption>${t.cap1}</figcaption></figure>
    <figure><img src="${a}assets/new-webapp.webp" alt="${t.alt2}" width="1160" height="760" loading="lazy"><figcaption>${t.cap2}</figcaption></figure>
  </div>
</div></section>
<section><div class="wrap">
  <h2>${t.h2c}</h2><p>${t.perfP}</p>
  <table>
    <thead><tr>${t.head.map((h) => `<th scope="col">${h}</th>`).join('')}</tr></thead>
    <tbody>
${t.perf.map(([m, d, c, w]) => `      <tr><th scope="row">${m}</th><td${w === 0 ? ' class="win-v"' : ''}>${d}</td><td${w === 1 ? ' class="win-v"' : ''}>${c}</td></tr>`).join('\n')}
    </tbody>
  </table>
  <p class="fine">${t.fine}</p>
</div></section>
<section id="install"><div class="wrap">
  <h2>${t.h2d}</h2><p>${t.getP}</p>
  <div class="get">
    <div><h3>Linux</h3><p>${t.linux}</p><code>sudo apt install ./DeskWarp_*_amd64.deb</code>${btn(DL, t.linuxBtn, 'primary')}</div>
    <div><h3>Windows</h3><p>${t.win}</p>${btn(DL, t.winBtn)}</div>
  </div>
</div></section>
</main>
<footer class="wrap">
  <a href="${t.lab}">${t.back}</a>
  <a href="https://ggermo.dev/">${t.author}</a>
  <a href="${REPO}">GitHub</a>
</footer>
</body>
</html>
`;
}

mkdirSync(new globalThis.URL('es/', import.meta.url), { recursive: true });
for (const [lang, t] of Object.entries(T)) writeFileSync(new globalThis.URL(`${t.path}index.html`, import.meta.url), page(lang, t));

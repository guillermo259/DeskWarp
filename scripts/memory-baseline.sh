#!/usr/bin/env bash
# Mide memoria (PSS) y tiempo hasta el primer WebProcess de DeskWarp en tres
# escenarios: dashboard solo, una WebApp y tres WebApps. Pensado para Linux.
#
# Uso:
#   scripts/memory-baseline.sh [--binary RUTA] [--apps N] [--wait SEGUNDOS]
#
# Por defecto usa src-tauri/target/release/deskwarp y lee los ids de
# ~/.config/deskwarp/apps.json (o $XDG_CONFIG_HOME). Necesita una sesión
# gráfica: la app abre ventanas de verdad.
set -euo pipefail

BINARY="src-tauri/target/release/deskwarp"
APPS=3
WAIT=8

usage() {
  sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --binary) BINARY="${2:?falta la ruta}"; shift 2 ;;
    --apps) APPS="${2:?falta el número}"; shift 2 ;;
    --wait) WAIT="${2:?faltan los segundos}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Opción desconocida: $1" >&2; exit 2 ;;
  esac
done

if [ ! -x "$BINARY" ]; then
  echo "No encuentro el binario $BINARY. Compílalo con 'npm run tauri:build' o pasa --binary." >&2
  exit 1
fi

if pgrep -x deskwarp >/dev/null 2>&1; then
  echo "Hay un DeskWarp en marcha; ciérralo para medir una instancia limpia." >&2
  exit 1
fi

APPS_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/deskwarp/apps.json"
if [ ! -f "$APPS_FILE" ]; then
  echo "No encuentro $APPS_FILE; crea al menos una WebApp antes de medir." >&2
  exit 1
fi

IDS=()
while IFS= read -r id; do
  [ -n "$id" ] && IDS+=("$id")
done < <(grep -o '"id": *"[^"]*"' "$APPS_FILE" | sed -E 's/.*"id": *"([^"]*)"/\1/' | head -n "$APPS")

if [ "${#IDS[@]}" -eq 0 ]; then
  echo "No hay WebApps en $APPS_FILE." >&2
  exit 1
fi

LOG="$(mktemp -t deskwarp-medicion.XXXXXX.log)"
PID=""

cleanup() {
  if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT

pss_kb() {
  awk '/^Pss:/ { sum += $2 } END { print sum + 0 }' "/proc/$1/smaps_rollup" 2>/dev/null || echo 0
}

process_name() {
  basename "$(readlink "/proc/$1/exe" 2>/dev/null || echo "?")"
}

tree() {
  local pid="$1" child
  echo "$pid"
  for child in $(cat "/proc/$pid/task/$pid/children" 2>/dev/null || true); do
    tree "$child"
  done
}

mb() {
  awk -v kb="$1" 'BEGIN { printf "%.1f MB", kb / 1024 }'
}

wait_for_web_process() {
  local pid="$1" deadline=$((SECONDS + 30)) process
  while [ "$SECONDS" -lt "$deadline" ]; do
    for process in $(tree "$pid"); do
      case "$(process_name "$process")" in
        *WebProcess*) return 0 ;;
      esac
    done
    sleep 0.2
  done
  return 1
}

start_app() {
  "$BINARY" "$@" >"$LOG" 2>&1 &
  echo $!
}

report() {
  local pid="$1" label="$2" process pss total=0
  printf '\n### %s\n\n| PID | Proceso | PSS |\n|---|---|---|\n' "$label"
  for process in $(tree "$pid"); do
    pss="$(pss_kb "$process")"
    total=$((total + pss))
    printf '| %s | %s | %s |\n' "$process" "$(process_name "$process")" "$(mb "$pss")"
  done
  printf '\nTotal del árbol: **%s**\n' "$(mb "$total")"
}

scenario() {
  local label="$1" started elapsed
  shift

  PID="$(start_app "$@")"
  started="$(date +%s%3N)"
  if wait_for_web_process "$PID"; then
    elapsed="$(( $(date +%s%3N) - started )) ms"
  else
    elapsed="no apareció WebProcess en 30 s"
  fi
  sleep "$WAIT"

  printf '\n## %s\n\nArranque hasta WebProcess: **%s**\n' "$label" "$elapsed"
  report "$PID" "Procesos"
  cleanup
  PID=""
}

# Escenario 1: dashboard solo.
scenario "Dashboard solo" 

# Escenario 2: una WebApp, sin dashboard.
scenario "Una WebApp (${IDS[0]})" --app-id="${IDS[0]}"

# Escenario 3: tres WebApps en la misma instancia.
if [ "${#IDS[@]}" -ge 3 ]; then
  PID="$(start_app --app-id="${IDS[0]}")"
  wait_for_web_process "$PID" || true
  for index in 1 2; do
    "$BINARY" --app-id="${IDS[$index]}" >/dev/null 2>&1 || true
    sleep 2
  done
  sleep "$WAIT"
  printf '\n## Tres WebApps (%s)\n\nArranque: no medido (las ventanas se piden al proceso ya abierto).\n' \
    "${IDS[0]}, ${IDS[1]}, ${IDS[2]}"
  report "$PID" "Procesos"
  cleanup
  PID=""
else
  echo "Solo hay ${#IDS[@]} WebApp(s); se omite el escenario de tres." >&2
fi

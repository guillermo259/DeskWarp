#!/usr/bin/env bash
# Mide el arranque de DeskWarp en frío (proceso nuevo) y en caliente (instancia
# única ya en marcha). Pensado para Linux con sesión gráfica.
#
# Uso:
#   scripts/startup-baseline.sh [--binary RUTA] [--runs N] [--app ID] [--help]
#
# Por cada ejecución en frío mide:
#   - arranque -> primer WebProcess (motor web listo)
#   - arranque -> primera ventana visible (necesita xdotool; si no está, se omite)
# En caliente mide lo que tarda una segunda instancia en delegar y salir.
#
# Un arranque realmente frío de la caché del sistema necesita root
# (`echo 3 > /proc/sys/vm/drop_caches`); este script no la toca.
set -euo pipefail

BINARY="src-tauri/target/release/deskwarp"
RUNS=5
APP=""
HAVE_XDOTOOL=""

usage() {
  sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --binary) BINARY="${2:?falta la ruta}"; shift 2 ;;
    --runs) RUNS="${2:?falta el número}"; shift 2 ;;
    --app) APP="${2:?falta el id}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Opción desconocida: $1" >&2; exit 2 ;;
  esac
done

if [ ! -x "$BINARY" ]; then
  echo "No encuentro el binario $BINARY. Compílalo con 'npm run tauri:build' o pasa --binary." >&2
  exit 1
fi

if pgrep -x deskwarp >/dev/null 2>&1; then
  echo "Hay un DeskWarp en marcha; ciérralo para medir un arranque limpio." >&2
  exit 1
fi

if command -v xdotool >/dev/null 2>&1; then
  HAVE_XDOTOOL=1
else
  echo "Aviso: sin xdotool no se puede medir la primera ventana visible." >&2
fi

APPS_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/deskwarp/apps.json"
if [ -z "$APP" ] && [ -f "$APPS_FILE" ]; then
  APP="$(grep -o '"id": *"[^"]*"' "$APPS_FILE" | sed -E 's/.*"id": *"([^"]*)"/\1/' | head -n 1 || true)"
fi

RESULTS="$(mktemp -t deskwarp-arranque.XXXXXX)"
INSTANCE=""
LOG="$(mktemp -t deskwarp-arranque.XXXXXX.log)"

cleanup() {
  stop_instance
  rm -f "$RESULTS" "$LOG"
}
trap cleanup EXIT

now_ms() {
  date +%s%3N
}

tree() {
  local pid="$1" child
  echo "$pid"
  for child in $(cat "/proc/$pid/task/$pid/children" 2>/dev/null || true); do
    tree "$child"
  done
}

process_name() {
  basename "$(readlink "/proc/$1/exe" 2>/dev/null || echo '?')"
}

has_web_process() {
  local pid="$1" process
  for process in $(tree "$pid"); do
    case "$(process_name "$process")" in
      *WebProcess*) return 0 ;;
    esac
  done
  return 1
}

window_visible() {
  [ -n "$HAVE_XDOTOOL" ] || return 1
  xdotool search --onlyvisible --pid "$1" >/dev/null 2>&1
}

stop_instance() {
  [ -n "$INSTANCE" ] || return 0
  if kill -0 "$INSTANCE" 2>/dev/null; then
    kill "$INSTANCE" 2>/dev/null || true
    for _ in $(seq 1 50); do
      kill -0 "$INSTANCE" 2>/dev/null || break
      sleep 0.1
    done
    kill -9 "$INSTANCE" 2>/dev/null || true
  fi
  wait "$INSTANCE" 2>/dev/null || true
  INSTANCE=""
}

results_add() {
  printf '%s|%s|%s\n' "$1" "$2" "$3" >>"$RESULTS"
}

# Mediana de la columna pedida para un escenario (0 = sin dato).
summarize() {
  local scenario="$1" column="$2" values count median
  values="$(awk -F'|' -v s="$scenario" -v c="$column" \
    '$1 == s && $c + 0 > 0 { print $c + 0 }' "$RESULTS" | sort -n)"
  count="$(printf '%s\n' "$values" | grep -c . || true)"
  if [ "$count" -eq 0 ]; then
    printf 'n/d'
    return
  fi
  median="$(printf '%s\n' "$values" |
    awk -v n="$count" 'NR == int((n + 1) / 2) { value = $1 } END { print value }')"
  printf '%s ms (min %s, max %s, n=%s)' "$median" "$(printf '%s\n' "$values" | head -n 1)" \
    "$(printf '%s\n' "$values" | tail -n 1)" "$count"
}

# Lanza la app, espera motor y ventana, y anota los tiempos.
measure_cold() {
  local label="$1"
  shift
  local start pid deadline current web="" win=""

  start="$(now_ms)"
  "$BINARY" "$@" >"$LOG" 2>&1 &
  pid=$!
  INSTANCE="$pid"
  deadline=$((start + 30000))

  while [ -z "$web" ] || { [ -n "$HAVE_XDOTOOL" ] && [ -z "$win" ]; }; do
    current="$(now_ms)"
    [ "$current" -ge "$deadline" ] && break
    if [ -z "$web" ] && has_web_process "$pid"; then
      web=$((current - start))
    fi
    if [ -n "$HAVE_XDOTOOL" ] && [ -z "$win" ] && window_visible "$pid"; then
      win=$((current - start))
    fi
    sleep 0.02
  done

  results_add "$label" "${web:-0}" "${win:-0}"
  stop_instance
}

print_cold_table() {
  local label="$1" run=0 web win
  printf '\n### %s\n\n| Ejecución | Motor web | Ventana visible |\n|---|---|---|\n' "$label"
  while IFS='|' read -r scenario web win; do
    [ "$scenario" = "$label" ] || continue
    run=$((run + 1))
    printf '| %s | %s | %s |\n' "$run" "$([ "$web" -gt 0 ] && echo "$web ms" || echo "n/d")" \
      "$([ "$win" -gt 0 ] && echo "$win ms" || echo "n/d")"
  done <"$RESULTS"
  printf '\nMediana del motor web: **%s**\n' "$(summarize "$label" 2)"
  if [ -n "$HAVE_XDOTOOL" ]; then
    printf 'Mediana de la ventana visible: **%s**\n' "$(summarize "$label" 3)"
  fi
}

printf '# Arranque de DeskWarp\n\nBinario: `%s`\nEjecuciones por escenario: %s\n' "$BINARY" "$RUNS"
printf 'Nota: entre ejecuciones la caché del sistema se mantiene caliente; vaciarla requiere root.\n'

for _ in $(seq 1 "$RUNS"); do
  measure_cold "frio-dashboard"
done
print_cold_table "frio-dashboard"

if [ -n "$APP" ]; then
  for _ in $(seq 1 "$RUNS"); do
    measure_cold "frio-webapp" --app-id="$APP"
  done
  print_cold_table "frio-webapp"

  echo
  echo "## Caliente (instancia única)"
  echo
  "$BINARY" "--app-id=$APP" >"$LOG" 2>&1 &
  INSTANCE=$!
  for _ in $(seq 1 100); do
    if has_web_process "$INSTANCE"; then
      break
    fi
    sleep 0.1
  done
  for _ in $(seq 1 "$RUNS"); do
    start="$(now_ms)"
    "$BINARY" "--app-id=$APP" >/dev/null 2>&1 || true
    results_add "caliente-webapp" "$(($(now_ms) - start))" 0
  done
  printf 'Delegar en la instancia abierta y salir: **%s**\n' "$(summarize "caliente-webapp" 2)"
  stop_instance
else
  echo
  echo "Sin WebApps en $APPS_FILE: se omite el escenario de WebApp y el caliente." >&2
fi

#!/usr/bin/env bash
# ============================================================
# security-check.sh — Pre-commit Security Scanner
# ============================================================
# USO:
#   chmod +x security-check.sh
#   ./security-check.sh            # Escaneo interactivo completo
#   ./security-check.sh --help     # Muestra esta ayuda
#   ./security-check.sh --ci       # Modo CI/CD no-interactivo
#   ./security-check.sh --report-only  # Solo reporte, sin bloquear
#   ./security-check.sh --fix-hints    # Incluye sugerencias de fix
#
# CONFIGURACIÓN:
#   Edita los arrays SECRET_PATTERNS, SENSITIVE_FILES,
#   INSECURE_CONFIG_PATTERNS, EXCLUDE_DIRS y EXCLUDE_FILES al
#   inicio del script para adaptar los checks a tu proyecto.
#
# INTEGRACIÓN COMO PRE-COMMIT HOOK:
#   cp security-check.sh .git/hooks/pre-commit
#   chmod +x .git/hooks/pre-commit
#
# CÓDIGOS DE SALIDA:
#   0  Sin issues críticos, o continuar elegido, o --report-only
#   1  Issues críticos y commit abortado (menú, o --ci)
#   2  Opción de CLI desconocida
# ============================================================

SCRIPT_NAME="$(basename "$0")"
FINDINGS_FILE=""
FILE_LIST=""
PROJECT_ROOT=""
IN_GIT=0
FLAG_CI=0
FLAG_REPORT_ONLY=0
FLAG_FIX_HINTS=0
AVAILABLE_TOOLS=()
GREP_EXCL=()

CRIT="CRÍTICO"
WARN="ADVERTENCIA"

# ------------------------------------------------------------
# Configuración editable (no hardcodear patrones en la lógica)
# ------------------------------------------------------------

# Patrones de secretos (ERE, compatible con grep -E en macOS y Linux)
SECRET_PATTERNS=(
  "sk_live_" "sk_test_" "pk_live_" "pk_test_"
  "AKIA[0-9A-Z]{16}" "ASIA[0-9A-Z]{16}"
  "-----BEGIN (RSA|EC|DSA|OPENSSH) PRIVATE KEY"
  "ghp_[a-zA-Z0-9]{36}" "ghs_[a-zA-Z0-9]{36}"
  "xox[baprs]-[0-9A-Za-z]"
  "AIza[0-9A-Za-z_-]{35}"
  "password[[:space:]]*=[[:space:]]*['\"][^'\"]{4,}"
  "api[_-]?key[[:space:]]*=[[:space:]]*['\"][^'\"]{8,}"
  "['\"]secret['\"][[:space:]]*:[[:space:]]*['\"][^'\"]{8,}"
  "token[[:space:]]*=[[:space:]]*['\"][^'\"]{8,}"
  "[0-9a-f]{32,64}"
)

# Archivos sensibles (nombre base con glob, o ruta relativa terminada en ese sufijo)
SENSITIVE_FILES=(
  ".env" ".env.local" ".env.production" ".env.staging"
  "*.pem" "*.key" "*.p12" "*.pfx" "*.jks"
  "id_rsa" "id_ecdsa" "id_ed25519" "id_dsa"
  "*.sql" "*.dump" "*.bak"
  "config/secrets.yml" "config/database.yml"
  "terraform.tfvars" "*.tfstate"
  ".npmrc" ".pypirc" "*.kubeconfig"
)

# Configuraciones inseguras
INSECURE_CONFIG_PATTERNS=(
  "DEBUG[[:space:]]*=[[:space:]]*True"
  "CORS.*\\*"
  "AllowAllOrigins"
  "0\\.0\\.0\\.0:[0-9]+"
  "ssl_verify[[:space:]]*=[[:space:]]*[Ff]alse"
  "verify=False"
  "NODE_ENV.*development"
  "APP_ENV.*dev"
)

# Directorios excluidos siempre del escaneo
EXCLUDE_DIRS=(.git node_modules vendor .venv __pycache__ dist build target)

# Archivos excluidos de los escaneos de contenido.
# Los lockfiles contienen checksums hexadecimales que disparan falsos positivos.
EXCLUDE_FILES=(package-lock.json Cargo.lock yarn.lock pnpm-lock.yaml Gemfile.lock composer.lock "$SCRIPT_NAME")

# ------------------------------------------------------------
# Utilidades: colores, logging y herramientas
# ------------------------------------------------------------

init_colors() {
  RED=""; YELLOW=""; GREEN=""; BLUE=""; BOLD=""; RESET=""
  if [ ! -t 1 ] || [ -n "${NO_COLOR:-}" ]; then
    return 0
  fi
  if command -v tput >/dev/null 2>&1 && [ "$(tput colors 2>/dev/null)" -ge 8 ] 2>/dev/null; then
    RED="$(tput setaf 1)"; YELLOW="$(tput setaf 3)"; GREEN="$(tput setaf 2)"
    BLUE="$(tput setaf 4)"; BOLD="$(tput bold)"; RESET="$(tput sgr0)"
  else
    RED=$'\033[0;31m'; YELLOW=$'\033[1;33m'; GREEN=$'\033[0;32m'
    BLUE=$'\033[0;34m'; BOLD=$'\033[1m'; RESET=$'\033[0m'
  fi
}

ok_line()   { printf '%s[OK]%s %s\n' "$GREEN" "$RESET" "$1"; }
info_line() { printf '%s[+]%s %s\n' "$BLUE" "$RESET" "$1"; }

banner() {
  printf '\n%s══════════════════════════════════════%s\n' "$BLUE" "$RESET"
  printf ' %s%s%s\n' "$BOLD" "$1" "$RESET"
  printf '%s══════════════════════════════════════%s\n' "$BLUE" "$RESET"
}

has_tool() { command -v "$1" >/dev/null 2>&1; }

fix_hint() {
  case "$1" in
    SECRETOS)     echo "Mueve el valor a una variable de entorno o gestor de secretos, y revoca la credencial expuesta." ;;
    ARCHIVOS)     echo "Añade la ruta a .gitignore. Si ya fue trackeada, usa 'git rm --cached <archivo>'." ;;
    DEPENDENCIAS) echo "Actualiza la dependencia afectada (p. ej. 'npm audit fix') y revisa los cambios." ;;
    CONFIG)       echo "Ajusta el valor para producción o léelo desde una variable de entorno." ;;
    GITIGNORE)    echo "Añade la entrada faltante al .gitignore." ;;
    *)            echo "Revisa el hallazgo manualmente." ;;
  esac
}

# add_finding CATEGORIA SEVERIDAD UBICACION DETALLE
# Imprime el hallazgo y lo guarda en FINDINGS_FILE para el reporte final.
add_finding() {
  local cat="$1" sev="$2" loc="$3" det="$4" color="$YELLOW"
  if [ "$sev" = "$CRIT" ]; then color="$RED"; fi
  det="$(printf '%s' "$det" | tr -d '\r' | cut -c1-160)"
  printf '%s|%s|%s|%s\n' "$cat" "$sev" "$loc" "$det" >> "$FINDINGS_FILE"
  printf '  %s[%s]%s %s → %s\n' "$color" "$cat" "$RESET" "$loc" "$det"
  if [ "$FLAG_FIX_HINTS" -eq 1 ]; then
    printf '      %s↳ %s%s\n' "$BLUE" "$(fix_hint "$cat")" "$RESET"
  fi
}

count_cat()      { grep -c "^$1|" "$FINDINGS_FILE" 2>/dev/null; }
count_critical() { grep -c "|$CRIT|" "$FINDINGS_FILE" 2>/dev/null; }
count_warning()  { grep -c "|$WARN|" "$FINDINGS_FILE" 2>/dev/null; }

# ok_if_unchanged CATEGORIA CONTEO_PREVIO MENSAJE
ok_if_unchanged() {
  if [ "$(count_cat "$1")" = "$2" ]; then ok_line "$3"; fi
}

build_grep_excludes() {
  local d f
  GREP_EXCL=()
  for d in "${EXCLUDE_DIRS[@]}"; do GREP_EXCL+=("--exclude-dir=$d"); done
  for f in "${EXCLUDE_FILES[@]}"; do GREP_EXCL+=("--exclude=$f"); done
}

# Lista todos los archivos del proyecto, podando los directorios excluidos.
find_project_files() {
  local prune=() d
  for d in "${EXCLUDE_DIRS[@]}"; do prune+=(-name "$d" -o); done
  find "$PROJECT_ROOT" \( "${prune[@]}" -false \) -prune -o -type f -print 2>/dev/null
}

# file_matches RUTA_RELATIVA NOMBRE_BASE PATRON
file_matches() {
  case "$3" in
    */*) case "$1" in *"$3") return 0 ;; esac ;;
    *)   case "$2" in $3) return 0 ;; esac ;;
  esac
  return 1
}

# is_ignored RUTA_RELATIVA: 0 si git ignora el archivo
is_ignored() {
  if [ "$IN_GIT" -eq 1 ]; then
    git -C "$PROJECT_ROOT" check-ignore -q -- "$1" 2>/dev/null
  else
    return 1
  fi
}

# scan_pattern CATEGORIA SEVERIDAD PATRON REDACTAR(0|1)
# Busca un patrón ERE con grep en el proyecto y registra cada coincidencia.
scan_pattern() {
  local cat="$1" sev="$2" pat="$3" redact="$4" hit rest rel ln snip
  grep -rIEn "${GREP_EXCL[@]}" -e "$pat" -- "$PROJECT_ROOT" 2>/dev/null | while IFS= read -r hit; do
    rest="${hit#"$PROJECT_ROOT"/}"
    rel="${rest%%:*}"; rest="${rest#*:}"
    ln="${rest%%:*}"; snip="${rest#*:}"
    snip="$(printf '%s' "$snip" | sed -E 's/^[[:space:]]+//')"
    if [ "$redact" = "1" ]; then
      snip="$(printf '%s' "$snip" | sed -E 's|[A-Za-z0-9_+/=-]{12,}|[REDACTADO]|g')"
    fi
    add_finding "$cat" "$sev" "$rel:$ln" "$snip"
  done
}

# ------------------------------------------------------------
# Checks
# ------------------------------------------------------------

check_optional_tools() {
  local t
  for t in gitleaks trufflehog semgrep; do
    if has_tool "$t"; then
      AVAILABLE_TOOLS+=("$t")
      info_line "Herramienta opcional disponible: $t"
    fi
  done
}

check_secrets() {
  banner "CHECK 1/5: Secretos y credenciales"
  local before pat rep rc f
  before="$(count_cat SECRETOS)"

  # Primario: gitleaks, si está instalado
  if has_tool gitleaks; then
    rep="$(mktemp "${TMPDIR:-/tmp}/gitleaks.XXXXXX")"
    gitleaks detect --no-git --source "$PROJECT_ROOT" --report-format json \
      --report-path "$rep" --redact --no-banner >/dev/null 2>&1
    rc=$?
    if [ "$rc" -eq 1 ]; then
      while IFS= read -r f; do
        [ -n "$f" ] && add_finding "SECRETOS" "$CRIT" "${f#"$PROJECT_ROOT"/}" "gitleaks: secreto detectado (valor redactado)"
      done < <(sed -n 's/.*"File": *"\([^"]*\)".*/\1/p' "$rep")
    elif [ "$rc" -ne 0 ]; then
      add_finding "SECRETOS" "$WARN" "gitleaks" "falló con código $rc; se usa solo el escaneo grep"
    fi
    rm -f "$rep"
  fi

  # Complemento/fallback: grep con SECRET_PATTERNS
  for pat in "${SECRET_PATTERNS[@]}"; do
    scan_pattern "SECRETOS" "$CRIT" "$pat" 1
  done

  ok_if_unchanged SECRETOS "$before" "Sin secretos detectados"
}

check_sensitive_files() {
  banner "CHECK 2/5: Archivos sensibles"
  local before f rel base pat
  before="$(count_cat ARCHIVOS)"
  while IFS= read -r f; do
    rel="${f#"$PROJECT_ROOT"/}"
    base="${rel##*/}"
    for pat in "${SENSITIVE_FILES[@]}"; do
      if file_matches "$rel" "$base" "$pat" && ! is_ignored "$rel"; then
        add_finding "ARCHIVOS" "$CRIT" "$rel" "archivo sensible sin ignorar (patrón: $pat)"
        break
      fi
    done
  done < "$FILE_LIST"
  ok_if_unchanged ARCHIVOS "$before" "Ningún archivo sensible sin ignorar"
}

# audit_lockfile RUTA_LOCKFILE: ejecuta la herramienta de auditoría correspondiente.
audit_lockfile() {
  local lock="$1" dir rel out meta crit total rc count
  dir="$(dirname "$lock")"
  rel="${lock#"$PROJECT_ROOT"/}"
  case "${lock##*/}" in
    package-lock.json)
      if ! has_tool npm; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "npm no disponible; dependencias sin auditar"
        return
      fi
      # npm imprime JSON indentado; se compacta para poder usar grep sobre una sola línea.
      out="$(cd "$dir" && npm audit --json 2>/dev/null | tr -d ' \n\r\t')"
      meta="$(printf '%s' "$out" | grep -o '"metadata":{"vulnerabilities":{[^}]*}' | grep -o '"vulnerabilities":{[^}]*}')"
      total="$(printf '%s' "$meta" | grep -o '"total":[0-9]*' | grep -o '[0-9]*$')"
      crit="$(printf '%s' "$meta" | grep -o '"critical":[0-9]*' | grep -o '[0-9]*$')"
      if [ -z "$total" ]; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "npm audit no devolvió resumen (¿sin red?)"
      elif [ "$total" -gt 0 ]; then
        if [ "${crit:-0}" -gt 0 ]; then
          add_finding "DEPENDENCIAS" "$CRIT" "$rel" "npm audit: $total vulnerabilidades ($crit críticas)"
        else
          add_finding "DEPENDENCIAS" "$WARN" "$rel" "npm audit: $total vulnerabilidades (ninguna crítica)"
        fi
      fi
      ;;
    Cargo.lock)
      if ! has_tool cargo-audit; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "cargo-audit no disponible; dependencias Rust sin auditar"
        return
      fi
      out="$(cd "$dir" && cargo audit 2>/dev/null)"; rc=$?
      count="$(printf '%s' "$out" | grep -c '^Crate:')"
      if [ "$rc" -ne 0 ] && [ "$count" -gt 0 ]; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "cargo audit: $count crates con vulnerabilidades"
      fi
      ;;
    requirements.txt)
      if ! has_tool pip-audit; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "pip-audit no disponible; dependencias Python sin auditar"
        return
      fi
      (cd "$dir" && pip-audit -r requirements.txt >/dev/null 2>&1); rc=$?
      if [ "$rc" -ne 0 ]; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "pip-audit reportó vulnerabilidades o falló"
      fi
      ;;
    Gemfile.lock)
      if ! has_tool bundle-audit; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "bundler-audit no disponible; dependencias Ruby sin auditar"
        return
      fi
      (cd "$dir" && bundle-audit check >/dev/null 2>&1); rc=$?
      if [ "$rc" -ne 0 ]; then
        add_finding "DEPENDENCIAS" "$WARN" "$rel" "bundler-audit reportó vulnerabilidades o falló"
      fi
      ;;
  esac
}

check_dependencies() {
  banner "CHECK 3/5: Dependencias vulnerables"
  local before f
  before="$(count_cat DEPENDENCIAS)"
  while IFS= read -r f; do
    case "${f##*/}" in
      package-lock.json|Cargo.lock|requirements.txt|Gemfile.lock) audit_lockfile "$f" ;;
    esac
  done < "$FILE_LIST"
  ok_if_unchanged DEPENDENCIAS "$before" "Sin vulnerabilidades en dependencias auditadas"
}

check_insecure_config() {
  banner "CHECK 4/5: Configuraciones inseguras"
  local before pat
  before="$(count_cat CONFIG)"
  for pat in "${INSECURE_CONFIG_PATTERNS[@]}"; do
    scan_pattern "CONFIG" "$WARN" "$pat" 0
  done
  ok_if_unchanged CONFIG "$before" "Sin configuraciones inseguras conocidas"
}

check_gitignore() {
  banner "CHECK 5/5: .gitignore"
  local before gi="$PROJECT_ROOT/.gitignore" pat f rel base
  before="$(count_cat GITIGNORE)"
  if [ ! -f "$gi" ]; then
    add_finding "GITIGNORE" "$WARN" ".gitignore" "el archivo no existe"
    return
  fi
  # Solo se reportan entradas sensibles que tienen un archivo presente en el proyecto.
  for pat in "${SENSITIVE_FILES[@]}"; do
    while IFS= read -r f; do
      rel="${f#"$PROJECT_ROOT"/}"
      base="${rel##*/}"
      if file_matches "$rel" "$base" "$pat"; then
        if ! grep -Fxq -- "$pat" "$gi"; then
          add_finding "GITIGNORE" "$WARN" "$rel" "no está en .gitignore (entrada esperada: $pat)"
        fi
        break
      fi
    done < "$FILE_LIST"
  done
  ok_if_unchanged GITIGNORE "$before" "El .gitignore cubre los archivos sensibles presentes"
}

# ------------------------------------------------------------
# Reporte e interacción
# ------------------------------------------------------------

print_report() {
  local crit warn
  crit="$(count_critical)"
  warn="$(count_warning)"
  printf '\n%s╔══════════════════════════════════════════╗%s\n' "$BLUE" "$RESET"
  printf '%s║         SECURITY SCAN REPORT             ║%s\n' "$BLUE" "$RESET"
  printf '%s╚══════════════════════════════════════════╝%s\n' "$BLUE" "$RESET"
  printf '  Secretos expuestos:       %s issues\n' "$(count_cat SECRETOS)"
  printf '  Archivos sensibles:       %s issues\n' "$(count_cat ARCHIVOS)"
  printf '  Dependencias vulnerables: %s issues\n' "$(count_cat DEPENDENCIAS)"
  printf '  Configs inseguras:        %s issues\n' "$(count_cat CONFIG)"
  printf '  .gitignore faltante:      %s issues\n' "$(count_cat GITIGNORE)"
  printf '  ─────────────────────────────────────\n'
  printf '  %sTOTAL:                    %s issues críticos%s\n' "$RED" "$crit" "$RESET"
  printf '  Advertencias:             %s\n' "$warn"
}

show_details() {
  local cat sev loc det color
  banner "Reporte detallado"
  if [ ! -s "$FINDINGS_FILE" ]; then
    ok_line "Sin hallazgos"
    return
  fi
  while IFS='|' read -r cat sev loc det; do
    color="$YELLOW"
    if [ "$sev" = "$CRIT" ]; then color="$RED"; fi
    printf '  %s[%s][%s]%s %s → %s\n' "$color" "$sev" "$cat" "$RESET" "$loc" "$det"
    printf '      %s↳ %s%s\n' "$BLUE" "$(fix_hint "$cat")" "$RESET"
  done < "$FINDINGS_FILE"
}

ask_action() {
  local opt
  if ! { : < /dev/tty; } 2>/dev/null; then
    printf '%s[!] Sin terminal interactiva. Usa --ci para bloquear sin preguntar.%s\n' "$RED" "$RESET"
    exit 1
  fi
  while true; do
    printf '\n¿Cómo deseas proceder?\n'
    printf '  [1] Abortar — no hacer commit (exit 1)\n'
    printf '  [2] Continuar de todas formas (exit 0, con advertencia)\n'
    printf '  [3] Ver reporte detallado completo\n'
    printf '  [4] Salir sin hacer nada (exit 1, el commit no se realiza)\n'
    printf 'Opción [1-4]: '
    read -r opt < /dev/tty || exit 1
    case "$opt" in
      1) printf '%s[!] Commit abortado.%s\n' "$RED" "$RESET"; exit 1 ;;
      2) printf '%s[!] Continuando con issues críticos bajo tu responsabilidad.%s\n' "$YELLOW" "$RESET"; exit 0 ;;
      3) show_details ;;
      4) exit 1 ;;
      *) printf 'Opción no válida: %s\n' "$opt" ;;
    esac
  done
}

usage() {
  cat <<EOF
Uso: $SCRIPT_NAME [opciones]

Escanea el proyecto antes del commit y bloquea si encuentra problemas críticos.

Opciones:
  --help          Muestra esta ayuda
  --ci            Modo no interactivo para pipelines CI/CD (exit 1 si hay críticos)
  --report-only   Solo muestra el reporte, sin bloquear (exit 0 siempre)
  --fix-hints     Muestra una sugerencia de corrección por cada hallazgo

Configuración: edita los arrays al inicio del script.
EOF
}

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --help|-h)     usage; exit 0 ;;
      --ci)          FLAG_CI=1 ;;
      --report-only) FLAG_REPORT_ONLY=1 ;;
      --fix-hints)   FLAG_FIX_HINTS=1 ;;
      *) printf 'Opción desconocida: %s\n\n' "$1" >&2; usage >&2; exit 2 ;;
    esac
    shift
  done
}

main() {
  parse_args "$@"
  init_colors

  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    IN_GIT=1
    PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null)"
  else
    PROJECT_ROOT="$(pwd)"
  fi

  FINDINGS_FILE="$(mktemp "${TMPDIR:-/tmp}/security-findings.XXXXXX")"
  FILE_LIST="$(mktemp "${TMPDIR:-/tmp}/security-files.XXXXXX")"
  trap 'rm -f "$FINDINGS_FILE" "$FILE_LIST"' EXIT

  find_project_files > "$FILE_LIST"
  build_grep_excludes

  printf '%sEscaneo de seguridad:%s %s\n' "$BOLD" "$RESET" "$PROJECT_ROOT"
  check_optional_tools
  check_secrets
  check_sensitive_files
  check_dependencies
  check_insecure_config
  check_gitignore

  print_report

  if [ "$(count_critical)" -eq 0 ]; then
    printf '\n%s[OK] Sin issues críticos.%s\n' "$GREEN" "$RESET"
    exit 0
  fi

  if [ "$FLAG_REPORT_ONLY" -eq 1 ]; then
    exit 0
  fi

  if [ "$FLAG_CI" -eq 1 ]; then
    printf '\n%s[!] Issues críticos detectados. Commit bloqueado (modo CI).%s\n' "$RED" "$RESET"
    exit 1
  fi

  ask_action
}

main "$@"

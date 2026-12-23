#!/usr/bin/env bash
# Verificación del repositorio. La usan el CI y `docker compose run --rm rust-check`.
# Requiere DATABASE_URL (semana 17).
set -euo pipefail
cd "$(dirname "$0")/.."
ulimit -c 0 # sem. 20: un todo!() en extern "C" aborta y dejaría un archivo core

python3 scripts/check-links.py

# Bloques de código de la teoría. Etiquetas: compile_fail = error a propósito;
# ignore = fragmento suelto; no_run = compila, pero no termina o usa red o archivos. Las semanas se añaden aquí al revisarlas.
# La semana 15 usa tokio: se enlaza el que compila cargo.
EXTERNOS=(-L "dependency=${CARGO_TARGET_DIR:-target}/debug/deps")
tokio=$(cargo build --locked -p project-crawler --message-format=json |
  sed -nE '/"name":"tokio"/s/.*"([^"]*libtokio-[^"]*\.rlib)".*/\1/p' | head -1)
EXTERNOS+=(--extern "tokio=$tokio")
thiserror=$(cargo build --locked -p project-crawler --message-format=json |
  sed -nE '/thiserror@2/s/.*"([^"]*libthiserror-[^"]*\.rlib)".*/\1/p' | head -1)
EXTERNOS+=(--extern "thiserror=$thiserror")

# Dependencias de un paquete, tal como cargo se las pasa a rustdoc.
externos_de() {
  { cargo test --doc --locked -p "$1" -v 2>&1 || true; } |
    grep -E 'rustdoc .*--test' | grep -oE -- '--extern [^ ]+=[^ ]+' | sort -u | tr '\n' ' '
}
# --extern de una dependencia concreta: paquete, crate y extensión (rlib, o so si es una macro).
# Sirve para los paquetes que no tienen doctests: binarios y cdylib.
externo() {
  local ruta
  ruta=$(cargo build --locked -p "$1" --message-format=json 2>/dev/null |
    sed -nE "/\"name\":\"$2\"/s/.*\"([^\"]*lib$2-[^\"]*\.$3)\".*/\1/p" | head -1)
  printf -- '--extern %s=%s ' "$2" "$ruta"
}
BASE=(-L "dependency=${CARGO_TARGET_DIR:-target}/debug/deps")

shopt -s nullglob
for semana in 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25; do
  case $semana in
    # shellcheck disable=SC2207
    17) EXTERNOS=("${BASE[@]}" $(externos_de project-task-api))
        # sqlx::migrate! busca las migraciones desde este directorio
        CARGO_MANIFEST_DIR=$(echo "$PWD"/bootcamp/week-17-*/2-practice/project-task-api)
        export CARGO_MANIFEST_DIR ;;
    # shellcheck disable=SC2207
    18) EXTERNOS=("${BASE[@]}" $(externos_de practice-04-attribute-macro-impl)); unset CARGO_MANIFEST_DIR ;;
    # shellcheck disable=SC2046,SC2207
    20) export CARGO_PKG_NAME=teoria CARGO_PKG_VERSION=0.1.0 # las lee la macro napi
        EXTERNOS=("${BASE[@]}"
          $(externo practice-01-c-from-rust libc rlib)
          $(externo practice-03-pyo3-basic pyo3 rlib)
          $(externo practice-04-napi-basic napi rlib)
          $(externo practice-04-napi-basic napi_derive so)) ;;
    # shellcheck disable=SC2207
    21) EXTERNOS=("${BASE[@]}" $(externo practice-01-api-ergonomics thiserror rlib)) ;;
    # shellcheck disable=SC2046,SC2207
    22) CARGO_MANIFEST_DIR=$(echo "$PWD"/bootcamp/week-22-*/2-practice/practice-01-wasm-bindgen)
        export CARGO_MANIFEST_DIR # la lee la macro wasm_bindgen
        EXTERNOS=("${BASE[@]}" $(externos_de practice-01-wasm-bindgen)
          $(externo practice-04-wasmtime-host wasmtime rlib)) ;;
    # shellcheck disable=SC2207
    24) EXTERNOS=("${BASE[@]}" $(externo practice-03-heapless heapless rlib)); unset CARGO_MANIFEST_DIR ;;
  esac
  # Desde la semana 13 el glosario está en 4-resources
  for md in bootcamp/week-"$semana"-*/{README.md,1-theory/*.md,5-glossary/*.md,4-resources/GLOSARIO.md}; do
    salida=$(timeout 120 rustdoc --test --edition 2024 "${EXTERNOS[@]}" "$md" 2>&1) || { echo "$salida"; exit 1; }
  done
done

# Ejercicios que NO compilan hasta que el aprendiz los completa.
NO_COMPILAN=(
  practice-01-basic-enums          # sem. 05: faltan las variantes del enum
  practice-03-derivable-traits     # sem. 09: faltan los #[derive]
  practice-01-macro-rules-basic    # sem. 18: las macros están por escribir
  practice-02-macro-rules-advanced
  practice-03-custom-derive
  practice-04-attribute-macro
  project-macro-toolkit
)
# Su código compila; sus tests, solo con el ejercicio resuelto.
TESTS_NO_COMPILAN=(
  practice-04-advanced-generics    # sem. 10: falta el tipo asociado
  practice-03-unsafe-traits        # sem. 19: falta el unsafe impl Send
)

excluir() { printf -- '--exclude %s ' "$@"; }

# shellcheck disable=SC2046
cargo check --locked --workspace $(excluir "${NO_COMPILAN[@]}")
# La semana 24 debe compilar sin std
cargo check --locked --target thumbv7em-none-eabihf \
  -p practice-01-no-std-lib -p practice-02-core-primitivos -p practice-03-heapless \
  -p practice-04-panic-handler -p project-firmware-sim
# cargo test no compila los benchmarks (sem. 23)
# shellcheck disable=SC2046
cargo check --locked --workspace --benches $(excluir "${NO_COMPILAN[@]}" "${TESTS_NO_COMPILAN[@]}")
# shellcheck disable=SC2046
cargo test --locked --workspace --no-run \
  $(excluir "${NO_COMPILAN[@]}" "${TESTS_NO_COMPILAN[@]}")

# Un test puede fallar solo si su paquete tiene ejercicios sin resolver.
log=$(mktemp)
trap 'rm -f "$log"' EXIT
# shellcheck disable=SC2046
if cargo test --locked --workspace --no-fail-fast \
  $(excluir "${NO_COMPILAN[@]}" "${TESTS_NO_COMPILAN[@]}") >"$log" 2>&1; then
  exit 0
fi

fallos=0
while read -r paquete; do
  manifest=$(grep -rlE --include=Cargo.toml "^name *= \"$paquete\"" bootcamp | head -1)
  carpeta=$(dirname "$manifest")
  if grep -rqsE 'todo!\(|TODO|← ' "$carpeta/src" "$carpeta/tests"; then
    echo "pendiente (esperado): $paquete"
  else
    echo "FALLO: $paquete"
    fallos=1
  fi
done < <(sed -nE 's/^    `-p ([^ ]+) .*/\1/p' "$log" | sort -u)

# Sin lista de fallos, cargo se detuvo por otra causa
grep -q 'targets\? failed' "$log" || { tail -40 "$log"; exit 1; }
if [ "$fallos" -ne 0 ]; then
  grep -A3 'panicked at' "$log" | tail -60
fi
exit "$fallos"

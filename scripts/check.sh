#!/usr/bin/env bash
# Verificación del repositorio. La usan el CI y `docker compose run --rm rust-check`.
# Requiere DATABASE_URL (semana 17).
set -euo pipefail
cd "$(dirname "$0")/.."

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
BASE=(-L "dependency=${CARGO_TARGET_DIR:-target}/debug/deps")

shopt -s nullglob
for semana in 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19; do
  case $semana in
    # shellcheck disable=SC2207
    17) EXTERNOS=("${BASE[@]}" $(externos_de project-task-api))
        # sqlx::migrate! busca las migraciones desde este directorio
        CARGO_MANIFEST_DIR=$(echo "$PWD"/bootcamp/week-17-*/2-practice/project-task-api)
        export CARGO_MANIFEST_DIR ;;
    # shellcheck disable=SC2207
    18) EXTERNOS=("${BASE[@]}" $(externos_de practice-04-attribute-macro-impl)); unset CARGO_MANIFEST_DIR ;;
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

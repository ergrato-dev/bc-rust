#!/usr/bin/env bash
# Verificación del repositorio. La usan el CI y `docker compose run --rm rust-check`.
# Requiere DATABASE_URL (semana 17).
set -euo pipefail
cd "$(dirname "$0")/.."

python3 scripts/check-links.py

# Bloques de código de la teoría. Etiquetas: compile_fail = error a propósito;
# ignore = fragmento suelto. Las semanas se añaden aquí al revisarlas.
for semana in 01 02 03 04 05 06 07 08 09 10; do
  for md in bootcamp/week-"$semana"-*/{README.md,1-theory/*.md,5-glossary/*.md}; do
    salida=$(rustdoc --test --edition 2024 "$md" 2>&1) || { echo "$salida"; exit 1; }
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
  if grep -rqE 'todo!\(|TODO|← ' "$(dirname "$manifest")/src"; then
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

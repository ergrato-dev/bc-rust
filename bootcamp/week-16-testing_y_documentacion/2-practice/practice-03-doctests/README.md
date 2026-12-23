# Practica 03: Documentation Tests

## Objetivo

Escribir documentacion con ejemplos ejecutables.

## Instrucciones

El codigo de `src/lib.rs` ya funciona. `add` esta documentada por completo y sirve de modelo.

1. Reemplaza cada `todo!()` de los bloques de ejemplo
2. Completa las secciones marcadas con `TODO`
3. Verifica que los doc tests pasen
4. Abre el HTML generado y lee tu documentacion como si no conocieras el codigo

> Los doc tests solo se ejecutan en bibliotecas (`src/lib.rs`). En un crate con solo `src/main.rs`, `cargo test` los ignora sin avisar.

## Secciones de Documentacion

- `# Arguments` - Parametros
- `# Returns` - Valor de retorno
- `# Example` - Ejemplo de uso
- `# Errors` - Errores posibles
- `# Panics` - Cuando produce panic

## Ejecutar

```bash
cargo test --doc
cargo doc --open
```

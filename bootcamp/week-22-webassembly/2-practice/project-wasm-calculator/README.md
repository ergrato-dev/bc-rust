# Proyecto — Calculadora WASM

## 🎯 Objetivo
Construir una calculadora con estado en Rust y usarla desde JavaScript, errores incluidos.

## 📋 Instrucciones

1. Escribe los mensajes de `CalcError`
2. Completa `apply`: anota cada operación con el valor que había antes
3. Completa `try_divide` y `try_undo`
4. Exporta el segundo bloque `impl`, con su constructor y su getter
5. Completa `subtract`, `multiply`, `undo` e `history`
6. Escribe en `tests/wasm.rs` el test de los errores

## 🛠️ Cómo probar

Desde el contenedor del bootcamp, que ya trae `wasm-pack` y Node.js, y en la carpeta de la práctica:

```bash
cargo test                                          # la lógica, en nativo
wasm-pack build --target nodejs && node check.cjs   # el paquete, desde JavaScript
wasm-pack test --node                               # los tests de tests/wasm.rs
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (5 tests)
- [ ] `wasm-pack test --node` pasa (2 tests)
- [ ] `node check.cjs` imprime `Correcto`
- [ ] Una operación que falla no cambia el valor ni el historial
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `JsError` solo funciona dentro de WASM. Por eso la lógica está en `try_divide`, con un error propio que `cargo test` puede comprobar, y `divide` solo lo convierte
- `?` convierte en `JsError` cualquier tipo que implemente `std::error::Error`
- `Vec::pop` devuelve `Option`; `ok_or` lo convierte en `Result`

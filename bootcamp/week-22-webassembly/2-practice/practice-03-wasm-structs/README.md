# Práctica 03 — Structs con `#[wasm_bindgen]`

## 🎯 Objetivo
Convertir un struct de Rust en una clase de JavaScript.

## 📋 Instrucciones

El código inicial es Rust normal: JavaScript no lo ve.

1. Importa `wasm_bindgen::prelude::*` y exporta el struct y su bloque `impl`
2. Haz que `new` sea el constructor de la clase
3. Haz que `value` se lea como propiedad: `counter.value`, sin paréntesis
4. Completa `increment`, `add` y `reset`

## 🛠️ Cómo probar

Desde el contenedor del bootcamp, que ya trae `wasm-pack` y Node.js, y en la carpeta de la práctica:

```bash
cargo test                                          # la lógica, en nativo
wasm-pack build --target nodejs && node check.cjs   # el paquete, desde JavaScript
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (3 tests)
- [ ] `node check.cjs` imprime `Correcto`
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- El atributo admite opciones: `#[wasm_bindgen(constructor)]`, `#[wasm_bindgen(getter)]`
- Los campos privados no se exportan: JavaScript solo ve los métodos
- `check.cjs` usa `free()`, que nadie ha escrito: lo genera `wasm-bindgen`. Búscalo en `pkg/`

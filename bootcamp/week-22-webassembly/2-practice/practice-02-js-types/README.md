# Práctica 02 — Tipos JS en WASM

## 🎯 Objetivo
Saber en qué se convierte cada tipo al cruzar la frontera entre JavaScript y Rust.

## 📋 Instrucciones

`squares` está resuelta y sirve de modelo. Completa:

1. `all_even`: recibe un `Int32Array` y devuelve un `boolean`
2. `mean`: devuelve `undefined` si no hay valores
3. `lengths`: mide cada palabra como lo hace JavaScript

## 🛠️ Cómo probar

Desde el contenedor del bootcamp, que ya trae `wasm-pack` y Node.js, y en la carpeta de la práctica:

```bash
cargo test                                          # la lógica, en nativo
wasm-pack build --target nodejs && node check.cjs   # el paquete, desde JavaScript
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests)
- [ ] `node check.cjs` imprime `Correcto`
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] Sabes explicar por qué `"🦀".length` es 2 en JavaScript y `"🦀".len()` es 4 en Rust

## 💡 Pistas

- `None` llega a JavaScript como `undefined`
- La media de cero valores sería `0.0 / 0.0`, que es `NaN`: compruébalo antes de dividir
- `str::encode_utf16` recorre las unidades UTF-16

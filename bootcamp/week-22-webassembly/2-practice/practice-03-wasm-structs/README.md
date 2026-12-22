# Práctica 03 — Structs con `#[wasm_bindgen]`

## 🎯 Objetivo
Exponer structs Rust con estado a JavaScript usando `#[wasm_bindgen]`.

## 📋 Instrucciones

1. Implementar `struct Counter` con `#[wasm_bindgen]`
2. Agregar `#[wasm_bindgen(constructor)]` para `new`
3. Métodos `value`, `increment`, `decrement`, `reset`, `add`
4. Compilar y verificar que desde JS se crea con `new Counter(0)`

## 🛠️ Cómo probar

```bash
wasm-pack build --target nodejs
cargo test
```

## ✅ Criterios de Aceptación

- [ ] Struct accesible desde JS con `new`
- [ ] Estado persiste entre llamadas a métodos
- [ ] `cargo test` pasa

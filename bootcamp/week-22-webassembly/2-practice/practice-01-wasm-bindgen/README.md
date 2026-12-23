# Práctica 01 — `wasm-bindgen` Básico

## 🎯 Objetivo
Compilar funciones de Rust a WASM y llamarlas desde JavaScript.

## 📋 Instrucciones

`greet` está resuelta y sirve de modelo. Completa:

1. `sum` y `reverse`: su código
2. El atributo que las exporta a JavaScript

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
- [ ] Has abierto `pkg/practice_01_wasm_bindgen.d.ts` y sabes de dónde sale cada tipo

## 💡 Pistas

- `cargo test` pasa aunque no exportes nada: compila para tu máquina, no para WASM. Lo que comprueba la exportación es `check.cjs`
- Si Node.js dice que `sum is not a function`, falta el atributo

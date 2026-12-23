# 🦀 Semana 22: WebAssembly

## 📋 Información General

| Campo | Detalle |
|-------|---------|
| **Semana** | 22 de 25 |
| **Tema** | WebAssembly: `wasm-bindgen`, `wasm-pack`, Wasmtime |
| **Duración** | 4 horas |
| **Nivel** | Avanzado — Fase de Sistemas y Performance |
| **Requisitos** | Semana 21, conocimiento básico de JavaScript/TypeScript |

---

## 🎯 Objetivos de Aprendizaje

1. **Compilar** código Rust a WebAssembly (`.wasm`)
2. **Usar** `wasm-bindgen` para interoperar con JavaScript
3. **Empaquetar** con `wasm-pack` para usarlo desde Node.js o el navegador
4. **Ejecutar** WASM desde el lado del host con Wasmtime
5. **Conocer** lo que no funciona en WASM: hilos, archivos, reloj
6. **Convertir** errores de Rust en excepciones de JavaScript

---

## 🛠️ Setup del entorno WASM

El contenedor del bootcamp (`docker compose run --rm rust-dev`) ya trae todo. Fuera de él:

```bash
# Instalar target WASM
rustup target add wasm32-unknown-unknown

# Instalar wasm-pack
cargo install --locked wasm-pack@0.15.1

# Compilar un proyecto wasm
wasm-pack build --target web

# Compilar para Node.js
wasm-pack build --target nodejs
```

---

## ⚠️ Restricciones en WASM

Todo esto **compila**, pero falla al ejecutarse:

- **`std::thread`** — entra en panic; para esperar sin bloquear, `wasm-bindgen-futures`
- **`println!`** — no imprime nada; usar `web_sys::console::log_1`
- **`std::time::Instant`** — entra en panic; usar `web_sys::Performance` en browser
- **`std::fs`** — devuelve un error; usar APIs del host

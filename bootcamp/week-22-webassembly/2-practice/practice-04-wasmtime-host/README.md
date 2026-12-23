# Práctica 04 — Wasmtime Host

## 🎯 Objetivo
Ejecutar módulos WASM desde un programa de Rust, darles funciones del host y limitar lo que consumen.

## 📋 Instrucciones

`run_sum` está resuelta y sirve de modelo. Completa:

1. `run_countdown`: el módulo importa `host.emit`. Defínela con un `Linker` y guarda en el `Store` los números que reciba
2. `run_spin`: el módulo no termina nunca. Dale un combustible limitado y devuelve el `Trap` que lo detiene

## 🛠️ Cómo probar

```bash
cargo test
cargo run
# sum(10, 32) = 42
# countdown(3) emite [3, 2, 1]
# spin() se detuvo: wasm trap: all fuel consumed by WebAssembly
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (3 tests)
- [ ] `cargo run` muestra la salida esperada
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- Sin `host.emit`, `instantiate` falla: un módulo no puede hacer nada que el host no le dé
- En la función del host, `caller.data_mut()` da acceso a los datos del `Store`; al terminar, `store.into_data()` los recupera
- El combustible se activa con `Config::consume_fuel` y se reparte con `Store::set_fuel`
- El error de `call` se convierte en `Trap` con `error.downcast::<Trap>()`

# Práctica 04 — Intro a SIMD y autovectorización

## 🎯 Objetivo
Descubrir cuándo el compilador vectoriza por su cuenta y cuándo hay que ayudarle.

## 📋 Instrucciones

`add_slices` y `sum_simple` están resueltas. Completa:

1. `sum_lanes`: suma con 8 acumuladores
2. `dot_lanes`: producto escalar con el mismo esquema
3. En `benches/simd_bench.rs`, las medidas que faltan

## 🛠️ Cómo ejecutar

```bash
cargo test
cargo bench
RUSTFLAGS="-C target-cpu=native" cargo bench   # con todas las instrucciones de tu CPU
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests)
- [ ] `sum/lanes` es varias veces más rápida que `sum/simple`
- [ ] Sabes explicar por qué el compilador no puede hacer ese cambio por ti
- [ ] `cargo clippy --all-targets -- -D warnings` pasa limpio

## 💡 Pistas

- `values.as_chunks::<LANES>()` devuelve los bloques completos y el resto
- Cada acumulador suma siempre la misma posición de cada bloque; al final se suman entre sí
- Con `f32`, `(a + b) + c` puede ser distinto de `a + (b + c)`

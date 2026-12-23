# Práctica 03 — Doctests y Ejemplos

## 🎯 Objetivo
Escribir documentación que se ejecuta y que falla cuando deja de ser cierta.

## 📋 Instrucciones

`factorial` está resuelta y documentada: sirve de modelo. Completa:

1. `try_factorial`, con sus secciones `# Errors` y `# Examples`
2. `fibonacci`, con sus secciones `# Panics` y `# Examples`
3. `is_prime`, con su sección `# Examples`
4. Un doctest del crate, en los comentarios `//!` del principio
5. `examples/demo.rs`

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (5 tests y al menos 6 doctests)
- [ ] `cargo run --example demo` muestra las cuatro funciones
- [ ] `cargo doc --open`: cada función pública tiene un ejemplo y los enlaces funcionan
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `fibonacci(93)` es el último que cabe en un `u64`. Cuidado: el bucle suele calcular uno de más
- `u64::isqrt` da la raíz cuadrada entera, sin pasar por `f64`
- `cargo test --doc` ejecuta solo los doctests

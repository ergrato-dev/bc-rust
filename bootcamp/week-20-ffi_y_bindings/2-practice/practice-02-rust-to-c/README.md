# Práctica 02 — Exportar Rust a C

## 🎯 Objetivo
Crear funciones de Rust que se puedan llamar desde C, con `#[unsafe(no_mangle)]`, `#[repr(C)]` y gestión explícita de ownership.

## 📋 Instrucciones

`Point` y `point_new` están resueltos y sirven de modelo. Completa:

1. `Sample`: haz que su layout sea el que espera C
2. `point_free`: recupera el `Box` y libéralo
3. `point_distance`: calcula la distancia y escribe su sección `# Safety`
4. `count_chars`: cuenta los caracteres de una cadena C

Ninguna función puede entrar en panic: un puntero nulo se responde con el valor de error que indica su documentación.

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (7 tests)
- [ ] Punteros nulos manejados con un valor de error
- [ ] `# Safety` en cada función `unsafe` y `// SAFETY:` en cada bloque `unsafe`
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] Sabes explicar por qué `Sample` ocupa 24 bytes en C y menos en Rust

## 💡 Pistas

- Un panic en una función `extern "C"` aborta el proceso, y `todo!()` es un panic: mientras quede alguno, ejecuta los tests de uno en uno (`cargo test distance_basic`)
- `Box::from_raw(ptr)` recupera el `Box`; al salir de scope, se libera
- `ptr.as_ref()` devuelve `None` si el puntero es nulo
- `CStr::from_ptr` también es `unsafe`, y dentro de una `unsafe fn` necesita su propio bloque

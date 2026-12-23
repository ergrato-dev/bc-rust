# Práctica 01 — Llamar a C desde Rust

## 🎯 Objetivo
Declarar funciones de la librería estándar de C en un bloque `unsafe extern "C"` y envolverlas en funciones seguras.

## 📋 Instrucciones

`getpid` y `process_id` están resueltas y sirven de modelo. Completa:

1. El bloque `extern`: declara `strlen`, `abs`, `toupper`, `malloc` y `free`
2. `strlen_safe`: convierte el `&str` con `CString::new` y llama a `strlen`
3. `abs_safe`: valor absoluto, sin el caso que C deja indefinido
4. `to_upper_c`: llama a `toupper` con cada byte
5. `round_trip_malloc`: pide memoria a C, copia los datos, léelos y libérala

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test` pasa (7 tests)
- [ ] Cada bloque `unsafe` tiene `// SAFETY:`
- [ ] Las envolturas son seguras: ninguna llamada posible provoca UB
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `libc::c_char` es el tipo correcto para el `char` de C
- `CString::as_ptr()` devuelve un puntero válido solo mientras la `CString` esté viva
- `malloc` puede devolver un puntero nulo, y `malloc(0)` también
- Un programa de Rust arranca con el locale "C": ahí `toupper` solo cambia las letras ASCII

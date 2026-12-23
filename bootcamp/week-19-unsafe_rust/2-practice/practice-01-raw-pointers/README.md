# Práctica 01 — Raw Pointers

## 🎯 Objetivo
Aprender a crear, verificar y desreferenciar raw pointers (`*const T`, `*mut T`) con invariantes documentados.

## 📋 Instrucciones

Completa los `todo!()` de `src/main.rs`:

1. `read_through_pointer`: obtener un `*const i32` y desreferenciarlo
2. `increment_through_pointer`: modificar un valor a través de un `*mut i32`
3. `read_or_none`: comprobar si el puntero es nulo antes de leer
4. `sum_with_pointers`: recorrer un slice con aritmética de punteros
5. En `main`, explicar en un comentario por qué leer `dangling` sería UB (no lo ejecutes)

> `read_or_none` es `unsafe fn` aunque compruebe si el puntero es nulo: un puntero colgante no es nulo y leerlo sigue siendo UB.

## ✅ Criterios de Aceptación

- [ ] El programa compila sin warnings
- [ ] Pasa `cargo test`
- [ ] Cada `unsafe` tiene `// SAFETY:` con justificación
- [ ] `read_or_none` comprueba `ptr.is_null()` antes de desreferenciar
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `std::ptr::null()` crea un null pointer del tipo correcto
- `ptr.is_null()` es el método de verificación
- Para crear `*mut` desde `&mut`: `&mut x as *mut i32`

# Proyecto — `RawVec<T>`: Vector con Gestión Manual de Memoria

## 🎯 Objetivo
Implementar un vector dinámico (`RawVec<T>`) que gestione su propia memoria usando el allocator global de Rust, demostrando el interior de `std::vec::Vec`.

## 📋 Instrucciones

Los campos, las firmas y 8 tests ya están en `src/main.rs`. Completa:

1. `new` y `push` (con `grow`, que duplica la capacidad usando `alloc::realloc`)
2. `pop` y `get`
3. `Drop`, que libera los elementos y después la memoria
4. Tipos de tamaño cero, como `()`: pedir 0 bytes al allocator es UB, así que nunca deben llegar a `grow`
5. Al menos 2 tests propios

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test` pasa (8 tests dados y 2 propios)
- [ ] Cada `unsafe` tiene `// SAFETY:` con justificación
- [ ] `Drop` libera memoria sin double-free ni leaks
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `NonNull::dangling()` es seguro para capacidad cero
- `std::alloc::Layout::array::<T>(n)` calcula el layout correcto
- `ptr.write(value)` inicializa sin leer el valor previo (importante para `MaybeUninit`)
- Si la reserva falla, `alloc::handle_alloc_error(layout)` termina el programa de la forma estándar
- Valida con Miri: detecta UB que los tests normales no ven (`rustup +nightly component add miri` y `cargo +nightly miri test`)

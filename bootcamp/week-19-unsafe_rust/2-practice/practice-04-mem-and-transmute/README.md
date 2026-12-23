# Práctica 04 — `std::mem`: `transmute`, `size_of`, `forget`

## 🎯 Objetivo
Usar las herramientas de `std::mem` para inspeccionar y manipular la representación en memoria de los tipos.

## 📋 Instrucciones

Completa `src/main.rs`:

1. `PADDED_SIZE` y `COMPACT_SIZE`: calcula los tamaños a mano, con el relleno, antes de ejecutar los tests
2. `Level::from_byte`: convertir un byte en un enum con `transmute`, rechazando antes los valores sin variante
3. `take_message`: sacar un `String` de una referencia sin clonar
4. `into_parts` y `rebuild`: entregar la memoria de un `Vec` con `mem::forget` y recuperarla

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test` pasa (5 tests)
- [ ] Cada `transmute` tiene `// SAFETY:` explicando por qué el byte es un valor válido del enum
- [ ] Sabes explicar qué pasaría si `into_parts` no llamara a `mem::forget`

## 💡 Pistas

- `mem::transmute::<A, B>` requiere que `size_of::<A>() == size_of::<B>()`
- Prefiere `bytemuck::cast` sobre `transmute` en código de producción cuando sea posible
- Un `transmute` a un valor sin variante es UB aunque los tamaños coincidan
- `mem::MaybeUninit<T>` es la forma idiomática de inicialización diferida en Rust moderno

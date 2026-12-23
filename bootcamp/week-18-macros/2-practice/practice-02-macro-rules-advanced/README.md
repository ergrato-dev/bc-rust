# Práctica 02 — macro_rules! Avanzado

## 🎯 Objetivo

Implementar macros declarativas avanzadas: recursión en `macro_rules!`, generación de structs e impls completos, y verificación de hygiene.

## 📋 Instrucciones

Implementa los tres macros en `src/main.rs`:

### 1. `max!` — Macro recursiva

- **Caso base** (`$x:expr`): retorna `$x` directamente.
- **Caso recursivo** (`$x:expr, $($rest:expr),+`): se queda con el mayor entre `$x` y el máximo del resto. Cada expresión debe evaluarse **una sola vez**.

### 2. `newtype!` — Generación de código

Genera para `newtype!(Nombre, Tipo)`:
- El struct `Nombre(Tipo)`
- `From<Tipo> for Nombre` y `From<Nombre> for Tipo`
- `Display`, con el valor seguido del nombre del tipo: `2.5 Liters`

### 3. `impl_ops!` — Operadores aritméticos

Genera para `impl_ops!(Nombre, Tipo)`:
- `Add` y `Sub` entre dos valores de `Nombre`
- `Mul<Tipo>`: multiplicar por un escalar

## ✅ Criterios de Aceptación

- [ ] `cargo test -p practice-02-macro-rules-advanced` pasa todos los tests
- [ ] `max!(3, 1, 4, 1, 5)` retorna `5` y evalúa cada argumento una sola vez
- [ ] `newtype!(Liters, f64)` genera Display con formato `"2.5 Liters"`
- [ ] `impl_ops!` genera Add, Sub y Mul correctamente
- [ ] El test de hygiene confirma que variables internas no se filtran

## 💡 Pistas

- `suma!`, en la teoría, tiene la misma estructura recursiva que `max!`.
- Si una expresión aparece dos veces en el cuerpo, se evalúa dos veces: guárdala en una variable.
- `stringify!($name)` convierte un identificador en `&str`.
- Escribe primero los `impl` a mano para un tipo concreto y después sustituye los nombres por fragmentos.

## 🔗 Referencias

- [The Little Book of Rust Macros — Recursion](https://veykril.github.io/tlborm/decl-macros/patterns/tt-muncher.html)
- [Rust Reference — Macro Hygiene](https://doc.rust-lang.org/reference/macros-by-example.html#hygiene)
- [Teoría: 02-macro-rules.md](../../1-theory/02-macro-rules.md)

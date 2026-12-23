# Práctica 01 — macro_rules! Básico

## 🎯 Objetivo

Crear tres macros declarativas con `macro_rules!`: una macro de saludo con múltiples ramas, una macro `map!` para construir `HashMap` con pares clave-valor, y una `assert_matches!` con soporte para guards.

## 📋 Instrucciones

Implementa el cuerpo de las tres macros en `src/main.rs`. Cada una tiene marcadores `todo!()` donde debes añadir tu código:

1. **`greet!`** — Dos ramas: una para un argumento (`name`) y otra para dos (`name`, `context`).

2. **`map!`** — Usa repetición `$(...),* $(,)?` para aceptar 0 o más pares `key => value` con coma final opcional. El resultado es un `HashMap`.

3. **`assert_matches!`** — Dos ramas:
   - Básica: hace pánico si la expresión no coincide con el patrón
   - Con guard: además exige una condición y usa el mensaje recibido

## ✅ Criterios de Aceptación

- [ ] El programa compila sin warnings
- [ ] `cargo test -p practice-01-macro-rules-basic` pasa todos los tests
- [ ] `cargo clippy -p practice-01-macro-rules-basic -- -D warnings` sin errores
- [ ] `map!{}` retorna un `HashMap` vacío
- [ ] `map!{ "a" => 1, }` acepta coma final sin error
- [ ] `assert_matches!(None, Some(_))` hace pánico

## 💡 Pistas

- `conjunto!`, en la teoría, se parece a `map!`: cambia el patrón y la colección.
- Si el cuerpo tiene varias sentencias, necesita llaves dobles `{{ }}` para ser una expresión.
- Un patrón `$p:pat` se puede usar como rama de un `match`; el guard va entre el patrón y `=>`.
- Mientras quede un `todo!()` en las macros, el crate no compila: empieza por `map!` y sigue los errores.

## 🔗 Referencias

- [The Rust Reference — Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
- [Teoría: 02-macro-rules.md](../../1-theory/02-macro-rules.md)

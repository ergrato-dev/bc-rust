# Práctica 03 — `unsafe` Traits: `Send` y `Sync`

## 🎯 Objetivo
Comprender cuándo y cómo implementar manualmente `Send` y `Sync`, documentando las garantías de seguridad.

## 📋 Instrucciones

`CounterHandle` imita un handle de una librería C. Completa:

1. `unsafe impl Send`, con una justificación basada en cómo se usa la memoria
2. `add` y `get`
3. `Drop`, para liberar la memoria
4. En `main`, descomentar la línea del `Rc`, leer el error y explicarlo

Hasta el paso 1, `cargo run` compila, pero `cargo test` no: es lo esperado.

> **No implementes `Sync` por costumbre.** `Arc<Mutex<T>>` solo exige que `T` sea `Send`. Cada `unsafe impl` es una promesa; haz solo las necesarias.

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test` pasa
- [ ] Cada `unsafe impl` tiene comentario `// SAFETY:` que justifica la decisión
- [ ] Un comentario explica por qué `Rc<T>` no es `Send`
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `unsafe impl Send for T {}` solo se justifica cuando sabemos que T puede cruzar threads
- Si contiene `*mut T`, Rust automáticamente marca el tipo como `!Send`
- `Box::into_raw` y `Box::from_raw` son una pareja: cada puntero vuelve a su `Box` exactamente una vez

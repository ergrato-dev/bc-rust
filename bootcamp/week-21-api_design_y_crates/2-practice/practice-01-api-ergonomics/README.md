# Práctica 01 — Ergonomía de API: Builder + Errores

## 🎯 Objetivo
Diseñar una API ergonómica con el patrón Builder y errores tipados con `thiserror`.

## 📋 Instrucciones

`UserBuilder::name` está resuelto y sirve de modelo. Completa:

1. `age` y `email`: guardan el dato y devuelven el builder
2. Los mensajes de `InvalidAge` e `InvalidEmail`, con el valor recibido
3. `build`: valida nombre, edad y correo, en ese orden
4. La documentación de `build`: sección `# Errors` y un doctest

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (6 tests y tu doctest)
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] Sabes explicar por qué `name` recibe `impl Into<String>` y no `String`

## 💡 Pistas

- El método recibe `self` por valor: para cambiar un campo, decláralo `mut self`
- Un nombre hecho solo de espacios también está vacío: mira `str::trim`
- El doctest usa el crate desde fuera: empieza con `use practice_01_api_ergonomics::UserBuilder;`

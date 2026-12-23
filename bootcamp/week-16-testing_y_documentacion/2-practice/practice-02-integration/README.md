# Practica 02: Tests de Integracion

## Objetivo

Crear tests de integracion para una biblioteca de usuarios.

## Instrucciones

La biblioteca de `src/lib.rs` ya esta completa, con sus tests unitarios.

1. Completa `create_test_store` en `tests/common/mod.rs`
2. Completa los tests de `tests/users_test.rs`, en orden
3. Intenta leer el campo privado `next_id` desde `tests/`: el compilador lo impide. Explica por que un test unitario si puede

## Estructura

```
practice-02-integration/
+-- Cargo.toml
+-- src/
|   +-- lib.rs
+-- tests/
    +-- common/
    |   +-- mod.rs
    +-- users_test.rs
```

## Ejecutar

```bash
cargo test
cargo test --test users_test
cargo test --lib
```

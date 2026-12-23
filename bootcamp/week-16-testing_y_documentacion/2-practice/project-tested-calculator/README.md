# Proyecto: Calculadora Testeada

## Objetivo

Implementar una calculadora completa con:
- Tests unitarios
- Tests de integracion
- Documentacion con doc tests
- Cobertura de errores

## Funcionalidades

1. Operaciones basicas (+, -, *, /)
2. Operaciones avanzadas (potencia, raiz, factorial)
3. Historial de operaciones
4. Manejo de errores

## Estructura

```
project-tested-calculator/
+-- Cargo.toml
+-- src/
|   +-- lib.rs
|   +-- main.rs
+-- tests/
    +-- integration_test.rs
```

## Requisitos

El codigo inicial trae los tipos, las firmas, 20 tests unitarios y 5 de integracion.

1. Completa los `todo!()` de `src/lib.rs` hasta que esos tests pasen
2. Agrega al menos 5 tests unitarios propios: casos limite que los dados no cubren (por ejemplo, `factorial(20)` o `lcm` con cero)
3. Agrega al menos 2 tests de integracion propios
4. Agrega un doc test a cada funcion publica que no lo tenga
5. Mide la cobertura con `cargo llvm-cov` y explica las lineas sin cubrir

## Ejecutar

```bash
cargo test
cargo test --doc
cargo doc --open
```

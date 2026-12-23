# Practica 01: Tests Unitarios

## Objetivo

Escribir tests unitarios para una calculadora que ya funciona.

## Instrucciones

1. Lee las funciones de `src/main.rs`: no hay que cambiarlas
2. Reemplaza cada `todo!()` del modulo `tests`
3. Usa las macros `assert!`, `assert_eq!`, `assert_ne!`
4. Al terminar cada test, rompe la funcion a proposito (por ejemplo, cambia `+` por `-`) y comprueba que el test falla. Despues, deshaz el cambio

## Ejercicios

### Ejercicio 1: Tests basicos
Completa los tests de `add` y `multiply`. El de `subtract` sirve de ejemplo.

### Ejercicio 2: Tests con panic
`divide` hace panic si el divisor es 0.
Completa el test con `#[should_panic]`.

### Ejercicio 3: Tests con Result
`divide_safe` retorna `Result`.
Completa los tests, uno de ellos con `?`.

### Ejercicio 4: Organizacion
Crea el submodulo `subtract_tests` y mueve ahi el test de ejemplo.

## Ejecutar

```bash
cargo test
cargo test add_tests
cargo test -- --show-output
```

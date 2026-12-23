# Practica 04: Test-Driven Development

## Objetivo

Implementar una Pila (Stack) usando TDD.

## Metodologia

1. **RED**: Escribe un test que falle
2. **GREEN**: Implementa el codigo minimo
3. **REFACTOR**: Mejora sin romper tests

## Ejercicios

Implementa una pila generica con:

1. `new()` - Crear pila vacia
2. `push(item)` - Agregar elemento
3. `pop()` - Quitar y retornar el tope
4. `peek()` - Ver el tope sin quitar
5. `is_empty()` - Verificar si esta vacia
6. `len()` - Cantidad de elementos

## Pasos TDD

El primer test ya esta escrito en `src/main.rs`:

```rust
#[test]
fn test_new_stack_is_empty() {
    let stack: Stack<i32> = Stack::new();
    assert!(stack.is_empty());
}
```

1. Ejecutalo y comprueba que falla
2. Implementa solo `new()` e `is_empty()`
3. Pasa al test 2: escribe el test, mira como falla y despues implementa el metodo
4. Repite hasta el test 7, sin adelantar codigo que ningun test pida
5. Con todo en verde, refactoriza

## Ejecutar

```bash
cargo test test_new_stack_is_empty
cargo test
```

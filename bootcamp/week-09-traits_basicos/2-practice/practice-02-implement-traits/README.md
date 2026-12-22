# 🔧 Práctica 02: Implementar Traits

## Objetivos

- Implementar traits para tipos propios
- Implementar múltiples traits para un mismo tipo
- Sobrescribir métodos default
- Usar métodos de traits implementados

## Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Trait Animal

Implementa el trait `Animal` para `Cat` y `Bird` (`Dog` es el ejemplo).

### Ejercicio 2: Múltiples Traits

Implementa `Nameable`, `WithAge`, `Presentable` y `Worker` para `Employee`.

### Ejercicio 3: Supertraits

`Printable` requiere `Display`: implementa `Display` para `Message`.

### Ejercicio 4: Métodos Asociados

Implementa `Creator` y `Resettable` para `Counter` y `Point`.

## Ejecutar Tests

```bash
cargo test --package practice-02-implement-traits
```

## Estructura

```
practice-02-implement-traits/
├── Cargo.toml
├── src/
│   └── main.rs
└── README.md
```

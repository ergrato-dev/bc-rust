# 🎯 Práctica 01: Definir Traits

## Objetivos

- Aprender a definir traits con métodos requeridos
- Crear métodos con implementación default
- Entender las firmas de métodos en traits

## Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Trait `Describable`

Trait `Describable`: completa su método default `info()`.

### Ejercicio 2: Trait `Calculable`

Completa el método default `is_large()` e implementa el trait para `Circle` y `Rectangle`.

### Ejercicio 3: Trait con Métodos Default

Completa los métodos default de `Greetable` e implementa `Robot`, que sobrescribe uno.

### Ejercicio 4: Trait `Validatable`

Completa el método default `validate()` e implementa el trait para `Age` (`Email` es el ejemplo).

## Ejecutar Tests

```bash
cargo test --package practice-01-define-traits
```

## Estructura

```
practice-01-define-traits/
├── Cargo.toml
├── src/
│   └── main.rs
└── README.md
```

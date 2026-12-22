# 🎯 Práctica 04: Trait Bounds

## Objetivos

- Usar trait bounds para restringir tipos genéricos
- Aplicar múltiples bounds con `+`
- Usar `where` clauses para legibilidad
- Entender `impl Trait` como parámetro y retorno

## Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
En las funciones que devuelven `impl Iterator` hay un `TODO` con un iterador vacío, porque ahí `todo!()`
no compila.

### Ejercicio 1: Bounds Básicos

Crea funciones genéricas con trait bounds.

### Ejercicio 2: Múltiples Bounds

Combina varios traits con `+`.

### Ejercicio 3: Where Clauses

Usa where para bounds complejos.

### Ejercicio 4: impl Trait

Usa `impl Trait` como parámetro y retorno.

## Ejecutar Tests

```bash
cargo test --package practice-04-trait-bounds
```

## Estructura

```
practice-04-trait-bounds/
├── Cargo.toml
├── src/
│   └── main.rs
└── README.md
```

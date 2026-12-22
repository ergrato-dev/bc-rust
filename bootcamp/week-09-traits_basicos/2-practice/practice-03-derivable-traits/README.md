# 🎁 Práctica 03: Traits Derivables

## Objetivos

- Usar `#[derive()]` para implementar traits automáticamente
- Entender cuándo derivar vs implementar manualmente
- Conocer los traits derivables comunes

## Ejercicios

El código inicial **no compila a propósito**: faltan los `#[derive(...)]` marcados con `TODO`. Agrégalos
struct por struct y usa los errores de `cargo check` como guía. `Product` es el ejemplo ya resuelto.

### Ejercicio 1: Debug y Clone

Usa derive para Debug y Clone en estructuras.

### Ejercicio 2: PartialEq y Eq

Deriva igualdad para comparar estructuras.

### Ejercicio 3: PartialOrd y Ord

Deriva ordenamiento para ordenar colecciones.

### Ejercicio 4: Hash y Default

Deriva Hash para usar en HashMap y Default para valores iniciales.

## Ejecutar Tests

```bash
cargo test --package practice-03-derivable-traits
```

## Estructura

```
practice-03-derivable-traits/
├── Cargo.toml
├── src/
│   └── main.rs
└── README.md
```

# Práctica 01: Closures Básicos

## 🎯 Objetivos

- Crear closures con diferentes sintaxis
- Pasar closures como argumentos a funciones
- Retornar closures de funciones
- Usar `move` para capturar por valor

## 📋 Ejercicios

### Ejercicio 1: Crear Duplicador (3 puntos)

Implementa `make_doubler()` que retorne un closure que multiplique por 2.

```rust
fn make_doubler() -> impl Fn(i32) -> i32 {
    // Tu código aquí
}
```

### Ejercicio 2: Crear Sumador (3 puntos)

Implementa `make_adder()` que retorne un closure que sume dos números.

```rust
fn make_adder() -> impl Fn(i32, i32) -> i32 {
    // Tu código aquí
}
```

### Ejercicio 3: Transformador (4 puntos)

Implementa `make_transformer()` que:
- Si el número es par, lo multiplica por 2
- Si el número es impar, le suma 1

```rust
fn make_transformer() -> impl Fn(i32) -> i32 {
    // Tu código aquí
}
```

### Ejercicio 4: Filtro de Pares (2 puntos)

Implementa `make_even_filter()` que retorne un predicado para filtrar números pares.

```rust
fn make_even_filter() -> impl Fn(&&i32) -> bool {
    // Tu código aquí
}
```

### Ejercicio 5: Factory de Multiplicadores (3 puntos)

Implementa `make_multiplier(factor)` que capture el factor y retorne un closure multiplicador.

```rust
fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    // Tu código aquí - usa 'move'
}
```

## 🧪 Tests

```bash
cargo test
```

## 💡 Pistas

1. **Sintaxis de closure**: `|args| expresion`
2. **Múltiples líneas**: `|args| { ... }`
3. **Captura por valor**: usa `move` antes de `|`
4. **`impl Fn`**: permite retornar closures

## ✅ Verificación

```bash
cargo run
cargo test
cargo clippy
```

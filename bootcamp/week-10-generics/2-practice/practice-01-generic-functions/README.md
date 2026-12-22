# Práctica 01: Funciones Genéricas

## 🎯 Objetivo

Dominar la sintaxis y uso de funciones genéricas en Rust, incluyendo:

- Definición de parámetros de tipo genérico
- Uso de trait bounds básicos
- Inferencia de tipos

## 📚 Conceptos Clave

### Sintaxis Básica

```rust
fn name<T>(parametro: T) -> T {
    parametro
}
```

### Con Trait Bounds

```rust
fn comparar<T: PartialOrd>(a: T, b: T) -> bool {
    a > b
}
```

## 📝 Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Función Identidad

Implementa una función que devuelve el mismo valor que recibe.

```rust
fn identity<T>(value: T) -> T
```

**Dificultad**: ⭐

---

### Ejercicio 2: Intercambiar Valores

Implementa una función que intercambia dos valores.

```rust
fn swap<T>(a: T, b: T) -> (T, T)
```

**Dificultad**: ⭐

---

### Ejercicio 3: Mayor de Dos

Implementa una función que devuelve el mayor de dos valores.

```rust
fn larger<T: PartialOrd>(a: T, b: T) -> T
```

**Pista**: Usa el operador `>` para comparar.

**Dificultad**: ⭐⭐

---

### Ejercicio 4: Primer Elemento

Implementa una función que devuelve el primer elemento de un slice.

```rust
fn first<T: Clone>(elements: &[T]) -> Option<T>
```

**Pista**: Los slices tienen un método que ya devuelve `Option<&T>`.

**Dificultad**: ⭐⭐

---

### Ejercicio 5: Contar Elementos

Implementa una función que cuenta los elementos de un slice.

```rust
fn count<T>(elements: &[T]) -> usize
```

**Dificultad**: ⭐

## 🧪 Ejecución

```bash
# Ejecutar el programa
cargo run

# Ejecutar tests
cargo test

# Ver tests con output
cargo test -- --nocapture
```

## ✅ Criterios de Éxito

- [ ] Todos los tests pasan
- [ ] No hay warnings de compilación
- [ ] El código usa genéricos correctamente
- [ ] Se entiende cuándo usar trait bounds

## 💡 Tips

1. **Sin bounds**: Si solo necesitas pasar el valor, no necesitas traits
2. **Clone**: Necesario cuando quieres duplicar un valor
3. **PartialOrd**: Necesario para comparaciones (<, >, <=, >=)
4. **Copy vs Clone**: `Copy` es implícito, `Clone` es explícito

## 🔗 Recursos

- [The Rust Book - Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Rust by Example - Generics](https://doc.rust-lang.org/rust-by-example/generics.html)

# Práctica 04: Ownership en Funciones

## 🎯 Objetivo

Diseñar funciones que manejen ownership correctamente.

## 📋 Ejercicios

### Ejercicio 1: Elegir la Firma Correcta

Para cada descripción, elige la firma de función correcta:

1. **Contar palabras** en un texto (sin modificar)
2. **Ordenar** un vector in-place
3. **Concatenar** dos strings en uno nuevo
4. **Vaciar** un vector y retornar sus elementos

Opciones:
- `fn f(x: T) -> Y`
- `fn f(x: &T) -> Y`
- `fn f(x: &mut T)`

### Ejercicio 2: Implementar Funciones

Decide primero qué va en cada `???`. Después compara con las firmas de `src/main.rs`, explica por qué
cada una recibe `T`, `&T` o `&mut T`, y escribe el cuerpo.

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

```rust
// a) Contar caracteres (solo lectura)
fn count_characters(???) -> usize

// b) Convertir a mayúsculas (modificar in-place)
fn to_uppercase(???)

// c) Crear saludo (retornar nuevo String)
fn create_greeting(name: ???) -> String

// d) Tomar primer elemento (consumir vector)
fn take_first(???) -> Option<T>
```

### Ejercicio 3: Refactorizar

Este código usa `.clone()` innecesariamente. Refactorízalo:

```rust
fn process_data(data: Vec<i32>) -> i32 {
    let copy = data.clone();
    let sum: i32 = copy.iter().sum();
    let max = copy.iter().max().unwrap_or(&0);
    sum + max
}

fn main() {
    let my_data = vec![1, 2, 3, 4, 5];
    let result = process_data(my_data.clone());
    println!("Datos: {:?}", my_data);
    println!("Resultado: {}", result);
}
```

### Ejercicio 4: Funciones de Inventario

Un inventario es un `Vec<String>`. Elige cómo recibe cada función sus datos (`T`, `&T` o `&mut T`):

```rust
// Agregar item
fn add_item(items: ???, item: ???)

// Buscar item
fn contains_item(items: ???, item: ???) -> bool

// Quitar item
fn remove_item(items: ???, item: ???) -> bool

// Convertir en texto y consumir el inventario
fn into_report(items: ???) -> String
```

---

## ✅ Criterios de Éxito

- [ ] Eliges `&T`, `&mut T`, o `T` apropiadamente
- [ ] No usas `.clone()` innecesariamente
- [ ] Tus funciones son flexibles (aceptan `&str` cuando es posible)
- [ ] El código compila sin warnings de clippy

---

## 💡 Reglas Generales

| Necesidad | Usar |
|-----------|------|
| Solo leer | `&T` o `&str` |
| Modificar | `&mut T` |
| Consumir/transformar | `T` |
| Crear nuevo | `-> T` |

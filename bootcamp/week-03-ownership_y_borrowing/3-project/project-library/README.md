# 📚 Proyecto: Sistema de Biblioteca

## 🎯 Objetivo

Implementar un sistema de gestión de biblioteca que modele el concepto de **préstamo (borrowing)** de forma real - cuando prestas un libro, ¡ya no lo tienes!

## 📋 Descripción

Crearás un sistema donde:
- La biblioteca tiene una colección de libros
- Los usuarios pueden **tomar prestados** libros
- Mientras un libro está prestado, no está disponible
- Los usuarios pueden **devolver** libros

## 🏗️ Estructura

Los datos se guardan con tipos que ya conoces, sin structs (llegan en la Semana 04):

```rust
let mut available: Vec<String> = Vec::new();          // títulos disponibles
let mut loaned: Vec<(String, String)> = Vec::new();   // (título, usuario)
```

Cada operación es una función:

```rust
fn add_book(available: &mut Vec<String>, title: String)
fn is_available(available: &[String], title: &str) -> bool
fn loan_book(available: &mut Vec<String>, loaned: &mut Vec<(String, String)>, title: &str, user: &str) -> bool
fn return_book(available: &mut Vec<String>, loaned: &mut Vec<(String, String)>, title: &str) -> bool
fn count_loans_of(loaned: &[(String, String)], user: &str) -> usize
```

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

## 📝 Funcionalidades Requeridas

### Nivel Básico ⭐

1. **Crear biblioteca** con algunos libros
2. **Listar libros disponibles** (referencia inmutable)
3. **Prestar libro** (mover libro de disponibles a prestados)
4. **Devolver libro** (mover libro de prestados a disponibles)

### Nivel Intermedio ⭐⭐

5. **Comprobar si un libro está disponible** (referencia)
6. **Ver libros prestados** con nombre del usuario
7. **Contar libros** prestados a un usuario

### Nivel Avanzado ⭐⭐⭐

8. **Historial de préstamos** por usuario
9. **Reservar libro** que está prestado
10. **Límite de libros** por usuario

## 🎨 Ejemplo de Uso

```rust
fn main() {
    let mut available: Vec<String> = Vec::new();
    let mut loaned: Vec<(String, String)> = Vec::new();

    let title = String::from("The C Programming Language");
    add_book(&mut available, title);
    // title ya no es válido: se movió a la biblioteca

    // Prestar: el libro se mueve de available a loaned
    if loan_book(&mut available, &mut loaned, "The C Programming Language", "Ana") {
        println!("Prestado a Ana");
    }
    println!("¿Disponible? {}", is_available(&available, "The C Programming Language"));

    // Devolver: el libro vuelve a available
    return_book(&mut available, &mut loaned, "The C Programming Language");
}
```

## ✅ Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Usa `&[T]` o `&str` para lectura | 20 |
| Usa `&mut Vec<T>` para modificación | 20 |
| No usa `.clone()` innecesariamente | 15 |
| Los casos inválidos devuelven `false` | 15 |
| Tests que verifican ownership | 15 |
| Código limpio y documentado | 15 |

## 💡 Pistas

1. Un libro **se mueve** cuando se presta (no se clona)
2. Usa `Vec::remove()` y `Vec::push()` para mover entre colecciones
3. Recorre con `for i in 0..vec.len()` para encontrar el índice
4. `let (libro, usuario) = tupla;` desarma una tupla y te da el ownership de cada parte

## 🚀 Extensiones Opcionales

- Añadir fechas de préstamo
- Multas por devolución tardía
- Persistencia en archivo JSON

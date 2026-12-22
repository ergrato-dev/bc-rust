# Práctica 03: RefCell - Interior Mutability

## 🎯 Objetivos

- Usar `RefCell<T>` para mutabilidad interior
- Combinar `Rc<RefCell<T>>` para datos mutables compartidos
- Manejar errores de borrowing en runtime

## 📋 Ejercicios

### Ejercicio 1: RefCell Básico

`append_all` modifica el vector aunque recibe `&RefCell`. `try_push` devuelve `false` en lugar de causar un panic cuando los datos ya están prestados:

```rust
fn append_all(data: &RefCell<Vec<i32>>, values: &[i32])
fn try_push(data: &RefCell<Vec<i32>>, value: i32) -> bool
```

### Ejercicio 2: Contador Compartido

Implementa `new`, `increment` y `get_value` de un contador que varias referencias pueden modificar:

```rust
let counter = Counter::new("Principal");
let ref1 = Rc::clone(&counter);

Counter::increment(&ref1);
Counter::increment(&counter);
```

### Ejercicio 3: Cache con Interior Mutability

Implementa una calculadora con cache interno. `expensive_calculate` recibe `&self` y aun así guarda el resultado:

```rust
struct Calculator {
    cache: RefCell<Option<i32>>,
    base: i32,
}
```

## 🔧 Ejecución

```bash
# Ejecutar
cargo run -p practice-03-refcell

# Ejecutar tests
cargo test -p practice-03-refcell
```

## ⚠️ Cuidado con Panic

RefCell puede causar panic en runtime:

```rust
let cell = RefCell::new(5);
let r1 = cell.borrow();
let r2 = cell.borrow_mut(); // PANIC!
```

Usa `try_borrow_mut()` para evitar panic:

```rust
match cell.try_borrow_mut() {
    Ok(mut r) => *r = 10,
    Err(e) => println!("Error: {}", e),
}
```

## 💡 Pistas

1. **borrow()** retorna `Ref<T>` (inmutable)
2. **borrow_mut()** retorna `RefMut<T>` (mutable)
3. Los borrows se liberan cuando salen de scope

## 📚 Recursos

- [RefCell en The Rust Book](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [Teoría: RefCell](../../1-theory/03-refcell.md)

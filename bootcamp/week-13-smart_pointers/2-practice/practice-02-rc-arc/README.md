# Práctica 02: Rc y Arc - Reference Counting

## 🎯 Objetivos

- Compartir datos entre múltiples propietarios con `Rc<T>`
- Usar `Arc<T>` para contextos multi-thread
- Entender `strong_count` y `weak_count`

## 📋 Ejercicios

### Ejercicio 1: Rc Básico

`share` devuelve `n` punteros al mismo vector. Al soltarlos, el contador vuelve a 1:

```rust
fn share(data: &Rc<Vec<i32>>, n: usize) -> Vec<Rc<Vec<i32>>>
```

### Ejercicio 2: Grafo con Nodos Compartidos

Implementa `Node::new` y `Node::connect`. Varios nodos pueden apuntar al mismo destino:

```rust
struct Node {
    name: String,
    connections: Vec<Rc<Node>>,
}
```

`connect` devuelve `false` si el nodo de origen ya tiene más de un dueño: `Rc` no permite mutar datos compartidos. La práctica 03 resuelve ese caso con `RefCell`.

### Ejercicio 3: Arc en Multi-threading

`sum_in_threads` lanza varios threads que leen los mismos datos y devuelve el resultado de cada uno:

```rust
fn sum_in_threads(data: &Arc<Vec<i32>>, threads: usize) -> Vec<i32>
```

## 🔧 Ejecución

```bash
# Ejecutar
cargo run -p practice-02-rc-arc

# Ejecutar tests
cargo test -p practice-02-rc-arc
```

## ✅ Tests Esperados

- `test_share_increments_count`: Clonar incrementa el contador y no copia los datos
- `test_drop_decrements_count`: Drop decrementa el contador
- `test_node_creation`: El nodo se crea sin conexiones
- `test_shared_node`: Varios nodos comparten destino
- `test_connect_keeps_previous_connections`: Conectar no borra lo anterior
- `test_connect_rejects_shared_node`: No se muta un nodo compartido
- `test_arc_across_threads`: Arc funciona entre threads

## 💡 Pistas

1. **Rc::clone** no clona los datos, solo incrementa el contador
2. **Arc** es como Rc pero thread-safe (más lento)
3. Usa `Rc::strong_count()` para ver cuántas referencias existen

## ⚠️ Errores Comunes

```rust
// ❌ Rc no es Send - no se puede usar en threads
let rc = Rc::new(5);
thread::spawn(move || println!("{}", rc)); // Error!

// ✅ Usar Arc para threads
let arc = Arc::new(5);
thread::spawn(move || println!("{}", arc)); // OK
```

## 📚 Recursos

- [Rc en The Rust Book](https://doc.rust-lang.org/book/ch15-04-rc.html)
- [Teoría: Rc y Arc](../../1-theory/02-rc-arc.md)

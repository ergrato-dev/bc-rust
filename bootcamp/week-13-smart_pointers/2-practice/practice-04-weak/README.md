# Práctica 04: Weak - Rompiendo Ciclos

## 🎯 Objetivos

- Usar `Weak<T>` para referencias no-owning
- Romper ciclos de referencia
- Implementar estructuras padre-hijo

## 📋 Ejercicios

### Ejercicio 1: Weak Básico

`describe` devuelve `"vivo: 42"` o `"eliminado"` según lo que responda `upgrade()`:

```rust
fn describe(weak: &Weak<i32>) -> String
```

### Ejercicio 2: Árbol con Parent

Implementa `add_child` y `get_parent` en un árbol donde los hijos conocen a su padre:

```rust
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,      // Weak
    children: RefCell<Vec<Rc<Node>>>, // Strong
}
```

### Ejercicio 3: Observer Pattern

Implementa `subscribe`, `notify` y `cleanup_dead`. El publicador no mantiene vivos a sus observadores:

```rust
struct Publisher {
    observers: RefCell<Vec<Weak<Observer>>>,
    value: RefCell<String>,
}
```

`notify` devuelve cuántos observadores siguen vivos y cuántos se eliminaron.

## 🔧 Ejecución

```bash
# Ejecutar
cargo run -p practice-04-weak

# Ejecutar tests
cargo test -p practice-04-weak
```

## 💡 Strong vs Weak

| Tipo   | Cuenta para Drop | upgrade() |
|--------|------------------|-----------|
| Strong | ✅ Sí            | N/A       |
| Weak   | ❌ No            | → Option  |

## ⚠️ Cuándo usar Weak

- ✅ Referencias al padre (evita ciclos)
- ✅ Caches que no deben prevenir cleanup
- ✅ Observadores que pueden desaparecer

## 📚 Recursos

- [Weak en The Rust Book](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
- [Teoría: Patrones](../../1-theory/05-patrones.md)

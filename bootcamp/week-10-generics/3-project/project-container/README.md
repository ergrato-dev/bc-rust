# Proyecto: Biblioteca de Contenedores Genéricos

## 📋 Descripción

En este proyecto crearás una biblioteca de contenedores genéricos reutilizables,
aplicando todos los conceptos de genéricos aprendidos en la semana.

Implementarás cuatro estructuras de datos fundamentales:

1. **Cola (Queue)** - FIFO (First In, First Out)
2. **Deque** - Cola de doble extremo
3. **Contenedor con Límite** - Capacidad máxima fija
4. **Caché LRU simplificado** - Least Recently Used

## 🎯 Objetivos de Aprendizaje

- Diseñar APIs genéricas idiomáticas
- Aplicar trait bounds apropiados
- Usar const generics para tamaños fijos
- Implementar traits estándar (Default, Debug, Clone, etc.)
- Escribir tests exhaustivos

## 📁 Estructura del Proyecto

```
project-container/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs          # Demo de uso
│   ├── lib.rs           # Módulo raíz
│   ├── queue.rs          # Cola genérica
│   ├── deque.rs         # Deque genérica
│   ├── bounded.rs      # Contenedor con límite
│   └── cache.rs         # Caché LRU
└── tests/
    └── integration.rs   # Tests de integración
```

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
`Queue` ya está resuelta como ejemplo. Sigue con `Deque`, `Bounded` y `Cache`, en ese orden.

## 📝 Requisitos por Componente

### 1. Queue<T> - Cola FIFO (ya resuelta, como ejemplo)

```rust
pub struct Queue<T> { ... }

impl<T> Queue<T> {
    pub fn new() -> Self;
    pub fn enqueue(&mut self, value: T);
    pub fn dequeue(&mut self) -> Option<T>;
    pub fn front(&self) -> Option<&T>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

**Traits a implementar**: `Default`, `Debug` (donde T: Debug)

---

### 2. Deque<T> - Double-Ended Queue

```rust
pub struct Deque<T> { ... }

impl<T> Deque<T> {
    pub fn new() -> Self;
    pub fn push_front(&mut self, value: T);
    pub fn push_back(&mut self, value: T);
    pub fn pop_front(&mut self) -> Option<T>;
    pub fn pop_back(&mut self) -> Option<T>;
    pub fn front(&self) -> Option<&T>;
    pub fn back(&self) -> Option<&T>;
    pub fn len(&self) -> usize;
}
```

**Traits a implementar**: `Default`, `Debug` (donde T: Debug)

---

### 3. Bounded<T, N> - Contenedor con Capacidad Fija

```rust
pub struct Bounded<T, const N: usize> { ... }

impl<T, const N: usize> Bounded<T, N> {
    pub fn new() -> Self;
    pub fn insert(&mut self, value: T) -> Result<(), T>;
    pub fn remove(&mut self) -> Option<T>;
    pub fn len(&self) -> usize;
    pub fn capacity(&self) -> usize;
    pub fn is_full(&self) -> bool;
}
```

**Nota**: `insert` devuelve `Err(value)` si está lleno (devuelve el valor rechazado).

---

### 4. Cache<K, V> - Caché LRU Simplificado

```rust
pub struct Cache<K, V> { ... }

impl<K: Eq + Hash + Clone, V> Cache<K, V> {
    pub fn new(capacity: usize) -> Self;
    pub fn insert(&mut self, key: K, value: V);
    pub fn get(&mut self, key: &K) -> Option<&V>;
    pub fn contains(&self, key: &K) -> bool;
    pub fn len(&self) -> usize;
}
```

**Comportamiento LRU**: Cuando la caché está llena, elimina el elemento menos recientemente usado.

## 🧪 Ejecución

```bash
# Ejecutar demo
cargo run

# Ejecutar todos los tests
cargo test

# Tests con output
cargo test -- --nocapture

# Solo tests de un módulo
cargo test queue::
cargo test deque::
```

## ✅ Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Queue<T> funcional con tests | 20 |
| Deque<T> funcional con tests | 20 |
| Bounded<T, N> con const generics | 25 |
| Cache<K, V> con trait bounds | 25 |
| Código limpio y documentado | 10 |
| **Total** | **100** |

## 💡 Tips de Implementación

### Para Queue y Deque
- Usa `VecDeque` internamente para eficiencia
- O implementa con `Vec` si prefieres más control

### Para Bounded
- `const N: usize` define la capacidad máxima
- Considera usar un `Vec` con verificación manual de tamaño

### Para Cache
- Usa `HashMap` para acceso O(1)
- Usa `Vec` o `VecDeque` para tracking de orden de uso
- Al acceder a un elemento, muévelo al "frente" (más reciente)

## 🔗 Recursos

- [VecDeque Documentation](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)
- [HashMap Documentation](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
- [LRU Cache - Wikipedia](https://en.wikipedia.org/wiki/Cache_replacement_policies#Least_recently_used_(LRU))

## 📅 Entrega

- Todos los tests deben pasar
- Código formateado con `cargo fmt`
- Sin warnings de `cargo clippy`
- Documentación básica con `///` en funciones públicas

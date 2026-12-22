//! Proyecto Final: Sistema de Cache LRU con Smart Pointers
//!
//! Implementa un cache LRU (Least Recently Used) usando:
//! - Rc<T> con campos RefCell<T> para nodos mutables compartidos
//! - Weak<T> para referencias bidireccionales
//! - HashMap para acceso O(1)

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::rc::{Rc, Weak};

fn main() {
    println!("=== Proyecto: Cache LRU ===\n");

    demo_cache_basic();
    demo_cache_with_capacity();
    demo_cache_statistics();

    println!("\n✅ Proyecto completado!");
}

// ============================================================
// ESTRUCTURAS
// ============================================================

/// Nodo de la lista doblemente enlazada
struct Node<K, V> {
    key: K,
    value: V,
    prev: RefCell<Weak<Node<K, V>>>,
    next: RefCell<Option<Rc<Node<K, V>>>>,
}

/// Cache LRU con capacidad limitada
struct LruCache<K, V> {
    capacity: usize,
    map: RefCell<HashMap<K, Rc<Node<K, V>>>>,
    head: RefCell<Option<Rc<Node<K, V>>>>,  // Más reciente
    tail: RefCell<Weak<Node<K, V>>>,        // Menos reciente
    hits: RefCell<usize>,
    misses: RefCell<usize>,
}

impl<K, V> Node<K, V> {
    fn new(key: K, value: V) -> Rc<Self> {
        Rc::new(Node {
            key,
            value,
            prev: RefCell::new(Weak::new()),
            next: RefCell::new(None),
        })
    }
}

impl<K, V> LruCache<K, V>
where
    K: Eq + Hash + Clone + Debug,
    V: Clone + Debug,
{
    /// Crea un nuevo cache con capacidad especificada
    ///
    /// # Panics
    /// Si `capacity` es 0
    fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "la capacidad debe ser mayor que 0");
        LruCache {
            capacity,
            map: RefCell::new(HashMap::new()),
            head: RefCell::new(None),
            tail: RefCell::new(Weak::new()),
            hits: RefCell::new(0),
            misses: RefCell::new(0),
        }
    }

    /// Obtiene un valor del cache
    fn get(&self, key: &K) -> Option<V> {
        todo!("Cuenta hit o miss; en un hit mueve el nodo al frente. Suelta el borrow del mapa antes")
    }

    /// Inserta o actualiza un valor en el cache
    fn put(&self, key: K, value: V) {
        todo!("Si la clave existe, quita el nodo viejo; si está lleno, remove_lru(); luego agrega al frente y al mapa")
    }

    /// Agrega un nodo al frente (más reciente)
    fn add_to_front(&self, node: &Rc<Node<K, V>>) {
        todo!("El nodo nuevo apunta al head actual; en una lista vacía también es el tail")
    }

    /// Remueve un nodo de la lista
    fn remove_node(&self, node: &Rc<Node<K, V>>) {
        todo!("Une prev y next entre sí; actualiza head o tail si era un extremo")
    }

    /// Mueve un nodo al frente
    fn move_to_front(&self, node: &Rc<Node<K, V>>) {
        todo!("Si ya es el head (Rc::ptr_eq) no hagas nada")
    }

    /// Remueve el elemento menos recientemente usado
    fn remove_lru(&self) {
        todo!("Copia el tail a una variable para soltar su borrow; quítalo de la lista y del mapa")
    }

    /// Retorna el número de elementos en el cache
    fn len(&self) -> usize {
        self.map.borrow().len()
    }

    /// Retorna estadísticas del cache
    fn stats(&self) -> (usize, usize, f64) {
        todo!("(hits, misses, porcentaje de hits); sin accesos, 0.0")
    }

    /// Imprime el contenido del cache (del más al menos reciente)
    fn print_cache(&self) {
        print!("Cache [");
        let mut current = self.head.borrow().clone();
        let mut first = true;
        while let Some(node) = current {
            if !first {
                print!(", ");
            }
            print!("{:?}:{:?}", node.key, node.value);
            first = false;
            current = node.next.borrow().clone();
        }
        println!("]");
    }
}

// ============================================================
// DEMOS
// ============================================================

fn demo_cache_basic() {
    println!("--- Demo: Cache Básico ---");
    
    let cache: LruCache<&str, i32> = LruCache::new(3);
    
    cache.put("a", 1);
    cache.put("b", 2);
    cache.put("c", 3);
    
    print!("Después de insertar a, b, c: ");
    cache.print_cache();
    
    // Acceder a 'a' lo mueve al frente
    let _ = cache.get(&"a");
    print!("Después de acceder 'a': ");
    cache.print_cache();
    
    // Insertar 'd' elimina 'b' (LRU)
    cache.put("d", 4);
    print!("Después de insertar 'd': ");
    cache.print_cache();
}

fn demo_cache_with_capacity() {
    println!("\n--- Demo: Cache con Capacidad ---");
    
    let cache: LruCache<i32, String> = LruCache::new(2);
    
    cache.put(1, "uno".to_string());
    cache.put(2, "dos".to_string());
    println!("Capacidad: 2, elementos: {}", cache.len());
    cache.print_cache();
    
    cache.put(3, "tres".to_string());
    println!("Después de insertar 3 (elimina 1):");
    cache.print_cache();
    
    // Verificar que 1 fue eliminado
    match cache.get(&1) {
        Some(_) => println!("1 encontrado"),
        None => println!("1 no encontrado (correcto - fue evicted)"),
    }
}

fn demo_cache_statistics() {
    println!("\n--- Demo: Estadísticas ---");
    
    let cache: LruCache<&str, &str> = LruCache::new(3);
    
    cache.put("user:1", "Alice");
    cache.put("user:2", "Bob");
    cache.put("user:3", "Charlie");
    
    // Simular accesos
    let _ = cache.get(&"user:1"); // hit
    let _ = cache.get(&"user:1"); // hit
    let _ = cache.get(&"user:4"); // miss
    let _ = cache.get(&"user:2"); // hit
    let _ = cache.get(&"user:5"); // miss
    
    let (hits, misses, hit_rate) = cache.stats();
    println!("Hits: {}, Misses: {}, Hit Rate: {:.1}%", hits, misses, hit_rate);
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_put_get() {
        let cache = LruCache::new(3);
        cache.put("a", 1);
        cache.put("b", 2);
        
        assert_eq!(cache.get(&"a"), Some(1));
        assert_eq!(cache.get(&"b"), Some(2));
        assert_eq!(cache.get(&"c"), None);
    }

    #[test]
    fn test_cache_capacity() {
        let cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        cache.put(3, "c"); // Elimina 1
        
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some("b"));
        assert_eq!(cache.get(&3), Some("c"));
    }

    #[test]
    fn test_cache_lru_order() {
        let cache = LruCache::new(3);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("c", 3);
        
        // Acceder a 'a' lo mueve al frente
        let _ = cache.get(&"a");
        
        // Insertar 'd' debería eliminar 'b' (ahora es LRU)
        cache.put("d", 4);
        
        assert_eq!(cache.get(&"b"), None); // Eliminado
        assert_eq!(cache.get(&"a"), Some(1)); // Todavía existe
    }

    #[test]
    fn test_update_moves_to_front() {
        let cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("a", 10); // 'b' queda como LRU
        cache.put("c", 3);

        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"a"), Some(10));
    }

    #[test]
    fn test_evicted_node_is_freed() {
        let cache = LruCache::new(1);
        cache.put("a", 1);
        let node = Rc::downgrade(cache.map.borrow().get("a").unwrap());
        cache.put("b", 2);
        assert!(node.upgrade().is_none()); // sin ciclos: se liberó
    }

    #[test]
    #[should_panic(expected = "capacidad")]
    fn test_zero_capacity() {
        LruCache::<&str, i32>::new(0);
    }

    #[test]
    fn test_cache_update() {
        let cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("a", 10); // Update
        
        assert_eq!(cache.get(&"a"), Some(10));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn test_cache_stats() {
        let cache = LruCache::new(2);
        cache.put("a", 1);
        
        let _ = cache.get(&"a"); // hit
        let _ = cache.get(&"b"); // miss
        let _ = cache.get(&"a"); // hit
        
        let (hits, misses, _) = cache.stats();
        assert_eq!(hits, 2);
        assert_eq!(misses, 1);
    }
}

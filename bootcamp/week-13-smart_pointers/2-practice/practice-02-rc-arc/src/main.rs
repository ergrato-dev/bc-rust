//! Práctica 02: Rc y Arc - Reference Counting
//!
//! En esta práctica aprenderás a:
//! - Compartir datos con múltiples propietarios usando Rc
//! - Usar Arc para contextos multi-thread
//! - Entender strong_count y weak_count

use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn main() {
    println!("=== Práctica 02: Rc y Arc ===\n");

    // Ejercicio 1: Compartir datos con Rc
    println!("--- Ejercicio 1: Rc Básico ---");
    exercise_rc_basic();

    // Ejercicio 2: Grafo con nodos compartidos
    println!("\n--- Ejercicio 2: Grafo con Rc ---");
    exercise_graph();

    // Ejercicio 3: Arc en multi-threading
    println!("\n--- Ejercicio 3: Arc Multi-thread ---");
    exercise_arc();

    println!("\n✅ Todos los ejercicios completados!");
}

// ============================================================
// EJERCICIO 1: Rc Básico
// ============================================================

/// Devuelve `n` punteros nuevos al mismo vector
fn share(data: &Rc<Vec<i32>>, n: usize) -> Vec<Rc<Vec<i32>>> {
    todo!("Rc::clone n veces: se copia el puntero, no el Vec")
}

fn exercise_rc_basic() {
    let data = Rc::new(vec![1, 2, 3, 4, 5]);
    println!("Datos originales: {:?}", data);
    println!("Strong count inicial: {}", Rc::strong_count(&data));

    let clones = share(&data, 2);
    println!("Strong count después de clones: {}", Rc::strong_count(&data));

    drop(clones);
    println!("Strong count después de drop: {}", Rc::strong_count(&data));
}

// ============================================================
// EJERCICIO 2: Grafo con Nodos Compartidos
// ============================================================

#[derive(Debug)]
struct Node {
    name: String,
    connections: Vec<Rc<Node>>,
}

impl Node {
    fn new(name: &str) -> Rc<Self> {
        todo!("Nodo sin conexiones, envuelto en Rc")
    }
    
    /// Agrega una conexión a `node`. Un Rc solo permite mutar su contenido
    /// mientras tiene un único dueño: si `node` ya está compartido, devuelve
    /// `false` y no cambia nada.
    fn connect(node: &mut Rc<Node>, dest: &Rc<Node>) -> bool {
        todo!("Rc::get_mut devuelve None si el nodo está compartido")
    }
}

fn exercise_graph() {
    let mut a = Node::new("A");
    let mut d = Node::new("D");
    let b = Node::new("B");
    let c = Node::new("C");

    // A -> B, A -> C y D -> B
    Node::connect(&mut a, &b);
    Node::connect(&mut a, &c);
    Node::connect(&mut d, &b);

    let names: Vec<&str> = a.connections.iter().map(|n| n.name.as_str()).collect();
    println!("A conecta con: {:?}", names);
    println!("Nodo B strong_count: {}", Rc::strong_count(&b));
}

// ============================================================
// EJERCICIO 3: Arc en Multi-threading
// ============================================================

/// Lanza `threads` threads. Cada uno suma los datos compartidos y devuelve
/// su resultado al hacer join.
fn sum_in_threads(data: &Arc<Vec<i32>>, threads: usize) -> Vec<i32> {
    todo!("Un Arc::clone por thread, spawn con move y join")
}

fn exercise_arc() {
    let data = Arc::new(vec![1, 2, 3, 4, 5]);
    println!("Datos: {:?}", data);

    println!("Resultados de threads: {:?}", sum_in_threads(&data, 3));
    println!("Arc strong_count final: {}", Arc::strong_count(&data));
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_share_increments_count() {
        let data = Rc::new(vec![1, 2, 3]);
        let clones = share(&data, 2);

        assert_eq!(clones.len(), 2);
        assert_eq!(Rc::strong_count(&data), 3);
        // Mismo dato en el heap, no una copia
        assert!(clones.iter().all(|c| Rc::ptr_eq(c, &data)));
    }

    #[test]
    fn test_drop_decrements_count() {
        let data = Rc::new(vec![1]);
        let clones = share(&data, 2);
        drop(clones);
        assert_eq!(Rc::strong_count(&data), 1);
    }

    #[test]
    fn test_node_creation() {
        let node = Node::new("Test");
        assert_eq!(node.name, "Test");
        assert!(node.connections.is_empty());
        assert_eq!(Rc::strong_count(&node), 1);
    }

    #[test]
    fn test_shared_node() {
        let mut a = Node::new("A");
        let mut d = Node::new("D");
        let b = Node::new("B");

        assert!(Node::connect(&mut a, &b));
        assert!(Node::connect(&mut d, &b));

        assert_eq!(Rc::strong_count(&b), 3);
        assert!(Rc::ptr_eq(&a.connections[0], &d.connections[0]));
    }

    #[test]
    fn test_connect_keeps_previous_connections() {
        let mut a = Node::new("A");
        Node::connect(&mut a, &Node::new("B"));
        Node::connect(&mut a, &Node::new("C"));
        assert_eq!(a.connections.len(), 2);
        assert_eq!(a.name, "A");
    }

    #[test]
    fn test_connect_rejects_shared_node() {
        let mut a = Node::new("A");
        let _other = Rc::clone(&a);
        assert!(!Node::connect(&mut a, &Node::new("B")));
        assert!(a.connections.is_empty());
    }

    #[test]
    fn test_arc_across_threads() {
        let data = Arc::new(vec![1, 2, 3]);
        assert_eq!(sum_in_threads(&data, 4), vec![6; 4]);
        // Los threads terminaron y soltaron sus clones
        assert_eq!(Arc::strong_count(&data), 1);
    }
}

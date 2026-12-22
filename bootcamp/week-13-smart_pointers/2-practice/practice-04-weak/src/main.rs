//! Práctica 04: Weak - Rompiendo Ciclos
//!
//! En esta práctica aprenderás a:
//! - Usar Weak<T> para referencias no-owning
//! - Romper ciclos de referencia
//! - Implementar estructuras padre-hijo

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn main() {
    println!("=== Práctica 04: Weak ===\n");

    // Ejercicio 1: Weak básico
    println!("--- Ejercicio 1: Weak Básico ---");
    exercise_weak_basic();

    // Ejercicio 2: Árbol con parent
    println!("\n--- Ejercicio 2: Árbol con Parent ---");
    exercise_tree();

    // Ejercicio 3: Observer pattern
    println!("\n--- Ejercicio 3: Observer Pattern ---");
    exercise_observer();

    println!("\n✅ Todos los ejercicios completados!");
}

// ============================================================
// EJERCICIO 1: Weak Básico
// ============================================================

/// Devuelve "vivo: <valor>" o "eliminado"
fn describe(weak: &Weak<i32>) -> String {
    todo!("upgrade() devuelve Option<Rc<i32>>")
}

fn exercise_weak_basic() {
    let strong_ref = Rc::new(42);
    let weak_ref = Rc::downgrade(&strong_ref);

    println!("Strong count: {}", Rc::strong_count(&strong_ref));
    println!("Weak count: {}", Rc::weak_count(&strong_ref));
    println!("Antes del drop: {}", describe(&weak_ref));

    drop(strong_ref);
    println!("Después del drop: {}", describe(&weak_ref));
}

// ============================================================
// EJERCICIO 2: Árbol con Referencias al Padre
// ============================================================

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,           // Weak para evitar ciclo
    children: RefCell<Vec<Rc<Node>>>,       // Strong para los hijos
}

impl Node {
    fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }
    
    fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
        todo!("El padre guarda un Rc del hijo; el hijo, un Weak del padre")
    }
    
    fn get_parent(&self) -> Option<Rc<Node>> {
        todo!("Convierte el Weak en Option<Rc<Node>>")
    }
}

fn exercise_tree() {
    let root = Node::new(1);
    let child1 = Node::new(2);
    let child2 = Node::new(3);
    let grandchild = Node::new(4);
    
    Node::add_child(&root, &child1);
    Node::add_child(&root, &child2);
    Node::add_child(&child1, &grandchild);
    
    println!("Raíz: {}", root.value);
    println!("  Hijos: {:?}", root.children.borrow().iter().map(|n| n.value).collect::<Vec<_>>());
    
    // Verificar referencia al padre
    if let Some(parent) = grandchild.get_parent() {
        println!("Padre de grandchild (4): {}", parent.value);
    }
    
    // Verificar counts
    println!("\nReference counts:");
    println!("  root - strong: {}, weak: {}", 
             Rc::strong_count(&root), Rc::weak_count(&root));
    println!("  child1 - strong: {}, weak: {}", 
             Rc::strong_count(&child1), Rc::weak_count(&child1));
}

// ============================================================
// EJERCICIO 3: Observer Pattern (Simplificado)
// ============================================================

struct Publisher {
    observers: RefCell<Vec<Weak<Observer>>>,
    value: RefCell<String>,
}

struct Observer {
    name: String,
}

impl Publisher {
    fn new() -> Self {
        Publisher {
            observers: RefCell::new(Vec::new()),
            value: RefCell::new(String::new()),
        }
    }
    
    fn subscribe(&self, obs: &Rc<Observer>) {
        todo!("Guarda un Weak, no un Rc")
    }
    
    /// Guarda el mensaje, lo muestra por cada observador vivo y devuelve
    /// (vivos, eliminados)
    fn notify(&self, message: &str) -> (usize, usize) {
        todo!("Guarda el mensaje, recorre los observadores y cuenta los vivos")
    }

    fn cleanup_dead(&self) {
        todo!("Vec::retain con los que aún existen")
    }
}

impl Observer {
    fn new(name: &str) -> Rc<Self> {
        Rc::new(Observer {
            name: name.to_string(),
        })
    }
}

fn exercise_observer() {
    let publisher = Publisher::new();
    
    let obs1 = Observer::new("Alice");
    let obs2 = Observer::new("Bob");
    
    publisher.subscribe(&obs1);
    publisher.subscribe(&obs2);
    
    println!("Notificación 1:");
    let (alive, dead) = publisher.notify("Hola a todos");
    println!("  Observadores: {alive} vivos, {dead} eliminados");
    
    // Eliminar un observador
    drop(obs2);
    
    println!("\nNotificación 2 (después de drop obs2):");
    let (alive, dead) = publisher.notify("Solo Alice recibirá esto");
    println!("  Observadores: {alive} vivos, {dead} eliminados");
    
    // Limpiar observadores muertos
    publisher.cleanup_dead();
    println!("\nDespués de limpiar: {} observadores", 
             publisher.observers.borrow().len());
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weak_upgrade() {
        let rc = Rc::new(100);
        let weak = Rc::downgrade(&rc);

        assert_eq!(describe(&weak), "vivo: 100");
        drop(rc);
        assert_eq!(describe(&weak), "eliminado");
    }

    #[test]
    fn test_tree_parent() {
        let root = Node::new(1);
        let child = Node::new(2);
        
        Node::add_child(&root, &child);
        
        let parent = child.get_parent();
        assert!(parent.is_some());
        assert_eq!(parent.unwrap().value, 1);
    }

    #[test]
    fn test_tree_no_memory_leak() {
        let root = Node::new(1);
        let child = Node::new(2);
        
        Node::add_child(&root, &child);
        
        // root tiene 1 strong ref (la variable local)
        assert_eq!(Rc::strong_count(&root), 1);
        
        // child tiene 2 strong refs (variable local + children del parent)
        assert_eq!(Rc::strong_count(&child), 2);
        
        // root tiene 1 weak ref (del child)
        assert_eq!(Rc::weak_count(&root), 1);
    }

    #[test]
    fn test_notify_counts() {
        let publisher = Publisher::new();
        let alice = Observer::new("Alice");
        let bob = Observer::new("Bob");
        publisher.subscribe(&alice);
        publisher.subscribe(&bob);

        drop(bob);
        assert_eq!(publisher.notify("hola"), (1, 1));
        assert_eq!(*publisher.value.borrow(), "hola");
    }

    #[test]
    fn test_observer_cleanup() {
        let pub_ = Publisher::new();
        let obs = Observer::new("Test");
        
        pub_.subscribe(&obs);
        assert_eq!(pub_.observers.borrow().len(), 1);
        
        drop(obs);
        pub_.cleanup_dead();
        assert_eq!(pub_.observers.borrow().len(), 0);
    }
}

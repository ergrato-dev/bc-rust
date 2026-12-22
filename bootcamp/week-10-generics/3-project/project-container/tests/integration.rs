//! Tests de integración para la biblioteca de contenedores

use project_container::{Cache, Queue, Deque, Bounded};

#[test]
fn test_queue_strings() {
    let mut queue: Queue<String> = Queue::new();

    queue.enqueue("primero".to_string());
    queue.enqueue("segundo".to_string());
    queue.enqueue("tercero".to_string());

    assert_eq!(queue.dequeue(), Some("primero".to_string()));
    assert_eq!(queue.dequeue(), Some("segundo".to_string()));
    assert_eq!(queue.dequeue(), Some("tercero".to_string()));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn test_deque_mixed_operations() {
    let mut deque: Deque<i32> = Deque::new();

    // Construir: [1, 2, 3, 4, 5]
    deque.push_back(3);
    deque.push_front(2);
    deque.push_front(1);
    deque.push_back(4);
    deque.push_back(5);

    // Verificar extremos
    assert_eq!(deque.front(), Some(&1));
    assert_eq!(deque.back(), Some(&5));

    // Remover alternando
    assert_eq!(deque.pop_front(), Some(1));
    assert_eq!(deque.pop_back(), Some(5));
    assert_eq!(deque.pop_front(), Some(2));
    assert_eq!(deque.pop_back(), Some(4));
    assert_eq!(deque.pop_front(), Some(3));
    assert!(deque.is_empty());
}

#[test]
fn test_bounded_overflow_handling() {
    let mut container: Bounded<char, 3> = Bounded::new();

    // Llenar el contenedor
    assert!(container.insert('a').is_ok());
    assert!(container.insert('b').is_ok());
    assert!(container.insert('c').is_ok());
    assert!(container.is_full());

    // Intentar insertar cuando está lleno
    let result = container.insert('d');
    assert_eq!(result, Err('d'));

    // Remover uno y volver a intentar
    container.remove();
    assert!(!container.is_full());
    assert!(container.insert('d').is_ok());
}

#[test]
fn test_cache_lru_full() {
    let mut cache: Cache<&str, i32> = Cache::new(3);

    // Insertar tres elementos
    cache.insert("a", 1);
    cache.insert("b", 2);
    cache.insert("c", 3);

    // Orden actual: a, b, c (c es más reciente)

    // Acceder a "a" lo hace más reciente
    // Orden: b, c, a
    cache.get(&"a");

    // Insertar "d" debería eliminar "b" (LRU)
    cache.insert("d", 4);

    assert!(cache.contains(&"a"));
    assert!(!cache.contains(&"b")); // Eliminado
    assert!(cache.contains(&"c"));
    assert!(cache.contains(&"d"));
}

#[test]
fn test_containers_with_custom_structs() {
    #[derive(Debug, Clone, PartialEq)]
    struct Person {
        name: String,
        age: u32,
    }

    let mut queue: Queue<Person> = Queue::new();
    queue.enqueue(Person {
        name: "Ana".to_string(),
        age: 25,
    });
    queue.enqueue(Person {
        name: "Bob".to_string(),
        age: 30,
    });

    let person = queue.dequeue().unwrap();
    assert_eq!(person.name, "Ana");
}

#[test]
fn test_bounded_different_sizes_compile() {
    // Verificar que const generics funciona con diferentes tamaños
    let _tiny: Bounded<u8, 1> = Bounded::new();
    let _small: Bounded<u8, 10> = Bounded::new();
    let _medium: Bounded<u8, 100> = Bounded::new();
    let _large: Bounded<u8, 1000> = Bounded::new();

    assert_eq!(_tiny.capacity(), 1);
    assert_eq!(_small.capacity(), 10);
    assert_eq!(_medium.capacity(), 100);
    assert_eq!(_large.capacity(), 1000);
}

#[test]
fn test_cache_update_value() {
    let mut cache: Cache<i32, &str> = Cache::new(2);

    cache.insert(1, "uno");
    cache.insert(1, "ONE"); // Actualizar

    assert_eq!(cache.get(&1), Some(&"ONE"));
    assert_eq!(cache.len(), 1); // Sigue siendo 1 elemento
}

#[test]
fn test_container_combination() {
    // Cola de deques
    let mut queue_of_deques: Queue<Deque<i32>> = Queue::new();

    let mut deque1 = Deque::new();
    deque1.push_back(1);
    deque1.push_back(2);

    let mut deque2 = Deque::new();
    deque2.push_back(3);
    deque2.push_back(4);

    queue_of_deques.enqueue(deque1);
    queue_of_deques.enqueue(deque2);

    let mut first_deque = queue_of_deques.dequeue().unwrap();
    assert_eq!(first_deque.pop_front(), Some(1));
}

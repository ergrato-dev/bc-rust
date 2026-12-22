//! Tests de integración para la biblioteca de contenedores

use proyecto_contenedor::{Cache, Queue, Deque, Bounded};

#[test]
fn test_cola_strings() {
    let mut cola: Queue<String> = Queue::new();

    cola.enqueue("primero".to_string());
    cola.enqueue("segundo".to_string());
    cola.enqueue("tercero".to_string());

    assert_eq!(cola.dequeue(), Some("primero".to_string()));
    assert_eq!(cola.dequeue(), Some("segundo".to_string()));
    assert_eq!(cola.dequeue(), Some("tercero".to_string()));
    assert_eq!(cola.dequeue(), None);
}

#[test]
fn test_deque_operaciones_mixtas() {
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
fn test_limitado_overflow_handling() {
    let mut contenedor: Bounded<char, 3> = Bounded::new();

    // Llenar el contenedor
    assert!(contenedor.insert('a').is_ok());
    assert!(contenedor.insert('b').is_ok());
    assert!(contenedor.insert('c').is_ok());
    assert!(contenedor.is_full());

    // Intentar insertar cuando está lleno
    let resultado = contenedor.insert('d');
    assert_eq!(resultado, Err('d'));

    // Remover uno y volver a intentar
    contenedor.remove();
    assert!(!contenedor.is_full());
    assert!(contenedor.insert('d').is_ok());
}

#[test]
fn test_cache_lru_completo() {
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
fn test_contenedores_con_structs_custom() {
    #[derive(Debug, Clone, PartialEq)]
    struct Persona {
        nombre: String,
        edad: u32,
    }

    let mut cola: Queue<Persona> = Queue::new();
    cola.enqueue(Persona {
        nombre: "Ana".to_string(),
        edad: 25,
    });
    cola.enqueue(Persona {
        nombre: "Bob".to_string(),
        edad: 30,
    });

    let persona = cola.dequeue().unwrap();
    assert_eq!(persona.nombre, "Ana");
}

#[test]
fn test_limitado_diferentes_tamaños_compilacion() {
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
fn test_cache_actualizar_valor() {
    let mut cache: Cache<i32, &str> = Cache::new(2);

    cache.insert(1, "uno");
    cache.insert(1, "ONE"); // Actualizar

    assert_eq!(cache.get(&1), Some(&"ONE"));
    assert_eq!(cache.len(), 1); // Sigue siendo 1 elemento
}

#[test]
fn test_combinacion_contenedores() {
    // Cola de deques
    let mut cola_de_deques: Queue<Deque<i32>> = Queue::new();

    let mut deque1 = Deque::new();
    deque1.push_back(1);
    deque1.push_back(2);

    let mut deque2 = Deque::new();
    deque2.push_back(3);
    deque2.push_back(4);

    cola_de_deques.enqueue(deque1);
    cola_de_deques.enqueue(deque2);

    let mut primera_deque = cola_de_deques.dequeue().unwrap();
    assert_eq!(primera_deque.pop_front(), Some(1));
}

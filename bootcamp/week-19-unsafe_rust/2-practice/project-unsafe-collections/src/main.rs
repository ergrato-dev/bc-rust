use std::alloc::{self, Layout};
use std::ptr::NonNull;

/// Vector mínimo con gestión manual de memoria.
///
/// Demuestra cómo `std::vec::Vec` gestiona memoria internamente
/// usando el allocator global de Rust.
pub struct RawVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> RawVec<T> {
    /// Crea un `RawVec` vacío sin reservar memoria.
    pub fn new() -> Self {
        // NonNull::dangling() es un puntero válido para 0 elementos
        todo!("Sin reservar memoria. ¿Qué capacidad tiene un RawVec de un tipo de tamaño 0?")
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Reserva espacio para al menos un elemento adicional.
    fn grow(&mut self) {
        todo!("Capacidad 0 pasa a 4; después se duplica con alloc::realloc. Nunca pidas 0 bytes")
    }

    /// Agrega un elemento al final.
    pub fn push(&mut self, value: T) {
        todo!("Crece si hace falta y escribe con ptr.write: la memoria no está inicializada")
    }

    /// Extrae el último elemento.
    pub fn pop(&mut self) -> Option<T> {
        todo!("Lee con ptr.read, que entrega la propiedad del elemento")
    }

    /// Devuelve referencia al elemento en `index`.
    pub fn get(&self, index: usize) -> Option<&T> {
        todo!("None fuera de rango; si no, una referencia al elemento")
    }
}

impl<T> Default for RawVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        // TODO: 1. drop_in_place de cada elemento inicializado
        //       2. dealloc con el mismo Layout, solo si se reservó memoria
        // Aquí no va un todo!(): un panic dentro de drop puede abortar el programa.
    }
}

fn main() {
    let mut v: RawVec<String> = RawVec::new();
    v.push("hola".to_string());
    v.push("mundo".to_string());
    println!("len={}, cap={}", v.len(), v.capacity());
    while let Some(s) = v.pop() {
        println!("popped: {s}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_basic() {
        let mut v: RawVec<i32> = RawVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.len(), 3);
        assert_eq!(v.pop(), Some(3));
        assert_eq!(v.pop(), Some(2));
        assert_eq!(v.pop(), Some(1));
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn grow_automatic() {
        let mut v: RawVec<i32> = RawVec::new();
        for i in 0..20 {
            v.push(i);
        }
        assert_eq!(v.len(), 20);
        assert!(v.capacity() >= 20);
    }

    #[test]
    fn get_out_of_range() {
        let mut v: RawVec<i32> = RawVec::new();
        v.push(42);
        assert_eq!(v.get(0), Some(&42));
        assert_eq!(v.get(1), None);
    }

    #[test]
    fn drop_no_panic() {
        let mut v: RawVec<String> = RawVec::new();
        v.push("test".to_string());
        // Drop implícito al salir del scope — no debe paniquear
    }

    #[test]
    fn empty_vec() {
        let v: RawVec<i32> = RawVec::new();
        assert!(v.is_empty());
        assert_eq!(v.capacity(), 0);
    }

    #[test]
    fn grow_keeps_elements() {
        let mut v = RawVec::new();
        for i in 0..50 {
            v.push(i.to_string());
        }
        for i in 0..50 {
            assert_eq!(v.get(i), Some(&i.to_string()));
        }
    }

    #[test]
    fn drop_runs_once_per_element() {
        use std::rc::Rc;
        let shared = Rc::new(());
        let mut v = RawVec::new();
        for _ in 0..5 {
            v.push(Rc::clone(&shared));
        }
        assert_eq!(Rc::strong_count(&shared), 6);

        drop(v.pop());
        assert_eq!(Rc::strong_count(&shared), 5, "pop entrega la propiedad");

        drop(v);
        assert_eq!(Rc::strong_count(&shared), 1, "Drop libera los que quedan");
    }

    #[test]
    fn zero_sized_types() {
        let mut v = RawVec::new();
        for _ in 0..100 {
            v.push(());
        }
        assert_eq!(v.len(), 100);
        assert_eq!(v.pop(), Some(()));
        assert_eq!(v.get(98), Some(&()));
        assert_eq!(v.get(99), None);
    }
}

//! Práctica 02: Construir con `core` lo que falta de `std`
#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};

/// Contador que una interrupción incrementa y el bucle principal lee.
///
/// Sus métodos reciben `&self`: así puede ser un `static`, sin `Mutex` ni
/// `static mut`.
pub struct TickCounter {
    ticks: AtomicU32,
}

impl TickCounter {
    /// Empieza en 0. Es `const` para poder usarla en un `static`.
    pub const fn new() -> Self {
        TickCounter {
            ticks: AtomicU32::new(0),
        }
    }

    /// Anota un tick. La llama la interrupción.
    pub fn tick(&self) {
        todo!("Suma 1 a {:?}", self.ticks.load(Ordering::Relaxed))
    }

    /// Devuelve los ticks acumulados y vuelve a 0, sin perder ninguno.
    pub fn take(&self) -> u32 {
        todo!("Lee y pon a 0 en una sola operación")
    }
}

impl Default for TickCounter {
    fn default() -> Self {
        Self::new()
    }
}

/// Pila de hasta `N` elementos, guardados dentro del propio struct.
#[derive(Debug)]
pub struct FixedStack<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> FixedStack<T, N> {
    /// Crea una pila vacía.
    pub const fn new() -> Self {
        FixedStack {
            items: [const { None }; N],
            len: 0,
        }
    }

    /// Añade un elemento. Si no cabe, lo devuelve en el error.
    pub fn push(&mut self, item: T) -> Result<(), T> {
        todo!("Busca el hueco; si no hay, devuelve el elemento")
    }

    /// Saca el último elemento añadido.
    pub fn pop(&mut self) -> Option<T> {
        todo!("Saca el último y deja None en su sitio")
    }

    /// Número de elementos.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Indica si no hay elementos.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T, const N: usize> Default for FixedStack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;

    #[test]
    fn take_returns_and_resets() {
        let counter = TickCounter::new();
        counter.tick();
        counter.tick();
        assert_eq!(counter.take(), 2);
        assert_eq!(counter.take(), 0);
    }

    #[test]
    fn no_tick_is_lost() {
        // El hilo hace de interrupción
        static COUNTER: TickCounter = TickCounter::new();
        let isr = std::thread::spawn(|| (0..10_000).for_each(|_| COUNTER.tick()));
        let mut total = 0;
        while !isr.is_finished() {
            total += COUNTER.take();
        }
        isr.join().unwrap();
        assert_eq!(total + COUNTER.take(), 10_000);
    }

    #[test]
    fn stack_is_last_in_first_out() {
        let mut stack = FixedStack::<_, 3>::new();
        assert_eq!(stack.push('a'), Ok(()));
        assert_eq!(stack.push('b'), Ok(()));
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.pop(), Some('b'));
        assert_eq!(stack.pop(), Some('a'));
        assert_eq!(stack.pop(), None);
        assert!(stack.is_empty());
    }

    #[test]
    fn full_stack_gives_the_item_back() {
        // Un tipo sin Copy ni Clone: hay que moverlo
        #[derive(Debug, PartialEq)]
        struct Packet(u8);

        let mut stack = FixedStack::<_, 1>::new();
        stack.push(Packet(1)).unwrap();
        assert_eq!(stack.push(Packet(2)), Err(Packet(2)));
        assert_eq!(stack.pop(), Some(Packet(1)));
    }
}

//! Práctica 03: `Send` y `Sync`
//!
//! `CounterHandle` imita un handle de una librería C: un puntero a memoria que
//! solo se libera con su propia función.

/// Contador al que se accede a través de un puntero.
///
/// Es el único dueño de la memoria apuntada. Como contiene un `*mut`, el
/// compilador lo considera `!Send` y `!Sync`.
pub struct CounterHandle {
    ptr: *mut u64,
}

// TODO (ejercicio 1): los tests no compilan hasta que CounterHandle sea Send.
// Decide si es correcto y escribe el `unsafe impl` con su `// SAFETY:`.

impl CounterHandle {
    pub fn new() -> Self {
        CounterHandle { ptr: Box::into_raw(Box::new(0)) }
    }

    /// Suma `n`. Exige `&mut self`: dos hilos no pueden llamarla a la vez.
    pub fn add(&mut self, n: u64) {
        todo!("Escribe a través de self.ptr")
    }

    pub fn get(&self) -> u64 {
        todo!("Lee a través de self.ptr")
    }
}

impl Default for CounterHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CounterHandle {
    fn drop(&mut self) {
        // TODO (ejercicio 3): recupera el Box con Box::from_raw para liberar la memoria.
        // Aquí no va un todo!(): un panic dentro de drop puede abortar el programa.
    }
}

fn main() {
    let mut counter = CounterHandle::new();
    counter.add(5);
    println!("Contador: {}", counter.get());

    // Ejercicio 4: descomenta esta línea y lee el error. ¿Por qué no debes
    // "arreglarlo" con un `unsafe impl Send` para un tipo que contenga un Rc?
    // let rc = std::rc::Rc::new(1); std::thread::spawn(move || println!("{rc}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::thread;

    #[test]
    fn moves_to_another_thread() {
        let mut counter = CounterHandle::new();
        let counter = thread::spawn(move || {
            counter.add(3);
            counter
        })
        .join()
        .unwrap();
        assert_eq!(counter.get(), 3);
    }

    #[test]
    fn shared_with_mutex() {
        // Mutex<T> es Sync si T es Send: aquí no hace falta que T sea Sync
        let counter = Arc::new(Mutex::new(CounterHandle::new()));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let counter = Arc::clone(&counter);
                thread::spawn(move || {
                    for _ in 0..100 {
                        counter.lock().unwrap().add(1);
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(counter.lock().unwrap().get(), 400);
    }
}

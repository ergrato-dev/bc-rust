//! Práctica 03: Un struct de Rust como clase de JavaScript
//!
//! El código inicial solo se puede usar desde Rust.

/// Contador con estado. Desde JavaScript:
///
/// ```javascript
/// const counter = new Counter(5);
/// counter.increment();
/// console.log(counter.value); // 6: es una propiedad, no un método
/// ```
// TODO: exporta el struct
pub struct Counter {
    initial: i32,
    value: i32,
}

// TODO: exporta los métodos
impl Counter {
    /// Crea un contador que empieza en `initial`.
    // TODO: que JavaScript lo use con `new Counter(5)`
    pub fn new(initial: i32) -> Counter {
        Counter {
            initial,
            value: initial,
        }
    }

    /// Valor actual.
    // TODO: que JavaScript lo lea como propiedad
    pub fn value(&self) -> i32 {
        self.value
    }

    /// Suma 1.
    pub fn increment(&mut self) {
        todo!("Suma 1")
    }

    /// Suma `n`, que puede ser negativo.
    pub fn add(&mut self, n: i32) {
        todo!("Suma n")
    }

    /// Vuelve al valor inicial.
    pub fn reset(&mut self) {
        todo!("Recupera el valor inicial")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_from_the_initial_value() {
        let mut counter = Counter::new(5);
        counter.increment();
        counter.increment();
        assert_eq!(counter.value(), 7);
    }

    #[test]
    fn adds_negative_numbers() {
        let mut counter = Counter::new(5);
        counter.add(-8);
        assert_eq!(counter.value(), -3);
    }

    #[test]
    fn resets_to_the_initial_value() {
        let mut counter = Counter::new(5);
        counter.add(10);
        counter.reset();
        assert_eq!(counter.value(), 5);
    }
}

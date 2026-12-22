use wasm_bindgen::prelude::*;

/// Contador con estado expuesto a JavaScript.
///
/// Accesible desde JS como:
/// ```javascript
/// const c = new Counter(0);
/// c.increment();
/// console.log(c.value()); // 1
/// ```
#[wasm_bindgen]
pub struct Counter {
    value: i32,
}

#[wasm_bindgen]
impl Counter {
    /// Crea un contador con valor inicial.
    #[wasm_bindgen(constructor)]
    pub fn new(initial: i32) -> Counter {
        Counter { value: initial }
    }

    /// Retorna el valor actual.
    pub fn value(&self) -> i32 {
        self.value
    }

    /// Incrementa el contador en 1.
    pub fn increment(&mut self) {
        self.value += 1;
    }

    /// Decrementa el contador en 1.
    pub fn decrement(&mut self) {
        self.value -= 1;
    }

    /// Resetea el contador a 0.
    pub fn reset(&mut self) {
        self.value = 0;
    }

    /// Suma un valor al contador.
    pub fn add(&mut self, n: i32) {
        self.value += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_increments() {
        let mut c = Counter::new(0);
        c.increment();
        c.increment();
        assert_eq!(c.value(), 2);
    }

    #[test]
    fn counter_resets() {
        let mut c = Counter::new(10);
        c.reset();
        assert_eq!(c.value(), 0);
    }

    #[test]
    fn counter_adds() {
        let mut c = Counter::new(5);
        c.add(3);
        assert_eq!(c.value(), 8);
    }
}

use wasm_bindgen::prelude::*;

/// Calculadora con estado persistente accesible desde JavaScript.
#[wasm_bindgen]
pub struct Calculator {
    accumulator: f64,
    history: Vec<String>,
}

#[wasm_bindgen]
impl Calculator {
    /// Crea una nueva calculadora con el acumulador en 0.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator {
            accumulator: 0.0,
            history: Vec::new(),
        }
    }

    /// Retorna el valor actual del acumulador.
    pub fn value(&self) -> f64 {
        self.accumulator
    }

    /// Suma al acumulador.
    pub fn add(&mut self, n: f64) -> f64 {
        self.history.push(format!("+ {n}"));
        self.accumulator += n;
        self.accumulator
    }

    /// Resta al acumulador.
    pub fn subtract(&mut self, n: f64) -> f64 {
        self.history.push(format!("- {n}"));
        self.accumulator -= n;
        self.accumulator
    }

    /// Multiplica el acumulador.
    pub fn multiply(&mut self, n: f64) -> f64 {
        self.history.push(format!("* {n}"));
        self.accumulator *= n;
        self.accumulator
    }

    /// Divide el acumulador. Retorna `NaN` si el divisor es 0.
    pub fn divide(&mut self, n: f64) -> f64 {
        if n == 0.0 {
            return f64::NAN;
        }
        self.history.push(format!("/ {n}"));
        self.accumulator /= n;
        self.accumulator
    }

    /// Resetea el acumulador y el historial a 0.
    pub fn reset(&mut self) {
        self.accumulator = 0.0;
        self.history.clear();
    }

    /// Retorna el número de operaciones realizadas.
    pub fn operation_count(&self) -> u32 {
        self.history.len() as u32
    }
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

/// Calcula la raíz cuadrada de un número.
#[wasm_bindgen]
pub fn square_root(n: f64) -> f64 {
    n.sqrt()
}

/// Calcula n elevado a la potencia p.
#[wasm_bindgen]
pub fn power(base: f64, exponent: f64) -> f64 {
    base.powf(exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_adds_and_subtracts() {
        let mut c = Calculator::new();
        c.add(10.0);
        c.subtract(3.0);
        assert_eq!(c.value(), 7.0);
        assert_eq!(c.operation_count(), 2);
    }

    #[test]
    fn calculator_multiplies_and_divides() {
        let mut c = Calculator::new();
        c.add(10.0);
        c.multiply(2.0);
        c.divide(4.0);
        assert_eq!(c.value(), 5.0);
    }

    #[test]
    fn division_by_zero_returns_nan() {
        let mut c = Calculator::new();
        let r = c.divide(0.0);
        assert!(r.is_nan());
    }

    #[test]
    fn reset_clears_state() {
        let mut c = Calculator::new();
        c.add(100.0);
        c.reset();
        assert_eq!(c.value(), 0.0);
        assert_eq!(c.operation_count(), 0);
    }

    #[test]
    fn root_and_power() {
        assert!((square_root(9.0) - 3.0).abs() < f64::EPSILON);
        assert!((power(2.0, 10.0) - 1024.0).abs() < f64::EPSILON);
    }
}

//! Ejercicio de gestión semver: simula la evolución de una API a través de versiones.
//!
//! ## Historial de versiones
//!
//! ### v0.2.0 (actual)
//! - AÑADIDO: `Calculator::with_precision` — constructor con precisión configurable
//! - AÑADIDO: `Calculator::history` — acceso al historial de operaciones
//! - CHANGED: `Calculator::divide` ahora retorna `Result<f64, DivisionError>` (minor change)
//!
//! ### v0.1.0
//! - API inicial: `Calculator::new`, `add`, `restar`, `multiplicar`, `divide`

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CalculatorError {
    #[error("división por cero")]
    DivisionByZero,
}

pub struct Calculator {
    precision: usize,
    history: Vec<String>,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator { precision: 2, history: Vec::new() }
    }

    pub fn with_precision(precision: usize) -> Self {
        Calculator { precision, history: Vec::new() }
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    pub fn add(&mut self, a: f64, b: f64) -> f64 {
        let r = (a + b * 10_f64.powi(self.precision as i32)).round()
            / 10_f64.powi(self.precision as i32);
        self.history.push(format!("{a} + {b} = {r}"));
        r
    }

    pub fn divide(&mut self, a: f64, b: f64) -> Result<f64, CalculatorError> {
        if b == 0.0 {
            return Err(CalculatorError::DivisionByZero);
        }
        let r = a / b;
        self.history.push(format!("{a} / {b} = {r}"));
        Ok(r)
    }
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

fn main() {
    let mut calc = Calculator::new();
    calc.add(1.5, 2.3);
    println!("Historial: {:?}", calc.history());
    match calc.divide(10.0, 0.0) {
        Err(e) => println!("Error esperado: {e}"),
        Ok(v) => println!("Resultado: {v}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_add() {
        let mut c = Calculator::new();
        let _ = c.add(1.0, 2.0);
        assert_eq!(c.history().len(), 1);
    }

    #[test]
    fn division_by_zero() {
        let mut c = Calculator::new();
        assert!(c.divide(5.0, 0.0).is_err());
    }

    #[test]
    fn valid_division() {
        let mut c = Calculator::new();
        assert!((c.divide(10.0, 4.0).unwrap() - 2.5).abs() < 1e-10);
    }
}

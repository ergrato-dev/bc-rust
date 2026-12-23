//! Práctica 04: Evolución de una API con semver
//!
//! Este código es la versión 1.0.0, ya publicada: hay usuarios que dependen de
//! ella. Los pasos para llegar a la 1.1.0 y a la 2.0.0 están en el README.

/// Calculadora que recuerda sus operaciones.
#[derive(Debug, Default)]
pub struct Calculator {
    history: Vec<String>,
}

impl Calculator {
    /// Crea una calculadora sin operaciones.
    pub fn new() -> Self {
        Self::default()
    }

    /// Suma dos números.
    pub fn add(&mut self, a: f64, b: f64) -> f64 {
        let result = a + b;
        self.history.push(format!("{a} + {b} = {result}"));
        result
    }

    /// Divide `a` entre `b`. Si `b` es cero, el resultado es infinito o NaN.
    pub fn divide(&mut self, a: f64, b: f64) -> f64 {
        let result = a / b;
        self.history.push(format!("{a} / {b} = {result}"));
        result
    }

    /// Imprime las operaciones realizadas.
    pub fn print_history(&self) {
        for operation in &self.history {
            println!("{operation}");
        }
    }
}

#[cfg(test)]
mod v1_0 {
    use super::*;

    // Estos tests describen lo que ya usa la gente: pasan sin cambios en la 1.1.0.
    #[test]
    fn add_does_not_round() {
        assert_eq!(Calculator::new().add(0.125, 1.0), 1.125);
    }

    #[test]
    fn divide_by_zero_is_infinite() {
        assert_eq!(Calculator::new().divide(1.0, 0.0), f64::INFINITY);
    }
}

// TODO, paso 1: descomenta estos tests.
// #[cfg(test)]
// mod v1_1 {
//     use super::*;
//
//     #[test]
//     fn with_precision_rounds() {
//         assert_eq!(Calculator::with_precision(2).add(0.125, 1.0), 1.13);
//     }
//
//     #[test]
//     fn history_is_readable() {
//         let mut calculator = Calculator::new();
//         calculator.add(1.0, 2.0);
//         assert_eq!(calculator.history(), ["1 + 2 = 3"]);
//     }
// }

// TODO, paso 2: descomenta estos tests y borra el que ya no describe la API.
// #[cfg(test)]
// mod v2_0 {
//     use super::*;
//
//     #[test]
//     fn divide_returns_result() {
//         let mut calculator = Calculator::with_precision(1);
//         assert_eq!(calculator.divide(10.0, 4.0), Ok(2.5));
//         assert_eq!(
//             calculator.divide(1.0, 0.0),
//             Err(CalculatorError::DivisionByZero)
//         );
//         assert_eq!(calculator.history().len(), 1);
//     }
// }

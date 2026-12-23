//! Proyecto: Calculadora en WebAssembly

use std::fmt;
use wasm_bindgen::prelude::*;

/// Errores de la calculadora.
///
/// Implementa `std::error::Error`: por eso `?` lo convierte en `JsError`, que
/// en JavaScript es una excepción.
#[derive(Debug, PartialEq)]
pub enum CalcError {
    /// Se intentó dividir entre cero.
    DivisionByZero,
    /// No queda ninguna operación que deshacer.
    NothingToUndo,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Escribe un mensaje para cada variante")
    }
}

impl std::error::Error for CalcError {}

/// Operación realizada y valor que había antes de ella.
struct Step {
    label: String,
    previous: f64,
}

/// Calculadora con un valor actual y un historial.
#[wasm_bindgen]
#[derive(Default)]
pub struct Calculator {
    value: f64,
    steps: Vec<Step>,
}

/// Lógica en Rust, con errores propios. Se prueba con `cargo test`.
impl Calculator {
    /// Anota la operación y cambia el valor.
    fn apply(&mut self, label: String, value: f64) -> f64 {
        todo!("Guarda {label} con el valor anterior y pasa a {value}")
    }

    /// Divide el valor actual. Si falla, no cambia nada.
    pub fn try_divide(&mut self, n: f64) -> Result<f64, CalcError> {
        todo!("Comprueba el cero antes de usar apply con {n}")
    }

    /// Deshace la última operación y devuelve el valor recuperado.
    pub fn try_undo(&mut self) -> Result<f64, CalcError> {
        todo!("Saca el último paso del historial")
    }
}

/// API para JavaScript.
// TODO: exporta este bloque
impl Calculator {
    /// Crea una calculadora con valor 0.
    // TODO: que se use con `new Calculator()`
    pub fn new() -> Calculator {
        Self::default()
    }

    /// Valor actual.
    // TODO: que se lea como propiedad
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Suma y devuelve el resultado. La operación se anota como `+ 10`.
    pub fn add(&mut self, n: f64) -> f64 {
        self.apply(format!("+ {n}"), self.value + n)
    }

    /// Resta y devuelve el resultado.
    pub fn subtract(&mut self, n: f64) -> f64 {
        todo!("Resta {n}")
    }

    /// Multiplica y devuelve el resultado.
    pub fn multiply(&mut self, n: f64) -> f64 {
        todo!("Multiplica por {n}")
    }

    /// Divide y devuelve el resultado. Lanza una excepción si `n` es 0.
    pub fn divide(&mut self, n: f64) -> Result<f64, JsError> {
        Ok(self.try_divide(n)?)
    }

    /// Deshace la última operación. Lanza una excepción si no hay ninguna.
    pub fn undo(&mut self) -> Result<f64, JsError> {
        todo!("Usa try_undo y convierte el error")
    }

    /// Operaciones realizadas, como `["+ 10", "/ 4"]`.
    pub fn history(&self) -> Vec<String> {
        todo!("Devuelve la etiqueta de cada paso")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_operations() {
        let mut calc = Calculator::new();
        assert_eq!(calc.add(10.0), 10.0);
        assert_eq!(calc.multiply(3.0), 30.0);
        assert_eq!(calc.subtract(2.0), 28.0);
        assert_eq!(calc.try_divide(4.0), Ok(7.0));
        assert_eq!(calc.value(), 7.0);
    }

    #[test]
    fn history_keeps_order() {
        let mut calc = Calculator::new();
        calc.add(10.0);
        calc.try_divide(4.0).unwrap();
        assert_eq!(calc.history(), ["+ 10", "/ 4"]);
    }

    #[test]
    fn division_by_zero_changes_nothing() {
        let mut calc = Calculator::new();
        calc.add(5.0);
        assert_eq!(calc.try_divide(0.0), Err(CalcError::DivisionByZero));
        assert_eq!(calc.value(), 5.0);
        assert_eq!(calc.history().len(), 1);
    }

    #[test]
    fn undo_recovers_the_previous_value() {
        let mut calc = Calculator::new();
        calc.add(5.0);
        calc.multiply(0.0);
        assert_eq!(calc.try_undo(), Ok(5.0));
        assert_eq!(calc.history(), ["+ 5"]);
        assert_eq!(calc.try_undo(), Ok(0.0));
        assert_eq!(calc.try_undo(), Err(CalcError::NothingToUndo));
    }

    #[test]
    fn errors_have_different_messages() {
        let zero = CalcError::DivisionByZero.to_string();
        assert!(zero.contains("cero"), "{zero}");
        assert_ne!(zero, CalcError::NothingToUndo.to_string());
    }
}

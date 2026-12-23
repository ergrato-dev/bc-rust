//! Módulo de Python que evalúa expresiones matemáticas.
//!
//! ```python
//! import capstone_option_a as calc
//!
//! calc.tokenize("3 + 4")   # ['3', '+', '4']
//! calc.evaluate("2 + 3 * 4")  # 14.0
//! ```
//!
//! Este archivo solo traduce entre Python y Rust. La lógica está en `expr`.
#![deny(missing_docs)]

mod expr;

use expr::ExprError;
use pyo3::prelude::*;

/// Permite usar `?` con `ExprError` en las funciones que ve Python.
impl From<ExprError> for PyErr {
    fn from(error: ExprError) -> Self {
        todo!("ZeroDivisionError al dividir entre cero, ValueError en lo demás: {error}")
    }
}

/// Separa una expresión en piezas y las devuelve como texto.
#[pyfunction]
fn tokenize(source: &str) -> PyResult<Vec<String>> {
    let tokens = expr::tokenize(source)?;
    Ok(tokens.iter().map(ToString::to_string).collect())
}

// TODO: expón evaluate, con su documentación: es la que muestra help() en Python

/// Expresiones matemáticas evaluadas en Rust.
#[pymodule]
fn capstone_option_a(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tokenize, m)?)?;
    // TODO: registra evaluate
    Ok(())
}

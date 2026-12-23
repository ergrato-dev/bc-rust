//! Práctica 03: Extensión de Python con PyO3
//!
//! `sum` está resuelta, registrada en el módulo, y sirve de modelo.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::collections::HashMap;

/// Suma dos enteros.
#[pyfunction]
fn sum(a: i64, b: i64) -> i64 {
    a + b
}

/// Media de una lista. Lanza `ValueError` si está vacía.
#[pyfunction]
fn mean(numbers: Vec<f64>) -> PyResult<f64> {
    todo!("Devuelve PyValueError::new_err(...) si la lista está vacía")
}

/// Cuántas veces aparece cada palabra. Python recibe un `dict`.
#[pyfunction]
fn word_frequencies(text: &str) -> HashMap<String, usize> {
    todo!("Recorre split_whitespace y cuenta con entry")
}

/// Contador: `Counter(10)` en Python.
#[pyclass]
struct Counter {
    value: i64,
}

// TODO: expón los métodos a Python con `#[pymethods]` y marca además:
// - `new`, que es el constructor
// - `value`, que se lee como propiedad: `c.value`, sin paréntesis
impl Counter {
    fn new(initial: i64) -> Self {
        todo!()
    }

    fn increment(&mut self) {
        todo!()
    }

    fn value(&self) -> i64 {
        todo!()
    }

    /// Texto que muestra Python: `Counter(10)`
    fn __repr__(&self) -> String {
        todo!()
    }
}

/// Módulo de Python. La función se llama igual que `[lib] name` en Cargo.toml.
#[pymodule]
fn practice_03_pyo3_basic(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum, m)?)?;
    // TODO: registra mean, word_frequencies y Counter
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_of_values() {
        assert!((mean(vec![1.0, 2.0, 6.0]).unwrap() - 3.0).abs() < 1e-10);
    }

    #[test]
    fn mean_of_empty_list_is_an_error() {
        assert!(mean(vec![]).is_err());
    }

    #[test]
    fn word_frequencies_counts_repeated_words() {
        let frequencies = word_frequencies("uno dos uno");
        assert_eq!(frequencies["uno"], 2);
        assert_eq!(frequencies["dos"], 1);
    }

    #[test]
    fn counter_increments() {
        let mut counter = Counter::new(10);
        counter.increment();
        assert_eq!(counter.value(), 11);
        assert_eq!(counter.__repr__(), "Counter(11)");
    }
}

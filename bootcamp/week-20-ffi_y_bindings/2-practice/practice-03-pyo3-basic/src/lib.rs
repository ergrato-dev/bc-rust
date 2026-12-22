use pyo3::prelude::*;

/// Suma dos enteros — función expuesta a Python.
#[pyfunction]
fn sum(a: i64, b: i64) -> i64 {
    a + b
}

/// Cuenta las palabras en una cadena — función expuesta a Python.
#[pyfunction]
fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Clase `Counter` expuesta a Python.
#[pyclass]
struct Counter {
    value: i64,
}

#[pymethods]
impl Counter {
    #[new]
    fn new(initial: i64) -> Self {
        Counter { value: initial }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn value(&self) -> i64 {
        self.value
    }
}

/// Módulo Python `practice_03_pyo3_basic`
#[pymodule]
fn practice_03_pyo3_basic(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum, m)?)?;
    m.add_function(wrap_pyfunction!(count_words, m)?)?;
    m.add_class::<Counter>()?;
    Ok(())
}

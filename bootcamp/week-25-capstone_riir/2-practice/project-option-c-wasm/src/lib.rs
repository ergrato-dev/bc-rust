//! Estadística para JavaScript, compilada a WebAssembly.
//!
//! ```javascript
//! const stats = new Statistics([1, 2, 3, 4]);
//! stats.median(); // 2.5
//! ```
#![deny(missing_docs)]

use std::fmt;
use wasm_bindgen::prelude::*;

/// Motivo por el que unos datos no se pueden analizar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsError {
    /// No hay ningún dato.
    Empty,
    /// Hay un `NaN` o un infinito.
    NotFinite,
    /// Las dos series no miden lo mismo.
    DifferentLengths,
    /// Una serie no varía: la correlación no está definida.
    Constant,
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Escribe un mensaje para cada variante: será el de la excepción")
    }
}

impl std::error::Error for StatsError {}

/// Datos listos para analizar: al menos uno, todos finitos y ordenados.
///
/// Se comprueban al crear el objeto; así los demás métodos no pueden fallar.
#[derive(Debug)]
#[wasm_bindgen]
pub struct Statistics {
    sorted: Vec<f64>,
}

/// Lógica en Rust, con errores propios. Se prueba con `cargo test`.
impl Statistics {
    /// Comprueba y ordena los datos.
    ///
    /// # Errors
    ///
    /// [`StatsError::Empty`] o [`StatsError::NotFinite`].
    pub fn from_values(mut values: Vec<f64>) -> Result<Self, StatsError> {
        todo!("Comprueba {} datos y ordénalos con f64::total_cmp", {
            values.sort_by(f64::total_cmp);
            values.len()
        })
    }
}

/// API para JavaScript.
#[wasm_bindgen]
impl Statistics {
    /// Crea el objeto. Lanza una excepción si los datos no son válidos.
    #[wasm_bindgen(constructor)]
    pub fn new(values: Vec<f64>) -> Result<Statistics, JsError> {
        Ok(Self::from_values(values)?)
    }

    /// Media.
    pub fn mean(&self) -> f64 {
        mean(&self.sorted)
    }

    /// Mediana: el valor central o, si son pares, la media de los dos centrales.
    pub fn median(&self) -> f64 {
        todo!("Los datos ya están ordenados")
    }

    /// Desviación estándar de la población.
    // TODO: en JavaScript debe llamarse stdDeviation
    pub fn std_deviation(&self) -> f64 {
        todo!("Raíz de la media de los cuadrados de las distancias a la media")
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Correlación de Pearson entre dos series: de -1 a 1.
///
/// # Errors
///
/// Si alguna serie no es válida, no miden lo mismo o alguna no varía.
pub fn try_correlation(x: &[f64], y: &[f64]) -> Result<f64, StatsError> {
    todo!("Valida las series y calcula la correlación")
}

// TODO: exporta a JavaScript una función correlation que use try_correlation

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(values: &[f64]) -> Statistics {
        Statistics::from_values(values.to_vec()).unwrap()
    }

    #[test]
    fn rejects_invalid_data() {
        let error = |values: &[f64]| Statistics::from_values(values.to_vec()).unwrap_err();
        assert_eq!(error(&[]), StatsError::Empty);
        assert_eq!(error(&[1.0, f64::NAN]), StatsError::NotFinite);
        assert_eq!(error(&[f64::INFINITY]), StatsError::NotFinite);
    }

    #[test]
    fn median_does_not_need_sorted_input() {
        assert_eq!(stats(&[9.0, 1.0, 5.0]).median(), 5.0);
        assert_eq!(stats(&[4.0, 1.0, 3.0, 2.0]).median(), 2.5);
        assert_eq!(stats(&[7.0]).median(), 7.0);
    }

    #[test]
    fn std_deviation_is_of_the_population() {
        let stats = stats(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]);
        assert_eq!(stats.mean(), 5.0);
        assert_eq!(stats.std_deviation(), 2.0);
    }

    #[test]
    fn correlation_goes_from_minus_one_to_one() {
        let x = [1.0, 2.0, 3.0];
        let close =
            |y: &[f64], expected: f64| (try_correlation(&x, y).unwrap() - expected).abs() < 1e-12;
        assert!(close(&[10.0, 20.0, 30.0], 1.0));
        assert!(close(&[3.0, 2.0, 1.0], -1.0));
        assert!(close(&[1.0, 5.0, 1.0], 0.0));
    }

    #[test]
    fn correlation_rejects_invalid_series() {
        let x = [1.0, 2.0];
        assert_eq!(
            try_correlation(&x, &[1.0]),
            Err(StatsError::DifferentLengths)
        );
        assert_eq!(try_correlation(&x, &[5.0, 5.0]), Err(StatsError::Constant));
        assert_eq!(try_correlation(&[], &[]), Err(StatsError::Empty));
        assert_eq!(
            try_correlation(&x, &[1.0, f64::NAN]),
            Err(StatsError::NotFinite)
        );
    }
}

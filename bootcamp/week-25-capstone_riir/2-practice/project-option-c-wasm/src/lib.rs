//! # project-option-c: Motor de estadísticas compilado a WASM
//!
//! Librería de cálculo estadístico implementada en Rust y compilada a WASM
//! para uso en navegadores y Node.js.
//!
//! ## Uso desde JavaScript
//!
//! ```javascript
//! const { Statistics } = await import('./pkg/project_option_c_wasm.js');
//! const stats = new Statistics([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
//! console.log(stats.mean());    // 5.5
//! console.log(stats.median());  // 5.5
//! console.log(stats.std_deviation()); // ~3.03
//! ```
#![deny(missing_docs)]

use wasm_bindgen::prelude::*;

/// Motor de cálculo estadístico accesible desde JavaScript.
#[wasm_bindgen]
pub struct Statistics {
    data: Vec<f64>,
}

#[wasm_bindgen]
impl Statistics {
    /// Crea un motor estadístico con los datos proporcionados.
    ///
    /// Los datos se copian internamente y se ordenan para el cálculo de mediana.
    #[wasm_bindgen(constructor)]
    pub fn new(data: Vec<f64>) -> Statistics {
        Statistics { data }
    }

    /// Retorna el número de elementos.
    pub fn n(&self) -> usize {
        self.data.len()
    }

    /// Calcula la media aritmética.
    pub fn mean(&self) -> f64 {
        if self.data.is_empty() {
            return f64::NAN;
        }
        self.data.iter().sum::<f64>() / self.data.len() as f64
    }

    /// Calcula la mediana.
    pub fn median(&self) -> f64 {
        if self.data.is_empty() {
            return f64::NAN;
        }
        let mut sorted = self.data.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let n = sorted.len();
        if n % 2 == 0 {
            (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
        } else {
            sorted[n / 2]
        }
    }

    /// Calcula la varianza poblacional.
    pub fn variance(&self) -> f64 {
        if self.data.is_empty() {
            return f64::NAN;
        }
        let mean = self.mean();
        self.data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / self.data.len() as f64
    }

    /// Calcula la desviación estándar poblacional.
    pub fn std_deviation(&self) -> f64 {
        self.variance().sqrt()
    }

    /// Retorna el valor mínimo.
    pub fn min(&self) -> f64 {
        self.data.iter().cloned().fold(f64::INFINITY, f64::min)
    }

    /// Retorna el valor máximo.
    pub fn max(&self) -> f64 {
        self.data.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
    }

    /// Retorna el rango (máximo − mínimo).
    pub fn range(&self) -> f64 {
        self.max() - self.min()
    }

    /// Agrega un nuevo dato al conjunto.
    pub fn add(&mut self, value: f64) {
        self.data.push(value);
    }
}

/// Calcula el coeficiente de correlación de Pearson entre dos conjuntos de datos.
///
/// Retorna `NaN` si los conjuntos tienen diferente longitud o están vacíos.
#[wasm_bindgen]
pub fn pearson_correlation(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.is_empty() {
        return f64::NAN;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let cov: f64 = x.iter().zip(y.iter()).map(|(xi, yi)| (xi - mean_x) * (yi - mean_y)).sum::<f64>() / n;
    let std_x = (x.iter().map(|xi| (xi - mean_x).powi(2)).sum::<f64>() / n).sqrt();
    let std_y = (y.iter().map(|yi| (yi - mean_y).powi(2)).sum::<f64>() / n).sqrt();
    if std_x == 0.0 || std_y == 0.0 { f64::NAN } else { cov / (std_x * std_y) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_correct() {
        let s = Statistics::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert!((s.mean() - 3.0).abs() < 1e-10);
    }

    #[test]
    fn median_even() {
        let s = Statistics::new(vec![1.0, 2.0, 3.0, 4.0]);
        assert!((s.median() - 2.5).abs() < 1e-10);
    }

    #[test]
    fn std_deviation_known() {
        let s = Statistics::new(vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]);
        assert!((s.std_deviation() - 2.0).abs() < 1e-10);
    }

    #[test]
    fn perfect_correlation() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0, 4.0, 6.0, 8.0, 10.0];
        assert!((pearson_correlation(&x, &y) - 1.0).abs() < 1e-10);
    }
}

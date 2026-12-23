//! Práctica 02: Tipos en la frontera entre JavaScript y Rust
//!
//! `squares` está resuelta y sirve de modelo.

use wasm_bindgen::prelude::*;

/// Cuadrado de cada número. `Float64Array` en los dos sentidos.
#[wasm_bindgen]
pub fn squares(values: &[f64]) -> Vec<f64> {
    values.iter().map(|x| x * x).collect()
}

/// Indica si todos los números son pares. Recibe un `Int32Array`.
#[wasm_bindgen]
pub fn all_even(values: &[i32]) -> bool {
    todo!("Comprueba todos los valores")
}

/// Media de los valores, o `undefined` en JavaScript si no hay ninguno.
#[wasm_bindgen]
pub fn mean(values: &[f64]) -> Option<f64> {
    todo!("Trata aparte el caso sin valores")
}

/// Longitud de cada palabra, igual que `palabra.length` en JavaScript.
///
/// JavaScript no cuenta bytes ni caracteres, sino unidades UTF-16.
#[wasm_bindgen]
pub fn lengths(words: Vec<String>) -> Vec<u32> {
    todo!("Cuenta unidades UTF-16")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_each_value() {
        assert_eq!(squares(&[1.0, -2.0, 3.0]), [1.0, 4.0, 9.0]);
    }

    #[test]
    fn all_even_checks_every_value() {
        assert!(all_even(&[2, 0, -6]));
        assert!(!all_even(&[2, 3, 6]));
        assert!(all_even(&[]));
    }

    #[test]
    fn mean_of_nothing_is_none() {
        assert_eq!(mean(&[1.0, 2.0, 6.0]), Some(3.0));
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn lengths_match_javascript() {
        let words = ["año", "🦀", ""].map(String::from).to_vec();
        assert_eq!(lengths(words), [3, 2, 0]);
    }
}

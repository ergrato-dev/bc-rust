use wasm_bindgen::prelude::*;

/// Retorna el cuadrado de cada número en el arreglo.
///
/// Demuestra cómo pasar y retornar `Vec<f64>` a través de la frontera WASM/JS.
#[wasm_bindgen]
pub fn squares(values: &[f64]) -> Vec<f64> {
    values.iter().map(|x| x * x).collect()
}

/// Filtra solo los valores positivos del arreglo.
#[wasm_bindgen]
pub fn only_positives(values: &[f64]) -> Vec<f64> {
    values.iter().copied().filter(|x| *x > 0.0).collect()
}

/// Retorna `true` si todos los elementos son pares.
#[wasm_bindgen]
pub fn all_even(values: &[i32]) -> bool {
    values.iter().all(|x| x % 2 == 0)
}

/// Convierte un slice de strings en sus longitudes.
#[wasm_bindgen]
pub fn longitudes(words: Vec<String>) -> Vec<u32> {
    words.iter().map(|s| s.len() as u32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_correct() {
        assert_eq!(squares(&[1.0, 2.0, 3.0]), vec![1.0, 4.0, 9.0]);
    }

    #[test]
    fn only_positives_filters() {
        assert_eq!(only_positives(&[-1.0, 2.0, -3.0, 4.0]), vec![2.0, 4.0]);
    }

    #[test]
    fn all_even_correct() {
        assert!(all_even(&[2, 4, 6]));
        assert!(!all_even(&[2, 3, 6]));
    }
}

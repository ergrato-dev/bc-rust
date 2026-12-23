//! Proyecto: Optimizar midiendo
//!
//! Las versiones `_v1` son correctas y lentas: no las cambies, son la referencia.

use std::collections::HashSet;

/// Suma de cuadrados. Guarda los cuadrados en un `Vec` que solo usa una vez.
pub fn sum_squares_v1(data: &[i64]) -> i64 {
    let squares: Vec<i64> = data.iter().map(|x| x * x).collect();
    squares.iter().sum()
}

/// Suma de cuadrados sin reservar memoria.
pub fn sum_squares_v2(data: &[i64]) -> i64 {
    todo!("Suma sin guardar los cuadrados")
}

/// Une las palabras. Cada vuelta copia todo lo anterior en un `String` nuevo.
pub fn join_v1(words: &[&str]) -> String {
    let mut result = String::new();
    for word in words {
        result = format!("{result}{word}");
    }
    result
}

/// Une las palabras con una sola reserva de memoria.
pub fn join_v2(words: &[&str]) -> String {
    todo!("Calcula antes cuánta memoria hace falta")
}

/// Indica si hay valores repetidos. Compara cada par: O(n²).
pub fn has_duplicates_v1(data: &[i64]) -> bool {
    data.iter()
        .enumerate()
        .any(|(i, x)| data[i + 1..].contains(x))
}

/// Indica si hay valores repetidos, en una sola pasada.
pub fn has_duplicates_v2(data: &[i64]) -> bool {
    let _seen: HashSet<i64> = HashSet::new();
    todo!("Recuerda los valores vistos")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_squares_match() {
        for data in [&[][..], &[-3], &[1, 2, 3, 4]] {
            assert_eq!(sum_squares_v1(data), sum_squares_v2(data));
        }
    }

    #[test]
    fn join_matches() {
        for words in [&[][..], &["hola"], &["año", " ", "nuevo"]] {
            assert_eq!(join_v1(words), join_v2(words));
        }
    }

    #[test]
    fn join_v2_reserves_once() {
        // Una capacidad sin margen indica que no hubo que ampliar la memoria
        let joined = join_v2(&["abc"; 100]);
        assert_eq!(joined.capacity(), joined.len());
    }

    #[test]
    fn has_duplicates_matches() {
        for data in [&[][..], &[1], &[1, 2, 3], &[1, 2, 1], &[5, 5]] {
            assert_eq!(has_duplicates_v1(data), has_duplicates_v2(data));
        }
    }
}

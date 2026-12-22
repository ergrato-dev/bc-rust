//! Librería `no_std` básica — solo `core::`.
//!
//! No hay acceso a heap, sistema de archivos, threads ni I/O estándar.
#![no_std]

use core::cmp::Ordering;

/// Busca el valor mínimo en un slice.
///
/// Retorna `None` si el slice está vacío.
pub fn min(data: &[i32]) -> Option<i32> {
    data.iter().copied().reduce(|a, b| if a <= b { a } else { b })
}

/// Busca el valor máximo en un slice.
pub fn max(data: &[i32]) -> Option<i32> {
    data.iter().copied().reduce(|a, b| if a >= b { a } else { b })
}

/// Ordena un slice in-place usando insertion sort (O(n²), sin allocación).
pub fn insertion_sort(data: &mut [i32]) {
    for i in 1..data.len() {
        let key = data[i];
        let mut j = i;
        while j > 0 && data[j - 1] > key {
            data[j] = data[j - 1];
            j -= 1;
        }
        data[j] = key;
    }
}

/// Busca binaria en un slice ordenado. Retorna el índice si se encuentra.
pub fn binary_search(data: &[i32], target: i32) -> Option<usize> {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match data[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
        }
    }
    None
}

/// Calcula el número de Fibonacci usando aritmética saturante.
pub fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 1..n {
        (a, b) = (b, a.saturating_add(b));
    }
    b
}

// Tests habilitados solo cuando std está disponible (test runner)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_correct() {
        assert_eq!(min(&[5, 3, 8, 1, 9]), Some(1));
        assert_eq!(min(&[]), None);
    }

    #[test]
    fn insertion_sort_correct() {
        let mut data = [5i32, 3, 8, 1, 9, 2];
        insertion_sort(&mut data);
        assert_eq!(data, [1, 2, 3, 5, 8, 9]);
    }

    #[test]
    fn binary_search_correct() {
        let data = [1i32, 2, 3, 5, 8, 9];
        assert_eq!(binary_search(&data, 5), Some(3));
        assert_eq!(binary_search(&data, 7), None);
    }

    #[test]
    fn fibonacci_correct() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(10), 55);
    }
}

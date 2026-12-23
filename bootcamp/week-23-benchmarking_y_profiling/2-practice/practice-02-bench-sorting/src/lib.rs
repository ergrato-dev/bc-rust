//! Práctica 02: Algoritmos de ordenación para comparar
//!
//! `bubble_sort` está resuelto.

/// Burbuja: O(n²). Se detiene si una pasada no cambia nada.
pub fn bubble_sort(data: &mut [i64]) {
    for end in (1..data.len()).rev() {
        let mut swapped = false;
        for i in 0..end {
            if data[i] > data[i + 1] {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            return;
        }
    }
}

/// Inserción: O(n²), pero casi lineal si los datos están casi ordenados.
pub fn insertion_sort(data: &mut [i64]) {
    todo!("Inserta cada elemento en su sitio entre los anteriores")
}

/// Mezcla: O(n log n), con memoria auxiliar.
pub fn merge_sort(data: &mut [i64]) {
    todo!("Ordena cada mitad y mézclalas")
}

/// La ordenación de la biblioteca estándar.
pub fn std_sort(data: &mut [i64]) {
    data.sort_unstable();
}

/// Números pseudoaleatorios, siempre los mismos: así los benchmarks se repiten.
pub fn random_data(len: usize) -> Vec<i64> {
    let mut x = 12345_u64;
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            (x >> 33) as i64
        })
        .collect()
}

/// Datos ordenados, salvo un elemento de cada cien.
pub fn almost_sorted(len: usize) -> Vec<i64> {
    let mut data: Vec<i64> = (0..len as i64).collect();
    for i in (1..len).step_by(100) {
        data.swap(i - 1, i);
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(sort: fn(&mut [i64])) {
        for data in [
            vec![],
            vec![1],
            vec![3, 1, 3, -2],
            random_data(257),
            almost_sorted(300),
        ] {
            let mut expected = data.clone();
            expected.sort();
            let mut actual = data;
            sort(&mut actual);
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn bubble_sort_works() {
        check(bubble_sort);
    }

    #[test]
    fn insertion_sort_works() {
        check(insertion_sort);
    }

    #[test]
    fn merge_sort_works() {
        check(merge_sort);
    }

    #[test]
    fn std_sort_works() {
        check(std_sort);
    }
}

/// Ordenamiento burbuja O(n²).
pub fn bubble_sort(data: &mut Vec<i64>) {
    let n = data.len();
    for i in 0..n {
        for j in 0..n - 1 - i {
            if data[j] > data[j + 1] {
                data.swap(j, j + 1);
            }
        }
    }
}

/// Ordenamiento por inserción O(n²) pero eficiente para datos casi ordenados.
pub fn insertion_sort(data: &mut Vec<i64>) {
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

/// Mergesort O(n log n).
pub fn mergesort(data: &mut Vec<i64>) {
    let len = data.len();
    if len <= 1 {
        return;
    }
    let mid = len / 2;
    let mut left = data[..mid].to_vec();
    let mut der = data[mid..].to_vec();
    mergesort(&mut left);
    mergesort(&mut der);
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < der.len() {
        if left[i] <= der[j] {
            data[k] = left[i];
            i += 1;
        } else {
            data[k] = der[j];
            j += 1;
        }
        k += 1;
    }
    while i < left.len() {
        data[k] = left[i];
        i += 1;
        k += 1;
    }
    while j < der.len() {
        data[k] = der[j];
        j += 1;
        k += 1;
    }
}

/// Ordena usando la implementación de la biblioteca estándar (pdqsort).
pub fn stdlib_sort(data: &mut Vec<i64>) {
    data.sort();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(mut data: Vec<i64>, f: fn(&mut Vec<i64>)) {
        let mut expected = data.clone();
        expected.sort();
        f(&mut data);
        assert_eq!(data, expected);
    }

    #[test]
    fn all_algorithms_correct() {
        let data = vec![5, 3, 8, 1, 9, 2, 7, 4, 6, 0];
        check(data.clone(), bubble_sort);
        check(data.clone(), insertion_sort);
        check(data.clone(), mergesort);
        check(data.clone(), stdlib_sort);
    }
}

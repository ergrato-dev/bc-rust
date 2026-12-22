/// Busca el máximo de un slice — versión v1 (simple).
pub fn max_v1(data: &[i64]) -> Option<i64> {
    if data.is_empty() {
        return None;
    }
    let mut max = data[0];
    for &x in &data[1..] {
        if x > max {
            max = x;
        }
    }
    Some(max)
}

/// Busca el máximo — versión v2 (usando iterator fold).
pub fn max_v2(data: &[i64]) -> Option<i64> {
    data.iter().copied().reduce(i64::max)
}

/// Cuenta ocurrencias — v1 (con HashMap allocation).
pub fn count_v1(data: &[i64], target: i64) -> usize {
    data.iter().filter(|&&x| x == target).count()
}

/// Suma de cuadrados — v1 (collect intermedio).
pub fn sum_squares_v1(data: &[i64]) -> i64 {
    let squares: Vec<i64> = data.iter().map(|x| x * x).collect();
    squares.iter().sum()
}

/// Suma de cuadrados — v2 (sin allocación intermedia).
pub fn sum_squares_v2(data: &[i64]) -> i64 {
    data.iter().map(|x| x * x).sum()
}

/// Concatena strings — v1 (+ operator, cuadrático).
pub fn concatenate_v1(words: &[&str]) -> String {
    let mut result = String::new();
    for &p in words {
        result = result + p;
    }
    result
}

/// Concatena strings — v2 (pre-alloca con capacity).
pub fn concatenate_v2(words: &[&str]) -> String {
    let capacity: usize = words.iter().map(|s| s.len()).sum();
    let mut result = String::with_capacity(capacity);
    for &p in words {
        result.push_str(p);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_matches() {
        let d = vec![3i64, 1, 4, 1, 5, 9, 2, 6];
        assert_eq!(max_v1(&d), max_v2(&d));
        assert_eq!(max_v1(&d), Some(9));
    }

    #[test]
    fn sum_squares_match() {
        let d: Vec<i64> = (1..=10).collect();
        assert_eq!(sum_squares_v1(&d), sum_squares_v2(&d));
        assert_eq!(sum_squares_v1(&d), 385);
    }

    #[test]
    fn concatenate_matches() {
        let words = ["hola", " ", "mundo"];
        assert_eq!(concatenate_v1(&words), concatenate_v2(&words));
    }
}

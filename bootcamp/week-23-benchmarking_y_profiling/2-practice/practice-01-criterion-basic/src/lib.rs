/// Fibonacci recursivo (lento — para benchmarking de comparación).
pub fn fib_recursive(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib_recursive(n - 1) + fib_recursive(n - 2),
    }
}

/// Fibonacci iterativo (rápido).
pub fn fib_iterative(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 1..n {
        (a, b) = (b, a + b);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_implementations_match() {
        for i in 0..=15 {
            assert_eq!(
                fib_recursive(i),
                fib_iterative(i),
                "Fibonacci({i}) debe coincidir"
            );
        }
    }
}

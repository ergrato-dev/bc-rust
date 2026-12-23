//! Práctica 01: Dos implementaciones de Fibonacci para comparar

/// Fibonacci recursivo: repite muchísimo trabajo.
pub fn fib_recursive(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib_recursive(n - 1) + fib_recursive(n - 2),
    }
}

/// Fibonacci iterativo, válido hasta `n = 90`.
pub fn fib_iterative(n: u32) -> u64 {
    todo!("Avanza con un bucle, guardando solo los dos últimos valores")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_implementations_match() {
        for n in 0..=15 {
            assert_eq!(fib_recursive(n), fib_iterative(n), "n = {n}");
        }
    }

    #[test]
    fn iterative_reaches_90() {
        assert_eq!(fib_iterative(90), 2_880_067_194_370_816_120);
    }
}

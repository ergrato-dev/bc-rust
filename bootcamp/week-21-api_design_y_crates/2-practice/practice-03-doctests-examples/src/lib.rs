//! Práctica 03: Funciones matemáticas con documentación que se ejecuta
//!
//! `factorial` está resuelta y documentada: sirve de modelo.
//!
//! TODO: añade aquí un doctest que use las cuatro funciones del crate
use std::fmt;

/// El factorial de `n` no cabe en un `u64`.
#[derive(Debug, PartialEq)]
pub struct FactorialOverflow {
    /// Número recibido.
    pub n: u64,
}

impl fmt::Display for FactorialOverflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "el factorial de {} no cabe en un u64", self.n)
    }
}

impl std::error::Error for FactorialOverflow {}

/// Calcula el factorial de `n`.
///
/// # Panics
///
/// Si `n > 20`: el resultado no cabe en un `u64`. Usa [`try_factorial`] si
/// `n` viene de fuera del programa.
///
/// # Examples
///
/// ```
/// use practice_03_doctests_examples::factorial;
///
/// assert_eq!(factorial(0), 1);
/// assert_eq!(factorial(5), 120);
/// ```
///
/// ```should_panic
/// # use practice_03_doctests_examples::factorial;
/// factorial(21);
/// ```
pub fn factorial(n: u64) -> u64 {
    assert!(n <= 20, "el factorial de {n} no cabe en un u64");
    (1..=n).product()
}

/// Calcula el factorial de `n` sin entrar en panic.
///
/// TODO: secciones `# Errors` y `# Examples`
pub fn try_factorial(n: u64) -> Result<u64, FactorialOverflow> {
    todo!("Devuelve Err si n no es válido; si lo es, reutiliza factorial")
}

/// Calcula el número de Fibonacci en la posición `n`, empezando en 0.
///
/// TODO: secciones `# Panics` y `# Examples`
pub fn fibonacci(n: u32) -> u64 {
    todo!("Comprueba el límite con assert! y calcula con un bucle, sin recursión")
}

/// Indica si `n` es primo.
///
/// TODO: sección `# Examples`
pub fn is_prime(n: u64) -> bool {
    todo!("Prueba divisores hasta la raíz cuadrada de n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_factorial_reports_overflow() {
        assert_eq!(try_factorial(20), Ok(2_432_902_008_176_640_000));
        assert_eq!(try_factorial(21), Err(FactorialOverflow { n: 21 }));
    }

    #[test]
    fn fibonacci_reaches_the_limit() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(93), 12_200_160_415_121_876_738);
    }

    #[test]
    #[should_panic(expected = "94")]
    fn fibonacci_panics_past_the_limit() {
        fibonacci(94); // el mensaje debe decir qué número falló
    }

    #[test]
    fn primes_below_30() {
        let primes: Vec<u64> = (0..30).filter(|&n| is_prime(n)).collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn square_of_a_prime_is_not_prime() {
        assert!(!is_prime(49));
        assert!(!is_prime(7919 * 7919));
    }
}

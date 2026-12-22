//! Ejemplo ejecutable: `cargo run --example demo`
//!
//! Muestra el uso de las funciones matemáticas del crate.

use practice_03_doctests_examples::{is_prime, factorial, fibonacci};

fn main() {
    println!("=== Factoriales ===");
    for n in [0u64, 1, 5, 10, 15, 20] {
        println!("  factorial({n:2}) = {}", factorial(n));
    }

    println!("\n=== Fibonacci ===");
    let serie: Vec<u64> = (0..10).map(fibonacci).collect();
    println!("  fib(0..10) = {serie:?}");

    println!("\n=== Primos hasta 30 ===");
    let primes: Vec<u64> = (2..=30).filter(|&n| is_prime(n)).collect();
    println!("  {primes:?}");
}

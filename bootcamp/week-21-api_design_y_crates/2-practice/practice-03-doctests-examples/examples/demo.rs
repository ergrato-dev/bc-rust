//! `cargo run --example demo`
//!
//! Un ejemplo usa el crate desde fuera, como lo haría cualquier usuario.

use practice_03_doctests_examples::factorial;

fn main() {
    println!("Factoriales");
    for n in [0, 1, 5, 10, 20] {
        println!("  {n:2}! = {}", factorial(n));
    }

    // TODO: imprime los 10 primeros números de Fibonacci, los primos hasta 30
    // y el error de try_factorial(21)
}

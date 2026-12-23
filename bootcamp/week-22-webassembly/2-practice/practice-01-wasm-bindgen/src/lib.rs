//! Práctica 01: Funciones de Rust llamadas desde JavaScript
//!
//! `greet` está resuelta y sirve de modelo.

use wasm_bindgen::prelude::*;

/// Saluda por su nombre. En JavaScript: `greet("Mundo")`.
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("¡Hola, {name}!")
}

/// Suma dos enteros.
// TODO: expórtala a JavaScript
pub fn sum(a: i32, b: i32) -> i32 {
    todo!("Suma los dos números")
}

/// Invierte el orden de los caracteres.
// TODO: expórtala a JavaScript
pub fn reverse(s: &str) -> String {
    todo!("Invierte por caracteres, no por bytes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("Rust"), "¡Hola, Rust!");
    }

    #[test]
    fn sum_accepts_negatives() {
        assert_eq!(sum(2, 3), 5);
        assert_eq!(sum(2, -3), -1);
    }

    #[test]
    fn reverse_works_on_chars() {
        assert_eq!(reverse("Rust"), "tsuR");
        assert_eq!(reverse("año"), "oña");
    }
}

//! Práctica 04: Addon de Node.js con napi-rs
//!
//! `sum` está resuelta y sirve de modelo.

use napi_derive::napi;

/// Suma dos números.
#[napi]
pub fn sum(a: f64, b: f64) -> f64 {
    a + b
}

/// Iniciales en mayúsculas: "ada lovelace" da "AL".
// TODO: expón la función a Node.js
pub fn initials(name: String) -> String {
    todo!("Primera letra de cada palabra, en mayúscula")
}

/// Factorial de `n`. Lanza un `Error` de JavaScript si `n > 18`.
///
/// Un `number` solo es exacto hasta 2^53, y 19! ya lo supera.
// TODO: expón la función a Node.js
pub fn factorial(n: u32) -> napi::Result<i64> {
    todo!("Devuelve napi::Error::from_reason(...) si n > 18")
}

/// Temperatura: `new Temperature(100)` en JavaScript.
// TODO: expón la clase, su constructor y `fahrenheit` como propiedad (getter)
pub struct Temperature {
    celsius: f64,
}

impl Temperature {
    pub fn new(celsius: f64) -> Self {
        todo!()
    }

    pub fn fahrenheit(&self) -> f64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_of_a_name() {
        assert_eq!(initials("ada lovelace".to_string()), "AL");
        assert_eq!(initials(String::new()), "");
    }

    #[test]
    fn factorial_in_range() {
        assert_eq!(factorial(0).unwrap(), 1);
        assert_eq!(factorial(18).unwrap(), 6_402_373_705_728_000);
    }

    #[test]
    fn factorial_out_of_range_is_an_error() {
        assert!(factorial(19).is_err());
    }

    #[test]
    fn temperature_in_fahrenheit() {
        assert!((Temperature::new(100.0).fahrenheit() - 212.0).abs() < 1e-10);
    }
}

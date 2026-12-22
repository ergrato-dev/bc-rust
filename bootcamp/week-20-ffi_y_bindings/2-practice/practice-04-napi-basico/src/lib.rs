#![deny(clippy::all)]

use napi_derive::napi;

/// Suma dos números — expuesta a Node.js.
#[napi]
pub fn suma(a: f64, b: f64) -> f64 {
    a + b
}

/// Convierte una cadena a mayúsculas.
#[napi]
pub fn a_mayusculas(s: String) -> String {
    s.to_uppercase()
}

/// Calcula el factorial de n (n <= 18).
///
/// Un `number` de JavaScript solo es exacto hasta 2^53; 19! ya lo supera.
#[napi]
pub fn factorial(n: u32) -> napi::Result<i64> {
    if n > 18 {
        return Err(napi::Error::from_reason("n debe ser <= 18"));
    }
    Ok((1..=i64::from(n)).product())
}

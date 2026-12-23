//! Práctica 04: Escribir código que el compilador pueda vectorizar
//!
//! `add_slices` y `sum_simple` están resueltas.

/// Número de sumas que se hacen a la vez.
pub const LANES: usize = 8;

/// Suma dos slices elemento a elemento. El compilador la vectoriza: ningún
/// resultado depende de otro.
pub fn add_slices(a: &[f32], b: &[f32], out: &mut [f32]) {
    assert!(a.len() == b.len() && a.len() == out.len());
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = x + y;
    }
}

/// Suma todos los valores en orden. El compilador NO la vectoriza: con
/// decimales, cambiar el orden de las sumas cambia el resultado.
pub fn sum_simple(values: &[f32]) -> f32 {
    values.iter().sum()
}

/// Suma los valores con `LANES` acumuladores independientes.
///
/// Aquí el nuevo orden lo decides tú, y el compilador ya puede vectorizar.
pub fn sum_lanes(values: &[f32]) -> f32 {
    todo!("Recorre bloques de LANES valores y suma aparte los que sobran")
}

/// Producto escalar: `a[0]*b[0] + a[1]*b[1] + ...`, con `LANES` acumuladores.
///
/// # Panics
///
/// Si los slices tienen longitudes distintas.
pub fn dot_lanes(a: &[f32], b: &[f32]) -> f32 {
    todo!("Comprueba que midan lo mismo y usa el esquema de sum_lanes")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(len: usize) -> Vec<f32> {
        (0..len).map(|i| (i % 10) as f32).collect()
    }

    #[test]
    fn add_slices_works() {
        let mut out = [0.0; 3];
        add_slices(&[1.0, 2.0, 3.0], &[10.0, 20.0, 30.0], &mut out);
        assert_eq!(out, [11.0, 22.0, 33.0]);
    }

    #[test]
    fn sum_lanes_matches_simple() {
        // Enteros pequeños: aquí el orden no cambia el resultado
        for len in [0, 1, 7, 8, 9, 100, 1001] {
            let values = numbers(len);
            assert_eq!(sum_lanes(&values), sum_simple(&values), "len = {len}");
        }
    }

    #[test]
    fn dot_lanes_works() {
        assert_eq!(dot_lanes(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), 32.0);
        let values = numbers(1001);
        let expected: f32 = values.iter().map(|x| x * x).sum();
        assert_eq!(dot_lanes(&values, &values), expected);
    }

    #[test]
    #[should_panic(expected = "longitud")]
    fn dot_lanes_rejects_different_lengths() {
        dot_lanes(&[1.0; 9], &[1.0; 8]);
    }
}

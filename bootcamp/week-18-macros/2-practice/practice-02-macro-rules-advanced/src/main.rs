// Práctica 02 — macro_rules! Avanzado
//
// Tres ejercicios que cubren recursión, generación de impls y hygiene.
// Implementa los bloques marcados con todo!(). No modifiques los tests.

// ─────────────────────────────────────────────────────────────
// EJERCICIO 1: macro recursiva `max!`
//
// Calcula el máximo de 2 o más valores comparables.
//   max!(3, 1)         → 3
//   max!(3, 1, 4, 1, 5, 9) → 9
//
// Pista: caso base (1 arg) y caso recursivo (primer + resto).
// ─────────────────────────────────────────────────────────────

/// Calcula el máximo de dos o más valores.
///
/// # Examples
/// ```
/// # use practice_02_macro_rules_advanced::max;
/// assert_eq!(max!(1, 5, 3), 5);
/// ```
#[macro_export]
macro_rules! max {
    // Caso base: un solo elemento
    ($x:expr) => {
        todo!("implementar caso base")
    };

    // Caso recursivo: primero + resto (uno o más)
    ($x:expr, $($rest:expr),+) => {
        todo!("implementar caso recursivo")
    };
}

// ─────────────────────────────────────────────────────────────
// EJERCICIO 2: macro generadora de newtype `newtype!`
//
// Genera un newtype struct con conversiones básicas.
// newtype!(Meters, f64) debe generar:
//   struct Meters(f64);
//   impl From<f64> para Meters
//   impl From<Meters> para f64
//   impl Display para Meters
//
// Uso:
//   newtype!(Meters, f64);
//   let m = Meters::from(3.14);
//   println!("{}", m);  // "3.14 Meters"
// ─────────────────────────────────────────────────────────────

/// Genera un newtype con conversiones básicas.
///
/// # Examples
/// ```
/// # use practice_02_macro_rules_advanced::newtype;
/// newtype!(Kilogramos, f64);
/// let k = Kilogramos::from(70.0);
/// let value: f64 = f64::from(k);
/// assert!((value - 70.0).abs() < f64::EPSILON);
/// ```
#[macro_export]
macro_rules! newtype {
    ($name:ident, $ty:ty) => {
        // TODO: generar el struct y los tres impls
        todo!("implementar newtype!")
    };
}

// ─────────────────────────────────────────────────────────────
// EJERCICIO 3: macro `impl_ops!` — implementar operadores
//
// Genera implementaciones de Add, Sub y Mul para un tipo newtype.
//
// impl_ops!(Meters, f64);
// →  impl Add<Meters> for Meters { type Output = Meters; ... }
// →  impl Sub<Meters> for Meters { ... }
// →  impl Mul<f64>    for Meters { ... }
// ─────────────────────────────────────────────────────────────

/// Genera implementaciones de operadores aritméticos para un newtype.
///
/// # Examples
/// ```
/// # use practice_02_macro_rules_advanced::{newtype, impl_ops};
/// newtype!(Euros, f64);
/// impl_ops!(Euros, f64);
/// let a = Euros::from(10.0);
/// let b = Euros::from(5.0);
/// let c = a + b;
/// let d = c * 2.0;
/// ```
#[macro_export]
macro_rules! impl_ops {
    ($name:ident, $ty:ty) => {
        // TODO: implementar Add<$name> for $name
        //       implementar Sub<$name> for $name
        //       implementar Mul<$ty>   for $name
        todo!("implementar impl_ops!")
    };
}

fn main() {
    // Prueba manual
    let max = max!(3, 1, 4, 1, 5, 9, 2, 6);
    println!("máximo: {}", max);

    newtype!(Meters, f64);
    impl_ops!(Meters, f64);

    let a = Meters::from(3.0);
    let b = Meters::from(2.0);
    let c = a + b;
    println!("3m + 2m = {}", c);  // "5 Meters"
}

// ─────────────────────────────────────────────────────────────
// TESTS — no modificar
// ─────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    // ── max! ─────────────────────────────────────────────────
    #[test]
    fn test_max_two() {
        assert_eq!(max!(3, 7), 7);
        assert_eq!(max!(10, 2), 10);
    }

    #[test]
    fn test_max_three() {
        assert_eq!(max!(3, 1, 4), 4);
    }

    #[test]
    fn test_max_five() {
        assert_eq!(max!(3, 1, 4, 1, 5), 5);
    }

    #[test]
    fn test_max_equal() {
        assert_eq!(max!(7, 7), 7);
    }

    #[test]
    fn test_max_evaluates_once() {
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            calls
        };
        assert_eq!(max!(next(), 0), 1);
        assert_eq!(calls, 1);
    }

    // ── newtype! ─────────────────────────────────────────────────
    #[test]
    fn test_newtype_from() {
        newtype!(Grams, f64);
        let g = Grams::from(100.0);
        let v: f64 = f64::from(g);
        assert!((v - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_newtype_display() {
        newtype!(Liters, f64);
        let l = Liters::from(2.5);
        assert_eq!(format!("{}", l), "2.5 Liters");
    }

    // ── impl_ops! ────────────────────────────────────────────────
    #[test]
    fn test_impl_ops_add() {
        newtype!(Cms, f64);
        impl_ops!(Cms, f64);
        let a = Cms::from(10.0);
        let b = Cms::from(5.0);
        let c = a + b;
        assert!((f64::from(c) - 15.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_impl_ops_sub() {
        newtype!(Kgs, f64);
        impl_ops!(Kgs, f64);
        let a = Kgs::from(10.0);
        let b = Kgs::from(3.0);
        let c = a - b;
        assert!((f64::from(c) - 7.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_impl_ops_mul() {
        newtype!(Secs, f64);
        impl_ops!(Secs, f64);
        let a = Secs::from(4.0);
        let c = a * 3.0;
        assert!((f64::from(c) - 12.0).abs() < f64::EPSILON);
    }

    // ── Hygiene ─────────────────────────────────────────────────
    #[test]
    fn test_hygiene_max() {
        // Las variables internas de la macro no deben contaminar este scope
        let first = "no_pisado";
        let _ = max!(1, 2, 3);
        assert_eq!(first, "no_pisado");
    }
}

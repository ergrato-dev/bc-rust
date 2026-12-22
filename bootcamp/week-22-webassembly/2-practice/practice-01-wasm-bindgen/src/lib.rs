use wasm_bindgen::prelude::*;

/// Saluda al usuario por su nombre.
///
/// Accesible desde JavaScript como: `greet("Mundo")` → `"¡Hola, Mundo!"`
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("¡Hola, {name}!")
}

/// Suma dos números enteros.
#[wasm_bindgen]
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

/// Invierte una cadena de texto.
#[wasm_bindgen]
pub fn reverse(s: &str) -> String {
    s.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_basic() {
        assert_eq!(greet("Rust"), "¡Hola, Rust!");
    }

    #[test]
    fn sum_is_correct() {
        assert_eq!(sum(2, 3), 5);
    }

    #[test]
    fn reverse_string() {
        assert_eq!(reverse("abc"), "cba");
    }
}

// Tests de wasm-bindgen (se ejecutan en el navegador o con wasm-pack test)
#[cfg(test)]
mod wasm_tests {
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn greet_in_wasm() {
        assert_eq!(super::greet("WASM"), "¡Hola, WASM!");
    }
}

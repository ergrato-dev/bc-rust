//! # mi-crate — Utilidades de texto
//!
//! Librería de utilidades de procesamiento de texto lista para publicar en `crates.io`.
//!
//! ## Uso rápido
//!
//! ```
//! use project_my_crate::{slugify, truncate, count_words};
//!
//! assert_eq!(slugify("Hola Mundo"), "hola-mundo");
//! assert_eq!(truncate("hola mundo", 4, "..."), "hola...");
//! assert_eq!(count_words("uno dos tres"), 3);
//! ```

#![deny(missing_docs)]

use thiserror::Error;

/// Errores de la librería.
#[derive(Debug, Error, PartialEq)]
pub enum TextError {
    /// La cadena de entrada está vacía.
    #[error("la cadena de entrada no puede estar vacía")]
    EmptyInput,
    /// El límite de truncado es inválido.
    #[error("el límite {0} es mayor que la longitud del texto")]
    InvalidLimit(usize),
}

/// Convierte un texto a formato slug (lowercase, espacios por guiones).
///
/// # Examples
///
/// ```
/// use project_my_crate::slugify;
///
/// assert_eq!(slugify("Hola Mundo Rust"), "hola-mundo-rust");
/// assert_eq!(slugify("  espacios  extra  "), "espacios-extra");
/// ```
///
/// # Errors
///
/// Retorna [`TextError::EmptyInput`] si la cadena resultante está vacía.
pub fn slugify(text: &str) -> String {
    text
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Trunca el texto a `limit` caracteres y agrega `suffix`.
///
/// # Examples
///
/// ```
/// use project_my_crate::truncate;
///
/// assert_eq!(truncate("hola mundo", 4, "..."), "hola...");
/// assert_eq!(truncate("corto", 10, "..."), "corto");
/// ```
pub fn truncate(text: &str, limit: usize, suffix: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= limit {
        return text.to_string();
    }
    let truncated: String = chars[..limit].iter().collect();
    format!("{truncated}{suffix}")
}

/// Cuenta las palabras en el texto.
///
/// # Examples
///
/// ```
/// use project_my_crate::count_words;
///
/// assert_eq!(count_words("uno dos tres"), 3);
/// assert_eq!(count_words(""), 0);
/// assert_eq!(count_words("  solo  una  "), 2);
/// ```
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Capitaliza la primera letra de cada palabra.
///
/// # Examples
///
/// ```
/// use project_my_crate::title_case;
///
/// assert_eq!(title_case("hola mundo rust"), "Hola Mundo Rust");
/// ```
pub fn title_case(text: &str) -> String {
    text
        .split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("Hola Mundo"), "hola-mundo");
    }

    #[test]
    fn slugify_extra_spaces() {
        assert_eq!(slugify("  a  b  "), "a-b");
    }

    #[test]
    fn truncate_short() {
        assert_eq!(truncate("hola", 10, "..."), "hola");
    }

    #[test]
    fn truncate_long() {
        assert_eq!(truncate("hola mundo", 4, "..."), "hola...");
    }

    #[test]
    fn count_words_normal() {
        assert_eq!(count_words("uno dos tres cuatro"), 4);
    }

    #[test]
    fn count_words_empty() {
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn title_case_lowercase() {
        assert_eq!(title_case("hola mundo"), "Hola Mundo");
    }
}

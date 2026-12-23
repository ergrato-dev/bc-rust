//! Utilidades de texto.
//!
//! TODO: explica qué ofrece el crate y añade un doctest de uso rápido.

// TODO: exige documentación en toda la API pública con el lint missing_docs.

use thiserror::Error;

/// Errores del crate.
// TODO: haz que añadir una variante más adelante no sea un cambio rompedor.
#[derive(Debug, Error, PartialEq)]
pub enum TextError {
    /// El texto no contiene letras ni números.
    #[error("TODO")]
    EmptySlug,
}

/// Convierte un texto en un slug para una URL.
///
/// Pasa a minúsculas y une con un guion cada grupo de letras o números. El
/// resto de caracteres separa grupos. Las letras con tilde se conservan.
///
/// TODO: secciones `# Errors` y `# Examples`
pub fn slugify(text: &str) -> Result<String, TextError> {
    todo!("Separa por lo que no sea alfanumérico, descarta vacíos y une con guiones")
}

/// Recorta el texto a `limit` caracteres y añade `suffix` si recortó algo.
///
/// `suffix` no cuenta para el límite.
///
/// TODO: sección `# Examples`
pub fn truncate(text: &str, limit: usize, suffix: &str) -> String {
    todo!("Recorta por caracteres, no por bytes")
}

// TODO: documenta esta función, con un doctest
pub fn count_words(text: &str) -> usize {
    todo!("Cuenta las palabras")
}

// TODO: documenta esta función, con un doctest
pub fn title_case(text: &str) -> String {
    todo!("Pasa a mayúscula la primera letra de cada palabra")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_joins_words() {
        assert_eq!(slugify("Hola Mundo").as_deref(), Ok("hola-mundo"));
        assert_eq!(slugify("  a   b  ").as_deref(), Ok("a-b"));
    }

    #[test]
    fn slugify_drops_punctuation() {
        assert_eq!(slugify("¡Rust 1.99, ya!").as_deref(), Ok("rust-1-99-ya"));
        assert_eq!(slugify("Año nuevo").as_deref(), Ok("año-nuevo"));
    }

    #[test]
    fn slugify_rejects_empty_result() {
        assert_eq!(slugify(""), Err(TextError::EmptySlug));
        assert_eq!(slugify(" ¿?! "), Err(TextError::EmptySlug));
    }

    #[test]
    fn error_has_a_message() {
        assert!(TextError::EmptySlug.to_string().len() > 10);
    }

    #[test]
    fn truncate_only_when_needed() {
        assert_eq!(truncate("hola", 4, "..."), "hola");
        assert_eq!(truncate("hola mundo", 4, "..."), "hola...");
        assert_eq!(truncate("hola", 0, ""), "");
    }

    #[test]
    fn truncate_counts_chars_not_bytes() {
        assert_eq!(truncate("ñandú", 2, "…"), "ña…");
    }

    #[test]
    fn count_words_ignores_extra_spaces() {
        assert_eq!(count_words("  uno  dos\ntres "), 3);
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn title_case_capitalizes_each_word() {
        assert_eq!(title_case("hola mundo"), "Hola Mundo");
        assert_eq!(title_case("élan ñandú"), "Élan Ñandú");
    }
}

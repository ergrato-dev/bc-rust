//! # project-option-a: Tokenizador de expresiones matemáticas para Python
//!
//! Expone un lexer/parser de expresiones matemáticas a Python usando PyO3.
//!
//! ## Ejemplo de uso desde Python
//!
//! ```python
//! from capstone_option_a import tokenizar, evaluar, Lexer
//!
//! tokens = tokenizar("3 + 4 * 2")
//! # [Token(Number, "3"), Token(Plus, "+"), ...]
//!
//! result = evaluar("(3 + 4) * 2")
//! # 14.0
//! ```
#![deny(missing_docs)]

use pyo3::prelude::*;

/// Tipo de token en una expresión matemática.
#[pyclass(eq, eq_int, from_py_object)]
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// Número literal.
    Number,
    /// Operador `+`.
    Plus,
    /// Operador `-`.
    Minus,
    /// Operador `*`.
    Star,
    /// Operador `/`.
    Division,
    /// Paréntesis izquierdo.
    LeftParen,
    /// Paréntesis derecho.
    ParenDer,
}

/// Unidad léxica de una expresión matemática.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct Token {
    /// Tipo del token.
    #[pyo3(get)]
    pub kind: TokenKind,
    /// Valor textual del token.
    #[pyo3(get)]
    pub value: String,
}

#[pymethods]
impl Token {
    fn __repr__(&self) -> String {
        format!("Token({:?}, {:?})", self.kind, self.value)
    }
}

/// Tokeniza una expresión matemática y retorna la lista de tokens.
///
/// # Errores
/// Retorna un error de Python si la expresión contiene caracteres inválidos.
#[pyfunction]
pub fn tokenizar(expression: &str) -> PyResult<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = expression.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => { chars.next(); }
            '0'..='9' | '.' => {
                let mut num = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        num.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token { kind: TokenKind::Number, value: num });
            }
            '+' => { tokens.push(Token { kind: TokenKind::Plus, value: "+".into() }); chars.next(); }
            '-' => { tokens.push(Token { kind: TokenKind::Minus, value: "-".into() }); chars.next(); }
            '*' => { tokens.push(Token { kind: TokenKind::Star, value: "*".into() }); chars.next(); }
            '/' => { tokens.push(Token { kind: TokenKind::Division, value: "/".into() }); chars.next(); }
            '(' => { tokens.push(Token { kind: TokenKind::LeftParen, value: "(".into() }); chars.next(); }
            ')' => { tokens.push(Token { kind: TokenKind::ParenDer, value: ")".into() }); chars.next(); }
            _ => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    format!("Carácter inválido: '{c}'")
                ));
            }
        }
    }
    Ok(tokens)
}

/// Evalúa una expresión matemática simple (sin precedencia de operadores).
///
/// Para una implementación completa con precedencia, usar un parser Pratt.
#[pyfunction]
pub fn evaluar_simple(expression: &str) -> PyResult<f64> {
    let tokens = tokenizar(expression)?;
    if tokens.is_empty() {
        return Ok(0.0);
    }

    let first: f64 = tokens[0].value.parse().map_err(|_| {
        pyo3::exceptions::PyValueError::new_err("El primer token debe ser un número")
    })?;

    let mut result = first;
    let mut i = 1;
    while i + 1 < tokens.len() {
        let op = &tokens[i].kind;
        let operand: f64 = tokens[i + 1].value.parse().map_err(|_| {
            pyo3::exceptions::PyValueError::new_err("Operando inválido")
        })?;
        match op {
            TokenKind::Plus => result += operand,
            TokenKind::Minus => result -= operand,
            TokenKind::Star => result *= operand,
            TokenKind::Division => {
                if operand == 0.0 {
                    return Err(pyo3::exceptions::PyZeroDivisionError::new_err("División por cero"));
                }
                result /= operand;
            }
            _ => return Err(pyo3::exceptions::PyValueError::new_err("Operador esperado")),
        }
        i += 2;
    }
    Ok(result)
}

/// Módulo Python `capstone_option_a`.
#[pymodule]
fn capstone_option_a(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<TokenKind>()?;
    m.add_class::<Token>()?;
    m.add_function(wrap_pyfunction!(tokenizar, m)?)?;
    m.add_function(wrap_pyfunction!(evaluar_simple, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyo3::Python;

    #[test]
    fn tokenize_sum() {
        Python::attach(|_py| {
            let tokens = tokenizar("3 + 4").unwrap();
            assert_eq!(tokens.len(), 3);
            assert_eq!(tokens[0].value, "3");
            assert_eq!(tokens[1].value, "+");
            assert_eq!(tokens[2].value, "4");
        });
    }

    #[test]
    fn tokenize_invalid_char() {
        Python::attach(|_py| {
            assert!(tokenizar("3 @ 4").is_err());
        });
    }
}

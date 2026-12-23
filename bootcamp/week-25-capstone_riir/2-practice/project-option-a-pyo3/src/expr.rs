//! Análisis y evaluación de expresiones. Rust puro: no sabe nada de Python.

use std::fmt;

/// Niveles de anidamiento admitidos. Cada uno consume pila del proceso: sin un
/// límite, una entrada con miles de paréntesis cerraría Python de golpe.
const MAX_DEPTH: usize = 100;

/// Pieza de una expresión.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LeftParen,
    RightParen,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Number(n) => write!(f, "{n}"),
            Token::Plus => f.write_str("+"),
            Token::Minus => f.write_str("-"),
            Token::Star => f.write_str("*"),
            Token::Slash => f.write_str("/"),
            Token::LeftParen => f.write_str("("),
            Token::RightParen => f.write_str(")"),
        }
    }
}

/// Motivo por el que una expresión no se puede evaluar.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprError {
    /// Carácter desconocido. La posición cuenta caracteres, como Python.
    InvalidChar { position: usize, found: char },
    /// Número mal escrito, como `1.2.3`.
    InvalidNumber(String),
    /// Una pieza donde no toca, como el `*` de `2 + * 3`.
    UnexpectedToken(Token),
    /// La expresión termina antes de tiempo.
    UnexpectedEnd,
    /// División entre cero.
    DivisionByZero,
    /// Más de `MAX_DEPTH` niveles de anidamiento.
    TooDeep,
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Escribe un mensaje para cada variante: es lo que verá quien use Python")
    }
}

impl std::error::Error for ExprError {}

/// Separa una expresión en piezas. Los espacios no cuentan.
pub fn tokenize(source: &str) -> Result<Vec<Token>, ExprError> {
    todo!("Recorre los caracteres con su posición; un número ocupa varios")
}

/// Evalúa una expresión con `+`, `-`, `*`, `/` y paréntesis.
pub fn evaluate(source: &str) -> Result<f64, ExprError> {
    let mut parser = Parser {
        tokens: tokenize(source)?,
        position: 0,
        depth: 0,
    };
    let value = parser.expression()?;
    match parser.next() {
        None => Ok(value),
        Some(extra) => Err(ExprError::UnexpectedToken(extra)),
    }
}

/// Un método por cada regla de la gramática:
///
/// ```text
/// expression = term   { ("+" | "-") term }
/// term       = factor { ("*" | "/") factor }
/// factor     = número | "-" factor | "(" expression ")"
/// ```
///
/// La precedencia sale sola: `expression` no suma hasta que `term` ha hecho
/// todas las multiplicaciones.
struct Parser {
    tokens: Vec<Token>,
    position: usize,
    depth: usize,
}

impl Parser {
    /// Mira la siguiente pieza sin avanzar.
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.position).copied()
    }

    /// Devuelve la siguiente pieza y avanza.
    fn next(&mut self) -> Option<Token> {
        let token = self.peek()?;
        self.position += 1;
        Some(token)
    }

    fn expression(&mut self) -> Result<f64, ExprError> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.next();
                    value += self.term()?;
                }
                Some(Token::Minus) => {
                    self.next();
                    value -= self.term()?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn term(&mut self) -> Result<f64, ExprError> {
        todo!("Como expression, con * y /. Comprueba la división entre cero")
    }

    fn factor(&mut self) -> Result<f64, ExprError> {
        todo!(
            "Lleva la cuenta en {} y no pases de {MAX_DEPTH}",
            self.depth
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_ignores_spaces() {
        let expected = [Token::Number(3.5), Token::Star, Token::LeftParen];
        assert_eq!(tokenize(" 3.5*  (").unwrap(), expected);
    }

    #[test]
    fn tokenize_reports_the_problem() {
        // La posición cuenta caracteres, no bytes
        let error = ExprError::InvalidChar {
            position: 2,
            found: 'ñ',
        };
        assert_eq!(tokenize("1+ñ"), Err(error));
        assert_eq!(
            tokenize("1.2.3"),
            Err(ExprError::InvalidNumber("1.2.3".into()))
        );
    }

    #[test]
    fn evaluate_respects_precedence() {
        assert_eq!(evaluate("2 + 3 * 4"), Ok(14.0));
        assert_eq!(evaluate("(2 + 3) * 4"), Ok(20.0));
        assert_eq!(evaluate("10 - 4 - 3"), Ok(3.0));
        assert_eq!(evaluate("8 / 4 / 2"), Ok(1.0));
    }

    #[test]
    fn evaluate_accepts_negatives() {
        assert_eq!(evaluate("-3 + 5"), Ok(2.0));
        assert_eq!(evaluate("2 * -(1 + 2)"), Ok(-6.0));
    }

    #[test]
    fn evaluate_rejects_broken_expressions() {
        assert_eq!(evaluate(""), Err(ExprError::UnexpectedEnd));
        assert_eq!(evaluate("2 +"), Err(ExprError::UnexpectedEnd));
        assert_eq!(evaluate("(2 + 3"), Err(ExprError::UnexpectedEnd));
        assert_eq!(
            evaluate("2 + * 3"),
            Err(ExprError::UnexpectedToken(Token::Star))
        );
        assert_eq!(
            evaluate("2 3"),
            Err(ExprError::UnexpectedToken(Token::Number(3.0)))
        );
        assert_eq!(evaluate("1 / 0"), Err(ExprError::DivisionByZero));
    }

    #[test]
    fn evaluate_limits_nesting() {
        let nested = |n| format!("{}1{}", "(".repeat(n), ")".repeat(n));
        assert_eq!(evaluate(&nested(50)), Ok(1.0));
        assert_eq!(evaluate(&nested(100_000)), Err(ExprError::TooDeep));
        assert_eq!(
            evaluate(&("-".repeat(100_000) + "1")),
            Err(ExprError::TooDeep)
        );
    }
}

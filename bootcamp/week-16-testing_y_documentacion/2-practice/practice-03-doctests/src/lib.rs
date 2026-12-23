//! # Biblioteca de Utilidades Matematicas
//!
//! Esta biblioteca proporciona funciones matematicas
//! con documentacion completa y ejemplos ejecutables.
//!
//! ## Ejemplo
//!
//! ```
//! use practice_03_doctests::{add, factorial};
//!
//! let result = add(2, 3);
//! assert_eq!(result, 5);
//! ```

/// Suma dos numeros enteros.
///
/// # Arguments
///
/// * `a` - Primer sumando
/// * `b` - Segundo sumando
///
/// # Returns
///
/// La suma de `a` y `b`.
///
/// # Example
///
/// ```
/// use practice_03_doctests::add;
///
/// assert_eq!(add(2, 3), 5);
/// assert_eq!(add(-1, 1), 0);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Calcula el factorial de un numero.
///
/// # Arguments
///
/// * `n` - Numero del cual calcular el factorial
///
/// # Returns
///
/// El factorial de `n`.
///
/// # Panics
///
/// Produce panic si `n` es mayor que 20 (overflow).
///
/// # Example
///
/// ```
/// use practice_03_doctests::factorial;
///
/// assert_eq!(factorial(0), 1);
/// assert_eq!(factorial(5), 120);
/// ```
///
/// TODO: agrega un segundo bloque, marcado con `should_panic`, que llame a
/// `factorial` con un valor que desborde.
pub fn factorial(n: u64) -> u64 {
    if n > 20 {
        panic!("Factorial overflow para n > 20");
    }
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

/// Divide dos numeros de forma segura.
///
/// TODO: agrega las secciones `# Arguments`, `# Returns` y `# Errors`.
///
/// # Example
///
/// ```
/// todo!("Muestra un caso Ok y un caso Err");
/// ```
pub fn divide(dividend: i32, divisor: i32) -> Result<i32, &'static str> {
    if divisor == 0 {
        Err("Division por cero")
    } else {
        Ok(dividend / divisor)
    }
}

/// Verifica si un numero es primo.
///
/// TODO: agrega las secciones `# Arguments` y `# Returns`.
///
/// # Example
///
/// ```
/// todo!("Incluye los casos limite: 1, 2 y un numero par");
/// ```
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let limit = (n as f64).sqrt() as u64;
    for i in (3..=limit).step_by(2) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

/// Representa un punto en 2D.
///
/// # Example
///
/// ```
/// use practice_03_doctests::Point;
///
/// let p = Point::new(3.0, 4.0);
/// assert_eq!(p.distance_to_origin(), 5.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Coordenada X
    pub x: f64,
    /// Coordenada Y
    pub y: f64,
}

impl Point {
    /// Crea un nuevo punto.
    ///
    /// # Example
    ///
    /// ```
    /// use practice_03_doctests::Point;
    ///
    /// let origin = Point::new(0.0, 0.0);
    /// assert_eq!(origin.x, 0.0);
    /// ```
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Calcula la distancia al origen.
    ///
    /// # Example
    ///
    /// ```
    /// todo!("Usa el punto (3, 4): la distancia es exacta");
    /// ```
    pub fn distance_to_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }

    /// Calcula la distancia a otro punto.
    ///
    /// # Example
    ///
    /// ```
    /// todo!("Crea dos puntos y comprueba la distancia");
    /// ```
    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx.powi(2) + dy.powi(2)).sqrt()
    }
}

// src/shapes/rectangle.rs
// Rectangle shape implementation

use super::Shape;

/// Represents a rectangle defined by width and height
#[derive(Debug, Clone, Copy)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Creates a new rectangle with the specified dimensions
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Creates a square (width = height)
    pub fn square(side: f64) -> Self {
        todo!("width and height equal to side")
    }

    /// Checks if it's a square
    pub fn is_square(&self) -> bool {
        todo!("Compare the sides with f64::EPSILON")
    }

    /// Returns the diagonal of the rectangle
    pub fn diagonal(&self) -> f64 {
        todo!("Pythagoras: use powi(2) and sqrt()")
    }
}

impl Shape for Rectangle {
    fn name(&self) -> &str {
        todo!("\"Square\" or \"Rectangle\"")
    }

    fn is_valid(&self) -> bool {
        todo!("Both sides positive and finite. See Circle::is_valid")
    }
}

impl Default for Rectangle {
    fn default() -> Self {
        Self {
            width: 1.0,
            height: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rectangle() {
        let r = Rectangle::new(4.0, 3.0);
        assert_eq!(r.width, 4.0);
        assert_eq!(r.height, 3.0);
    }

    #[test]
    fn test_square() {
        let s = Rectangle::square(5.0);
        assert_eq!(s.width, 5.0);
        assert_eq!(s.height, 5.0);
        assert!(s.is_square());
    }

    #[test]
    fn test_not_square() {
        let r = Rectangle::new(4.0, 3.0);
        assert!(!r.is_square());
    }

    #[test]
    fn test_diagonal() {
        let r = Rectangle::new(3.0, 4.0);
        assert!((r.diagonal() - 5.0).abs() < 0.0001);
    }

    #[test]
    fn test_is_valid() {
        let r = Rectangle::new(4.0, 3.0);
        assert!(r.is_valid());
    }

    #[test]
    fn test_not_valid_zero() {
        let r = Rectangle::new(0.0, 3.0);
        assert!(!r.is_valid());
    }

    #[test]
    fn test_name_rectangle() {
        let r = Rectangle::new(4.0, 3.0);
        assert_eq!(r.name(), "Rectangle");
    }

    #[test]
    fn test_name_square() {
        let s = Rectangle::square(5.0);
        assert_eq!(s.name(), "Square");
    }

    #[test]
    fn test_default() {
        let r = Rectangle::default();
        assert_eq!(r.width, 1.0);
        assert_eq!(r.height, 1.0);
    }
}

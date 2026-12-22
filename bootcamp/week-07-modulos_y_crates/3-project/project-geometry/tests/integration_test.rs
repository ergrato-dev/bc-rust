// tests/integration_test.rs
// Tests de integración para la biblioteca de geometría

use project_geometry::calculations::{area, perimeter};
use project_geometry::format;
use project_geometry::{Circle, Rectangle, Shape, Triangle};

#[test]
fn test_full_circle() {
    let circle = Circle::new(5.0);

    assert!(circle.is_valid());
    assert_eq!(circle.name(), "Circle");

    let area_calc = area::circle_area(&circle);
    let perim_calc = perimeter::circle_perimeter(&circle);

    // π × 5² ≈ 78.54
    assert!((area_calc - 78.5398).abs() < 0.001);
    // 2π × 5 ≈ 31.42
    assert!((perim_calc - 31.4159).abs() < 0.001);
}

#[test]
fn test_full_rectangle() {
    let rect = Rectangle::new(4.0, 3.0);

    assert!(rect.is_valid());
    assert_eq!(rect.name(), "Rectangle");

    assert_eq!(area::rectangle_area(&rect), 12.0);
    assert_eq!(perimeter::rectangle_perimeter(&rect), 14.0);
}

#[test]
fn test_square_is_rectangle() {
    let square = Rectangle::square(5.0);

    assert!(square.is_valid());
    assert!(square.is_square());
    assert_eq!(square.name(), "Square");

    assert_eq!(area::rectangle_area(&square), 25.0);
    assert_eq!(perimeter::rectangle_perimeter(&square), 20.0);
}

#[test]
fn test_full_triangle() {
    let triangle = Triangle::new(3.0, 4.0, 5.0);

    assert!(triangle.is_valid());
    assert_eq!(triangle.name(), "Scalene Triangle");

    let area_calc = area::triangle_area(&triangle);
    assert!((area_calc - 6.0).abs() < 0.0001);

    assert_eq!(perimeter::triangle_perimeter(&triangle), 12.0);
}

#[test]
fn test_equilateral_triangle() {
    let tri = Triangle::equilateral(6.0);

    assert!(tri.is_valid());
    assert!(tri.is_equilateral());
    assert_eq!(tri.name(), "Equilateral Triangle");

    assert_eq!(perimeter::triangle_perimeter(&tri), 18.0);
}

#[test]
fn test_invalid_triangle_inequality() {
    let tri = Triangle::new(1.0, 2.0, 10.0);
    assert!(!tri.is_valid());
}

#[test]
fn test_invalid_negative_circle() {
    let circle = Circle::new(-5.0);
    assert!(!circle.is_valid());
}

#[test]
fn test_invalid_zero_rectangle() {
    let rect = Rectangle::new(0.0, 5.0);
    assert!(!rect.is_valid());
}

#[test]
fn test_result_format() {
    let result = format::format_result("Test", 10.0, 20.0);
    assert!(result.contains("Test"));
    assert!(result.contains("10.0"));
    assert!(result.contains("20.0"));
}

#[test]
fn test_table_format() {
    let data = vec![("Circle", 78.54, 31.42), ("Rectangle", 12.0, 14.0)];

    let table = format::format_table(&data);

    assert!(table.contains("Circle"));
    assert!(table.contains("Rectangle"));
    assert!(table.contains("Area"));
    assert!(table.contains("Perimeter"));
}

#[test]
fn test_multiple_shapes() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle::new(1.0)),
        Box::new(Rectangle::new(2.0, 3.0)),
        Box::new(Triangle::equilateral(4.0)),
    ];

    for shape in &shapes {
        assert!(shape.is_valid());
        assert!(!shape.name().is_empty());
    }
}

// tests/integration_test.rs
// Tests de integración para la biblioteca de geometría

use proyecto_geometria::calculations::{area, perimeter};
use proyecto_geometria::format;
use proyecto_geometria::{Circle, Rectangle, Shape, Triangle};

#[test]
fn test_circulo_completo() {
    let circulo = Circle::new(5.0);

    assert!(circulo.is_valid());
    assert_eq!(circulo.name(), "Circle");

    let area_calc = area::circle_area(&circulo);
    let perim_calc = perimeter::circle_perimeter(&circulo);

    // π × 5² ≈ 78.54
    assert!((area_calc - 78.5398).abs() < 0.001);
    // 2π × 5 ≈ 31.42
    assert!((perim_calc - 31.4159).abs() < 0.001);
}

#[test]
fn test_rectangulo_completo() {
    let rect = Rectangle::new(4.0, 3.0);

    assert!(rect.is_valid());
    assert_eq!(rect.name(), "Rectangle");

    assert_eq!(area::rectangle_area(&rect), 12.0);
    assert_eq!(perimeter::rectangle_perimeter(&rect), 14.0);
}

#[test]
fn test_cuadrado_es_rectangulo() {
    let cuadrado = Rectangle::square(5.0);

    assert!(cuadrado.is_valid());
    assert!(cuadrado.is_square());
    assert_eq!(cuadrado.name(), "Square");

    assert_eq!(area::rectangle_area(&cuadrado), 25.0);
    assert_eq!(perimeter::rectangle_perimeter(&cuadrado), 20.0);
}

#[test]
fn test_triangulo_completo() {
    let triangulo = Triangle::new(3.0, 4.0, 5.0);

    assert!(triangulo.is_valid());
    assert_eq!(triangulo.name(), "Scalene Triangle");

    let area_calc = area::triangle_area(&triangulo);
    assert!((area_calc - 6.0).abs() < 0.0001);

    assert_eq!(perimeter::triangle_perimeter(&triangulo), 12.0);
}

#[test]
fn test_triangulo_equilatero() {
    let tri = Triangle::equilateral(6.0);

    assert!(tri.is_valid());
    assert!(tri.is_equilateral());
    assert_eq!(tri.name(), "Equilateral Triangle");

    assert_eq!(perimeter::triangle_perimeter(&tri), 18.0);
}

#[test]
fn test_triangulo_invalido_desigualdad() {
    let tri = Triangle::new(1.0, 2.0, 10.0);
    assert!(!tri.is_valid());
}

#[test]
fn test_circulo_invalido_negativo() {
    let circulo = Circle::new(-5.0);
    assert!(!circulo.is_valid());
}

#[test]
fn test_rectangulo_invalido_cero() {
    let rect = Rectangle::new(0.0, 5.0);
    assert!(!rect.is_valid());
}

#[test]
fn test_formato_resultado() {
    let resultado = format::format_result("Test", 10.0, 20.0);
    assert!(resultado.contains("Test"));
    assert!(resultado.contains("10.0"));
    assert!(resultado.contains("20.0"));
}

#[test]
fn test_formato_tabla() {
    let datos = vec![("Circle", 78.54, 31.42), ("Rectangle", 12.0, 14.0)];

    let tabla = format::format_table(&datos);

    assert!(tabla.contains("Circle"));
    assert!(tabla.contains("Rectangle"));
    assert!(tabla.contains("Area"));
    assert!(tabla.contains("Perimeter"));
}

#[test]
fn test_multiples_formas() {
    let formas: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle::new(1.0)),
        Box::new(Rectangle::new(2.0, 3.0)),
        Box::new(Triangle::equilateral(4.0)),
    ];

    for forma in &formas {
        assert!(forma.is_valid());
        assert!(!forma.name().is_empty());
    }
}

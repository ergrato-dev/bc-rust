// ============================================
// Weekly Project: Type Calculator
// ============================================
// Week 02: Variables and Data Types
// ============================================

use std::mem::size_of;

// ============================================
// CONSTANTS
// ============================================
const PI: f64 = std::f64::consts::PI;
const DAYS_PER_YEAR: u32 = 365;
const HOURS_PER_DAY: u32 = 24;
const MINUTES_PER_HOUR: u32 = 60;

fn main() {
    println!("╔════════════════════════════════════════╗");
    println!("║   🧮 TYPE CALCULATOR - RUST           ║");
    println!("║      Week 02 Project                  ║");
    println!("╚════════════════════════════════════════╝\n");

    // Run all demos
    demo_geometry();
    demo_temperature();
    demo_statistics();
    demo_type_explorer();
    demo_age_calculator();

    println!("\n✅ Project completed");
}

// ============================================
// LEVEL 1: GEOMETRY
// ============================================
fn demo_geometry() {
    println!("═══ 📐 GEOMETRY ═══\n");

    // Rectangle
    let width: f64 = 10.0;
    let height: f64 = 5.0;
    
    let rect_area = calculate_rectangle_area(width, height);
    let rect_perimeter = calculate_rectangle_perimeter(width, height);
    
    println!("Rectangle ({}x{}):", width, height);
    println!("  Area: {:.2}", rect_area);
    println!("  Perimeter: {:.2}", rect_perimeter);

    // Circle
    let radius: f64 = 7.0;
    
    let circle_area = calculate_circle_area(radius);
    let circumference = calculate_circumference(radius);
    
    println!("\nCircle (radius {}):", radius);
    println!("  Area: {:.2}", circle_area);
    println!("  Circumference: {:.2}", circumference);
    println!();
}

fn calculate_rectangle_area(width: f64, height: f64) -> f64 {
    todo!("width times height")
}

fn calculate_rectangle_perimeter(width: f64, height: f64) -> f64 {
    todo!("Sum of the four sides")
}

fn calculate_circle_area(radius: f64) -> f64 {
    todo!("PI times the radius squared")
}

fn calculate_circumference(radius: f64) -> f64 {
    todo!("Two times PI times the radius")
}

// ============================================
// LEVEL 1: TEMPERATURE
// ============================================
fn demo_temperature() {
    println!("═══ 🌡️ TEMPERATURE ═══\n");

    let celsius: f64 = 25.0;
    let fahrenheit = celsius_to_fahrenheit(celsius);
    println!("{}°C = {:.1}°F", celsius, fahrenheit);

    let fahrenheit: f64 = 98.6;
    let celsius = fahrenheit_to_celsius(fahrenheit);
    println!("{}°F = {:.1}°C", fahrenheit, celsius);
    println!();
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    todo!("F = C * 9/5 + 32")
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    todo!("C = (F - 32) * 5/9")
}

// ============================================
// LEVEL 1: STATISTICS
// ============================================
fn demo_statistics() {
    todo!("Declare 5 i32 numbers and print their sum, average (f64), minimum and maximum")
}

// ============================================
// LEVEL 2: TYPE EXPLORER
// ============================================
fn demo_type_explorer() {
    todo!("Print size_of::<T>() for each primitive type, and MIN/MAX for the integers")
}

// ============================================
// LEVEL 2: AGE CALCULATOR
// ============================================
fn demo_age_calculator() {
    todo!("Convert an age in years to days, hours, minutes and seconds (which type fits the seconds?)")
}

// ============================================
// TESTS
// ============================================
#[cfg(test)]
mod tests {
    use super::*;

    // Geometry tests
    #[test]
    fn test_rectangle_area() {
        assert!((calculate_rectangle_area(10.0, 5.0) - 50.0).abs() < 0.001);
    }

    #[test]
    fn test_rectangle_perimeter() {
        assert!((calculate_rectangle_perimeter(10.0, 5.0) - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_circle_area() {
        let area = calculate_circle_area(1.0);
        assert!((area - PI).abs() < 0.001);
    }

    #[test]
    fn test_circumference() {
        let circ = calculate_circumference(1.0);
        assert!((circ - 2.0 * PI).abs() < 0.001);
    }

    // Temperature tests
    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < 0.001);
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < 0.001);
    }

    #[test]
    fn test_fahrenheit_to_celsius() {
        assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < 0.001);
        assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < 0.001);
    }

    #[test]
    fn test_round_trip_conversion() {
        let original = 25.0;
        let converted = fahrenheit_to_celsius(celsius_to_fahrenheit(original));
        assert!((original - converted).abs() < 0.001);
    }

    // Type tests
    #[test]
    fn test_type_sizes() {
        assert_eq!(size_of::<i8>(), 1);
        assert_eq!(size_of::<i32>(), 4);
        assert_eq!(size_of::<i64>(), 8);
        assert_eq!(size_of::<char>(), 4);
    }

    #[test]
    fn test_ranges() {
        assert_eq!(i8::MIN, -128);
        assert_eq!(i8::MAX, 127);
        assert_eq!(u8::MIN, 0);
        assert_eq!(u8::MAX, 255);
    }
}

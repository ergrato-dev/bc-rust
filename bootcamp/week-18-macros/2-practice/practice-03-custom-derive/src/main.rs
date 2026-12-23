// practice-03-custom-derive/src/main.rs
//
// Crate consumidor del derive macro `Describe`.
// Una vez que implementes impl_describe en el crate -macro, este archivo
// debe compilar y los tests deben pasar sin modificaciones.

use practice_03_custom_derive_macro::Describe;

/// Trait que el macro genera automáticamente.
/// Ya está definido aquí — el macro solo genera la impl.
pub trait Describe {
    fn describe(&self) -> String;
}

// ── Struct con campos nombrados ──────────────────────────────
#[derive(Describe, Debug)]
struct User {
    name: String,
    age: u32,
    active: bool,
}

// ── Struct con campos posicionales (tuple struct) ────────────
#[derive(Describe, Debug)]
struct Point(f64, f64);

// ── Struct unit (sin campos) ─────────────────────────────────
#[derive(Describe, Debug)]
struct Marker;

// ── Struct con un solo campo ─────────────────────────────────
#[derive(Describe, Debug)]
struct Wrapper {
    value: i64,
}

// ── Enum con las tres formas de variante ─────────────────────
#[derive(Describe, Debug)]
enum Shape {
    Empty,
    Circle(f64),
    Rect { w: u32, h: u32 },
}

fn main() {
    let u = User {
        name: String::from("Ana"),
        age: 30,
        active: true,
    };
    println!("{}", u.describe());
    // Esperado: User { name: "Ana", age: 30, active: true }

    let p = Point(3.14, 2.71);
    println!("{}", p.describe());
    // Esperado: Point { 0: 3.14, 1: 2.71 }

    let m = Marker;
    println!("{}", m.describe());
    // Esperado: Marker

    let w = Wrapper { value: -42 };
    println!("{}", w.describe());
    // Esperado: Wrapper { value: -42 }

    for shape in [Shape::Empty, Shape::Circle(2.0), Shape::Rect { w: 1, h: 2 }] {
        println!("{}", shape.describe());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_describe_named_fields() {
        let u = User {
            name: String::from("Carlos"),
            age: 25,
            active: false,
        };
        let desc = u.describe();
        assert!(desc.contains("User"), "debe contener el nombre del tipo");
        assert!(desc.contains("name"), "debe contener el campo 'name'");
        assert!(desc.contains("Carlos"), "debe contener el valor del campo");
        assert!(desc.contains("age"), "debe contener el campo 'age'");
        assert!(desc.contains("25"), "debe contener el valor numérico");
    }

    #[test]
    fn test_describe_positional_fields() {
        let p = Point(1.0, 2.0);
        let desc = p.describe();
        assert!(desc.contains("Point"), "debe contener el nombre del tipo");
        assert!(desc.contains('0'), "debe contener índice 0");
        assert!(desc.contains('1'), "debe contener índice 1");
    }

    #[test]
    fn test_describe_unit() {
        let m = Marker;
        let desc = m.describe();
        assert_eq!(desc, "Marker");
    }

    #[test]
    fn test_describe_wrapper() {
        let w = Wrapper { value: 99 };
        let desc = w.describe();
        assert!(desc.contains("Wrapper"));
        assert!(desc.contains("99"));
    }

    #[test]
    fn test_describe_exact_format() {
        assert_eq!(Point(1.0, 2.5).describe(), "Point { 0: 1.0, 1: 2.5 }");
        assert_eq!(Wrapper { value: 9 }.describe(), "Wrapper { value: 9 }");
    }

    #[test]
    fn test_describe_enum() {
        assert_eq!(Shape::Empty.describe(), "Shape::Empty");
        assert_eq!(Shape::Circle(2.0).describe(), "Shape::Circle { 0: 2.0 }");
        assert_eq!(Shape::Rect { w: 1, h: 2 }.describe(), "Shape::Rect { w: 1, h: 2 }");
    }

    #[test]
    fn test_describe_keeps_debug() {
        // derive(Describe) no debe interferir con derive(Debug)
        let u = User {
            name: String::from("Test"),
            age: 1,
            active: true,
        };
        let debug = format!("{:?}", u);
        assert!(debug.contains("User"));
    }
}

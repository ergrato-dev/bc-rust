// project-macro-toolkit/tests/integration_test.rs
//
// Tests de integración para el proyecto macro toolkit.
// Verifica que los tres macros proc y las dos macros declarativas
// funcionan correctamente en conjunto.

use project_macro_toolkit::{assert_matches, builder, log_call, map, Describe};

// ── Fixtures ─────────────────────────────────────────────────────────────────

#[derive(Describe, Debug)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Describe, Debug)]
struct Label(String);

#[derive(Describe, Debug)]
struct Empty;

#[builder]
pub struct ServerConfig {
    host: String,
    port: u16,
    max_connections: u32,
}

#[log_call]
fn double(n: i32) -> i32 {
    n * 2
}

#[log_call]
fn first_even(numbers: &[i32]) -> Option<i32> {
    for n in numbers {
        if n % 2 == 0 {
            return Some(*n);
        }
    }
    None
}

// ── Tests: Describe ───────────────────────────────────────────────────────────

#[test]
fn test_describe_named_fields() {
    let p = Point { x: 1.0, y: 2.0 };
    let d = p.describe();
    assert!(d.contains("Point"), "debe incluir nombre del tipo");
    assert!(d.contains('x'), "debe incluir campo x");
    assert!(d.contains('y'), "debe incluir campo y");
}

#[test]
fn test_describe_positional_fields() {
    let e = Label("hola".to_string());
    let d = e.describe();
    assert!(d.contains("Label"), "debe incluir nombre del tipo");
    assert!(d.contains('0'), "debe incluir índice 0");
}

#[test]
fn test_describe_unit() {
    let v = Empty;
    assert_eq!(v.describe(), "Empty");
}

// ── Tests: log_call ───────────────────────────────────────────────────────────

#[test]
fn test_log_call_correct_value() {
    assert_eq!(double(5), 10);
    assert_eq!(double(-3), -6);
    assert_eq!(double(0), 0);
}

#[test]
fn test_log_call_early_return() {
    assert_eq!(first_even(&[1, 4, 6]), Some(4));
    assert_eq!(first_even(&[1]), None);
}

// ── Tests: builder ────────────────────────────────────────────────────────────

#[test]
fn test_builder_complete() {
    let config = ServerConfigBuilder::new()
        .host("127.0.0.1".to_string())
        .port(8080)
        .max_connections(100)
        .build()
        .expect("debería construirse sin error");

    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 8080);
    assert_eq!(config.max_connections, 100);
}

#[test]
fn test_builder_missing_field_returns_error() {
    let result = ServerConfigBuilder::new()
        .host("localhost".to_string())
        // puerto y max_connections no configurados
        .build();

    assert!(result.is_err(), "build() sin campos requeridos debe retornar Err");
}

// ── Tests: macros declarativas ────────────────────────────────────────────────

#[test]
fn test_map_empty() {
    let m: std::collections::HashMap<&str, i32> = map![];
    assert!(m.is_empty());
}

#[test]
fn test_map_with_pairs() {
    let m = map!["a" => 1, "b" => 2, "c" => 3];
    assert_eq!(m.len(), 3);
    assert_eq!(m["a"], 1);
    assert_eq!(m["b"], 2);
    assert_eq!(m["c"], 3);
}

#[test]
fn test_assert_matches_ok() {
    let v: Result<i32, &str> = Ok(42);
    assert_matches!(v, Ok(_));
}

#[test]
#[should_panic]
fn test_assert_matches_fails() {
    let v: Result<i32, &str> = Err("error");
    assert_matches!(v, Ok(_));
}

#[test]
fn test_assert_matches_with_guard() {
    let v = Some(10);
    assert_matches!(v, Some(n) if n > 5);
}

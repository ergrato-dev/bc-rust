// project-macro-toolkit/src/main.rs
//
// Demo del macro toolkit completo.
// Solo compila y ejecuta cuando las tres macros del crate -derive están
// completamente implementadas.

use project_macro_toolkit::{assert_matches, builder, log_call, map, Describe};

// ── Describe ─────────────────────────────────────────────────────────────────

#[derive(Describe, Debug)]
struct Product {
    name: String,
    price: f64,
    stock: u32,
}

// ── log_call ──────────────────────────────────────────────────────────────────

#[log_call]
fn calculate_total(price: f64, amount: u32) -> f64 {
    price * amount as f64
}

// ── builder ───────────────────────────────────────────────────────────────────

#[builder]
pub struct ConnectionConfig {
    host: String,
    port: u16,
    timeout_ms: u64,
}

fn main() {
    // 1. Describe
    let p = Product {
        name: "Widget".to_string(),
        price: 9.99,
        stock: 100,
    };
    println!("Producto: {}", p.describe());

    // 2. log_call
    let total = calculate_total(9.99, 3);
    println!("Total: {:.2}", total);

    // 3. builder
    let config = ConnectionConfigBuilder::new()
        .host("localhost".to_string())
        .port(5432)
        .timeout_ms(3000)
        .build()
        .expect("Config válida");
    println!(
        "Conectando a {}:{} (límite: {} ms)",
        config.host, config.port, config.timeout_ms
    );

    // 4. Macros declarativas
    let prices = map![
        "widget" => 9.99_f64,
        "gadget" => 24.99_f64,
    ];
    println!("Widget cuesta {:.2}", prices["widget"]);

    let result: Option<i32> = Some(42);
    assert_matches!(result, Some(_));
    println!("assert_matches! OK");
}

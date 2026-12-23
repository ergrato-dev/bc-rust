//! Se ejecutan dentro de WASM: `wasm-pack test --node`
#![cfg(target_arch = "wasm32")]

use project_wasm_calculator::Calculator;
use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn adds_in_wasm() {
    let mut calc = Calculator::new();
    assert_eq!(calc.add(2.0), 2.0);
}

// TODO: comprueba que `divide(0.0)` y `undo()` sin operaciones devuelven error.
// JsError solo existe en WASM: por eso este test no puede ir en src/lib.rs.

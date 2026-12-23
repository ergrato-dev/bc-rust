//! Se ejecutan dentro de WASM: `wasm-pack test --node`
#![cfg(target_arch = "wasm32")]

use project_option_c_wasm::Statistics;
use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn constructor_rejects_empty_data() {
    assert!(Statistics::new(vec![]).is_err());
}

// TODO: prueba también correlation

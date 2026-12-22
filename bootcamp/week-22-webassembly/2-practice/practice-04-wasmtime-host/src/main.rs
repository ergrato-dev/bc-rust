use wasmtime::*;

/// Módulo WASM mínimo en formato WAT (WebAssembly Text Format).
///
/// Define una función `sum` que recibe dos i32 y retorna su suma.
const WASM_SUM: &str = r#"
(module
  (func (export "sum") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.add
  )
)
"#;

fn main() -> anyhow::Result<()> {
    // Crear el motor y el almacén de estado
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());

    // Compilar el módulo WAT directamente
    let module = Module::new(&engine, WASM_SUM)?;

    // Instanciar sin imports
    let instance = Instance::new(&mut store, &module, &[])?;

    // Obtener la función exportada
    let sum = instance
        .get_typed_func::<(i32, i32), i32>(&mut store, "sum")?;

    // Llamar a la función WASM
    let result = sum.call(&mut store, (10, 32))?;
    println!("sum(10, 32) = {result}");
    assert_eq!(result, 42, "El resultado debe ser 42");

    let result2 = sum.call(&mut store, (100, -58))?;
    println!("sum(100, -58) = {result2}");
    assert_eq!(result2, 42, "El resultado debe ser 42");

    println!("✓ Wasmtime ejecutó el módulo WASM correctamente");
    Ok(())
}

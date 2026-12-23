//! Práctica 04: Ejecutar WASM desde Rust con Wasmtime
//!
//! `run_sum` está resuelta y sirve de modelo. Los módulos están en WAT, el
//! formato de texto de WebAssembly: no hace falta modificarlos.

use wasmtime::*;

/// Exporta `sum(a, b)`. No importa nada del host.
const SUM: &str = r#"
(module
  (func (export "sum") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.add))
"#;

/// Exporta `countdown(n)`, que llama a la función `host.emit` con n, n-1, ..., 1.
const COUNTDOWN: &str = r#"
(module
  (import "host" "emit" (func $emit (param i32)))
  (func (export "countdown") (param $n i32)
    (loop $next
      (if (i32.gt_s (local.get $n) (i32.const 0))
        (then
          (call $emit (local.get $n))
          (local.set $n (i32.sub (local.get $n) (i32.const 1)))
          (br $next))))))
"#;

/// Exporta `spin()`, que no termina nunca.
const SPIN: &str = r#"
(module
  (func (export "spin")
    (loop $forever (br $forever))))
"#;

/// Ejecuta `sum` dentro de WASM.
fn run_sum(a: i32, b: i32) -> Result<i32> {
    let engine = Engine::default();
    let module = Module::new(&engine, SUM)?;
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[])?;
    let sum = instance.get_typed_func::<(i32, i32), i32>(&mut store, "sum")?;
    sum.call(&mut store, (a, b))
}

/// Ejecuta `countdown` y devuelve los números que emitió el módulo.
fn run_countdown(from: i32) -> Result<Vec<i32>> {
    let engine = Engine::default();
    let module = Module::new(&engine, COUNTDOWN)?;
    // El Store guarda los datos del host: aquí, los números recibidos.
    let mut store = Store::new(&engine, Vec::<i32>::new());
    let mut linker = Linker::new(&engine);
    // TODO: define `host.emit` con linker.func_wrap. La función recibe un
    // Caller<'_, Vec<i32>> y el número, y lo guarda en los datos del Store.

    let instance = linker.instantiate(&mut store, &module)?;
    // TODO: obtén `countdown`, llámala y devuelve los datos del Store.
    todo!("Llama a countdown({from}) con {instance:?}")
}

/// Ejecuta `spin` con `fuel` unidades de combustible.
///
/// El módulo no es de fiar: el host debe recuperar el control. Devuelve la
/// causa por la que se detuvo.
fn run_spin(fuel: u64) -> Result<Trap> {
    // TODO: activa el combustible en un Config, crea con él el Engine, y da
    // `fuel` unidades al Store. La llamada a `spin` devolverá un error.
    todo!("Ejecuta spin y devuelve el Trap que lo detuvo")
}

fn main() -> Result<()> {
    println!("sum(10, 32) = {}", run_sum(10, 32)?);
    println!("countdown(3) emite {:?}", run_countdown(3)?);
    println!("spin() se detuvo: {}", run_spin(10_000)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_runs_in_wasm() {
        assert_eq!(run_sum(10, 32).unwrap(), 42);
        assert_eq!(run_sum(i32::MAX, 1).unwrap(), i32::MIN);
    }

    #[test]
    fn countdown_calls_the_host() {
        assert_eq!(run_countdown(3).unwrap(), [3, 2, 1]);
        assert!(run_countdown(0).unwrap().is_empty());
    }

    #[test]
    fn spin_runs_out_of_fuel() {
        assert_eq!(run_spin(10_000).unwrap(), Trap::OutOfFuel);
    }
}

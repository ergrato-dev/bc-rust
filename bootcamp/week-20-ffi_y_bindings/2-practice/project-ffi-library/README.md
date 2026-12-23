# Proyecto — `project-ffi-library`: Motor de Estadísticas con API C

## 🎯 Objetivo
Implementar una librería de Rust con API C: crear y destruir un objeto opaco, operar sobre él y comunicar los errores sin `panic!`.

## 📋 Instrucciones

`FfiError` y `dataset_len` están resueltos y sirven de modelo. Completa en `src/lib.rs`:

1. `dataset_new` y `dataset_free`
2. `dataset_push`
3. `dataset_mean`: el resultado sale por el puntero `out`
4. `dataset_label` y `dataset_string_free`
5. La sección `# Safety` de cada función
6. Genera el header y usa la librería desde C

`DataSet` no lleva `#[repr(C)]`: C solo guarda el puntero y nunca lee sus campos. `FfiError` sí, porque C recibe su valor.

## 🛠️ Cómo probarla desde C

En el contenedor, desde la carpeta del proyecto:

```bash
cargo build
cbindgen --config cbindgen.toml --output target/dataset.h
gcc -Wall -Wextra examples/main.c -Itarget -L/workspace/target/debug \
    -lproject_ffi_library -Wl,-rpath,/workspace/target/debug -o target/demo
./target/demo   # ventas: 2 valores, media 15.0
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (6 tests)
- [ ] `examples/main.c` compila y muestra el resultado esperado
- [ ] Punteros nulos manejados sin panic en todas las funciones
- [ ] `# Safety` en cada función y `// SAFETY:` en cada bloque `unsafe`
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] No hay fugas de memoria: `cargo +nightly miri test` no informa de ninguna

## 💡 Pistas

- Un panic en una función `extern "C"` aborta el proceso, y `todo!()` es un panic: mientras quede alguno, ejecuta los tests de uno en uno (`cargo test new_rejects`)
- Quien reserva la memoria la libera: lo que sale con `into_raw` vuelve con `from_raw`
- `ptr.as_ref()` y `ptr.as_mut()` devuelven `None` si el puntero es nulo
- En `dataset_mean`, comprueba todo antes de escribir en `out`

# Opción C — Estadística para JavaScript

## 🎯 Objetivo

Compilar a WebAssembly una librería de estadística que se use desde JavaScript con naturalidad.

## 📋 Instrucciones

Completa `src/lib.rs`:

1. **`Display` de `StatsError`**: el mensaje de la excepción en JavaScript.
2. **`Statistics::from_values`**: comprueba y ordena los datos. Con datos ya válidos, los demás métodos no pueden fallar.
3. **`median`** y **`std_deviation`**. En JavaScript, la segunda debe llamarse `stdDeviation`.
4. **`try_correlation`**, y una función **`correlation`** que la exporte.

La correlación de Pearson, con `dx` y `dy` como distancias a la media de cada serie:

```text
suma(dx · dy) / ( raíz(suma(dx²)) · raíz(suma(dy²)) )
```

Después, añade en `tests/wasm.rs` una prueba de `correlation`.

Cuando los tests pasen, **amplía el proyecto** con el dominio que te asigne el instructor. Por ejemplo: otra medida y una página web que la muestre con datos de tu dominio.

## 🛠️ Cómo probar

```bash
cargo test -p project-option-c-wasm

# En el contenedor, desde esta carpeta
wasm-pack test --node
wasm-pack build --target nodejs && node check.cjs   # Correcto
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan y `check.cjs` muestra `Correcto`
- [ ] Los datos no válidos lanzan una excepción con un mensaje claro; nunca devuelven `NaN`
- [ ] La API de JavaScript usa nombres de JavaScript
- [ ] `cargo clippy -p project-option-c-wasm --all-targets -- -D warnings` y `cargo fmt --check` pasan limpios
- [ ] La ampliación tiene tests y está documentada en este README

## 💡 Pistas

- `f64` no implementa `Ord`. `f64::total_cmp` sirve para ordenar.
- `?` convierte en `JsError` cualquier tipo que implemente `std::error::Error`.
- `JsError` solo funciona dentro de WASM: con `cargo test`, prueba las funciones que devuelven `StatsError`.
- Atributos útiles: `#[wasm_bindgen]` y `#[wasm_bindgen(js_name = nombre)]`.

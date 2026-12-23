# Opción A — Expresiones para Python

## 🎯 Objetivo

Escribir en Rust un evaluador de expresiones matemáticas y usarlo desde Python como un módulo más.

## 📋 Instrucciones

El código está separado en dos partes: `expr.rs` es Rust puro y `lib.rs` traduce entre Python y Rust.

En `src/expr.rs`:

1. **`Display` de `ExprError`**: el mensaje que verá quien use Python.
2. **`tokenize`**: separa la expresión en piezas.
3. **`term` y `factor`**: `expression` está resuelto como modelo. Cada método sigue una regla de la gramática del comentario de `Parser`.

En `src/lib.rs`, donde `tokenize` sirve de modelo:

4. **`From<ExprError> for PyErr`**: elige la excepción de cada error.
5. **`evaluate`**: expón la función, documéntala y regístrala.

Cuando los tests pasen, **amplía el proyecto** con el dominio que te asigne el instructor. Por ejemplo: variables con nombre, funciones propias del dominio o unidades.

## 🛠️ Cómo probar

```bash
# En el contenedor, que trae Python y maturin
cargo test -p project-option-a-pyo3

# Desde esta carpeta
uv venv && source .venv/bin/activate
maturin develop --uv
python check.py   # Correcto
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan y `check.py` muestra `Correcto`
- [ ] Ninguna entrada cierra Python: siempre hay una excepción
- [ ] `expr.rs` no usa `pyo3`
- [ ] `cargo clippy -p project-option-a-pyo3 --all-targets -- -D warnings` y `cargo fmt --check` pasan limpios
- [ ] La ampliación tiene tests y está documentada en este README

## 💡 Pistas

- `chars().enumerate().peekable()` da cada carácter con su posición; `next_if` avanza solo si se cumple una condición.
- En `factor`, suma 1 a `depth` al entrar y réstalo al salir.
- `expression` consume una suma entera: tras un `(`, llámala y comprueba que después viene `)`.
- `PyValueError::new_err(mensaje)` crea la excepción, sin lanzarla.

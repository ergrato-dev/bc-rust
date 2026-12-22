# Práctica 03 — Python Bindings con PyO3

## 🎯 Objetivo
Crear una extensión Python nativa en Rust usando PyO3 y `maturin`.

## 📋 Instrucciones

1. Implementar `#[pyfunction] fn sum(a: i64, b: i64) -> i64`
2. Implementar `#[pyfunction] fn count_words(text: &str) -> usize`
3. Crear `#[pyclass] struct Counter` con métodos `#[pymethods]`
4. Registrar todo en el `#[pymodule]`
5. Compilar y probar desde Python con `maturin develop`

## 🛠️ Cómo compilar y probar

```bash
# Instalar maturin (ya viene en el contenedor)
uv tool install maturin==1.15.0

# Crear y activar un entorno virtual en la práctica
uv venv && source .venv/bin/activate

# Compilar en modo desarrollo (instala en el venv actual)
maturin develop --uv

# Probar desde Python
python3 -c "
import practice_03_pyo3_basic as m
print(m.sum(2, 3))           # 5
print(m.count_words('hola mundo rust'))  # 3
c = m.Counter(0)
c.increment()
print(c.value())              # 1
"
```

## ✅ Criterios de Aceptación

- [ ] `maturin develop` compila sin errores
- [ ] Las 3 funciones/clase son accesibles desde Python
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] Manejo de errores Python con `PyErr` (al menos 1 función que pueda fallar)

## 💡 Pistas

- `PyResult<T>` es el tipo de retorno para funciones que pueden lanzar excepciones Python
- `#[pyo3(get, set)]` expone campos de un `#[pyclass]` como propiedades Python
- `maturin build --release` genera un `.whl` instalable

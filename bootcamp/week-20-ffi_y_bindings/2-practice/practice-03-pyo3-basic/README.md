# Práctica 03 — Python Bindings con PyO3

## 🎯 Objetivo
Crear una extensión Python nativa en Rust usando PyO3 y `maturin`.

## 📋 Instrucciones

`sum` está resuelta y registrada; sirve de modelo. Completa:

1. `mean`: media de una lista, con `ValueError` si está vacía
2. `word_frequencies`: cuántas veces aparece cada palabra
3. `Counter`: los métodos y los atributos que PyO3 necesita
4. El `#[pymodule]`: registra lo anterior
5. Compila con `maturin develop` y pruébalo desde Python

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
print(m.sum(2, 3))                       # 5
print(m.mean([1.0, 2.0, 6.0]))           # 3.0
print(m.word_frequencies('uno dos uno'))  # {'uno': 2, 'dos': 1}
c = m.Counter(10)
c.increment()
print(c, c.value)                        # Counter(11) 11
m.mean([])                               # ValueError
"
```

El orden de las claves del diccionario puede variar.

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests; en el contenedor, que trae la librería de Python)
- [ ] `maturin develop` compila sin errores
- [ ] El script de Python muestra los valores esperados
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `PyResult<T>` es el tipo de retorno para funciones que pueden lanzar excepciones Python
- Los tests llaman a las funciones desde Rust: si olvidas registrarlas, solo lo notarás en Python
- `maturin build --release` genera un `.whl` instalable

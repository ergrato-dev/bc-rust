# 📖 05 — Bindings Python con PyO3 y Node.js con napi-rs

## PyO3: Rust como extensión Python

PyO3 permite escribir módulos Python nativos en Rust. El módulo compilado
es un archivo `.so` (Linux) que Python importa directamente — sin overhead
de IPC ni subprocesos. Convertir los argumentos sí tiene un coste: una `list`
que llega como `Vec<f64>` se copia entera.

```text
┌──────────────────────────────────────────────────────────────────┐
│                   ARQUITECTURA PyO3                              │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Python script                                                   │
│  ┌─────────────────────────────────┐                            │
│  │  import mi_modulo                │                            │
│  │  resultado = mi_modulo.calcular()│                            │
│  └────────────────┬────────────────┘                            │
│                   │  CPython C API                               │
│                   ▼                                              │
│  ┌─────────────────────────────────┐                            │
│  │  mi_modulo.so (cdylib)           │                            │
│  │  ┌───────────────────────────┐  │                            │
│  │  │  Rust + PyO3              │  │                            │
│  │  │  #[pyfunction] calcular() │  │                            │
│  │  └───────────────────────────┘  │                            │
│  └─────────────────────────────────┘                            │
│                                                                  │
│  Mismo proceso — sin serializar ni enviar datos entre procesos   │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## Configuración inicial con maturin

```bash
# Instalar maturin (ya viene en el contenedor)
uv tool install maturin==1.15.0

# Crear y activar un entorno virtual en el proyecto
uv venv && source .venv/bin/activate

# Crear nuevo proyecto PyO3 desde cero
maturin init --bindings pyo3

# Compilar e instalar en el virtualenv activo (desarrollo)
maturin develop --uv

# Compilar wheel de distribución
maturin build --release
```

`cargo test` también funciona: una `#[pyfunction]` se puede llamar desde Rust como
una función normal. Necesita la librería de Python para enlazar; el contenedor la trae.

`Cargo.toml` mínimo:

```toml
[package]
name    = "mi-extension"
version = "0.1.0"
edition = "2024"

[lib]
name       = "mi_extension"   # nombre del módulo Python
crate-type = ["cdylib"]

[dependencies]
pyo3 = "0.29.3"
```

---

## `#[pyfunction]` — funciones Python

```rust
use pyo3::prelude::*;

/// Suma dos números — docstring visible desde Python como `help(suma)`.
#[pyfunction]
fn suma(a: f64, b: f64) -> f64 {
    a + b
}

/// Función que puede fallar → retorna PyResult
#[pyfunction]
fn dividir(a: f64, b: f64) -> PyResult<f64> {
    if b == 0.0 {
        // Lanzar excepción Python ZeroDivisionError
        return Err(pyo3::exceptions::PyZeroDivisionError::new_err(
            "división por cero"
        ));
    }
    Ok(a / b)
}

/// Acepta tipos Python nativos
#[pyfunction]
fn contar_palabras(texto: &str) -> usize {
    texto.split_whitespace().count()
}

/// Trabaja con listas Python
#[pyfunction]
fn suma_lista(numeros: Vec<f64>) -> f64 {
    numeros.iter().sum()
}
```

---

## `#[pyclass]` — clases Python

```rust
use pyo3::prelude::*;

/// Clase expuesta a Python como `mi_extension.Pila`
#[pyclass]
pub struct Pila {
    datos: Vec<i64>,
}

#[pymethods]
impl Pila {
    /// Constructor: `Pila()` en Python
    #[new]
    fn new() -> Self {
        Pila { datos: Vec::new() }
    }

    /// `pila.push(valor)`
    fn push(&mut self, valor: i64) {
        self.datos.push(valor);
    }

    /// `pila.pop()` — retorna None si está vacía
    fn pop(&mut self) -> Option<i64> {
        self.datos.pop()
    }

    /// `len(pila)` — protocolo Python
    fn __len__(&self) -> usize {
        self.datos.len()
    }

    /// `repr(pila)` — representación legible
    fn __repr__(&self) -> String {
        format!("Pila({:?})", self.datos)
    }

    /// Propiedad: `pila.vacia`
    #[getter]
    fn vacia(&self) -> bool {
        self.datos.is_empty()
    }
}
```

---

## `#[pymodule]` — registrar el módulo

```rust,ignore
use pyo3::prelude::*;

// Funciones y clases definidas arriba...

/// El nombre de la función DEBE coincidir con el `name` en Cargo.toml [lib].
#[pymodule]
fn mi_extension(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(suma, m)?)?;
    m.add_function(wrap_pyfunction!(dividir, m)?)?;
    m.add_function(wrap_pyfunction!(contar_palabras, m)?)?;
    m.add_function(wrap_pyfunction!(suma_lista, m)?)?;
    m.add_class::<Pila>()?;
    // Constantes
    m.add("VERSION", "1.0.0")?;
    Ok(())
}
```

Uso desde Python:

```python
import mi_extension

print(mi_extension.suma(3.0, 4.0))     # 7.0
print(mi_extension.dividir(10.0, 2.0)) # 5.0

pila = mi_extension.Pila()
pila.push(42)
pila.push(99)
print(len(pila))   # 2
print(pila.pop())  # 99
```

---

## napi-rs: Rust como addon Node.js

`napi-rs` es el framework más usado para addons nativos de Node.js escritos en
Rust; es un proyecto de la comunidad. Usa Node-API (antes N-API), la interfaz de
Node.js que mantiene la compatibilidad entre versiones.

```text
┌──────────────────────────────────────────────────────────────────┐
│                  ARQUITECTURA napi-rs                            │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  JavaScript / TypeScript                                         │
│  ┌──────────────────────────────────────┐                       │
│  │  const { suma } = require('./index') │                       │
│  │  suma(3, 4)  // 7                    │                       │
│  └───────────────────┬──────────────────┘                       │
│                      │  Node-API (ABI estable)                   │
│                      ▼                                           │
│  ┌──────────────────────────────────────┐                       │
│  │  mi-addon.linux-x64-gnu.node (cdylib)│                       │
│  │  ┌────────────────────────────────┐  │                       │
│  │  │  Rust + napi-rs                │  │                       │
│  │  │  #[napi] pub fn suma(...)      │  │                       │
│  │  └────────────────────────────────┘  │                       │
│  └──────────────────────────────────────┘                       │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## Configuración napi-rs

```toml
# Cargo.toml
[package]
name    = "mi-addon"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
napi        = "3.16.3"
napi-derive = "3.7.2"

[build-dependencies]
napi-build = "2.6.0"
```

```rust,ignore
// build.rs — obligatorio para napi-rs
fn main() {
    napi_build::setup();
}
```

---

## `#[napi]` — funciones y clases para Node.js

```rust
use napi_derive::napi;

/// Función simple: automáticamente genera la type definition TypeScript.
#[napi]
pub fn suma(a: f64, b: f64) -> f64 {
    a + b
}

/// Clase para Node.js
#[napi]
pub struct Contador {
    valor: i64,
}

#[napi]
impl Contador {
    /// Constructor `new Contador(inicial)`
    #[napi(constructor)]
    pub fn new(inicial: i64) -> Self {
        Contador { valor: inicial }
    }

    /// Método `contador.incrementar()`
    #[napi]
    pub fn incrementar(&mut self) {
        self.valor += 1;
    }

    /// Getter `contador.valor`
    #[napi(getter)]
    pub fn valor(&self) -> i64 {
        self.valor
    }
}

fn main() {} // solo para compilar el ejemplo suelto: un addon no lleva main
```

### Enteros grandes

| Rust | JavaScript | Rango |
|------|------------|-------|
| `i32`, `u32`, `f64` | `number` | Exacto |
| `i64` | `number` | Exacto solo hasta 2^53 |
| `u64` | `bigint` | Exacto; requiere la feature `napi6` |

### Funciones asíncronas

Una `async fn` llega a JavaScript como una `Promise`. Hay que activar una feature:

```toml
[dependencies]
napi  = { version = "3.16.3", features = ["async"] }
tokio = { version = "1.53.4", features = ["time"] }
```

```rust,ignore
#[napi]
pub async fn suma_lenta(a: f64, b: f64) -> f64 {
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    a + b
}
```

---

## Compilar y usar napi-rs

```bash
# Compilar para la plataforma actual
napi build --platform

# Compilar en modo release
napi build --platform --release

# El resultado:
#   mi-addon.linux-x64-gnu.node  el binario de esta plataforma
#   index.js                     carga el binario que corresponda
#   index.d.ts                   tipos de TypeScript
```

Uso desde JavaScript/TypeScript:

```typescript
import { suma, Contador } from './index'

console.log(suma(3, 4))      // 7

const c = new Contador(0)
c.incrementar()
c.incrementar()
console.log(c.valor)          // 2
```

---

## Comparación PyO3 vs napi-rs vs cbindgen

| Aspecto | PyO3 | napi-rs | cbindgen (C) |
|---------|------|---------|--------------|
| Lenguaje destino | Python | Node.js | C / C++ / cualquiera |
| Build tool | maturin | napi CLI | cbindgen |
| Tipos automáticos | No (.pyi manual) | Sí (.d.ts) | Sí (.h) |
| Async | `#[pyfunction]` + asyncio | `async fn` + Promise | No (manual) |
| Clases/objetos | `#[pyclass]` | `#[napi]` struct | Opaque pointer |
| Error handling | `PyResult<T>` | `napi::Result<T>` | Código de retorno |
| Madurez | Alta | Alta | Muy alta |

---

## Anti-patrones comunes con PyO3 y napi-rs

El GIL es el cerrojo que solo deja ejecutar Python a un hilo a la vez. Una
`#[pyfunction]` se ejecuta con él tomado.

```rust
use pyo3::prelude::*;

fn computo_pesado() -> u64 {
    (0..1_000_000u64).map(|n| n % 7).sum()
}

// ❌ PyO3: conservar el GIL durante un cómputo largo
#[pyfunction]
fn calcular_bloqueando() -> u64 {
    computo_pesado() // los demás hilos de Python esperan
}

// ✅ PyO3: soltar el GIL durante el cómputo
#[pyfunction]
fn calcular(py: Python<'_>) -> u64 {
    py.detach(computo_pesado) // Python puede ejecutar otros hilos
}
```

`detach` se llamaba `allow_threads` en versiones antiguas de PyO3; muchos
tutoriales usan todavía ese nombre.

```rust,ignore
// ❌ napi-rs: bloquear el event loop de Node
#[napi]
pub fn operacion_bloqueante() -> String {
    std::thread::sleep(std::time::Duration::from_secs(5)); // Bloquea Node!
    "listo".to_string()
}

// ✅ napi-rs: usar async para operaciones lentas
#[napi]
pub async fn operacion_lenta() -> String {
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    "listo".to_string()
}
```

---

## Distribución: maturin publish

```bash
# Publicar en PyPI (requiere cuenta)
maturin publish

# Construir wheels para múltiples plataformas (en CI)
# usa cibuildwheel o maturin action en GitHub Actions

# napi-rs: publicar en el registro de npm (prepara un paquete por plataforma)
napi pre-publish
pnpm publish
```

`maturin` genera wheels que incluyen el binario nativo compilado —
el usuario final instala con `uv add mi-paquete` sin necesidad
de tener Rust instalado.

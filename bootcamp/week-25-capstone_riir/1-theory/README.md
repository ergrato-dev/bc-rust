# Semana 25 — Capstone: una librería lista para otras personas

Esta semana no hay lenguaje nuevo. El objetivo es terminar un proyecto que otra persona pueda instalar, usar y mantener.

## 1. Las cuatro opciones

![Opciones del capstone](../0-assets/01-opciones-capstone.svg)

"Rewrite It In Rust" (RIIR) es la costumbre, medio en broma, de reescribir en Rust herramientas que ya existen.

| Opción | Proyecto | Herramientas | Repasa la semana |
|--------|----------|--------------|------------------|
| **A** | Expresiones matemáticas para Python | `pyo3`, `maturin` | 20 |
| **B** | Programa de terminal, como `wc` | `clap` | 06 y 16 |
| **C** | Estadística para JavaScript | `wasm-bindgen`, `wasm-pack` | 22 |
| **D** | Hashes con API C | `cbindgen` | 19 y 20 |

Elige según quién va a usar el resultado. Si no lo tienes claro, la B es la que menos herramientas externas necesita.

### ¿Conviene reescribir?

Reescribir cuesta más de lo que parece: el programa original contiene años de casos raros resueltos. Tiene sentido si hay un motivo que puedas medir:

- Una parte concreta es lenta y ya la has medido (semana 23).
- Procesa datos de fuera y ha tenido errores de memoria.
- Es difícil de distribuir, y un solo ejecutable lo resuelve.

Casi siempre compensa más **sustituir solo esa parte** y llamarla desde el programa original. Las opciones A, C y D hacen eso.

---

## 2. Separar el núcleo de la frontera

![Las cuatro integraciones](../0-assets/03-integraciones.svg)

Los cuatro proyectos se organizan igual:

```text
Python, JavaScript, C o terminal
        │
     frontera     traduce tipos y errores; no decide nada
        │
      núcleo      Rust puro, con sus propios errores
```

El núcleo se prueba con `cargo test`, sin Python ni navegador, y podría usarse con otra frontera. Este es un ejemplo de núcleo, que convierte textos como `1h30m`:

```rust
use std::fmt;

/// Motivo por el que un texto no es una duración.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DuracionError {
    /// El texto está vacío.
    Vacia,
    /// Falta el número o la unidad no es `h` ni `m`.
    NoValida(String),
}

impl fmt::Display for DuracionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vacia => f.write_str("la duración está vacía"),
            Self::NoValida(texto) => write!(f, "duración no válida: {texto:?}"),
        }
    }
}

impl std::error::Error for DuracionError {}

/// Convierte `1h30m`, `2h` o `45m` en minutos.
pub fn minutos(texto: &str) -> Result<u32, DuracionError> {
    if texto.is_empty() {
        return Err(DuracionError::Vacia);
    }
    let error = || DuracionError::NoValida(texto.to_string());
    let numero = |n: &str| n.parse::<u32>().map_err(|_| error());

    let (horas, resto) = match texto.split_once('h') {
        Some((horas, resto)) => (numero(horas)?, resto),
        None => (0, texto),
    };
    let minutos = match resto {
        "" => 0,
        _ => numero(resto.strip_suffix('m').ok_or_else(error)?)?,
    };
    horas
        .checked_mul(60)
        .and_then(|m| m.checked_add(minutos))
        .ok_or_else(error)
}

assert_eq!(minutos("1h30m"), Ok(90));
assert_eq!(minutos("45m"), Ok(45));
assert_eq!(minutos(""), Err(DuracionError::Vacia));
assert!(minutos("99999999999h").is_err()); // demasiado grande: error, no panic
```

Qué hace la frontera con cada error:

| Frontera | El `Err` se convierte en |
|----------|--------------------------|
| Python | Una excepción: `ValueError`, `KeyError`… |
| JavaScript | Una excepción, con `JsError` |
| C | Un código de estado; el resultado sale por un puntero |
| Terminal | Un mensaje en `stderr` y un código de salida distinto de 0 |

### Los datos vienen de fuera

El núcleo recibe datos que no controlas. Antes de terminar, prueba con:

- Una entrada vacía, y otra enorme.
- Texto que no es ASCII, y bytes que no son UTF-8.
- `NaN` e infinitos, si hay decimales.
- Los valores mínimo y máximo de cada tipo.
- Estructuras muy anidadas, si hay recursión. Desbordar la pila cierra el proceso y no se puede capturar.

---

## 3. Diseñar la API

![Diseño de API](../0-assets/02-api-design.svg)

Es un resumen de la semana 21. Empieza escribiendo cómo te gustaría **usar** la librería y deduce de ahí las firmas.

| Regla | Ejemplo |
|-------|---------|
| Los getters no llevan `get_` | `nombre()`, no `get_nombre()` |
| El prefijo indica el coste | `as_` gratis, `to_` copia, `into_` consume |
| Convertir desde texto es un trait | `impl FromStr`, no un método `from_str` propio |
| Pide lo mínimo | `&str`, no `&String`; `impl BufRead`, no `File` |
| Haz privados los campos | Podrás cambiarlos sin romper nada |

Si crear un objeto tiene muchas opciones, usa un builder. Comprueba los datos en `build`:

```rust
/// Aviso programado.
#[derive(Debug, PartialEq)]
pub struct Aviso {
    texto: String,
    repeticiones: u8,
}

/// Prepara un [`Aviso`].
pub struct AvisoBuilder {
    texto: String,
    repeticiones: u8,
}

impl Aviso {
    /// Lo obligatorio se pide aquí; lo opcional, con los métodos del builder.
    pub fn builder(texto: impl Into<String>) -> AvisoBuilder {
        AvisoBuilder { texto: texto.into(), repeticiones: 1 }
    }
}

impl AvisoBuilder {
    /// Veces que suena. Por defecto, 1.
    pub fn repeticiones(mut self, n: u8) -> Self {
        self.repeticiones = n;
        self
    }

    /// Devuelve `None` si el aviso no sonaría nunca.
    pub fn build(self) -> Option<Aviso> {
        (self.repeticiones > 0).then_some(Aviso {
            texto: self.texto,
            repeticiones: self.repeticiones,
        })
    }
}

assert!(Aviso::builder("Riego").repeticiones(3).build().is_some());
assert!(Aviso::builder("Riego").repeticiones(0).build().is_none());
```

---

## 4. Documentar

`#![deny(missing_docs)]` convierte en error cualquier elemento público sin documentar:

```rust,ignore
#![deny(missing_docs)]
//! Un crate documentado.

pub fn sin_documentar() {}
```

El lint solo comprueba que haya un comentario. Que sea útil depende de ti:

| Sección | Cuándo |
|---------|--------|
| `# Examples` | En todo lo importante. `cargo test` los ejecuta |
| `# Errors` | Si devuelve `Result`: qué error y cuándo |
| `# Panics` | Si puede entrar en `panic!` |
| `# Safety` | Si es `unsafe`: qué debe garantizar quien llama |

### El README

Quien llega por primera vez quiere saber, en este orden:

1. Qué hace, en una frase.
2. Un ejemplo que pueda copiar.
3. Cómo se instala.
4. Qué **no** hace: límites y casos no admitidos.

---

## 5. Probar

![Flujo de calidad y publicación](../0-assets/04-flujo-publicacion.svg)

| Nivel | Dónde | Qué comprueba |
|-------|-------|---------------|
| Unitarios | `src/`, en `mod tests` | El núcleo, con los casos límite |
| Integración | `tests/` | La API pública, como la ve otra persona |
| Doctests | En los comentarios `///` | Que los ejemplos funcionan |
| De extremo a extremo | `check.py`, `check.cjs`, `demo.c`, `tests/cli.rs` | La frontera, desde el otro lado |

El último nivel es el que más se olvida. Los tests de Rust pueden pasar aunque la función no esté registrada en el módulo de Python.

Para un programa de terminal, `cargo` indica a los tests la ruta del ejecutable:

```rust,ignore
// tests/cli.rs
let salida = std::process::Command::new(env!("CARGO_BIN_EXE_mi-programa"))
    .arg("no-existe.txt")
    .output()?;
assert_eq!(salida.status.code(), Some(1));
```

---

## 6. Publicar

### `Cargo.toml`

```toml
[package]
name = "nombre-del-crate"
version = "0.1.0"
edition = "2024"
description = "Qué hace, en una frase"      # obligatorio en crates.io
license = "MIT OR Apache-2.0"               # obligatorio en crates.io
repository = "https://github.com/usuario/repo"
keywords = ["parser", "math"]               # 5 como máximo
categories = ["parsing"]                    # de la lista de crates.io
```

### Qué número subir

Antes de la versión 1.0, `cargo` trata el **segundo** número como si fuera el primero:

| Cambio | Desde `0.1.0` | Desde `1.0.0` |
|--------|---------------|---------------|
| Corrección | `0.1.1` | `1.0.1` |
| Función nueva, compatible | `0.1.1` | `1.1.0` |
| Rompe código que ya compilaba | `0.2.0` | `2.0.0` |

Pasar a `1.0.0` no es obligatorio al romper algo: indica que consideras estable la API.

### Dónde se publica cada opción

| Opción | Se genera con | Destino |
|--------|---------------|---------|
| A | `maturin build --release` | Un `.whl`, para PyPI |
| B | `cargo build --release` | Un ejecutable, o crates.io para `cargo install` |
| C | `wasm-pack build --release` | La carpeta `pkg/`, para npm |
| D | `cargo build --release` | La librería, con su header |

Una versión publicada en crates.io **no se puede borrar**. `cargo yank` solo evita que la usen proyectos nuevos. Por eso conviene ensayar con `cargo publish --dry-run`. En este curso no hace falta publicar.

---

## 7. Antes de entregar

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps   # también detecta enlaces rotos
cargo audit                                      # fallos conocidos en dependencias
```

Además de los comandos:

- [ ] Alguien que no conoce el proyecto ha seguido el README y ha llegado al final
- [ ] No queda ningún `todo!()`, `dbg!` ni código comentado
- [ ] Cada `unwrap` fuera de los tests tiene una razón, o ha desaparecido
- [ ] Sabes explicar por qué está cada dependencia

### Errores comunes

| Síntoma | Causa |
|---------|-------|
| `cargo test` pasa, pero Python no encuentra la función | Falta registrarla en `#[pymodule]` |
| Python o Node.js se cierran sin mensaje | Desbordamiento de pila, o `panic!` en `extern "C"` |
| El test pasa solo y falla con los demás | Dos tests usan el mismo archivo |
| Funciona en tu máquina, pero no en otra | El README olvida un paso o una herramienta |
| `cargo publish` rechaza una dependencia | Usa `path` sin `version` |

---

## 8. La demo

Tienes tres minutos. Funciona bien este orden:

1. **El problema**, en una frase.
2. **El programa funcionando**, con un caso normal y otro que falla.
3. **Una decisión** de la que estés orgulloso, con su alternativa: qué ganaste y qué perdiste.
4. **Qué harías** con una semana más.

Prepara los comandos en un archivo para copiarlos. Escribir en directo casi siempre sale mal.

# 📖 04 — Documentación, Doctests y `examples/`

## La documentación como parte del contrato

En Rust, la documentación no es opcional para una librería pública: es parte
del contrato de la API. `cargo doc` genera HTML navegable y `cargo test --doc`
ejecuta los ejemplos de código incrustados en ella.

```text
┌─────────────────────────────────────────────────────────────────┐
│               TIPOS DE COMENTARIOS EN RUST                      │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  //  → comentario de implementación (no aparece en docs)        │
│  ///  → documenta el ÍTEM siguiente (fn, struct, enum, const)   │
│  //!  → documenta el MÓDULO que lo contiene (inner doc)         │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## `///` — Documentar un ítem

```rust
/// Devuelve las iniciales de un nombre, en mayúscula.
///
/// Los espacios de más se ignoran.
///
/// # Examples
///
/// ```
/// use mi_crate::iniciales;
///
/// assert_eq!(iniciales("Ana García"), "AG");
/// assert_eq!(iniciales("  ana   garcía "), "AG");
/// ```
pub fn iniciales(nombre: &str) -> String {
    nombre
        .split_whitespace()
        .filter_map(|palabra| palabra.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}
```

La primera línea es el resumen: aparece sola en los índices de `cargo doc`, así que debe entenderse sin
el resto. No hace falta una sección para decir que la función no falla ni entra en panic.

---

## `//!` — Documentar el módulo o crate raíz

```rust
//! Utilidades para nombres de personas.
//!
//! - [`iniciales`]: iniciales de un nombre
//! - [`apellido_primero`]: formato «García, Ana»
//!
//! # Inicio rápido
//!
//! ```
//! use mi_crate::iniciales;
//!
//! assert_eq!(iniciales("Ana García"), "AG");
//! ```

// El código del módulo sigue aquí...
```

---

## Secciones canónicas de documentación

| Sección | Cuándo incluirla | Ejemplo |
|---------|-----------------|---------|
| `# Examples` | **Siempre** en funciones públicas | Código ejecutable |
| `# Errors` | Cuando la función retorna `Result<T, E>` | Variantes del error |
| `# Panics` | Cuando la función puede hacer `panic!` | Condición de panic |
| `# Safety` | Cuando la función es `unsafe` | Invariantes que el caller debe cumplir |

```rust,ignore
/// Lee una edad escrita como texto.
///
/// # Errors
///
/// [`EdadError::NoEsNumero`] si `texto` no es un entero positivo, y
/// [`EdadError::FueraDeRango`] si pasa de 150.
///
/// # Examples
///
/// ```
/// use mi_crate::leer_edad;
///
/// assert_eq!(leer_edad("42")?, 42);
/// assert!(leer_edad("mil").is_err());
/// # Ok::<(), mi_crate::EdadError>(())
/// ```
pub fn leer_edad(texto: &str) -> Result<u8, EdadError> { ... }
```

Con la última línea, oculta en el HTML, el doctest puede usar `?` en lugar de `unwrap()`.

---

## Doctests — ejemplos que son tests

Los bloques de código en `///` se ejecutan con `cargo test --doc`:

```rust
/// Porcentaje entero que representa `parte` sobre `total`.
///
/// # Panics
///
/// Si `total` es 0.
///
/// # Examples
///
/// ```
/// use mi_crate::porcentaje;
///
/// assert_eq!(porcentaje(1, 4), 25);
/// ```
///
/// ```should_panic
/// # use mi_crate::porcentaje;
/// porcentaje(1, 0);
/// ```
pub fn porcentaje(parte: u32, total: u32) -> u32 {
    parte * 100 / total
}
```

Cada doctest es un programa aparte que usa tu crate **desde fuera**: solo ve lo público, y necesita su
`use`. En la edición 2024 se compilan juntos, y por eso son mucho más rápidos que antes. Solo existen en
crates de librería: `cargo test` no ejecuta los de un binario.

### Directivas en doctests

```rust,ignore
/// ```
/// # use mi_crate::Foo;  // la almohadilla oculta la línea en el HTML, pero se ejecuta
/// let f = Foo::new();
/// assert!(f.is_valid());
/// ```
///
/// ```compile_fail
/// let x: i32 = "hola";  // documenta que algo NO compila
/// ```
///
/// ```no_run
/// // Compila, pero no se ejecuta: útil si usa la red
/// let conexion = std::net::TcpStream::connect("example.com:80");
/// ```
```

| Directiva | Efecto |
|-----------|--------|
| `# código` | Oculto en HTML, incluido en el test |
| `should_panic` | El bloque debe hacer panic |
| `compile_fail` | El bloque debe dar error de compilación |
| `no_run` | Se comprueba que compile pero no se ejecuta |
| `ignore` | Se muestra, pero ni se compila ni se ejecuta |
| `text` | No es código Rust: un diagrama o una salida |

`compile_fail` pasa con **cualquier** error, también con una errata. Compruébalo quitando la línea que debe
fallar: el resto tiene que compilar.

---

## `#[deny(missing_docs)]` — API completamente documentada

Añadir este atributo al crate root fuerza documentar toda la API pública:

```rust,ignore
//! Documentación del crate

#![deny(missing_docs)]

pub struct MiStruct {      // ❌ Error — struct público sin doc
    // ❌ Error — campo público sin doc
    pub campo: String,
}

/// Struct bien documentado.
pub struct OtroStruct {
    /// El nombre del elemento.
    pub nombre: String,
}
```

Con `warn` en lugar de `deny` solo avisa: es lo cómodo mientras escribes el crate. Cuando `cargo build` o `cargo doc` encuentra un ítem público sin `///`,
se convierte en un **error** de compilación (no un warning).

---

## La carpeta `examples/`

Los archivos en `examples/` son binarios independientes que se ejecutan con
`cargo run --example nombre`:

```text
mi_crate/
├── src/
│   └── lib.rs
└── examples/
    ├── basico.rs      → cargo run --example basico
    └── avanzado.rs    → cargo run --example avanzado
```

```rust,ignore
// examples/basico.rs
use mi_crate::iniciales;

fn main() {
    for nombre in ["Ana García", "  luis   pérez  "] {
        println!("{nombre:?} → {}", iniciales(nombre));
    }
}
```

`cargo test` los compila, aunque no los ejecuta: un ejemplo que deja de compilar rompe el CI. Pueden usar
las `[dev-dependencies]` del crate.

---

## Generar y publicar documentación

```bash
# Ver docs localmente
cargo doc --open

# Solo doctests
cargo test --doc

# Ver qué doctests hay
cargo test --doc -- --list

# Incluir también los ítems privados
cargo doc --document-private-items

# Publicar en docs.rs (automático al publicar en crates.io)
cargo publish  # docs.rs genera docs automáticamente
```

---

## Enlazar a otros ítems en la documentación

Rust soporta **intra-doc links** (enlaces a otros ítems del mismo crate):

```rust,ignore
/// Procesa un archivo y devuelve un [`Reporte`].
///
/// # Errors
///
/// [`ProcesadorError::NoEncontrado`] si la ruta no existe.
pub fn procesar(ruta: &str) -> Result<Reporte, ProcesadorError> { ... }

/// Resultado del procesamiento. Véase también [`procesar`].
pub struct Reporte { ... }
```

`cargo doc` resuelve los enlaces. Si el ítem no existe, avisa con un warning; en el CI conviene que sea un
error:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

---

## Comparación con otros lenguajes

| Lenguaje | Sistema de docs | Tests en docs |
|----------|----------------|---------------|
| **Rust** | `///` → HTML via `rustdoc` | Sí — `cargo test --doc` |
| Python | Docstrings → Sphinx | Sí — `doctest` |
| Java | Javadoc | No directamente |
| Go | Comentarios `//` | Sí — funciones `Example` |
| JavaScript | JSDoc | No estándar |

En Rust viene de serie: `cargo test` los ejecuta sin configurar nada, y un ejemplo desactualizado hace fallar el CI.

---

## Errores comunes en documentación

| Error | Consecuencia | Solución |
|-------|--------------|----------|
| Olvidar `use` en el doctest | Falla en `cargo test --doc` | Añadir `# use mi_crate::Tipo;` |
| Ejemplo inconsistente con la implementación | Falla en CI | Los doctests lo detectan |
| Sección `# Safety` ausente en `unsafe fn` | Riesgo de uso incorrecto | Documentar invariantes |

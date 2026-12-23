# 📖 05 — Semver, CHANGELOG y `cargo publish`

## Semantic Versioning (semver)

Todos los crates de Rust siguen `semver`: **MAJOR.MINOR.PATCH**

```text
     1  .  2  .  3
     │     │     │
     │     │     └── PATCH — corrección de bugs (compatible)
     │     └──────── MINOR — nueva funcionalidad (compatible)
     └────────────── MAJOR — cambio rompedor (incompatible)
```

### ¿Qué es un "breaking change"? (bump de MAJOR)

| Cambio | Breaking? |
|--------|-----------|
| Eliminar una función pública | ✅ Sí |
| Cambiar la firma de una función pública | ✅ Sí |
| Añadir una variante a un enum público | ✅ Sí, salvo que sea `#[non_exhaustive]` |
| Cambiar un campo público de struct | ✅ Sí |
| Añadir una función pública nueva | ❌ No |
| Añadir un campo a un struct con algún campo privado o `#[non_exhaustive]` | ❌ No |
| Añadir un método obligatorio a un trait público | ✅ Sí. Con implementación por defecto, no |
| Subir la versión mayor de una dependencia cuyos tipos expones | ✅ Sí |
| Corregir un bug (cambio de comportamiento) | ⚠️ Depende |

La lista completa está en el [libro de Cargo](https://doc.rust-lang.org/cargo/reference/semver.html). La
herramienta `cargo-semver-checks` compara tu API con la última versión publicada y detecta muchos de estos
cambios.

### Versión 0.x — desarrollo inicial

Cuando el crate es `0.y.z` (antes de la primera versión estable):
- `y` hace de MAJOR: `0.1 → 0.2` puede romper la API
- `z` hace de MINOR y PATCH: `0.1.0 → 0.1.1` debe ser compatible

Cargo aplica esta regla: `mi-crate = "0.1.0"` acepta `0.1.9`, pero nunca `0.2.0`.

---

## Gestionar la versión en `Cargo.toml`

```toml
[package]
name    = "mi-crate"
version = "0.1.0"      # ← actualizar con cada release
edition = "2024"
```

La versión en `Cargo.toml` es la "fuente de verdad". Cambiarla a mano:

```bash
# Forma manual (editar Cargo.toml)
# version = "0.1.0"  →  version = "0.2.0"

# Con el subcomando de cargo-edit (se instala aparte)
cargo set-version 0.2.0

# Ver la versión actual
cargo pkgid
```

---

## El atributo `#[deprecated]`

Cuando una función o tipo deja de ser la forma recomendada pero no puedes
eliminarlo sin romper la API, márcalo como deprecado:

```rust
/// Distancia en millas.
#[deprecated(since = "1.2.0", note = "usa `distancia_km`")]
pub fn distancia(minutos: f64, velocidad: f64) -> f64 {
    distancia_km(minutos, velocidad) / 1.609344
}

/// Distancia en kilómetros, con la velocidad en km/h.
pub fn distancia_km(minutos: f64, velocidad: f64) -> f64 {
    velocidad * minutos / 60.0
}
```

Quien use `distancia` verá un warning, pero su código sigue compilando:

```text
warning: use of deprecated function `mi_crate::distancia`: usa `distancia_km`
```

Marcar algo como obsoleto es un cambio MINOR. Eliminarlo es MAJOR. El orden amable es: primero se marca,
y se elimina en la siguiente versión mayor.

En los tests que aún cubren la función obsoleta, silencia el aviso con `#[allow(deprecated)]`.

---

## CHANGELOG.md — formato Keep a Changelog

El proyecto [keepachangelog.com](https://keepachangelog.com/) define una
convención estándar para documentar cambios entre versiones:

```markdown
# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es/1.1.0/).
Este proyecto sigue [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

### Added

- `Ruta::invertir`, que recorre la ruta en sentido contrario.

## [1.2.0] - 2026-05-21

### Added

- `distancia_km`, en kilómetros.

### Deprecated

- `distancia`: usa `distancia_km`.

### Fixed

- `Ruta::duracion` ya no cuenta dos veces la última parada.

[Unreleased]: https://github.com/usuario/mi-crate/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/usuario/mi-crate/compare/v1.1.0...v1.2.0
```

Se escribe para quien usa el crate: qué cambia para esa persona, no la lista de commits.

### Categorías del CHANGELOG

| Categoría | Qué incluye |
|-----------|-------------|
| `Added` | Nuevas funciones, tipos, módulos |
| `Changed` | Cambios en funcionalidad existente |
| `Deprecated` | Funciones marcadas con `#[deprecated]` |
| `Removed` | Funciones o tipos eliminados |
| `Fixed` | Correcciones de bugs |
| `Security` | Correcciones de vulnerabilidades |

---

## Preparar el `Cargo.toml` para publicación

`crates.io` requiere cierta metadata. Ejemplo completo:

```toml
[package]
name        = "mi-crate"
version     = "0.1.0"
edition     = "2024"
description = "Utilidades de procesamiento de texto para Rust"  # obligatorio
license     = "MIT OR Apache-2.0"          # obligatorio (SPDX identifier)
repository  = "https://github.com/usuario/mi-crate"  # recomendado
homepage    = "https://mi-crate.rs"        # opcional
documentation = "https://docs.rs/mi-crate" # opcional (auto-generado)
readme      = "README.md"                  # recomendado
keywords    = ["text", "utils", "string"]  # máx. 5, de hasta 20 caracteres
categories  = ["text-processing"]         # de la lista de crates.io
exclude     = ["tests/fixtures/**", ".github/**"]  # no incluir en el crate

[dependencies]
thiserror = "2.0.20"
```

### Licencias válidas en `crates.io`

```toml
# Una licencia
license = "MIT"

# Doble licencia (lo más común en Rust)
license = "MIT OR Apache-2.0"

# Licencia en archivo separado
license-file = "LICENSE.txt"
```

---

## `cargo publish` — el flujo completo

```bash
# 1. Crear cuenta en crates.io y obtener API token
#    → https://crates.io/settings/tokens

# 2. Autenticarse: pide el token por teclado
#    (como argumento quedaría en el historial de la terminal)
cargo login

# 3. Simular la publicación (no sube nada)
cargo publish --dry-run

# 4. Ver qué archivos se incluirán
cargo package --list

# 5. Si todo está bien, publicar
cargo publish

# En un workspace, publicar un solo paquete
cargo publish --package mi-crate
```

Desde GitHub Actions no hace falta guardar un token: con [Trusted Publishing](https://crates.io/docs/trusted-publishing),
`crates.io` da uno temporal al workflow que autorices.

### ¿Qué incluye el paquete publicado?

Por defecto, todos los archivos de la carpeta del paquete que git no ignora, más `Cargo.toml` y
`Cargo.lock`. Se ajusta en `Cargo.toml` con `exclude` (todo menos eso) o `include` (solo eso).

Compruébalo siempre con `cargo package --list`: un `.env` publicado ya no se puede retirar.

---

## Reglas de `crates.io` — no olvidar

1. **Una versión es permanente**: no se puede sustituir ni reutilizar su número. `cargo yank` evita que
   proyectos nuevos la elijan, pero sigue descargable para quien ya la tiene en su `Cargo.lock`
2. **Borrar el crate entero** solo se puede en casos limitados: en las primeras 72 horas, o después si tiene
   un único dueño, pocas descargas y ningún crate que dependa de él
3. **El nombre es de quien llega primero**
4. **Máximo 10 MB** por publicación

Un secreto publicado hay que revocarlo: `yank` no lo borra.

```bash
# Si publicas accidentalmente una versión con bugs:
cargo yank --version 0.1.0 --package mi-crate

# Para des-yankar
cargo yank --undo --version 0.1.0 --package mi-crate
```

---

## Verificar antes de publicar — checklist

```bash
# Compilación limpia
cargo build --release

# Tests pasan (incluidos doctests)
cargo test

# Clippy sin warnings
cargo clippy -- -D warnings

# Formato correcto
cargo fmt --check

# Documentación generada sin warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# Simulación de publicación
cargo publish --dry-run

# Lista de archivos que se incluirán
cargo package --list
```

---

## Comparación con otros ecosistemas

| Aspecto | Rust (crates.io) | npm | PyPI |
|---------|-----------------|-----|------|
| Borrar una versión | No, solo `yank` | Sí, con límites tras 72 horas | Sí |
| Reutilizar un número de versión | No | No | No |
| Semver | Convención que Cargo da por hecha | Convención | No: usa PEP 440 |
| Docs automáticas | docs.rs | No | Read the Docs (manual) |
| Auditoría CVE | `cargo audit` | `npm audit` | `pip-audit` |
| Namespace | Global (sin scope) | `@scope/paquete` | Global |
| Publicar desde el CI sin token fijo | Trusted Publishing | Trusted Publishing | Trusted Publishing |

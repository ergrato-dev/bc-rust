# 📖 03 — Exportar Rust a C

## Anatomía de una función exportada

Para que código C pueda llamar a una función Rust, se necesitan tres ingredientes:

```rust
// 1. #[unsafe(no_mangle)]   — deshabilita el name mangling de Rust
// 2. pub            — visibilidad pública
// 3. extern "C"     — ABI de C (convención de llamada)

#[unsafe(no_mangle)]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

Sin `#[unsafe(no_mangle)]`, el símbolo en el binario sería algo como
`_RNvCsh8YYvfq6pgY_8mi_crate3add`, y C no encontraría `add`.

---

## Tipos de crate para exportar

La clave está en el campo `crate-type` de `Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]   # librería dinámica (.so / .dll / .dylib)
# o
crate-type = ["staticlib"] # librería estática (.a / .lib)
# o ambos
crate-type = ["cdylib", "rlib"]  # dynamic + rlib para tests de Rust
```

```text
┌──────────────────────────────────────────────────────────────────┐
│                 TIPOS DE LIBRERÍA                                │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  cdylib   → .so (Linux) / .dll (Windows) / .dylib (macOS)       │
│             Linkado dinámico — cargado en runtime                 │
│             ✅ Python extensions, Node.js addons                  │
│                                                                  │
│  staticlib → .a (Unix) / .lib (Windows)                          │
│             Linkado estático — incluido en el binario final       │
│             ✅ Embeber Rust en proyectos C/C++ grandes            │
│                                                                  │
│  rlib     → formato interno de Rust                              │
│             ✅ Dependencias entre crates de Rust                  │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## `#[repr(C)]` en structs — obligatorio en la frontera ABI

Por defecto, Rust puede reordenar los campos de un struct para optimizar
el uso de memoria. Esto rompe cualquier código C que asuma un layout fijo.
`#[repr(C)]` garantiza que el orden y padding son idénticos a los de C.

```rust
// ❌ Sin #[repr(C)]: Rust elige el orden de los campos
pub struct PixelRust {
    pub alfa: u8,
    pub color: u32,
    pub visible: u8,
}

// ✅ Con #[repr(C)]: layout idéntico al struct C equivalente
#[repr(C)]
pub struct Pixel {
    pub alfa: u8,    // offset 0, seguido de 3 bytes de relleno
    pub color: u32,  // offset 4
    pub visible: u8, // offset 8, seguido de 3 bytes de relleno
}

fn main() {
    assert_eq!(size_of::<Pixel>(), 12);
    assert_eq!(size_of::<PixelRust>(), 8); // color va primero: menos relleno
}
```

```c
/* Equivalente en C */
typedef struct {
    uint8_t  alfa;     /* offset 0 */
    uint32_t color;    /* offset 4 */
    uint8_t  visible;  /* offset 8 */
} Pixel;
```

**Reglas para `#[repr(C)]`:**
- Toda struct pasada por valor a/desde C
- Toda struct cuyos campos lee o escribe C a través de un puntero
- **No** hace falta en un tipo opaco: C solo guarda el puntero, como con `Motor` más abajo
- Enums que se mapean a enteros C (`#[repr(C)]` o `#[repr(i32)]`)

---

## Patrón de ownership en FFI: `Box::into_raw` / `Box::from_raw`

Este es el patrón más importante para gestionar objetos Rust desde C.
El ciclo de vida es:

```text
Rust crea el objeto     → Box::into_raw     → *mut T (C lo almacena)
C usa el puntero opaco  → funciones Rust     → acceden vía &mut *ptr
C ya no necesita el obj → función_free(ptr)  → Box::from_raw → drop
```

```rust
use std::ffi::{CStr, c_char};

pub struct Motor {
    velocidad: f64,
    nombre: String,
}

/// Crea un Motor. El caller DEBE liberarlo con `motor_free`.
///
/// # Safety
/// `nombre` debe apuntar a una cadena C válida terminada en null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn motor_new(nombre: *const c_char, vel: f64) -> *mut Motor {
    if nombre.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: verificamos null arriba. El caller garantiza cadena C válida.
    let nombre_str = match unsafe { CStr::from_ptr(nombre) }.to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return std::ptr::null_mut(),
    };
    Box::into_raw(Box::new(Motor {
        velocidad: vel,
        nombre: nombre_str,
    }))
}

/// Retorna la velocidad del Motor.
/// Retorna -1.0 si el puntero es nulo.
///
/// # Safety
/// `ptr` es nulo o viene de `motor_new` y no se ha liberado.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn motor_velocidad(ptr: *const Motor) -> f64 {
    if ptr.is_null() { return -1.0; }
    // SAFETY: verificamos null arriba. El caller garantiza puntero válido.
    unsafe { (*ptr).velocidad }
}

/// Libera el Motor. Llamar exactamente una vez.
///
/// # Safety
/// `ptr` debe haber sido creado por `motor_new` y no haberse liberado antes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn motor_free(ptr: *mut Motor) {
    if ptr.is_null() { return; }
    // SAFETY: `ptr` proviene de `Box::into_raw` en `motor_new`.
    // La API garantiza que se llama exactamente una vez.
    unsafe { drop(Box::from_raw(ptr)); }
}
```

---

## Generación automática de headers con `cbindgen`

`cbindgen` lee el código Rust y genera el header C correspondiente:

```bash
# Instalar
cargo install --locked cbindgen@0.29.3

# cbindgen.toml (en la raíz del crate)
cat > cbindgen.toml << 'EOF'
language = "C"
include_guard = "MI_LIBRERIA_H"

[parse]
parse_deps = false
EOF

# Generar
cbindgen --config cbindgen.toml --crate mi-libreria --output include/mi_libreria.h
```

Resultado generado:

```c
/* Generado automáticamente por cbindgen */
#ifndef MI_LIBRERIA_H
#define MI_LIBRERIA_H

#include <stdint.h>

typedef struct Motor Motor;

Motor *motor_new(const char *nombre, double vel);
double motor_velocidad(const Motor *ptr);
void motor_free(Motor *ptr);

#endif /* MI_LIBRERIA_H */
```

---

## Manejo de errores: sin `panic!` en funciones exportadas

Un `panic!` que llega al borde de una función `extern "C"` **aborta el proceso**
(desde Rust 1.81; antes era comportamiento indefinido). No corrompe memoria, pero
tumba el programa de C que te llamó. Para evitarlo se captura con
`std::panic::catch_unwind`:

```rust
use std::panic;

fn calcular(input: i32) -> i32 {
    100 / input // paniquea con 0
}

/// Versión segura ante panics para exportar a C.
#[unsafe(no_mangle)]
pub extern "C" fn operacion_segura(input: i32) -> i32 {
    match panic::catch_unwind(|| {
        // Aquí puede haber código que potencialmente paniquea
        calcular(input)
    }) {
        Ok(resultado) => resultado,
        Err(_) => -1, // Código de error que C puede interpretar
    }
}
```

**Alternativa preferida**: diseñar funciones que no puedan paniquear.
Validar los inputs al principio y retornar códigos de error. Además,
`catch_unwind` no captura nada si el perfil usa `panic = "abort"`.

---

## Códigos de error en FFI: el patrón C

```rust
/// Códigos de error que C puede interpretar.
#[repr(C)]
pub enum FfiResult {
    Ok          = 0,
    NullPointer = 1,
    InvalidArg  = 2,
}

pub struct Motor {
    velocidad: f64,
}

/// Multiplica la velocidad por `factor`.
///
/// # Safety
/// `ptr` es nulo o viene de `motor_new`, y nadie más lo usa durante la llamada.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn procesar(ptr: *mut Motor, factor: f64) -> FfiResult {
    if ptr.is_null() {
        return FfiResult::NullPointer;
    }
    if factor.is_nan() || factor <= 0.0 {
        return FfiResult::InvalidArg;
    }
    // SAFETY: verificamos null y validez del factor arriba.
    unsafe { (*ptr).velocidad *= factor; }
    FfiResult::Ok
}
```

---

## Variables estáticas y thread safety en FFI

Evitar `static mut` — preferir `Mutex` o `OnceLock`:

```rust
use std::sync::OnceLock;

static CONFIGURACION: OnceLock<String> = OnceLock::new();

/// # Safety
/// `valor` es nulo o apunta a una cadena C terminada en null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_config(valor: *const std::os::raw::c_char) -> bool {
    if valor.is_null() { return false; }
    // SAFETY: verificamos null arriba.
    let s = unsafe { std::ffi::CStr::from_ptr(valor) };
    let texto = match s.to_str() {
        Ok(t) => t.to_string(),
        Err(_) => return false,
    };
    CONFIGURACION.set(texto).is_ok()
}
```

El `bool` de Rust es compatible con el `_Bool` de C: ocupa un byte y vale 0 o 1.
Si C entrega un `bool` con otro valor, hay UB; ante la duda, recibe un `u8` y
compáralo con 0.

---

## Comparación: exportar Rust vs exportar C++

| Aspecto | Rust | C++ |
|---------|------|-----|
| ABI estable | Solo con `extern "C"` | Solo con `extern "C"` |
| Name mangling | deshabilitado con `#[unsafe(no_mangle)]` | deshabilitado con `extern "C"` |
| Panics / excepciones | Abortan en la frontera; `catch_unwind` los captura | Si llegan a código C, UB |
| Tipos genéricos en ABI | No permitido | No permitido |
| Documentación de safety | `# Safety` y `// SAFETY:` (convención que Clippy comprueba) | Sin convención |

---

## Ejemplo de Makefile para compilar y enlazar

```makefile
# Compilar la librería Rust como .so
.PHONY: build
build:
	cargo build --release
	cp target/release/libmi_libreria.so .

# Compilar el programa C que la usa
test_c: main.c libmi_libreria.so
	gcc -o test_c main.c -L. -lmi_libreria -Iinclude -Wl,-rpath,.

# Ejecutar
run: test_c
	./test_c
```

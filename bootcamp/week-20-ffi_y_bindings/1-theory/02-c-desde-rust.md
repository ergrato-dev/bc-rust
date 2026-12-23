# 📖 02 — Llamar a C desde Rust

## El bloque `extern`

Para llamar a una función de C desde Rust, primero hay que declararla en un
bloque `extern "C"`. Rust confía ciegamente en esta declaración — si el tipo
no coincide con la realidad, el comportamiento es indefinido.

```rust
unsafe extern "C" {
    // Declaramos las funciones C que queremos usar.
    // Los tipos deben coincidir exactamente con el header de C.
    fn strlen(s: *const libc::c_char) -> libc::size_t;
    fn abs(n: libc::c_int) -> libc::c_int;
    fn malloc(size: libc::size_t) -> *mut libc::c_void;
    fn free(ptr: *mut libc::c_void);
}
```

Llamar a una función de un bloque `extern` es `unsafe` porque el compilador no
puede verificar las precondiciones de la función C. La excepción son las que se
declaran con `safe fn`.

### FFI en la edición 2024

| Edición 2021 | Edición 2024 | Motivo |
|--------------|--------------|--------|
| `extern "C" { ... }` | `unsafe extern "C" { ... }` | Una firma mal escrita ya es UB: quien la escribe responde por ella |
| Toda función externa es `unsafe` | Se puede declarar `safe fn` | Hay funciones C que no tienen precondiciones |
| `#[no_mangle]` | `#[unsafe(no_mangle)]` | Un símbolo repetido es UB |
| `unsafe fn` permite operaciones `unsafe` en todo su cuerpo | Avisa si falta el bloque `unsafe { }` | Cada operación lleva su `// SAFETY:` |

```rust
unsafe extern "C" {
    // Sin argumentos y sin fallos posibles: se puede declarar `safe`
    safe fn getppid() -> libc::c_int;
    // Lee memoria a través de un puntero: sigue siendo `unsafe`
    unsafe fn atoi(s: *const libc::c_char) -> libc::c_int;
}

fn main() {
    println!("proceso padre: {}", getppid()); // sin bloque unsafe

    // SAFETY: el literal c"42" termina en nulo y vive todo el programa.
    let n = unsafe { atoi(c"42".as_ptr()) };
    assert_eq!(n, 42);
}
```

`safe` es una promesa tuya, no una comprobación. `abs` parece inofensiva, pero
`abs(INT_MIN)` es UB en C, así que no se debe declarar `safe`.

---

## El crate `libc` — tipos portables

El crate `libc` expone los tipos C en forma portátil para cada plataforma:

```rust
use libc::{
    c_int,     // int  de C  (32-bit en todas las plataformas modernas)
    c_char,    // char de C  (i8 en la mayoría)
    c_void,    // void de C  (para punteros opacos)
    size_t,    // size_t de C (usize en la mayoría)
    c_double,  // double de C (f64)
    c_float,   // float  de C (f32)
};
```

**¿Por qué no usar `i32` directamente?**

```text
┌──────────────────────────────────────────────────────────────────┐
│              TIPOS C vs TIPOS RUST                               │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Tipo C    │  Rust portátil │  Rust directo │  Problema          │
│  ──────────┼────────────────┼───────────────┼──────────────────  │
│  int       │  c_int         │  i32          │  puede ser 16 bits │
│  long      │  c_long        │  i64/i32      │  platform-depend.  │
│  size_t    │  size_t        │  usize        │  tamaño varía      │
│  char      │  c_char        │  i8 o u8      │  signedness varía  │
│                                                                  │
│  ✅ Usar libc::c_int garantiza compatibilidad en cualquier       │
│     plataforma donde el crate libc esté disponible.             │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## Patrón: wrapper seguro

El código `unsafe` debe encapsularse en funciones con API segura.
El módulo interno usa `unsafe`; el módulo público expone una API
que cumple las precondiciones antes de llamar al código C.

```rust
use libc::{c_char, c_int};
use std::cmp::Ordering;
use std::ffi::CString;

unsafe extern "C" {
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
}

/// Compara dos cadenas byte a byte con `strcmp`.
///
/// Retorna `None` si alguna contiene bytes nulos.
pub fn compare_c(a: &str, b: &str) -> Option<Ordering> {
    // CString::new falla si hay bytes nulos — cumplimos la precondición de strcmp.
    let a = CString::new(a).ok()?;
    let b = CString::new(b).ok()?;
    // SAFETY: ambos punteros apuntan a cadenas C terminadas en null, y las dos
    // CString viven hasta el fin de esta función.
    let result = unsafe { strcmp(a.as_ptr(), b.as_ptr()) };
    Some(result.cmp(&0))
}

fn main() {
    assert_eq!(compare_c("a", "b"), Some(Ordering::Less));
    assert_eq!(compare_c("a\0", "a"), None);
}
```

**Regla de diseño**: la cantidad de código `unsafe` debe ser la mínima posible.
El wrapper seguro verifica las precondiciones para que el caller de Rust
no necesite pensar en ellas.

---

## Herramienta `bindgen` — generar bindings automáticamente

Para headers C grandes, escribir cada declaración a mano es tedioso y propenso
a errores. `bindgen` lee un header `.h` y genera los bloques `extern` de Rust:

```bash
# Instalar
cargo install --locked bindgen-cli@0.73.1

# Generar bindings desde un header
bindgen include/mi_libreria.h -o src/bindings.rs

# Usar en build.rs (recomendado para librerías publicadas)
```

```rust,ignore
// build.rs — genera bindings en tiempo de compilación
fn main() {
    let bindings = bindgen::Builder::default()
        .header("include/mi_libreria.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).unwrap();
    println!("cargo::rerun-if-changed=include/mi_libreria.h");
}
```

---

## Llamar a funciones con punteros de salida (out-params)

En C es común el patrón de "parámetro de salida" (out-param):

```c
// C: la función escribe el resultado en *out
int compute(int input, double *out);
```

```rust,no_run
unsafe extern "C" {
    fn compute(input: libc::c_int, out: *mut libc::c_double) -> libc::c_int;
}

pub fn compute_safe(input: i32) -> Result<f64, i32> {
    let mut result: f64 = 0.0;
    // SAFETY: `&mut result` es un puntero válido, alineado y exclusivo.
    // `compute` es una función C que sigue la convención de out-param documentada.
    let ret = unsafe { compute(input, &mut result) };
    if ret == 0 {
        Ok(result)
    } else {
        Err(ret)
    }
}
```

---

## Llamar a funciones con callbacks (punteros a función)

```c
// C: acepta un puntero a función como callback
void set_log_handler(void (*handler)(const char *message));
```

```rust,no_run
unsafe extern "C" {
    fn set_log_handler(handler: Option<extern "C" fn(*const libc::c_char)>);
}

// El callback debe ser `extern "C"` para que tenga el ABI correcto.
extern "C" fn my_log_handler(msg: *const libc::c_char) {
    if msg.is_null() { return; }
    // SAFETY: `msg` es una cadena C válida pasada por la librería C.
    let s = unsafe { std::ffi::CStr::from_ptr(msg) };
    eprintln!("[C LOG] {}", s.to_string_lossy());
}

pub fn init_logging() {
    // SAFETY: `my_log_handler` tiene el ABI C correcto y no captura nada.
    unsafe { set_log_handler(Some(my_log_handler)) };
}
```

---

## Variadic functions (`...`)

Rust puede llamar a funciones C variádicas (como `printf`):

```rust
unsafe extern "C" {
    // `...` en el bloque extern
    fn printf(fmt: *const libc::c_char, ...) -> libc::c_int;
}

pub fn c_print(s: &str) {
    // Preferir `puts` sobre `printf` para strings simples (sin %s)
    let msg = std::ffi::CString::new(s).expect("null byte");
    // SAFETY: el formato "%s\n" pide una cadena C, y `msg` lo es.
    unsafe { printf(c"%s\n".as_ptr(), msg.as_ptr()) };
}
```

> ⚠️ Las funciones variádicas son inherentemente `unsafe`. Preferir wrappers
> específicos cuando sea posible.

---

## Gestión de memoria: `malloc`/`free` vs Box

```rust
use libc::{c_void, calloc, free};

/// Pide a C un buffer de `len` contadores a cero.
///
/// Retorna un puntero nulo si no hay memoria.
pub fn counters_new(len: usize) -> *mut u32 {
    // SAFETY: `calloc` acepta cualquier tamaño y comprueba el desbordamiento.
    unsafe { calloc(len, size_of::<u32>()) }.cast::<u32>()
}

/// Libera un buffer de `counters_new`.
///
/// # Safety
/// `ptr` es nulo o viene de `counters_new`, y no se ha liberado antes.
pub unsafe fn counters_free(ptr: *mut u32) {
    // SAFETY: el caller garantiza que viene de `calloc`. `free` acepta nulos.
    unsafe { free(ptr.cast::<c_void>()) };
}
```

**Regla de oro**: nunca mezclar `malloc`/`free` de C con `Box` de Rust.
Si C asigna memoria, C debe liberarla. Si Rust la asigna, Rust la libera.

---

## Errores comunes al llamar C desde Rust

```rust
use std::ffi::CString;

fn main() {
    // ❌ ERROR: la CString temporal se libera al acabar esta línea.
    // El compilador avisa (dangling_pointers_from_temporaries).
    // let ptr = CString::new("42").unwrap().as_ptr();
    // unsafe { libc::atoi(ptr) }; // UB: dangling pointer

    // ❌ ERROR: un &str no termina en nulo; C seguiría leyendo tras el buffer.
    // unsafe { libc::atoi("42".as_ptr().cast()) };

    // ✅ CORRECTO: la CString vive mientras se usa el puntero
    let text = CString::new("42").unwrap();
    // SAFETY: `text` termina en nulo y sigue viva durante la llamada.
    assert_eq!(unsafe { libc::atoi(text.as_ptr()) }, 42);

    // ✅ CORRECTO y sin asignar memoria: un literal de C
    // SAFETY: el literal termina en nulo y vive todo el programa.
    assert_eq!(unsafe { libc::atoi(c"42".as_ptr()) }, 42);
}
```

---

## Ejemplo completo: wrapper sobre `qsort` de C

```rust
use libc::{c_int, c_void, qsort};

/// Ordena un slice de i32 usando qsort de C.
pub fn sort_c(data: &mut [i32]) {
    extern "C" fn comparar(a: *const c_void, b: *const c_void) -> c_int {
        // SAFETY: qsort garantiza que a y b apuntan a elementos del array.
        let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
        a.cmp(&b) as c_int
    }

    if data.is_empty() { return; }
    // SAFETY: `data.as_mut_ptr()` es válido, `data.len()` es correcto,
    // `size_of::<i32>()` es el tamaño de cada elemento, `comparar` tiene ABI C.
    unsafe {
        qsort(
            data.as_mut_ptr() as *mut c_void,
            data.len(),
            std::mem::size_of::<i32>(),
            Some(comparar),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordena_ints() {
        let mut v = vec![5, 3, 1, 4, 2];
        sort_c(&mut v);
        assert_eq!(v, [1, 2, 3, 4, 5]);
    }
}
```

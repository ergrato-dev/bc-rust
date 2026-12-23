# 📖 01 — ¿Qué es FFI y cuándo usarlo?

## Motivación: el ecosistema es políglota

Ningún lenguaje existe en aislamiento. Hay décadas de código C/C++ en el mundo
(OpenSSL, SQLite, libpng, BLAS...) que sería insensato reescribir. FFI
(**Foreign Function Interface**) permite que Rust hable con ese código sin copiar
la lógica ni sacrificar rendimiento.

```text
┌─────────────────────────────────────────────────────────────────────┐
│                     EL MUNDO POLÍGLOTA                              │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│   Python / Node.js / C / C++                                        │
│         │                                                           │
│         │  FFI / bindings                                           │
│         ▼                                                           │
│   ┌───────────────┐     ┌─────────────────────────┐                │
│   │  Rust Library │────▶│  Alto rendimiento        │                │
│   │  (.so / .dll) │     │  Seguridad de memoria    │                │
│   └───────────────┘     │  Interfaz C estable      │                │
│                         └─────────────────────────┘                │
│                                                                     │
│  Rust puede ser:                                                    │
│    ● Caller  — llamar a librerías C existentes                      │
│    ● Callee  — exponer una API que C/Python/Node consumen           │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## ¿Qué es el ABI de C?

El **ABI** (Application Binary Interface) es el contrato de bajo nivel que define:

- Cómo se pasan los argumentos a las funciones (registros vs. stack)
- Cómo se retornan los valores
- Quién limpia el stack después de la llamada
- El layout de memoria de los tipos de datos

El **ABI de C** es el estándar universal. Casi todos los lenguajes de sistema pueden
generar o consumir código con ABI C. Por eso lo usamos como "lingua franca" de FFI.

```text
┌────────────────────────────────────────────────────────────────────┐
│                    CALLING CONVENTION (x86-64 Linux)               │
├────────────────────────────────────────────────────────────────────┤
│                                                                    │
│  Argumentos enteros:  rdi, rsi, rdx, rcx, r8, r9 → stack          │
│  Argumentos float:    xmm0-xmm7                                    │
│  Valor de retorno:    rax (entero), xmm0 (float)                   │
│                                                                    │
│  add(a: i32, b: i32) → i32                                         │
│  ┌────────┐   ┌────────┐     ┌────────┐                            │
│  │  rdi   │   │  rsi   │     │  rax   │                            │
│  │   a    │   │   b    │ →   │ a + b  │                            │
│  └────────┘   └────────┘     └────────┘                            │
│                                                                    │
└────────────────────────────────────────────────────────────────────┘
```

---

## Name Mangling: el problema que resuelve `no_mangle`

El compilador de Rust transforma los nombres de las funciones internamente
(name mangling) para incorporar información de módulo, tipos genéricos y
versiones. Usar `extern "C"` cambia la convención de llamada, pero **no** el
nombre: para eso hace falta `#[unsafe(no_mangle)]`.

```rust
// Símbolo: _RNvCsh8YYvfq6pgY_8my_crate3add
pub fn add(a: i32, b: i32) -> i32 { a + b }

// Símbolo: _RNvCsh8YYvfq6pgY_8my_crate5add_c — ABI de C, pero C no lo encuentra
pub extern "C" fn add_c(a: i32, b: i32) -> i32 { a + b }

// Símbolo: add_exported
#[unsafe(no_mangle)]
pub extern "C" fn add_exported(a: i32, b: i32) -> i32 { a + b }
```

El atributo lleva `unsafe` desde la edición 2024: si dos librerías exportan el
mismo símbolo, o el tuyo pisa uno de C (`malloc`, por ejemplo), hay UB sin que
aparezca ningún bloque `unsafe`.

| Atributo/keyword | Efecto |
|------------------|--------|
| `extern "C"` | Usar la convención de llamada de C |
| `#[unsafe(no_mangle)]` | Preservar el nombre exacto en el binario |
| `#[repr(C)]` | Layout de memoria compatible con C |

---

## Cuándo usar FFI — árbol de decisiones

```text
¿Existe una librería que necesito?
        │
        ├── Sí, está en Rust (crates.io)
        │         └── cargo add → no necesitas FFI
        │
        └── No está en Rust o está en C/C++
                  │
                  ├── ¿Quiero llamarla desde Rust?
                  │       └── extern "C" + libc/bindgen
                  │
                  └── ¿Quiero exponerla a Python/Node?
                            ├── Python → PyO3 + maturin
                            └── Node.js → napi-rs
```

---

## El coste de FFI

FFI no es gratuito. Cruzar la frontera ABI implica:

| Coste | Descripción | Magnitud |
|-------|-------------|----------|
| Conversión de tipos | `String` → `CString` → `*const c_char` | nanosegundos |
| No-inlining | El compilador no puede hacer inline cross-ABI | sin LTO |
| Overhead de llamada | Resolución de símbolo dinámico (cdylib) | nanosegundos |
| Unsafe explícito | El programador asume responsabilidad | cero coste en CPU |

**Regla práctica**: FFI es eficiente para llamadas que hacen trabajo real
(procesamiento de datos, I/O). Evitar llamadas FFI en loops muy calientes
donde el overhead supere el trabajo útil.

---

## Tipos de interop cubiertos en esta semana

| Semana 20 | Herramienta | Dirección |
|-----------|-------------|-----------|
| C → Rust | `extern "C"`, `libc` | Rust llama C |
| Rust → C | `#[unsafe(no_mangle)]`, `cbindgen` | C llama Rust |
| Python → Rust | `PyO3`, `maturin` | Python llama Rust |
| Node.js → Rust | `napi-rs` | Node llama Rust |

---

## Relación con la semana anterior (`unsafe`)

FFI implica `unsafe` casi siempre. Las funciones C:

- No garantizan que los punteros sean válidos
- No garantizan aliasing correcto
- No tienen borrow checker
- Pueden devolver punteros nulos

Por eso **cada bloque `unsafe` en código FFI debe tener `// SAFETY:`**
que documente qué invariantes asume Rust sobre el código C.

```rust
/// Suma los `len` enteros que C dejó en `ptr`.
///
/// # Safety
/// `ptr` apunta a `len` enteros inicializados que nadie modifica durante la llamada.
pub unsafe fn sum_from_c(ptr: *const i32, len: usize) -> i32 {
    // SAFETY: el caller garantiza `len` enteros válidos, alineados y sin alias mutables.
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    slice.iter().sum()
}
```

---

## Errores comunes en FFI

| Error | Consecuencia | Solución |
|-------|--------------|----------|
| Pasar `&str` a C directamente | C espera null terminator, `&str` no tiene | Usar `CString` |
| Olvidar `#[repr(C)]` en un struct cuyos campos lee C | Layout incorrecto → datos corruptos | `#[repr(C)]`; no hace falta si C solo guarda el puntero |
| Olvidar `#[unsafe(no_mangle)]` | El símbolo no se encuentra → linker error | Siempre en exports |
| Double-free de un `Box` | Undefined behavior | Documentar ownership |
| `panic!` que llega a la frontera `extern "C"` | El proceso aborta (desde Rust 1.81; antes era UB) | Devolver errores, o `catch_unwind` |

---

## Comparación con otros lenguajes

| Lenguaje | Mecanismo FFI hacia C | Seguridad |
|----------|----------------------|-----------|
| **Rust** | `extern "C"` + `unsafe` | Media: el cruce queda marcado, pero nadie comprueba la declaración |
| Python | `ctypes`, `cffi` | Baja (todo es runtime) |
| Go | `cgo` | Media (el GC complica el ownership) |
| Java | JNI | Baja (JVM overhead + runtime checks) |
| C++ | Directo, `extern "C"` | Baja (el cruce no se distingue de una llamada normal) |

La ventaja de Rust es que el cruce FFI se marca con `unsafe`: es explícito y se
puede auditar buscando esa palabra. Otros lenguajes tienen marcas parecidas, como
`unsafe` en C#.

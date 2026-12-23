# Semana 22 — Teoría: WebAssembly

## 1. ¿Qué es WebAssembly?

**WebAssembly (WASM)** es un formato de instrucciones binario, portátil y de bajo nivel diseñado
como objetivo de compilación para lenguajes de alto nivel. Ejecuta en navegadores web y en runtimes
server-side a velocidades cercanas al nativo.

| Característica | JavaScript | WebAssembly |
|----------------|-----------|-------------|
| Tipado | Dinámico | Estático (tipos del guest) |
| Formato | Texto | Binario compacto |
| Velocidad | El JIT optimiza sobre la marcha | Más predecible: los tipos ya se conocen |
| Casos de uso | Lógica UI | Cómputo intensivo, librerías |
| Memoria | GC automático | Memoria lineal: un gran array de bytes |

Rust encaja bien en WASM: no lleva runtime ni GC, el compilador incluye los targets y hay
herramientas maduras (`wasm-bindgen`, `wasm-pack`).

No siempre es más rápido que JavaScript. Cruzar la frontera cuesta, sobre todo con strings y arrays:
compensa mandar mucho trabajo en pocas llamadas, no al revés.

---

## 2. Targets de compilación WASM en Rust

Los dos targets que usarás:

```bash
# Sin sistema operativo (navegador y runtimes embebidos)
rustup target add wasm32-unknown-unknown

# Con WASI (WebAssembly System Interface): acceso a archivos, stdio
rustup target add wasm32-wasip1
```

| Target | Dónde ejecuta | `std::fs` | `std::thread` |
|--------|---------------|-----------|---------------|
| `wasm32-unknown-unknown` | Navegador, Node.js, Wasmtime | ❌ | ❌ |
| `wasm32-wasip1` | Wasmtime, Wasmer, WASI hosts | ✅ Lo que permita el host | ❌ |

En `wasm32-unknown-unknown` la biblioteca estándar **compila entera**: lo que no existe falla al
ejecutarse. `File::open` devuelve un error e `Instant::now` entra en panic.

---

## 3. `wasm-bindgen`: el puente Rust ↔ JavaScript

`wasm-bindgen` genera automáticamente el "glue code" JavaScript que traduce tipos entre el
mundo JS y la memoria lineal de WASM.

```rust
use wasm_bindgen::prelude::*;

/// En JavaScript: gritar("hola") → "¡HOLA!"
#[wasm_bindgen]
pub fn gritar(texto: &str) -> String {
    format!("¡{}!", texto.to_uppercase())
}
```

Al compilar, `wasm-bindgen` produce:
- El binario `.wasm`
- Un fichero `.js` con el glue code de conversiones
- Opcionalmente, tipos TypeScript (`.d.ts`)

### Cómo funciona la conversión de strings

Las strings no se pasan directamente porque JS y WASM tienen espacios de memoria separados.
`wasm-bindgen` copia los bytes UTF-8 a la memoria lineal del módulo WASM y pasa un par
`(ptr, len)` al código Rust.

```text
Argumento &str:  string de JS ── copia a UTF-8 ──► memoria WASM ── (ptr, len) ──► Rust
Retorno String:  Rust ── (ptr, len) ──► copia a un string de JS ──► se libera en WASM
```

---

## 4. Tipos en la frontera WASM/JS

| Tipo Rust | Tipo JS generado | Notas |
|-----------|-----------------|-------|
| `i32`, `u32`, `f64` | `number` | Sin coste de conversión |
| `i64`, `u64` | `bigint` | No es `number`: en JS se escribe `10n` |
| `bool` | `boolean` | |
| `&str` | `string` | Copia en memoria WASM |
| `String` | `string` | Copia y ownership Rust |
| `Vec<f64>` | `Float64Array` | Copia el buffer |
| `Vec<String>` | `string[]` | Copia cada string |
| `Option<T>` | `T \| undefined` | `None` es `undefined` |
| `Result<T, JsError>` | `T` | `Err` lanza una excepción |
| `JsValue` | `any` | Tipo opaco de JS |
| Struct con `#[wasm_bindgen]` | Clase JS | Referencia por puntero |

```rust
use wasm_bindgen::prelude::*;

/// Escala los valores para que el mayor sea 1. Float64Array → Float64Array
#[wasm_bindgen]
pub fn normalizar(valores: &[f64]) -> Vec<f64> {
    let maximo = valores.iter().copied().fold(f64::MIN, f64::max);
    valores.iter().map(|v| v / maximo).collect()
}
```

### Errores: `Result` se convierte en excepción

`JsError` acepta con `?` cualquier error que implemente `std::error::Error`:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn leer_puerto(texto: &str) -> Result<u16, JsError> {
    Ok(texto.trim().parse::<u16>()?)
}
```

```javascript
try {
  leer_puerto("mil");
} catch (e) {
  console.error(e.message); // invalid digit found in string
}
```

Un `panic!` también llega como excepción, pero deja el módulo en un estado dudoso. Para los fallos
esperables, `Result`.

`JsError` solo funciona dentro de WASM: crear uno en un `cargo test` nativo entra en panic. Deja la
lógica en una función con tu propio error, y convierte en una capa fina.

---

## 5. Structs con `#[wasm_bindgen]`

Los structs Rust se convierten en **clases JavaScript** con estado en la memoria del módulo WASM.

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Cesta {
    precios: Vec<f64>, // privado: JavaScript no lo ve
}

#[wasm_bindgen]
impl Cesta {
    #[wasm_bindgen(constructor)]  // new Cesta()
    #[allow(clippy::new_without_default)]
    pub fn new() -> Cesta {
        Cesta { precios: Vec::new() }
    }

    pub fn agregar(&mut self, precio: f64) { self.precios.push(precio); }

    #[wasm_bindgen(getter)]       // cesta.total, sin paréntesis
    pub fn total(&self) -> f64 { self.precios.iter().sum() }
}
```

Desde JavaScript:

```javascript
const cesta = new Cesta();
cesta.agregar(12.5);
console.log(cesta.total); // 12.5
cesta.free();             // libera la memoria ya
```

El objeto de JavaScript solo guarda un puntero. `wasm-bindgen` registra cada objeto para liberarlo cuando
lo recoja el GC, pero no se sabe cuándo ocurrirá. Si creas muchos, llama a `free()`. Usar el objeto después
lanza una excepción.

---

## 6. `wasm-pack`: flujo de build y targets

`wasm-pack` orquesta `cargo build`, `wasm-bindgen-cli` y empaqueta un módulo npm listo para usar.

```bash
# Instalar (el contenedor del bootcamp ya lo trae)
cargo install --locked wasm-pack@0.15.1

# Targets disponibles
wasm-pack build --target web       # ESModule para navegador
wasm-pack build --target bundler   # Para webpack/vite (import estático)
wasm-pack build --target nodejs    # CommonJS para Node.js
wasm-pack build --target no-modules  # <script> sin bundler

# Por defecto compila en release. Sin optimizar, más rápido de compilar:
wasm-pack build --dev --target web
```

El directorio `pkg/` generado contiene:
- `mi_crate_bg.wasm` — el binario WASM
- `mi_crate.js` — glue code JavaScript
- `mi_crate.d.ts` — tipos TypeScript
- `package.json` — metadatos npm

---

## 7. `web-sys` y `js-sys`

- **`js-sys`**: bindings a objetos estándar de JavaScript (`Array`, `Math`, `Date`, `Promise`...)
- **`web-sys`**: bindings a APIs del navegador (`Document`, `Window`, `fetch`, `console`...)

```rust,ignore
use wasm_bindgen::prelude::*;
use web_sys::console;

#[wasm_bindgen]
pub fn log_mensaje(msg: &str) {
    console::log_1(&msg.into());
}
```

Cada API de `web-sys` es un **feature** que hay que activar en `Cargo.toml`:

```toml
[dependencies]
web-sys = { version = "0.3.106", features = ["console", "Window", "Document"] }
```

---

## 8. Restricciones de WASM

| API | En `wasm32-unknown-unknown` | Alternativa |
|-----|----------------------------|-------------|
| `std::thread::spawn` | Entra en panic: no hay hilos | Web Workers; para esperar, `wasm-bindgen-futures` |
| `std::fs` | Devuelve un error | APIs del host, o `wasm32-wasip1` |
| `println!` | No imprime nada, y no avisa | `web_sys::console::log_1` |
| `std::time::Instant::now` | Entra en panic | `performance.now()` con `web-sys` |

`wasm-bindgen-futures` convierte una `async fn` en una `Promise`. No da paralelismo: todo sigue en un hilo.

Un panic llega a la consola como `RuntimeError: unreachable`, sin más. Para ver el mensaje, llama una vez al
arrancar a `console_error_panic_hook::set_once()`, del crate del mismo nombre.

---

## 9. Wasmtime: ejecutar WASM desde el server-side

**Wasmtime** es un runtime WASM embebible en aplicaciones Rust (y otros lenguajes). Permite
ejecutar módulos WASM fuera del navegador, ideal para plugins, funciones serverless y sandboxing.

Un módulo empieza aislado: no ve archivos, red ni reloj. Solo puede llamar a las funciones que el host le dé
con un `Linker`.

```rust
use wasmtime::*;

fn main() -> Result<()> {
    let engine = Engine::default();

    // El módulo importa una función del host y exporta la suya.
    // WAT es el formato de texto de WebAssembly.
    let module = Module::new(&engine, r#"
        (module
          (import "host" "iva" (func $iva (result i32)))
          (func (export "precio_final") (param i32) (result i32)
            local.get 0
            local.get 0
            call $iva
            i32.mul
            i32.const 100
            i32.div_s
            i32.add))
    "#)?;

    let mut linker = Linker::new(&engine);
    linker.func_wrap("host", "iva", || 21_i32)?;

    let mut store = Store::new(&engine, ());
    let instance = linker.instantiate(&mut store, &module)?;
    let precio_final = instance.get_typed_func::<i32, i32>(&mut store, "precio_final")?;

    assert_eq!(precio_final.call(&mut store, 200)?, 242);
    Ok(())
}
```

Contra un módulo que no termina, el host puede limitar el **combustible**: cada instrucción gasta un poco y, al
agotarse, la llamada devuelve un `Trap`. Se activa con `Config::consume_fuel(true)` y `Store::set_fuel`.

Conceptos clave de Wasmtime:

| Tipo | Rol |
|------|-----|
| `Engine` | Configuración y compilador, compartidos entre módulos |
| `Store<T>` | Dueño de las instancias y de los datos del host (`T`) |
| `Linker<T>` | Funciones del host disponibles para los módulos |
| `Module` | Módulo WASM compilado (reutilizable) |
| `Instance` | Módulo instanciado con su memoria propia |
| `TypedFunc` | Función WASM con tipos Rust verificados |

---

## 10. Testing con `wasm-bindgen-test`

`cargo test` compila para tu máquina: es rápido y sirve para la lógica. Para probar dentro de WASM:

```rust,ignore
// tests/wasm.rs
#![cfg(target_arch = "wasm32")] // cargo test lo salta

use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn puerto_invalido() {
    assert!(mi_crate::leer_puerto("mil").is_err());
}
```

```bash
# Ejecutar tests en Node.js
wasm-pack test --node

# Ejecutar tests en un navegador headless
wasm-pack test --headless --firefox
```

Para el navegador, añade `wasm_bindgen_test_configure!(run_in_browser);` al archivo de tests.

---

## 11. Errores comunes

| Error | Causa | Solución |
|-------|-------|----------|
| `x is not a function` en JS | Falta `#[wasm_bindgen]` | Añadirlo y volver a compilar |
| `trait IntoWasmAbi is not implemented` | Tipo que no puede cruzar | Un tipo de la tabla, o `serde-wasm-bindgen` |
| `Cannot mix BigInt and other types` | `i64` o `u64` en la firma | `i32`, `f64` o `10n` en JS |
| `null pointer passed to rust` | Objeto usado tras `free()` | No guardar referencias a él |
| `RuntimeError: unreachable` | Panic sin hook | `console_error_panic_hook` |

---

## 12. Comparación con otros lenguajes

| Lenguaje | Herramientas | Qué incluye el binario |
|----------|--------------|------------------------|
| **Rust** | `wasm-bindgen`, `wasm-pack` | Tu código y lo que use |
| C/C++ | Emscripten | Tu código y parte de la libc |
| AssemblyScript | `asc` | Tu código y un GC pequeño |
| Go | `GOOS=js GOARCH=wasm`, TinyGo | El runtime de Go; con TinyGo, uno reducido |
| Python | Pyodide | El intérprete de CPython entero |

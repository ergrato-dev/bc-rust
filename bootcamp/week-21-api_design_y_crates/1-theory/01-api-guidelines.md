# 📖 01 — Rust API Guidelines y Ergonomía

## ¿Por qué importa el diseño de API?

Una API bien diseñada es aquella que:
- Es **difícil de usar mal** (los errores no compilan)
- Es **fácil de usar correctamente** (el caso común requiere poco código)
- Es **predecible** (los nombres sugieren el comportamiento)
- Es **flexible** sin sacrificar seguridad

Rust tiene un documento oficial: las **Rust API Guidelines** (`rust-lang.github.io/api-guidelines/`).
Esta semana las aplicamos en la práctica.

---

## Naming Conventions — coherencia ante todo

| Elemento | Convención | Ejemplos |
|----------|------------|---------|
| Funciones y métodos | `snake_case` | `to_string`, `as_bytes`, `into_inner` |
| Tipos y traits | `PascalCase` | `HashMap`, `IntoIterator`, `Display` |
| Constantes y statics | `SCREAMING_SNAKE_CASE` | `MAX_SIZE`, `DEFAULT_TIMEOUT` |
| Módulos | `snake_case` | `std::collections`, `std::io` |
| Variables de tipo genérico | `PascalCase`, cortas | `T`, `K`, `V`, `E`, `Err` |

### Prefijos de conversión estándar

Rust tiene convenciones para métodos de conversión:

| Prefijo | Recibe | Coste | Ejemplo |
|---------|--------|-------|---------|
| `as_*` | `&self` | Gratis: devuelve una vista | `String::as_str` |
| `to_*` | `&self` | Puede reservar memoria | `str::to_uppercase` |
| `into_*` | `self` | Consume el valor; suele ser barato | `String::into_bytes` |

```rust
let s = String::from("hola");       // From
let vista: &str = s.as_str();       // as_*: s sigue siendo la dueña
let mayus: String = s.to_uppercase(); // to_*: String nueva
assert_eq!((vista, mayus.as_str()), ("hola", "HOLA"));

let bytes: Vec<u8> = s.into_bytes(); // into_*: s ya no se puede usar
assert_eq!(bytes, b"hola");
```

---

## El patrón `impl Into<T>` — flexibilidad en parámetros

Una API que acepta `String` obliga al caller a pasar exactamente un `String`:

```rust
// ❌ Poco ergonómico — fuerza a hacer .to_string()
fn saludar(nombre: String) { println!("Hola, {nombre}"); }

let nombre = String::from("Luis");
saludar("Ana".to_string());  // caller debe convertir
saludar(nombre.clone());     // si aún necesita nombre, debe clonar
```

La solución idiomática: `impl Into<String>`.

```rust
// ✅ Ergonómico — acepta &str, String, &String, Cow<str>...
fn saludar(nombre: impl Into<String>) {
    let nombre = nombre.into();
    println!("Hola, {nombre}");
}

let nombre = String::from("Luis");
saludar("Ana");            // &str — sin conversión explícita
saludar(String::from("Ana")); // String — directo
saludar(&nombre);          // &String — funciona también
```

Úsalo solo si la función va a **guardar** el `String`. Si solo lo lee, `&str` basta y no reserva memoria.

Variantes similares:
- `impl AsRef<str>` — para operaciones de solo lectura (sin necesitar `String`)
- `impl AsRef<Path>` — para funciones que aceptan rutas
- `impl IntoIterator<Item = T>` — acepta un `Vec`, un array o un iterador

---

## Newtype Pattern — semántica sobre primitivos

Un **newtype** es un struct de un solo campo que envuelve otro tipo para darle
identidad semántica. Resuelve la "primitive obsession":

```rust
// ❌ Sin newtype — fácil confundir argumentos
fn registrar_usuario(nombre: &str, email: &str, edad: u32) {}

registrar_usuario("ana@example.com", "Ana", 25);  // compila, y es incorrecto
```

```rust,compile_fail
// ✅ Con newtypes — el compilador te protege
pub struct Nombre(String);
pub struct Email(String);
pub struct Edad(u32);

fn registrar_usuario(nombre: Nombre, email: Email, edad: Edad) {}

let nombre = Nombre("Ana".into());
let email = Email("ana@example.com".into());
registrar_usuario(email, nombre, Edad(25));  // error de compilación
```

### Implementar newtypes ergonómicamente

```rust
pub struct Metros(f64);

impl Metros {
    pub fn new(valor: f64) -> Self {
        Metros(valor)
    }

    pub fn valor(&self) -> f64 {
        self.0
    }
}

// Conversiones estándar
impl From<f64> for Metros {
    fn from(v: f64) -> Self { Metros(v) }
}

impl std::fmt::Display for Metros {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}m", self.0)
    }
}

// Uso
let distancia: Metros = 42.5.into();
println!("{distancia}");  // "42.5m"
```

---

## Consistencia en constructores

Rust no tiene constructores en el sentido de C++ o Java. La convención es:

| Método | Uso | Ejemplo |
|--------|-----|---------|
| `Type::new(...)` | Constructor principal | `Vec::new()`, `String::new()` |
| `Type::default()` | Valor por defecto (trait `Default`) | `HashMap::default()` |
| `Type::from(x)` / `x.into()` | Conversión desde otro tipo | `String::from("hola")` |
| `Type::with_capacity(n)` | Constructor con configuración | `Vec::with_capacity(100)` |
| `Type::builder()` | Inicio de un Builder | `Request::builder()` |

```rust
// ✅ Seguir las convenciones hace la API predecible
pub struct Config {
    pub timeout_ms: u64,
    pub retries: u32,
    pub base_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            timeout_ms: 5000,
            retries: 3,
            base_url: "https://api.example.com".to_string(),
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
}
```

Si un tipo tiene `new()` sin argumentos y `Default`, los dos deben dar **el mismo valor**. Con `#[derive(Default)]`, este `Config` tendría `timeout_ms: 0`.

---

## Getters — regla de naming

A diferencia de Java, Rust no usa el prefijo `get_`:

```rust
pub struct Punto {
    x: f64,
    y: f64,
}

impl Punto {
    // ✅ Sin prefijo get_
    pub fn x(&self) -> f64 { self.x }
    pub fn y(&self) -> f64 { self.y }

    // ✅ Si devuelve bool: is_* o has_*
    pub fn is_origin(&self) -> bool { self.x == 0.0 && self.y == 0.0 }

    // ❌ No hacer esto
    pub fn get_x(&self) -> f64 { self.x }
}
```

`get` a secas sí se usa para buscar algo que puede no estar: `slice.get(3)`, `mapa.get("clave")`.

---

## Tipos de retorno — ser explícito con los errores

```rust,ignore
// ❌ Oculta qué puede fallar
pub fn leer_config(path: &str) -> Option<Config> { ... }

// ✅ Documenta el tipo de error
pub fn leer_config(path: &str) -> Result<Config, ConfigError> { ... }
```

Un fallo que el caller puede provocar (un archivo que no existe, un dato mal escrito) se devuelve
como `Result<T, E>`, nunca con `unwrap()`. Un panic queda para los errores de programación, y se
documenta en la sección `# Panics`.

---

## `#[non_exhaustive]` — dejar sitio para crecer

Añadir una variante a un enum público, o un campo a un struct con todos sus campos públicos, rompe el
código de quien lo usa. `#[non_exhaustive]` lo evita:

```rust
#[non_exhaustive]
#[derive(Debug)]
pub enum Formato {
    Json,
    Toml,
}
```

Desde otro crate, un `match` sobre `Formato` está obligado a llevar una rama `_`. Así, añadir `Yaml`
más adelante es un cambio compatible. Es lo habitual en los enums de error. En un struct, impide
construirlo con `Tipo { ... }` desde fuera: hay que ofrecer un constructor o un builder.

Dentro del propio crate el atributo no tiene efecto.

---

## Trait `Default` — cuándo implementarlo

Implementa `Default` cuando el tipo tiene un valor "vacío" o "inicial" razonable:

```rust
#[derive(Default)]
pub struct ContadorEstadisticas {
    pub total: u64,
    pub errores: u64,
    pub latencia_ms: f64,
}

// El derive genera:
// impl Default for ContadorEstadisticas {
//     fn default() -> Self {
//         ContadorEstadisticas { total: 0, errores: 0, latencia_ms: 0.0 }
//     }
// }
```

Beneficio: los callers pueden usar `..Default::default()` para
crear instancias con algunos campos personalizados:

```rust
# #[derive(Default)]
# pub struct ContadorEstadisticas { pub total: u64, pub errores: u64, pub latencia_ms: f64 }
let stats = ContadorEstadisticas {
    total: 100,
    ..Default::default()  // errores = 0, latencia_ms = 0.0
};
```

---

## Comparación con otros lenguajes

| Aspecto | Rust | Java | Python |
|---------|------|------|--------|
| Constructores | `Type::new()` convención | `new Type()` obligatorio | `__init__` |
| Getters | Sin prefijo `get_` | `getX()` convención | Property `@property` |
| Errores | `Result<T, E>`, en la firma | Excepciones, solo las *checked* en la firma | Excepciones |
| Conversiones | `From`/`Into` traits | `.toString()`, casting | Duck typing |
| Ausencia de valor | `Option<T>`, obliga a comprobarlo | `null` en cualquier referencia | `None` en cualquier variable |

---

## Errores comunes en diseño de API

| Error | Ejemplo incorrecto | Solución |
|-------|-------------------|----------|
| Parámetros primitivos sin semántica | `fn mover(x: f64, y: f64)` | Newtype `Coord`, `Metros` |
| API que retorna `bool` en lugar de `Result` | `fn guardar() -> bool` | `fn guardar() -> Result<(), io::Error>` |
| Usar `String` cuando `&str` es suficiente | `fn mostrar(s: String)` | `fn mostrar(s: &str)` |
| Clonar innecesariamente | `fn nombre(&self) -> String` | `fn nombre(&self) -> &str` |
| `bool` como parámetro | `abrir(ruta, true)` | Enum: `abrir(ruta, Modo::Lectura)` |

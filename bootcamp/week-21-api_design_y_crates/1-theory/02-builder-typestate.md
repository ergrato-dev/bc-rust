# 📖 02 — Patrón Builder: Clásico y Typestate

## El problema que resuelve Builder

Los constructores con muchos argumentos son frágiles:

```rust,ignore
// ❌ 6 parámetros: difícil de leer, fácil de confundir orden
fn crear_servidor(host: String, puerto: u16, workers: usize,
                  timeout_ms: u64, reintentos: u32, tls: bool) -> Servidor { ... }

// Llamada confusa: ¿qué era el 4? ¿y el 3?
crear_servidor("0.0.0.0".into(), 8080, 4, 5000, 3, true);
```

El **patrón Builder** resuelve esto:

```rust,ignore
// ✅ Fluent interface — cada llamada documenta su intención
let servidor = ServidorBuilder::new()
    .host("0.0.0.0")
    .puerto(8080)
    .workers(4)
    .timeout_ms(5000)
    .tls(true)
    .build()?;
```

---

## Builder Clásico — implementación paso a paso

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServidorError {
    #[error("el host no puede estar vacío")]
    HostVacio,
    #[error("el puerto {0} está reservado (< 1024), usa sudo o elige otro")]
    PuertoReservado(u16),
}

#[derive(Debug)]
pub struct Servidor {
    pub host: String,
    pub puerto: u16,
    pub workers: usize,
    pub timeout_ms: u64,
    pub tls: bool,
}

/// Builder para `Servidor`.
///
/// # Examples
///
/// ```
/// use mi_crate::ServidorBuilder;
///
/// let srv = ServidorBuilder::new()
///     .host("127.0.0.1")
///     .puerto(8080)
///     .build()
///     .unwrap();
/// assert_eq!(srv.puerto, 8080);
/// ```
#[derive(Default)]
pub struct ServidorBuilder {
    host:       Option<String>,
    puerto:     Option<u16>,
    workers:    usize,
    timeout_ms: u64,
    tls:        bool,
}

impl ServidorBuilder {
    pub fn new() -> Self {
        ServidorBuilder {
            workers:    4,
            timeout_ms: 5000,
            ..Default::default()
        }
    }

    // impl Into<String> — acepta &str y String sin conversión explícita
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    pub fn puerto(mut self, puerto: u16) -> Self {
        self.puerto = Some(puerto);
        self
    }

    pub fn workers(mut self, workers: usize) -> Self {
        self.workers = workers;
        self
    }

    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    pub fn tls(mut self, tls: bool) -> Self {
        self.tls = tls;
        self
    }

    /// Valida los campos y construye el `Servidor`.
    pub fn build(self) -> Result<Servidor, ServidorError> {
        let host = self.host.unwrap_or_default();
        if host.is_empty() {
            return Err(ServidorError::HostVacio);
        }
        let puerto = self.puerto.unwrap_or(8080);
        if puerto < 1024 {
            return Err(ServidorError::PuertoReservado(puerto));
        }
        Ok(Servidor { host, puerto, workers: self.workers,
                       timeout_ms: self.timeout_ms, tls: self.tls })
    }
}
```

### Diagrama de flujo del Builder clásico

```text
ServidorBuilder::new()
        │
        ▼  .host("0.0.0.0")
  { host: Some("0.0.0.0"), puerto: None, ... }
        │
        ▼  .puerto(8080)
  { host: Some(...), puerto: Some(8080), ... }
        │
        ▼  .build()
   ┌────────────┐
   │ Validación │──── Err(HostVacio) si host vacío
   │            │──── Err(PuertoReservado) si puerto < 1024
   └─────┬──────┘
         │ Ok
         ▼
   Servidor { host, puerto, ... }
```

---

## Builder con Typestate — garantías en tiempo de compilación

El Builder clásico valida en runtime. El **typestate** lo hace en **compile-time**:
si olvidas especificar un campo obligatorio, tu programa no compila.

Cada estado es un tipo distinto. El que ya tiene el dato lo guarda dentro:

```rust
pub struct SinDestino;
pub struct ConDestino(String);
pub struct SinAsunto;
pub struct ConAsunto(String);
```

### Implementación completa

```rust
# pub struct SinDestino;
# pub struct ConDestino(String);
# pub struct SinAsunto;
# pub struct ConAsunto(String);
pub struct Correo {
    pub destino: String,
    pub asunto: String,
    pub copias: Vec<String>,
}

pub struct CorreoBuilder<D, A> {
    destino: D,
    asunto: A,
    copias: Vec<String>,
}

// Estado inicial: faltan los dos datos obligatorios
impl CorreoBuilder<SinDestino, SinAsunto> {
    pub fn new() -> Self {
        CorreoBuilder { destino: SinDestino, asunto: SinAsunto, copias: Vec::new() }
    }
}

// Transición: indicar el destino, esté o no el asunto
impl<A> CorreoBuilder<SinDestino, A> {
    pub fn destino(self, destino: impl Into<String>) -> CorreoBuilder<ConDestino, A> {
        CorreoBuilder {
            destino: ConDestino(destino.into()),
            asunto: self.asunto,
            copias: self.copias,
        }
    }
}

// Transición: indicar el asunto, esté o no el destino
impl<D> CorreoBuilder<D, SinAsunto> {
    pub fn asunto(self, asunto: impl Into<String>) -> CorreoBuilder<D, ConAsunto> {
        CorreoBuilder {
            destino: self.destino,
            asunto: ConAsunto(asunto.into()),
            copias: self.copias,
        }
    }
}

// Opcional: disponible en cualquier estado, y no lo cambia
impl<D, A> CorreoBuilder<D, A> {
    pub fn copia(mut self, correo: impl Into<String>) -> Self {
        self.copias.push(correo.into());
        self
    }
}

// build() solo existe cuando están los dos
impl CorreoBuilder<ConDestino, ConAsunto> {
    pub fn build(self) -> Correo {
        Correo { destino: self.destino.0, asunto: self.asunto.0, copias: self.copias }
    }
}

let correo = CorreoBuilder::new()
    .asunto("Reunión")
    .destino("ana@example.com")
    .build(); // sin Result: no puede fallar
assert_eq!(correo.asunto, "Reunión");
```

Si falta el destino, el compilador lo dice:

```text
error[E0599]: no method named `build` found for struct
              `CorreoBuilder<SinDestino, ConAsunto>` in the current scope
```

### ¿Y `PhantomData`?

Aquí no hace falta: los campos `destino` y `asunto` ya usan `D` y `A`. Se necesita cuando el estado
**no guarda nada** y el parámetro no aparece en ningún campo:

```rust
use std::marker::PhantomData;

pub struct Cerrada;
pub struct Abierta;

pub struct Puerta<Estado> {
    aperturas: u32,
    _estado: PhantomData<Estado>, // ocupa 0 bytes
}

impl Puerta<Cerrada> {
    pub fn abrir(self) -> Puerta<Abierta> {
        Puerta { aperturas: self.aperturas + 1, _estado: PhantomData }
    }
}
```

---

## Comparación: Builder Clásico vs. Typestate

| Característica | Builder Clásico | Builder Typestate |
|----------------|-----------------|-------------------|
| Detección de errores | Runtime (`build()`) | Compile-time |
| Complejidad de implementación | Baja | Media-Alta |
| Mensajes de error | Los que escribas | Los del compilador, menos claros |
| Campos opcionales | Natural con `Option<T>` | Natural (no cambian tipos) |
| Campos obligatorios | Validados en `build()` | Imposible olvidar |
| Valida el contenido (host vacío) | Sí | No: solo que el dato esté |

**¿Cuándo usar cada uno?**
- **Clásico**: API pública de librería, muchos campos opcionales, errores descriptivos
- **Typestate**: Cuando olvidar un campo es un error grave, APIs de máquinas de estado

---

## Fluent Interface: `self` o `&mut self`

Las dos formas permiten encadenar, si el método devuelve el builder:

```rust
#[derive(Default)]
pub struct PorValor { host: String }
impl PorValor {
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = host.into();
        self
    }
}

#[derive(Default)]
pub struct PorReferencia { host: String }
impl PorReferencia {
    pub fn host(&mut self, host: impl Into<String>) -> &mut Self {
        self.host = host.into();
        self
    }
}
```

| | `self` → `Self` | `&mut self` → `&mut Self` |
|---|---|---|
| Todo en una expresión | ✅ | ✅ |
| Paso a paso, con un `if` | `b = b.host("x")` | `b.host("x");` |
| `build` puede mover los datos | ✅ | ❌ Los clona, o recibe `&self` |
| Typestate | ✅ | ❌ El tipo no puede cambiar |
| Ejemplo | `thread::Builder` | `process::Command` |

---

## Ejercicio mental: ¿Qué compila?

```rust,ignore
let b = ServidorBuilder::new();
let b2 = b.host("localhost");
// ¿Puedo usar `b` aquí? No: se movió a `b2`

// Lo habitual es encadenar:
let srv = ServidorBuilder::new()
    .host("localhost")
    .puerto(8080)
    .build()?;
```

El movimiento evita seguir usando por error un builder a medias.

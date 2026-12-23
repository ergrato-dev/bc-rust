# Semana 24 — Teoría: `no_std` y Embedded

## 1. Tres capas: `core`, `alloc` y `std`

![Jerarquía de core, alloc y std](../0-assets/01-no-std-jerarquia.svg)

| Capa | Necesita | Contiene |
|------|----------|----------|
| `core` | Nada | `Option`, `Result`, iteradores, `fmt`, `mem`, atómicos |
| `alloc` | Un allocator | `Box`, `Rc`, `Arc`, `Vec`, `String`, `BTreeMap` |
| `std` | Un sistema operativo | Archivos, red, hilos, `println!`, `HashMap` |

`std` incluye las otras dos y las reexporta: `std::mem::swap` y `core::mem::swap` son la misma función.

Un microcontrolador ejecuta tu programa sin sistema operativo. No hay archivos ni hilos, y la memoria se mide en kilobytes. Ahí solo está garantizado `core`.

También se usa `no_std` en librerías normales: si no necesitan `std`, sirven en más sitios.

---

## 2. `#![no_std]`

El atributo va al principio de `lib.rs` o `main.rs`, y hace que el crate no use `std` por defecto:

```rust,ignore
#![no_std]

use core::time::Duration;

/// Tiempo de espera del intento `n`: 100 ms, 200 ms, 400 ms… hasta 5 s.
pub fn espera(n: u32) -> Duration {
    let ms = 100_u64.saturating_mul(2_u64.saturating_pow(n));
    Duration::from_millis(ms.min(5000))
}
```

| No está | En su lugar |
|---------|-------------|
| `println!` | `write!` sobre un puerto serie, `defmt` |
| `Vec`, `String` | `heapless`, o `alloc` con un allocator |
| `HashMap` | `heapless::index_map::FnvIndexMap` |
| `std::sync::Mutex` | Atómicos, `critical-section`, RTIC |
| `std::thread` | Interrupciones, RTIC, Embassy |
| `std::time::Instant` | Los temporizadores del HAL |
| `std::error::Error` | `core::error::Error`, desde Rust 1.81 |

### Comprobar que funciona

Tu máquina siempre tiene `std`. Para asegurarte de que una librería no lo usa, ni ella ni sus dependencias, compílala para un target que no lo tiene:

```bash
rustup target add thumbv7em-none-eabihf
cargo build --target thumbv7em-none-eabihf
```

El nombre describe el equipo: `thumbv7em` es la arquitectura de los Cortex-M4F y M7F, `none` indica que no hay sistema operativo y `hf`, que hay unidad de coma flotante.

Los tests sí se ejecutan en tu máquina. `cargo test` enlaza `std` para el programa de pruebas, aunque la librería sea `no_std`.

---

## 3. Trabajar solo con `core`

### Texto sin `String`

`write!` funciona con cualquier tipo que implemente `core::fmt::Write`. Solo hay que decir qué hacer con cada trozo de texto. Nada se guarda en memoria:

```rust
use core::fmt::{self, Write};

/// Puerto serie simulado: cuenta los bytes en lugar de enviarlos.
struct Uart {
    enviados: usize,
}

impl Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for _byte in s.bytes() {
            // En el equipo real: esperar al registro y escribir _byte
            self.enviados += 1;
        }
        Ok(())
    }
}

let mut uart = Uart { enviados: 0 };
write!(uart, "temp={:.1}", 36.64).unwrap();
assert_eq!(uart.enviados, "temp=36.6".len());
```

### Compartir datos con una interrupción

Una interrupción puede cortar el programa principal en cualquier punto. Es el mismo problema que con los hilos, y `static mut` no lo resuelve: es una carrera de datos. Los atómicos sí:

```rust
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static DATO: AtomicU32 = AtomicU32::new(0);
static LISTO: AtomicBool = AtomicBool::new(false);

/// La llama el hardware.
fn interrupcion(valor: u32) {
    DATO.store(valor, Ordering::Relaxed);
    LISTO.store(true, Ordering::Release); // publica DATO
}

interrupcion(42);
if LISTO.load(Ordering::Acquire) {
    assert_eq!(DATO.load(Ordering::Relaxed), 42);
}
```

Los Cortex-M0 solo pueden leer y escribir atómicamente; no tienen `fetch_add` ni `swap`. El crate `portable-atomic` lo resuelve.

### Capacidad fija con `const N`

Sin heap, el tamaño de cada tipo se conoce al compilar. Un parámetro `const` deja que lo elija quien usa el tipo:

```rust
/// Marca qué canales están activos.
struct Canales<const N: usize>([bool; N]);

impl<const N: usize> Canales<N> {
    fn activar(&mut self, canal: usize) -> Result<(), usize> {
        // get_mut devuelve None si el canal no existe: no hay panic
        *self.0.get_mut(canal).ok_or(canal)? = true;
        Ok(())
    }
}

let mut canales = Canales([false; 4]);
assert_eq!(canales.activar(2), Ok(()));
assert_eq!(canales.activar(9), Err(9));
assert_eq!(size_of_val(&canales), 4);
```

---

## 4. Panics sin sistema operativo

![Flujo de un panic en no_std](../0-assets/03-panic-handler.svg)

Con `std`, un `panic!` muestra un mensaje y termina el hilo. Sin `std` nadie sabe qué hacer, así que el programa debe definirlo:

```rust,ignore
#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Reinicia el equipo
    cortex_m::peripheral::SCB::sys_reset()
}
```

El tipo `!` indica que la función nunca termina: después de un `panic!` no hay adónde volver.

- **Solo puede haber uno** en todo el programa. Lo define el binario, no las librerías.
- Hay crates que lo traen hecho: `panic-halt` se queda parado; `panic-probe` envía el mensaje al depurador.
- Quedarse parado en un bucle facilita depurar. En un equipo instalado suele ser mejor reiniciar.

### ¿Y `panic = "abort"`?

Son dos cosas distintas, y una no sustituye a la otra:

| | Qué decide |
|---|---|
| `#[panic_handler]` | Qué código se ejecuta. En `no_std` siempre hace falta |
| `panic = "abort"` | Que no se recorra la pila para liberar los valores |

Recorrer la pila (`unwind`) necesita ayuda de `std`. Los targets sin sistema operativo, como `thumbv7em-none-eabihf`, ya usan `abort` sin configurarlo.

### Errores en lugar de panics

En un equipo sin pantalla ni consola, un `panic!` es difícil de investigar. Devuelve `Result` y evita lo que puede entrar en `panic!`: `unwrap`, indexar con `[]` y dividir entre un valor que puede ser 0.

Un `enum` sirve como error y no necesita heap, al contrario que `Box<dyn Error>`:

```rust
use core::fmt;

#[derive(Debug, PartialEq)]
enum ErrorBus {
    SinRespuesta { direccion: u8 },
}

impl fmt::Display for ErrorBus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ErrorBus::SinRespuesta { direccion } = self;
        write!(f, "nadie responde en {direccion:#04x}")
    }
}

impl core::error::Error for ErrorBus {}

assert_eq!(
    ErrorBus::SinRespuesta { direccion: 8 }.to_string(),
    "nadie responde en 0x08"
);
```

---

## 5. `heapless`: colecciones de capacidad fija

![Tipos de heapless](../0-assets/02-heapless-tipos.svg)

La capacidad forma parte del tipo y los elementos se guardan dentro del propio valor. Si no caben más, el método devuelve un error; nunca pide memoria.

```rust
use heapless::{String, Vec};

let mut pines: Vec<u8, 2> = Vec::new();
assert_eq!(pines.push(13), Ok(()));
assert_eq!(pines.push(14), Ok(()));
assert_eq!(pines.push(15), Err(15)); // devuelve lo que no cabe

let mut nombre: String<8> = String::new();
assert!(nombre.push_str("sensor").is_ok());
assert!(nombre.push_str("-norte").is_err());
assert_eq!(nombre, "sensor"); // o cabe entero, o no se añade nada
```

Ignorar ese error con `.ok()` equivale a perder datos en silencio. Decide qué hacer: descartar lo más antiguo, contar las pérdidas o avisar.

| Tipo | Parecido a | `N` |
|------|-----------|-----|
| `Vec<T, N>` | `Vec<T>` | Elementos |
| `String<N>` | `String` | Bytes, no caracteres |
| `Deque<T, N>` | `VecDeque<T>` | Elementos |
| `index_map::FnvIndexMap<K, V, N>` | `HashMap<K, V>` | Pares; debe ser potencia de 2 |
| `spsc::Queue<T, N>` | `mpsc::channel` | Caben `N - 1` |

### Una cola entre la interrupción y el programa

`spsc` significa un solo productor y un solo consumidor. `split` separa la cola en dos mitades que se pueden usar a la vez, sin bloqueos:

```rust
use heapless::spsc::Queue;

let mut cola: Queue<char, 4> = Queue::new(); // caben 3
let (mut productor, mut consumidor) = cola.split();

// En la interrupción
productor.enqueue('a').unwrap();
productor.enqueue('b').unwrap();

// En el bucle principal
assert_eq!(consumidor.dequeue(), Some('a'));
assert_eq!(consumidor.dequeue(), Some('b'));
assert_eq!(consumidor.dequeue(), None);
```

Cuidado con la pila: un `heapless::Vec<u8, 10_000>` en una variable local ocupa 10 kB de pila aunque esté vacío. Los buffers grandes van en un `static`.

---

## 6. `alloc`: heap sin sistema operativo

Si el equipo tiene memoria suficiente, puedes registrar un allocator y usar `Box`, `Vec` y `String`:

```rust,ignore
#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use embedded_alloc::LlffHeap as Heap;

#[global_allocator]
static HEAP: Heap = Heap::empty();

const HEAP_SIZE: usize = 8 * 1024;
static mut HEAP_MEM: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

fn arrancar() {
    // SAFETY: se llama una sola vez, antes de reservar memoria, y nadie más
    // usa HEAP_MEM.
    unsafe { HEAP.init(&raw mut HEAP_MEM as usize, HEAP_SIZE) }
    let datos: Vec<u8> = Vec::with_capacity(64);
}
```

Tiene un coste. Un programa que funciona durante meses puede **fragmentar** el heap: queda memoria libre, pero en trozos demasiado pequeños. Con capacidades fijas, el uso de los buffers se conoce al compilar.

Una librería puede usar `alloc` sin registrar ningún allocator. Igual que el panic handler, lo elige el binario.

---

## 7. Del registro al trait

![Arquitectura HAL](../0-assets/04-hal-arquitectura.svg)

El hardware se controla escribiendo en direcciones de memoria llamadas **registros**. Nadie quiere hacerlo a mano, así que se reparte en capas:

| Capa | Qué aporta | Ejemplo |
|------|------------|---------|
| Tu aplicación o un driver | La lógica | Leer un sensor de temperatura |
| `embedded-hal` | Traits comunes a todos los equipos | `OutputPin`, `I2c` |
| HAL | Implementa esos traits para una familia | `stm32f4xx-hal` |
| PAC | Acceso con tipos a los registros. Lo genera `svd2rust` | `stm32f4` |

Las escrituras en registros usan `write_volatile`: sin ella, el compilador podría eliminarlas, porque nadie lee después ese valor.

---

## 8. `embedded-hal` y drivers portables

Un driver escrito contra los traits funciona en cualquier placa cuyo HAL los implemente:

```rust,ignore
use embedded_hal::{delay::DelayNs, digital::OutputPin};

fn parpadear<P: OutputPin>(
    led: &mut P,
    delay: &mut impl DelayNs,
    veces: u32,
) -> Result<(), P::Error> {
    for _ in 0..veces {
        led.set_high()?;
        delay.delay_ms(200);
        led.set_low()?;
        delay.delay_ms(200);
    }
    Ok(())
}
```

| Trait (versión 1.0) | Para qué | Métodos |
|---------------------|----------|---------|
| `digital::OutputPin` | Salida digital | `set_high`, `set_low` |
| `digital::InputPin` | Entrada digital | `is_high`, `is_low` |
| `delay::DelayNs` | Esperas | `delay_ns`, `delay_us`, `delay_ms` |
| `i2c::I2c` | Bus I2C | `read`, `write`, `write_read` |
| `spi::SpiDevice` | Un dispositivo en un bus SPI | `transaction`, `transfer` |
| `pwm::SetDutyCycle` | Salida PWM | `set_duty_cycle` |

El puerto serie no está en `embedded-hal` 1.0: sus traits `Read` y `Write` pasaron al crate `embedded-io`. Muchos tutoriales usan la versión 0.2, con otros nombres.

### Probar sin hardware

La otra ventaja es que un test puede pasar una implementación falsa:

```rust
// Versión mínima de un trait de lectura
trait Termometro {
    fn leer(&mut self) -> Option<i16>;
}

/// Media de tres lecturas. Falla si falla alguna.
fn media(t: &mut impl Termometro) -> Option<i16> {
    Some((t.leer()? + t.leer()? + t.leer()?) / 3)
}

/// Devuelve valores preparados en lugar de leer un sensor.
struct Falso<'a>(core::slice::Iter<'a, i16>);

impl Termometro for Falso<'_> {
    fn leer(&mut self) -> Option<i16> {
        self.0.next().copied()
    }
}

assert_eq!(media(&mut Falso([20, 22, 24].iter())), Some(22));
assert_eq!(media(&mut Falso([20].iter())), None); // el sensor deja de responder
```

Con esto, casi toda la lógica se prueba con `cargo test`, incluidos los fallos difíciles de provocar en una placa. El crate `embedded-hal-mock` trae imitaciones ya hechas.

---

## 9. Concurrencia: RTIC y Embassy

Un programa sencillo es un bucle infinito con algunas interrupciones. Cuando crece, dos frameworks ayudan a organizarlo:

| | RTIC | Embassy |
|---|------|---------|
| Modelo | Tareas activadas por interrupciones, con prioridades | `async` / `await` |
| Datos compartidos | `lock`, comprobado al compilar | Canales y mutex asíncronos |
| Encaja en | Tiempo real, con plazos estrictos | Mucha espera: red, radio, sensores |

```rust,ignore
#[rtic::app(device = stm32f4xx_hal::pac)]
mod app {
    #[shared]
    struct Shared {
        contador: u32,
    }

    #[local]
    struct Local {}

    #[init]
    fn init(_cx: init::Context) -> (Shared, Local) {
        (Shared { contador: 0 }, Local {})
    }

    #[task(binds = EXTI0, shared = [contador], priority = 1)]
    fn boton(mut cx: boton::Context) {
        cx.shared.contador.lock(|c| *c += 1);
    }
}
```

`lock` no espera a nadie: sube la prioridad durante un momento para que ninguna otra tarea que use `contador` pueda interrumpir. RTIC calcula al compilar qué prioridad necesita, y así evita carreras de datos y bloqueos mutuos.

---

## 10. Grabar y depurar

```bash
# Graba el programa y muestra sus mensajes
probe-rs run --chip STM32F411CEUx target/thumbv7em-none-eabihf/release/firmware
```

| Herramienta | Qué hace |
|-------------|----------|
| `probe-rs` | Graba y depura a través de una sonda. Incluye `cargo flash` y `cargo embed` |
| RTT | Pasa los mensajes por la memoria del equipo, que lee la sonda. Mucho más rápido que un puerto serie |
| `defmt` | Envía un número en lugar del texto; el ordenador reconstruye el mensaje |
| `flip-link` | Convierte un desbordamiento de pila en un fallo visible |

```rust,ignore
defmt::info!("temperatura={}", 36.6_f32);
// Viajan un identificador y 4 bytes, no "temperatura=36.6"
```

---

## 11. Errores comunes

| Mensaje | Causa y solución |
|---------|------------------|
| `can't find crate for \`std\`` | Algo usa `std`: tu crate sin `#![no_std]`, o una dependencia. Prueba con `default-features = false` |
| `\`#[panic_handler]\` function required, but not found` | El binario no define ninguno. Añádelo o usa `panic-halt` |
| `found duplicate lang item \`panic_impl\`` | Hay dos: suele definirlo también una librería, o `std` |
| `cannot find type \`Vec\` in this scope` | Falta `use heapless::Vec` o `use alloc::vec::Vec` |
| `no global memory allocator found` | Usas `alloc` sin `#[global_allocator]` |

---

## 12. Comparación con otros lenguajes

| Aspecto | Rust `no_std` | C | MicroPython |
|---------|---------------|---|-------------|
| Errores de memoria | Los impide el compilador, salvo en `unsafe` | A cargo de quien programa | Los evita el intérprete |
| Tamaño y velocidad | Similares a C | La referencia | Necesita un intérprete, de cientos de kB |
| Datos compartidos con interrupciones | Los comprueba el compilador | A cargo de quien programa | Con restricciones del intérprete |
| Equipos compatibles | Los principales, y creciendo | Casi todos | Los de más memoria |

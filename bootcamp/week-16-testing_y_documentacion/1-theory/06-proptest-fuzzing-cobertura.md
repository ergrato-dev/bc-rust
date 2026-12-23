# Mas Alla de los Ejemplos: Propiedades, Fuzzing y Cobertura

## Objetivos

- Probar propiedades con `proptest` en lugar de ejemplos sueltos
- Saber cuando usar `cargo-fuzz`
- Medir la cobertura y leerla con criterio

---

## El Limite de los Tests con Ejemplos

Un test con `assert_eq!` solo comprueba los casos que se te ocurrieron. Los errores suelen estar en los que no se te ocurrieron:

```rust
/// Promedio de dos numeros.
fn average(a: u32, b: u32) -> u32 {
    (a + b) / 2
}

assert_eq!(average(2, 4), 3);
assert_eq!(average(10, 20), 15);
// Todo en verde, pero average(u32::MAX, 1) desborda
```

---

## Property-Based Testing con proptest

En lugar de un ejemplo, describes una **propiedad** que debe cumplirse siempre. `proptest` genera cientos de entradas al azar para intentar romperla.

```toml
[dev-dependencies]
proptest = "1.11.0"
```

```rust,ignore
use proptest::prelude::*;

fn average(a: u32, b: u32) -> u32 {
    (a + b) / 2
}

proptest! {
    #[test]
    fn average_is_between_inputs(a: u32, b: u32) {
        let m = average(a, b);
        prop_assert!(m >= a.min(b) && m <= a.max(b));
    }
}
```

Este test falla. Cuando eso ocurre, `proptest` hace dos cosas:

1. **Reduce el caso** (*shrinking*): busca una entrada mas simple que tambien falle, para que sea facil de leer.
2. **Lo guarda** en la carpeta `proptest-regressions/`. Sube esa carpeta a git: el caso se repetira en cada ejecucion.

La correccion es `a.midpoint(b)`, de la biblioteca estandar:

```rust
fn average(a: u32, b: u32) -> u32 {
    a.midpoint(b)
}

assert_eq!(average(u32::MAX, 1), 1 << 31);
```

### Limitar las Entradas

Una **estrategia** define que valores se generan:

```rust,ignore
use proptest::prelude::*;

proptest! {
    #[test]
    fn sort_keeps_length(mut v in prop::collection::vec(0i32..1000, 0..50)) {
        let len = v.len();
        v.sort();
        prop_assert_eq!(v.len(), len);
        prop_assert!(v.is_sorted());
    }
}
```

### Que Propiedades Buscar

| Propiedad | Ejemplo |
|-----------|---------|
| Ida y vuelta | `parse(format(x)) == x` |
| Invariante | Ordenar no cambia la longitud |
| Idempotencia | Ordenar dos veces es igual que ordenar una |
| Comparar con otra version | La funcion rapida coincide con la simple |
| No hace panic | `parse` acepta cualquier texto y devuelve `Ok` o `Err` |

Los tests con ejemplos siguen siendo utiles: documentan el comportamiento y fijan los casos limite conocidos. Las propiedades los complementan.

---

## Fuzzing con cargo-fuzz

El *fuzzing* tambien genera entradas, pero observa que ramas del codigo recorre cada una y las muta para llegar a ramas nuevas. Puede ejecutarse durante horas.

Es la herramienta adecuada para codigo que recibe **datos externos no confiables**: parsers, decodificadores, protocolos de red y codigo `unsafe`.

```bash
cargo install cargo-fuzz --version 0.13.1 --locked

# Crea fuzz/ con un primer objetivo
cargo fuzz init

# Necesita el compilador nightly. Sin limite de tiempo no termina
cargo +nightly fuzz run fuzz_target_1 -- -max_total_time=60
```

El objetivo es una funcion que recibe bytes. No hay asserts: basta con que el codigo no haga panic.

```rust,ignore
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        // Err es una respuesta valida; un panic, no
        let _ = mi_proyecto::parse(text);
    }
});
```

Si encuentra un fallo, guarda la entrada en `fuzz/artifacts/`. Conviertela en un test normal antes de corregir el error.

| | proptest | cargo-fuzz |
|---|----------|------------|
| Compilador | Estable | Nightly |
| Duracion | Segundos, en cada `cargo test` | Minutos u horas, aparte |
| Entradas | Tipos de Rust | Bytes |
| Uso tipico | Logica propia | Datos externos |

---

## Cobertura

La cobertura indica que lineas ejecutaron los tests:

```bash
rustup component add llvm-tools
cargo install cargo-llvm-cov --version 0.9.3 --locked

# Resumen en la terminal
cargo llvm-cov

# Informe HTML, linea por linea
cargo llvm-cov --open
```

Una linea cubierta se **ejecuto**, pero eso no significa que se **comprobara**:

```rust
fn discount(price: f64) -> f64 {
    price * 1.10 // Error: sube el precio
}

#[test]
fn test_discount() {
    discount(100.0); // Cobertura del 100 %, y no detecta nada
}
```

Usa el informe para encontrar lo que **no** esta probado, sobre todo las ramas de error. No persigas un porcentaje.

---

## Resumen

1. **Ejemplos** para documentar y fijar casos conocidos
2. **Propiedades** para la logica con muchas entradas posibles
3. **Fuzzing** para datos externos y codigo `unsafe`
4. **Cobertura** para encontrar huecos, no como meta

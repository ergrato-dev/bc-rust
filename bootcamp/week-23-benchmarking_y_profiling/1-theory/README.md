# Semana 23 — Teoría: Benchmarking y Profiling

## 1. Por qué no basta con un cronómetro

Medir con `Instant::now()` antes y después engaña: una función de nanosegundos se pierde en el ruido del
sistema, y el compilador puede eliminar el cálculo si nadie usa el resultado.

Rust incluye `#[bench]`, pero solo en **nightly**. **Criterion** funciona en stable y además:

- Repite la medida miles de veces y da un intervalo, no un solo número
- Compara con la ejecución anterior y dice si la diferencia es significativa
- Genera gráficos

---

## 2. Criterion: fundamentos estadísticos

Criterion ejecuta cada benchmark múltiples veces y aplica análisis estadístico:

- **Calentamiento**: ejecuta sin medir hasta llenar cachés y estabilizar la frecuencia de la CPU
- **Muestras**: 100 por defecto, cada una con muchas iteraciones
- **Intervalo de confianza del 95 %**: los tres números de `time: [bajo estimación alto]`
- **Valores atípicos**: avisa de las muestras raras, que suelen venir de otros programas
- **Detección de regresión**: compara con la ejecución anterior

```toml
# Cargo.toml — agregar criterion como dev-dependency
[dev-dependencies]
criterion = { version = "0.8.1", features = ["html_reports"] }

[[bench]]
name    = "mi_bench"
harness = false   # Criterion trae su propio main

[lib]
bench = false     # si no, `cargo bench -- --opción` falla con "Unrecognized option"
```

---

## 3. Anatomía de un benchmark con Criterion

```rust,ignore
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_mi_funcion(c: &mut Criterion) {
    // c es el contexto de benchmarking — gestiona muestras y tiempo
    c.bench_function("nombre_descriptivo", |b| {
        // b.iter() ejecuta el closure miles de veces
        b.iter(|| {
            // black_box: el compilador no puede suponer que vale 100
            mi_funcion(black_box(100))
        })
    });
}

// Registrar el grupo de benchmarks
criterion_group!(benches, bench_mi_funcion);
// Generar el main del harness
criterion_main!(benches);
```

Estructura de archivos:

```text
mi-crate/
├── src/lib.rs          ← código a benchmarkear
└── benches/
    └── mi_bench.rs     ← benchmark (harness = false en Cargo.toml)
```

---

## 4. `black_box`: el escudo contra el compilador

Si la entrada es una constante, el compilador puede calcular el resultado al compilar, y mides una función
vacía:

```rust,ignore
use std::hint::black_box;

// ❌ Entrada constante: puede dar 0,2 ns, menos que un ciclo de CPU
b.iter(|| fib(90));

// ✅ El compilador no sabe qué valor llega
b.iter(|| fib(black_box(90)));

// ✅ Para una referencia, igual
b.iter(|| sumar(black_box(&datos)));
```

El valor que devuelve el closure ya lo protege `b.iter`: no hace falta envolverlo. Un resultado que no se
devuelve, sí.

`criterion::black_box` está obsoleta: usa la de `std::hint`.

---

## 5. `BenchmarkGroup` y `BenchmarkId`: comparar variantes

```rust,ignore
use criterion::{BenchmarkId, Criterion};
use std::hint::black_box;

fn bench_busqueda(c: &mut Criterion) {
    let mut group = c.benchmark_group("busqueda");

    for size in [10, 1_000, 100_000] {
        let datos: Vec<u32> = (0..size).collect();
        let ultimo = size - 1; // el peor caso para la lineal

        group.bench_with_input(BenchmarkId::new("lineal", size), &datos, |b, datos| {
            b.iter(|| datos.contains(black_box(&ultimo)))
        });
        group.bench_with_input(BenchmarkId::new("binaria", size), &datos, |b, datos| {
            b.iter(|| datos.binary_search(black_box(&ultimo)))
        });
    }

    group.finish();
}
```

### Funciones que modifican su entrada

Si la función cambia los datos, cada iteración necesita una copia nueva, y copiar no debe contar.
`iter_batched_ref` separa la preparación de la medida:

```rust,ignore
b.iter_batched_ref(
    || datos.clone(),             // no se mide
    |v| v.retain(|x| x % 2 == 0), // se mide
    BatchSize::SmallInput,
);
```

---

## 6. Reportes HTML y cómo interpretarlos

La terminal ya muestra lo importante:

```text
busqueda/binaria/1000   time:   [3.1021 ns 3.1377 ns 3.1808 ns]
                        change: [-12.4% -10.9% -9.3%] (p = 0.00 < 0.05)
                        Performance has improved.
```

El informe HTML añade la distribución de las muestras y la curva de tiempo según el tamaño. Se guarda en
`target/criterion/report/index.html`. En el contenedor, `target` es un volumen que no ves desde fuera; pide
otra carpeta:

```bash
CRITERION_HOME=/workspace/criterion cargo bench
# y abre criterion/report/index.html en el navegador
```

Una diferencia del 1 o 2 % suele ser ruido, aunque Criterion la marque. Cierra otros programas, enchufa el
portátil y repite antes de creerla.

```bash
# Guardar un baseline con nombre
cargo bench -- --save-baseline antes_optimizacion

# Comparar contra el baseline guardado
cargo bench -- --baseline antes_optimizacion
```

---

## 7. Flamegraph: instalación y generación

Un **flamegraph** es una dibujo de las pilas de llamadas. `perf` interrumpe el programa muchas veces por segundo y
anota en qué función está. El **ancho** de cada bloque es la fracción de muestras en que apareció; la altura, la
profundidad de llamadas. El orden de izquierda a derecha es alfabético: **no** es el paso del tiempo.

```bash
# La imagen del bootcamp trae perf y flamegraph. Entra con permiso para usarlos:
docker compose run --rm --cap-add PERFMON rust-dev

# release con símbolos: optimizado, pero con nombres de función
CARGO_PROFILE_RELEASE_DEBUG=true cargo flamegraph --bin mi-binario

# Salida: flamegraph.svg en el directorio actual
# Abrir en navegador — los frames son interactivos (click para zoom)
```

**Cómo leer el flamegraph:**
- Las funciones en la **base** son el punto de entrada (main)
- Las funciones en la **cima** son las que están "on CPU"
- Los rectángulos **más anchos** = más tiempo de CPU = hot path
- Buscar "mesetas" planas en la cima: candidatas a optimizar
- Si falta una función, el compilador la integró en quien la llama; `#[inline(never)]` la hace visible

La **ley de Amdahl** pone el límite: si una función ocupa el 10 %, aunque tarde cero el programa solo mejora un
10 %. Empieza por el bloque más ancho.

---

## 8. `perf` en Linux: eventos de CPU

```bash
# Estadísticas generales
perf stat ./target/release/mi-binario

# Eventos de caché
perf stat -e cache-misses,cache-references ./target/release/mi-binario

# Profiling por función
perf record -g ./target/release/mi-binario
perf report
```

Eventos clave a monitorear:

| Evento | Qué indica |
|--------|-----------|
| `cache-misses` | Accesos a RAM (lento) en lugar de caché |
| `branch-misses` | Predicciones de salto fallidas |
| `instructions` | Instrucciones ejecutadas total |
| `cycles` | Ciclos de CPU consumidos |

---

## 9. Patrones de optimización comunes en Rust

### Elegir bien el algoritmo

Es lo que más suele ganar. Un `contains` sobre un `Vec` dentro de un bucle es O(n²):

```rust
use std::collections::HashSet;

// ❌ Recorre permitidos entero por cada id
fn contar_v1(ids: &[u32], permitidos: &[u32]) -> usize {
    ids.iter().filter(|id| permitidos.contains(id)).count()
}

// ✅ Una consulta de coste constante por id
fn contar_v2(ids: &[u32], permitidos: &HashSet<u32>) -> usize {
    ids.iter().filter(|id| permitidos.contains(id)).count()
}
```

Con 5 o 10 elementos puede ganar el `Vec`: calcular un hash también cuesta. Mídelo con tus tamaños.

### Evitar reservas de memoria en el camino crítico

```rust
// ❌ Un String nuevo por línea, solo para comparar
fn errores_v1(log: &str) -> usize {
    log.lines().filter(|l| l.to_uppercase().starts_with("ERROR")).count()
}

// ✅ Compara sin reservar
fn errores_v2(log: &str) -> usize {
    log.lines()
        .filter(|l| l.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("error")))
        .count()
}
```

### Reservar una vez

```rust
let n = 1_000;

// Crece varias veces, y cada vez puede copiar lo que ya tenía
let mut a = Vec::new();
// ✅ Una sola reserva
let mut b = Vec::with_capacity(n);

for i in 0..n {
    a.push(i);
    b.push(i);
}
```

`collect()` ya reserva lo necesario cuando el iterador conoce su longitud.

### Cuidado con las falsas optimizaciones

| Creencia | Realidad |
|----------|----------|
| `s = s + "x"` copia todo cada vez | Reutiliza el mismo `String`, igual que `push_str`. Lo que copia es `format!("{s}x")` |
| Los iteradores son más lentos que un `for` | Generan el mismo código, a menudo con menos comprobaciones de límites |
| `#[inline]` acelera | El compilador ya decide bien casi siempre. Mide antes de ponerlo |

---

## 10. Introducción a SIMD y autovectorización

**SIMD** (Single Instruction Multiple Data) permite operar sobre múltiples datos en paralelo
con una sola instrucción de CPU:

```text
Escalar:  [a0] + [b0] = [c0]                      (1 operación)
SIMD x4:  [a0,a1,a2,a3] + [b0,b1,b2,b3] = [c0,c1,c2,c3]  (4 en paralelo)
```

En release, el compilador **autovectoriza** bucles simples si los datos están contiguos y ningún resultado depende
del anterior:

```rust
// ✅ Se vectoriza: cada elemento es independiente
fn escalar(valores: &mut [f32], factor: f32) {
    for v in valores {
        *v *= factor;
    }
}

// ❌ No se vectoriza: cada resultado depende del anterior
fn producto(valores: &[f32]) -> f32 {
    valores.iter().product()
}
```

El segundo caso sorprende. Con decimales, `(a * b) * c` y `a * (b * c)` pueden dar resultados distintos, y el
compilador no cambia el resultado de tu programa. Con enteros sí puede reordenar.

La solución es escribir tú el nuevo orden: varios **acumuladores** independientes, cada uno con su parte de los
datos, que se combinan al final. Es lo que harás en la práctica 04.

Por defecto se usan solo las instrucciones que tiene cualquier CPU x86-64 (SSE2). Para usar todas las de la tuya:

```bash
RUSTFLAGS="-C target-cpu=native" cargo bench
```

El binario puede no funcionar en una máquina más antigua.

Para comprobar si se vectorizó, mira el ensamblador. La letra importa: `mulps` (*packed*) opera sobre varios
valores; `mulss` (*scalar*), sobre uno.

```bash
cargo rustc --release --lib -- --emit asm
```

Para controlar SIMD a mano existe `std::simd`, solo en nightly, y los intrínsecos de `std::arch`, en stable.

---

## 11. Errores comunes en benchmarking

| Error | Problema | Solución |
|-------|---------|----------|
| Entrada constante sin `black_box` | El compilador calcula el resultado antes | `black_box` en la entrada |
| Medir la preparación | Infla los tiempos | Fuera de `b.iter()`, o `iter_batched_ref` |
| Una sola medida | No sabes cuánto es ruido | Criterion, y repetir |
| Release desactivado | Debug es 10-100x más lento | `cargo bench` usa release por defecto |
| Datos ya modificados | Desde la segunda iteración se mide otra cosa | `iter_batched_ref` con una copia |
| Datos poco realistas | Optimizas un caso que no ocurre | Tamaños y datos parecidos a los reales |
| Fiarse solo del microbenchmark | La función mejora y el programa no | Perfilar el programa entero |

---

## 12. Comparación de herramientas

| Herramienta | Qué mide | Nivel |
|-------------|---------|-------|
| `criterion` | Tiempo de funciones individuales | Microbenchmark |
| `flamegraph` | Distribución de tiempo entre funciones | Profiling |
| `perf stat` | Eventos de hardware (caché, ciclos) | Profiling bajo nivel |
| `heaptrack` | Allocaciones de heap | Memory profiling |
| `twiggy` | Tamaño de secciones en binarios | WASM / binario |
| `cargo-llvm-lines` | Líneas de LLVM IR generadas | Análisis de code bloat |

# Semana 15: Programación Asíncrona (Async/Await)

## 🎯 Objetivos de la Semana

Al finalizar esta semana, serás capaz de:

1. Entender el modelo de programación asíncrona en Rust
2. Usar `async`/`await` para escribir código no bloqueante
3. Trabajar con el runtime Tokio
4. Implementar operaciones I/O asíncronas
5. Manejar concurrencia con futures y tasks

## 📚 Contenido

### Teoría

| Archivo | Tema | Duración |
|---------|------|----------|
| [01-fundamentos.md](1-theory/01-fundamentos.md) | Fundamentos de Async | 45 min |
| [02-futures.md](1-theory/02-futures.md) | Futures y el trait Future | 40 min |
| [03-tokio.md](1-theory/03-tokio.md) | Runtime Tokio | 45 min |
| [04-io-async.md](1-theory/04-io-async.md) | I/O Asíncrono | 40 min |
| [05-patrones.md](1-theory/05-patrones.md) | Patrones Async | 35 min |

### Práctica

| Proyecto | Descripción | Dificultad |
|----------|-------------|------------|
| [practice-01-async-basic](2-practice/practice-01-async-basic/) | Funciones async y await | ⭐⭐ |
| [practice-02-tokio](2-practice/practice-02-tokio/) | Runtime y tasks | ⭐⭐⭐ |
| [practice-03-io-async](2-practice/practice-03-io-async/) | Archivos y red async | ⭐⭐⭐ |
| [practice-04-channels](2-practice/practice-04-channels/) | join!, select!, channels | ⭐⭐⭐ |
| [project-crawler](2-practice/project-crawler/) | **Web Crawler Async** | ⭐⭐⭐⭐ |

## 🔑 Conceptos Clave

### Async vs Sync

```rust,ignore
// Síncrono: bloquea el thread
fn fetch_sync(url: &str) -> String {
    // El thread espera aquí
    blocking_request(url)
}

// Asíncrono: no bloquea
async fn fetch_async(url: &str) -> String {
    // El thread puede hacer otras cosas mientras espera
    non_blocking_request(url).await
}
```

### El trait Future

```rust,ignore
pub trait Future {
    type Output;
    
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub enum Poll<T> {
    Ready(T),    // El valor está listo
    Pending,     // Aún no está listo
}
```

### Async/Await

```rust,ignore
async fn procesar_datos() -> Result<(), Error> {
    let datos = fetch_datos().await?;      // Espera sin bloquear
    let resultado = calcular(&datos).await?;
    guardar(resultado).await?;
    Ok(())
}
```

### Runtime Tokio

```rust,ignore
#[tokio::main]
async fn main() {
    // Spawn tasks concurrentes
    let t1 = tokio::spawn(async { tarea1().await });
    let t2 = tokio::spawn(async { tarea2().await });
    
    // Esperar ambas
    let (r1, r2) = tokio::join!(t1, t2);
}
```

## 📊 Comparativa: Threads vs Async

| Aspecto | Threads | Async |
|---------|---------|-------|
| **Overhead** | ~8KB stack por thread | ~pocos bytes por future |
| **Cambio contexto** | Costoso (kernel) | Barato (userspace) |
| **Escalabilidad** | Miles | Millones |
| **Uso** | CPU-bound | I/O-bound |
| **Complejidad** | Menor | Mayor |
| **Bloqueo** | Bloquea thread | No bloquea |

## 🏗️ Modelo Mental

```text
┌─────────────────────────────────────────────────────────┐
│                     RUNTIME (Tokio)                      │
│  ┌─────────────────────────────────────────────────────┐│
│  │                    EXECUTOR                          ││
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐   ││
│  │  │ Task 1  │ │ Task 2  │ │ Task 3  │ │ Task N  │   ││
│  │  │(Future) │ │(Future) │ │(Future) │ │(Future) │   ││
│  │  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘   ││
│  │       │           │           │           │         ││
│  │       └───────────┴─────┬─────┴───────────┘         ││
│  │                         │                            ││
│  │                    ┌────▼────┐                       ││
│  │                    │  POLL   │                       ││
│  │                    └────┬────┘                       ││
│  └─────────────────────────┼───────────────────────────┘│
│                            │                             │
│  ┌─────────────────────────▼───────────────────────────┐│
│  │                    REACTOR                           ││
│  │            (epoll/kqueue/IOCP)                       ││
│  │         Notifica cuando I/O está listo              ││
│  └─────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## 📦 Dependencias

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
futures = "0.3"
reqwest = { version = "0.12", features = ["json"] }
```

## ⚠️ Errores Comunes

### 1. Olvidar `.await`

```rust,ignore
// MAL: fetch_data() retorna un Future, no datos
let datos = fetch_data();  // datos es Future, no String

// BIEN
let datos = fetch_data().await;
```

### 2. Bloquear en contexto async

```rust
use std::time::Duration;

// MAL: std::thread::sleep bloquea el runtime
async fn malo() {
    std::thread::sleep(Duration::from_secs(1)); // ¡NO!
}

// BIEN: usar versión async
async fn bueno() {
    tokio::time::sleep(Duration::from_secs(1)).await;
}
```

### 3. No usar spawn para tareas independientes

```rust,ignore
// MAL: secuencial
let a = tarea_a().await;
let b = tarea_b().await;  // Espera a que termine a

// BIEN: paralelo con join!
let (a, b) = tokio::join!(tarea_a(), tarea_b());
```

## 📅 Distribución del Tiempo

| Actividad | Tiempo |
|-----------|--------|
| Teoría (5 temas) | 3.5 horas |
| Prácticas (4) | 2.5 horas |
| Proyecto Crawler | 2 horas |
| Ejercicios extra | 1 hora |
| **Total** | **9 horas** |

## 🔗 Recursos

- [Async Book](https://rust-lang.github.io/async-book/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Tokio Docs](https://docs.rs/tokio/)
- [futures crate](https://docs.rs/futures/)

## ✅ Checklist de Aprendizaje

- [ ] Entiendo la diferencia entre sync y async
- [ ] Puedo escribir funciones async con await
- [ ] Sé configurar y usar Tokio runtime
- [ ] Puedo hacer I/O de archivos asíncrono
- [ ] Puedo hacer requests HTTP async
- [ ] Sé usar join!, select!, spawn
- [ ] Puedo manejar errores en código async
- [ ] Completé el proyecto crawler

---

**Siguiente semana:** [Semana 16 - Testing y Documentación](../week-16-testing_y_documentacion/README.md)

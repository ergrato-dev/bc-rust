# Práctica 02: Tokio Runtime

## 🎯 Objetivo

Dominar el uso del runtime Tokio: spawn, join!, select!, y timers.

## 📋 Ejercicios

### Ejercicio 1: Timer Interval

Implementa un contador que imprima cada segundo:

```rust
/// Imprime un contador cada segundo durante `n` segundos.
async fn interval_counter(n: u32) {
    // Usar tokio::time::interval
    todo!()
}
```

### Ejercicio 2: Timeout Robusto

Implementa una función que ejecute una operación con timeout y reintentos:

```rust
/// Ejecuta `operation` con timeout. Si falla, reintenta hasta `max_attempts`.
async fn with_retries<T, F, Fut>(
    max_attempts: u32,
    timeout_ms: u64,
    operation: F,
) -> Option<T>
where
    F: Fn() -> Fut,
    Fut: Future<Output = T>,
{
    todo!()
}
```

### Ejercicio 3: Select con Múltiples Fuentes

Implementa un manejador que responda al primer evento:

```rust
enum Event {
    Timer,
    User(String),
    Shutdown,
}

/// Espera múltiples fuentes de eventos y retorna el primero.
async fn wait_for_event(
    rx_user: &mut mpsc::Receiver<String>,
    rx_shutdown: &mut oneshot::Receiver<()>,
    timeout_ms: u64,
) -> Event {
    todo!()
}
```

### Ejercicio 4: JoinSet

Usa JoinSet para ejecutar y recolectar tareas dinámicamente:

```rust
/// Ejecuta `urls` concurrentemente (simulado) y retorna los primeros `n` resultados.
async fn fetch_first(urls: Vec<String>, n: usize) -> Vec<String> {
    // Usar tokio::task::JoinSet
    todo!()
}
```

## 🧪 Tests

```bash
cargo test
```

## ✅ Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| interval_counter funciona correctamente | 25 |
| with_retries maneja timeouts y retries | 25 |
| wait_for_event responde al primer evento | 25 |
| fetch_first usa JoinSet correctamente | 25 |

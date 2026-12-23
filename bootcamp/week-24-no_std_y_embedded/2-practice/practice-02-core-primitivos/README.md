# Práctica 02 — Construir con `core`

## 🎯 Objetivo

Sustituir dos piezas de `std` con lo que ofrece `core`: compartir un dato con una interrupción y guardar una colección sin heap.

## 📋 Instrucciones

Abre `src/lib.rs`. Los constructores están resueltos.

1. **`TickCounter`**: `tick` suma 1; `take` devuelve la cuenta y la pone a 0. Si lees y pones a 0 en dos pasos, se pierden los ticks que lleguen entre ambos: el test `no_tick_is_lost` puede detectarlo.
2. **`FixedStack<T, N>`**: una pila sobre un array. Si no hay sitio, `push` devuelve el elemento a quien llama, que decide qué hacer con él.

Fíjate en que los métodos de `TickCounter` reciben `&self`: por eso puede ser un `static` que usan a la vez la interrupción y el bucle principal.

## 🛠️ Cómo probar

```bash
# Los tests se ejecutan en tu máquina
cargo test -p practice-02-core-primitivos

# Y la librería debe compilar para un microcontrolador, sin sistema operativo
cargo build -p practice-02-core-primitivos --target thumbv7em-none-eabihf
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan
- [ ] Compila para `thumbv7em-none-eabihf`
- [ ] `take` usa una sola operación atómica
- [ ] No hay `unsafe` ni `static mut`
- [ ] Explicas por qué `FixedStack` guarda `Option<T>` y no `T`

## 💡 Pistas

- `AtomicU32` tiene operaciones que leen y escriben de una vez: `fetch_add`, `swap`…
- `Ordering::Relaxed` basta: el contador no protege otros datos.
- `self.items.get_mut(self.len)` devuelve `None` justo cuando la pila está llena.
- `Option::take` saca el valor y deja `None` en su sitio.

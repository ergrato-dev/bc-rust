# Práctica 03 — Colecciones con `heapless`

## 🎯 Objetivo

Usar `heapless::Vec` y `heapless::String`, y tratar el caso «no cabe» como una situación normal.

## 📋 Instrucciones

Abre `src/lib.rs` y completa `TemperatureBuffer`.

1. **`add`**: guarda una lectura. Si el buffer está lleno, la devuelve en el error.
2. **`average`** y **`range`**: devuelven `None` si no hay lecturas. Una media de 0 °C sería un dato falso.
3. **`summary`**: texto para una pantalla de 20 caracteres, como `18.5C (17.0..20.0)`. Si no cabe, devuelve el error; no lo ignores.

## 🛠️ Cómo probar

```bash
# Los tests se ejecutan en tu máquina
cargo test -p practice-03-heapless

# Y la librería debe compilar para un microcontrolador, sin sistema operativo
cargo build -p practice-03-heapless --target thumbv7em-none-eabihf
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan
- [ ] Compila para `thumbv7em-none-eabihf`
- [ ] No hay `unwrap` fuera de los tests
- [ ] Explicas qué ocurriría con un `Vec` normal al llegar la lectura 17, y con la memoria agotada

## 💡 Pistas

- `heapless::Vec::push` ya devuelve `Result<(), T>`.
- `f32` no implementa `Ord`, por `NaN`: `iter().max()` no compila. Usa `reduce(f32::max)`.
- `write!` necesita `use core::fmt::Write;`. Con `{:.1}` escribe un decimal.
- `heapless::String` implementa `Write`, y `write!` devuelve error si el texto no cabe.

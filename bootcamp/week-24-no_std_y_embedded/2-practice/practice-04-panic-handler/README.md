# Práctica 04 — Errores y panic handler

## 🎯 Objetivo

Definir errores sin heap y guardar el mensaje de un `panic!` cuando no hay sistema operativo que lo muestre.

## 📋 Instrucciones

Abre `src/lib.rs`.

1. **`SensorError`**: implementa `Display` y `core::error::Error`. El trait `Error` está en `core` desde Rust 1.81.
2. **`CrashBuffer`**: implementa `write_str`. Lo que no cabe se descarta, sin partir un carácter por la mitad.
3. **`panic`**: escribe el `PanicInfo` en `CRASH`. Este código solo existe en el target ARM: compílalo con el segundo comando.

`CrashBuffer` nunca devuelve error, al contrario que `heapless::String`. Durante un `panic!` ya no hay quien lo trate, y el principio del mensaje suele bastar para encontrar el fallo.

## 🛠️ Cómo probar

```bash
# Los tests se ejecutan en tu máquina
cargo test -p practice-04-panic-handler

# Y la librería debe compilar para un microcontrolador, sin sistema operativo
cargo build -p practice-04-panic-handler --target thumbv7em-none-eabihf
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan
- [ ] Compila para `thumbv7em-none-eabihf`, con el mensaje guardado en `CRASH`
- [ ] `SensorError` implementa `core::error::Error`
- [ ] El bloque `unsafe` lleva un comentario `SAFETY` que lo justifica
- [ ] Explicas por qué `#[panic_handler]` lleva `#[cfg(target_os = "none")]`

## 💡 Pistas

- `s.floor_char_boundary(n)` da la mayor posición, hasta `n`, que no parte ningún carácter.
- `copy_from_slice` exige que ambos lados midan lo mismo.
- `PanicInfo` implementa `Display`: `write!(crash, "{info}")`.
- Una referencia directa a un `static mut` no compila en la edición 2024. Obtén un puntero con `&raw mut CRASH` y conviértelo en referencia dentro de `unsafe`.

# Práctica 01 — Librería `no_std`

## 🎯 Objetivo

Escribir funciones que no dependen de `std`: sin heap y sin posibilidad de `panic!`.

## 📋 Instrucciones

Abre `src/lib.rs`. `checksum` está resuelta como modelo.

1. **`min_max`**: devuelve el mínimo y el máximo en una sola pasada.
2. **`to_hex`**: escribe el número en el buffer que recibe. Es la forma habitual de devolver texto sin `String`: la memoria la pone quien llama.
3. **`parse_frame`**: comprueba una trama recibida por un cable y devuelve su contenido, que es una parte de la entrada.

| Byte | Contenido |
|------|-----------|
| 0 | `0x7E`, inicio de trama |
| 1 | Longitud `n` del contenido |
| 2 a `n + 1` | Contenido |
| `n + 2` | `checksum` del contenido |

Los datos llegan de fuera: pueden estar cortados o mentir sobre su longitud. En un microcontrolador, un `panic!` puede dejar el equipo parado, así que ninguna trama debe provocarlo.

## 🛠️ Cómo probar

```bash
# Los tests se ejecutan en tu máquina
cargo test -p practice-01-no-std-lib

# Y la librería debe compilar para un microcontrolador, sin sistema operativo
cargo build -p practice-01-no-std-lib --target thumbv7em-none-eabihf
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan
- [ ] Compila para `thumbv7em-none-eabihf`
- [ ] `parse_frame` no indexa con `[]` ni usa `unwrap`
- [ ] No aparece `std::` en el código

## 💡 Pistas

- `data.split_first()` separa el primer elemento y devuelve `None` si no hay.
- Cada cifra hexadecimal son 4 bits: `value >> 12 & 0xF` es la primera.
- Un patrón de slice comprueba y separa a la vez: `let [START, len, rest @ ..] = frame else { … }`.
- `split_at_checked` devuelve `None` en lugar de entrar en `panic!`.

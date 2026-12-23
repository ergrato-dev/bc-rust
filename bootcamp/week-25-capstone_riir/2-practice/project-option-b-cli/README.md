# Opción B — Programa de terminal: `rwc`

## 🎯 Objetivo

Reescribir `wc` en Rust: un programa que se combina con otros y trata bien los errores.

## 📋 Instrucciones

1. En `src/lib.rs`, completa **`count`** y la suma de `Counts`. No cargues la entrada entera en memoria ni supongas que es UTF-8.
2. En `src/main.rs`, añade las opciones `-w` y `-c` a **`Args`** y escribe **`main`**.

| Situación | Comportamiento |
|-----------|----------------|
| Sin opciones | Líneas, palabras y bytes |
| Con opciones | Solo lo pedido, siempre en ese orden |
| Sin archivos | Lee la entrada estándar y no muestra nombre |
| Varios archivos | Una fila por archivo y otra con `total` |
| Un archivo no se puede leer | Mensaje en `stderr`, sigue con los demás y termina con código 1 |

Cada número ocupa 8 columnas, alineado a la derecha, y el nombre va detrás de un espacio.

Cuando los tests pasen, **amplía el proyecto** con el dominio que te asigne el instructor. Por ejemplo: otra métrica, una salida en JSON o un filtro para los archivos de tu dominio.

## 🛠️ Cómo probar

```bash
cargo test -p project-option-b-cli

cargo run -p project-option-b-cli -- --help
cargo run -p project-option-b-cli -- -l README.md Cargo.toml
echo "hola mundo" | cargo run -p project-option-b-cli
```

Compara el resultado con el `wc` del sistema.

## ✅ Criterios de Aceptación

- [ ] Los tests pasan, también los de `tests/cli.rs`
- [ ] Cuenta un archivo binario sin fallar
- [ ] Los datos van a `stdout` y los errores a `stderr`
- [ ] `rwc archivos… | head -1` no termina en `panic!`
- [ ] `cargo clippy -p project-option-b-cli --all-targets -- -D warnings` y `cargo fmt --check` pasan limpios
- [ ] La ampliación tiene tests y está documentada en este README

## 💡 Pistas

- `read_until(b'\n', &mut buffer)` añade al buffer: vacíalo en cada vuelta. Devuelve 0 al terminar.
- `main` puede devolver `ExitCode`.
- `println!` entra en `panic!` si nadie lee la salida. `writeln!(io::stdout(), …)` devuelve el error, y puedes tratar `ErrorKind::BrokenPipe`.
- Separa la lógica en una función que reciba `&mut impl Write`: será más fácil de probar.

# Opción D — Hashes con API C

## 🎯 Objetivo

Escribir una librería de hashes en Rust que se pueda usar con seguridad desde C.

## 📋 Instrucciones

> ⚠️ FNV-1a y CRC-32 **no son criptográficos**: sirven para tablas hash y para detectar errores accidentales, nunca para contraseñas, firmas ni frente a un atacante. Para eso existen crates revisados, como `sha2`, `blake3` o `argon2`.

El código está separado en dos partes: `hash.rs` es Rust seguro y `lib.rs` traduce entre C y Rust.

1. En `src/hash.rs`, completa **`Fnv1a::update`** y **`crc32`**.
2. En `src/lib.rs`, completa las funciones **`hasher_*`**. `hash_crc32` está resuelta como modelo.
3. Escribe la sección **`# Safety`** de cada una. También la leerá quien programe en C: pasa al header.

CRC-32, byte a byte:

```text
crc = todos los bits a 1
por cada byte:
    crc = crc XOR byte
    8 veces:
        si el último bit de crc es 1:  crc = (crc >> 1) XOR polinomio
        si no:                         crc = crc >> 1
resultado = crc con todos los bits invertidos
```

`cargo build` ejecuta `build.rs`, que genera `capstone_d.h` con `cbindgen`. No lo edites a mano.

Cuando los tests pasen, **amplía el proyecto** con el dominio que te asigne el instructor. Por ejemplo: otro algoritmo no criptográfico o una función que calcule el hash de los registros de tu dominio.

## 🛠️ Cómo probar

```bash
cargo test -p project-option-d-ffi --lib            # algoritmos
cargo test -p project-option-d-ffi --test c_api     # API C
```

En el contenedor, desde esta carpeta, con el programa en C:

```bash
cargo build
gcc -Wall -Wextra examples/demo.c -I. -L/workspace/target/debug \
    -lproject_option_d_ffi -Wl,-rpath,/workspace/target/debug -o /tmp/demo
printf foobar | /tmp/demo   # 85944171f73967e8
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan y el programa en C muestra el resultado esperado
- [ ] Un puntero nulo devuelve `NullPointer`; nunca hay un `panic!`
- [ ] Cada función `unsafe` tiene `# Safety` y cada bloque, `// SAFETY:`
- [ ] `cargo +nightly miri test --test c_api` no encuentra errores ni fugas
- [ ] `cargo clippy -p project-option-d-ffi --all-targets -- -D warnings` y `cargo fmt --check` pasan limpios
- [ ] La ampliación tiene tests y está documentada en este README

## 💡 Pistas

- Un `panic!` en una función `extern "C"` aborta el proceso, y `todo!()` es un `panic!`. Mientras quede alguno, ejecuta los tests de uno en uno: `cargo test --test c_api crc32`.
- `Box::into_raw` entrega la propiedad a C; `Box::from_raw` la recupera.
- `puntero.as_mut()` devuelve `None` si es nulo.
- FNV-1a multiplica con desbordamiento a propósito: usa `wrapping_mul`.

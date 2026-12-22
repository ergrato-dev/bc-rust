# Recursos — Semana 20: FFI y Language Bindings

## 📖 Lectura Obligatoria

- [The Rustonomicon: FFI](https://doc.rust-lang.org/nomicon/ffi.html)
- [PyO3 User Guide](https://pyo3.rs/)
- [napi-rs Documentation](https://napi.rs/)
- [cbindgen: Generating C/C++ Headers](https://github.com/mozilla/cbindgen)

## 🛠️ Herramientas

```bash
# Generar bindings C desde código C existente
cargo install --locked bindgen-cli@0.73.1

# Generar headers C desde Rust
cargo install --locked cbindgen@0.29.3

# Compilar extensiones Python
uv tool install maturin==1.15.0

# Compilar addons Node.js
pnpm --package=@napi-rs/cli@3.11.1 dlx napi build --platform
```

## 📚 Artículos

- [Calling C from Rust](https://doc.rust-lang.org/std/ffi/index.html)
- [Rust FFI Guide](https://michael-f-bryan.github.io/rust-ffi-guide/)
- [PyO3: From Zero to Python Extension](https://pyo3.rs/v0.29.3/getting-started.html)

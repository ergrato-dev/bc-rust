# Proyecto — Macro Toolkit

## 🎯 Objetivo

Construir una librería utilitaria completa que combine las tres técnicas de macros vistas en la semana:
- **`#[derive(Describe)]`** — ya implementado como referencia
- **`#[log_call]`** — a implementar (version avanzada con prefijo `[TOOLKIT]`)
- **`#[builder]`** — a implementar (patrón Builder automático)
- **`map!` y `assert_matches!`** — macros declarativas de la práctica 01, ahora exportadas desde una librería

## 🗂️ Estructura del Proyecto

```
project-macro-toolkit-derive/    ← proc-macro crate (EDITAR)
├── Cargo.toml
└── src/lib.rs

project-macro-toolkit/           ← librería + demo + tests
├── Cargo.toml
├── src/
│   ├── lib.rs                   ← re-exporta todo
│   └── main.rs                  ← demo interactivo
└── tests/
    └── integration_test.rs      ← tests de integración
```

## 📋 Instrucciones

### Tarea 1 — `map!` y `assert_matches!`

En `project-macro-toolkit/src/lib.rs`. Parte de tu práctica 01, con dos diferencias:

- Se usan desde otros crates: escribe rutas absolutas, como `::std::collections::HashMap`
- La rama con guard no recibe mensaje: genera uno propio

### Tarea 2 — `#[log_call]` (versión Toolkit)

En `project-macro-toolkit-derive/src/lib.rs`, función `impl_log_call_toolkit`. Como en la práctica 04, pero:

- El prefijo es `[TOOLKIT]`
- El mensaje de salida se imprime también si la función termina con `return` o con `?`

### Tarea 3 — `#[builder]`

En el mismo archivo, función `impl_builder`. El docstring muestra qué debe generar. Para cada campo necesitas cuatro fragmentos:

1. El campo del builder, de tipo `Option<T>`
2. Su valor inicial en `new()`
3. El *setter*, que recibe y devuelve `self`
4. La asignación en `build()`, con error si falta

`#[getters]`, en la teoría, muestra cómo generar un fragmento por campo. Recuerda volver a emitir el struct original.

## Verificar

```bash
# Compilar
cargo build -p project-macro-toolkit

# Expandir macros
cargo expand -p project-macro-toolkit

# Ejecutar demo
cargo run -p project-macro-toolkit

# Tests de integración
cargo test -p project-macro-toolkit
```

## ✅ Criterios de Aceptación

- [ ] `cargo build -p project-macro-toolkit` sin errores ni warnings
- [ ] `cargo test -p project-macro-toolkit` — todos los tests pasan
- [ ] `#[log_call]` imprime prefijo `[TOOLKIT]`
- [ ] `#[builder]` genera `XxxBuilder` con setters fluent y `build() -> Result<Xxx, String>`
- [ ] `build()` retorna `Err` cuando falta un campo requerido
- [ ] `map!` y `assert_matches!` funcionan en los integration tests

## 💡 Consejos

- Estudia primero el `#[derive(Describe)]` ya implementado — sigue el mismo patrón
- Usa `cargo expand` para ver el código generado antes de testear
- Si hay errores de tipo en el builder, verifica que los tipos de los campos sean `Clone` o que los valores se muevan correctamente

## 🔗 Referencias

- [Teoría: 03-proc-macros-intro.md](../../1-theory/03-proc-macros-intro.md)
- [Teoría: 04-derive-macros.md](../../1-theory/04-derive-macros.md)
- [Teoría: 05-macros-avanzadas.md](../../1-theory/05-macros-avanzadas.md)
- [proc-macro workshop (David Tolnay)](https://github.com/dtolnay/proc-macro-workshop)

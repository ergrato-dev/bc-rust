# Proyecto — Una librería lista para `crates.io`

## 🎯 Objetivo
Dejar una librería pequeña implementada, documentada y lista para publicar, sin llegar a publicarla.

## 📋 Instrucciones

1. Implementa `slugify`, `truncate`, `count_words` y `title_case`
2. Escribe el mensaje de `TextError` y márcalo para poder añadir variantes sin romper a nadie
3. Activa `#![deny(missing_docs)]` y documenta lo que falte
4. Escribe un doctest por función y uno del crate
5. Completa `Cargo.toml`: `description`, `license`, `repository`, `keywords` y `categories`
6. Sustituye este `README.md` por el de tu crate: es lo que se vería en `crates.io`
7. Haz commit y simula la publicación

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (8 tests y al menos 5 doctests)
- [ ] `#![deny(missing_docs)]` activo
- [ ] `cargo publish --dry-run` termina sin errores ni avisos sobre metadatos
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `str::split` acepta un closure: `text.split(|c: char| ...)`
- Cortar un `&str` por bytes puede entrar en panic con `ñ`: `char_indices` da posiciones válidas
- Un doctest puede usar `?` si termina con la línea oculta `# Ok::<(), project_my_crate::TextError>(())`
- `cargo package --list` muestra qué archivos se publicarían
- `cargo publish --dry-run` se niega si hay cambios sin commit

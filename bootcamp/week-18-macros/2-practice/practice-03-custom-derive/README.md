# Práctica 03 — Custom Derive con `syn` + `quote`

## 🎯 Objetivo

Implementar el derive macro `#[derive(Describe)]` que genera automáticamente el método `fn describe(&self) -> String` para structs y enums, mostrando el nombre del tipo y sus campos con sus valores.

## 🗂️ Estructura del Ejercicio

Este ejercicio usa **dos crates** en el workspace:

| Crate | Ruta | Rol |
|-------|------|-----|
| `practice-03-custom-derive-macro` | `practice-03-custom-derive-macro/` | Proc-macro (editar aquí) |
| `practice-03-custom-derive` | `practice-03-custom-derive/` | Consumidor (tests aquí) |

## 📋 Instrucciones

Solo debes editar `practice-03-custom-derive-macro/src/lib.rs`, en la función `impl_describe`:

### Paso 1 — Structs

Completa las ramas `Fields::Named` y `Fields::Unnamed`. La teoría desarrolla este caso: cierra el archivo y escríbelo sin copiarlo.

### Paso 2 — Enums

La teoría no cubre este caso. Completa `describe_enum`, que genera un `match self` con una rama por variante:

| Variante | Resultado de `describe()` |
|----------|----------------------------|
| `Shape::Empty` | `Shape::Empty` |
| `Shape::Circle(2.0)` | `Shape::Circle { 0: 2.0 }` |
| `Shape::Rect { w: 1, h: 2 }` | `Shape::Rect { w: 1, h: 2 }` |

Antes de escribir el `quote!`, escribe a mano el `impl` que quieres generar para `Shape`.

### Paso 3 — Verificar

```bash
cargo expand -p practice-03-custom-derive
cargo test -p practice-03-custom-derive
```

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test -p practice-03-custom-derive` — todos los tests pasan
- [ ] `User { name: "Ana", age: 30, active: true }` para campos nombrados
- [ ] `Point { 0: 3.14, 1: 2.71 }` para campos posicionales
- [ ] `Marker` para struct unit (sin campos)
- [ ] Las tres formas de variante de un enum
- [ ] `derive(Describe)` no interfiere con otros derives (`Debug`, `Clone`)

## 💡 Pistas

<details>
<summary>Pista — Cómo acceder a un campo por índice en quote!</summary>

Para campos posicionales (`struct Point(f64, f64)`), acceder a `self.0` y `self.1` requiere un `syn::Index`, no un `usize` directo:

```rust
let idx = syn::Index::from(0usize);
quote! { self.#idx }  // genera self.0
```
</details>

<details>
<summary>Pista — Por qué #(#partes),*</summary>

La sintaxis `#(#partes),*` en `quote!` equivale al `$()*` de `macro_rules!`: itera el Vec de TokenStreams y los separa con `,`. El resultado se puede pasar a `vec![...]`.
</details>

<details>
<summary>Pista — Nombrar los campos de una variante posicional</summary>

En el patrón `Shape::Circle(x)` hace falta un nombre para cada campo. `format_ident!("f{}", i)` crea los identificadores `f0`, `f1`…
</details>

## 🔗 Referencias

- [syn::DeriveInput](https://docs.rs/syn/latest/syn/struct.DeriveInput.html)
- [quote! macro](https://docs.rs/quote/latest/quote/macro.quote.html)
- [Teoría: 04-derive-macros.md](../../1-theory/04-derive-macros.md)

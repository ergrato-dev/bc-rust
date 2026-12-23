# Práctica 04 — Attribute Macros: `#[log_call]` y `#[rename]`

## 🎯 Objetivo

Implementar dos attribute macros de proc-macro:
- `#[log_call]` — registra la entrada y salida de cualquier función
- `#[rename("nuevo")]` — cambia el identificador de una función en tiempo de compilación

## 🗂️ Estructura del Ejercicio

| Crate | Ruta | Rol |
|-------|------|-----|
| `practice-04-attribute-macro-impl` | `practice-04-attribute-macro-impl/` | Proc-macro (editar aquí) |
| `practice-04-attribute-macro` | `practice-04-attribute-macro/` | Consumidor (tests aquí) |

## 📋 Instrucciones

Edita **`practice-04-attribute-macro-impl/src/lib.rs`** e implementa las dos funciones:

### 1. `impl_log_call`

La función resultante debe:
1. Imprimir `[LOG] → nombre()`
2. Ejecutar el cuerpo original y guardar su resultado
3. Imprimir `[LOG] ← nombre() = resultado`, con `{:?}`
4. Devolver el resultado

`#[cronometrar]`, en la teoría, envuelve el cuerpo de una función de la misma manera.

> **Nota**: el tipo de retorno debe implementar `Debug` para usar `{:?}`. Las funciones de los tests lo hacen.

### 2. `impl_rename`

Cambia `func.sig.ident` por un identificador nuevo, que conserve el *span* del original, y vuelve a emitir la función.

## Verificar

```bash
cargo build  -p practice-04-attribute-macro
cargo test   -p practice-04-attribute-macro
cargo expand -p practice-04-attribute-macro
```

## ✅ Criterios de Aceptación

- [ ] `cargo test -p practice-04-attribute-macro` — todos los tests pasan
- [ ] `sum(3, 4)` retorna `7` (el valor no cambia)
- [ ] `#[log_call]` imprime `[LOG] → sum()` y `[LOG] ← sum() = 7`
- [ ] `#[rename("addition")]` permite llamar a la función como `addition()`
- [ ] La función original (`add`) ya no es accesible tras el rename
- [ ] No hay warnings de compilación

## 💡 Pistas

<details>
<summary>Pista — Firma de #[proc_macro_attribute]</summary>

Un attribute macro siempre recibe dos `TokenStream`:
- `attr` — los argumentos dentro de los paréntesis: `#[rename("nuevo")]` → `"nuevo"`
- `item` — el elemento sobre el que se aplica (la función completa)

```rust
#[proc_macro_attribute]
pub fn mi_macro(attr: TokenStream, item: TokenStream) -> TokenStream { ... }
```
</details>

<details>
<summary>Pista — Preservar atributos y visibilidad</summary>

`ItemFn` tiene los campos `attrs`, `vis` y `sig`. Si no los incluyes en el resultado, se pierden `pub`, `#[inline]`, etc. Modificar `func` y emitirla entera los conserva.
</details>

## 🔗 Referencias

- [syn::ItemFn](https://docs.rs/syn/latest/syn/struct.ItemFn.html)
- [Rust Reference — Attribute Macros](https://doc.rust-lang.org/reference/procedural-macros.html#attribute-macros)
- [Teoría: 05-macros-avanzadas.md](../../1-theory/05-macros-avanzadas.md)

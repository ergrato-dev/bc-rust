# 📖 Macros Avanzadas: Attribute y Function-like

## Attribute Macros

Las macros de atributo se aplican a cualquier item de Rust (funciones, structs, módulos, impls) y pueden **transformar completamente** el item al que se aplican.

```rust,ignore
// El item original...
#[cronometrar]
fn suma(a: i32, b: i32) -> i32 {
    a + b
}

// ...se transforma en algo como:
fn suma(a: i32, b: i32) -> i32 {
    let inicio = std::time::Instant::now();
    let resultado = { a + b };
    eprintln!("suma tardó {:?}", inicio.elapsed());
    resultado
}
```

---

## Firma de una Attribute Macro

```rust,ignore
// La firma tiene DOS TokenStreams de entrada:
// - attr: los argumentos del atributo #[mi_attr(ESTOS ARGUMENTOS)]
// - item: el código del item al que se aplica

#[proc_macro_attribute]
pub fn mi_attr(
    attr: proc_macro::TokenStream,   // argumentos del atributo
    item: proc_macro::TokenStream,   // el item transformado
) -> proc_macro::TokenStream {
    // retorna el item modificado (o completamente nuevo)
    todo!()
}
```

---

## Ejemplo: `#[cronometrar]`

```rust,ignore
// cronometrar-macro/src/lib.rs
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

#[proc_macro_attribute]
pub fn cronometrar(
    _attr: TokenStream,   // sin argumentos en esta versión
    item: TokenStream,
) -> TokenStream {
    let funcion = parse_macro_input!(item as ItemFn);
    impl_cronometrar(funcion).into()
}

fn impl_cronometrar(mut funcion: ItemFn) -> TokenStream2 {
    let nombre_str = funcion.sig.ident.to_string();

    // Extraer el cuerpo original de la función
    let cuerpo_original = &funcion.block;

    // Reemplazarlo por uno que lo envuelve; parse_quote! convierte tokens en AST
    funcion.block = syn::parse_quote! {
        {
            let __inicio = ::std::time::Instant::now();
            let __resultado = #cuerpo_original;
            eprintln!("{} tardó {:?}", #nombre_str, __inicio.elapsed());
            __resultado
        }
    };

    // Atributos, visibilidad y firma siguen intactos dentro de funcion
    quote! { #funcion }
}
```

> **Cuidado con `return` y `?`:** dentro de `cuerpo_original` salen de toda la función, así que el mensaje no se imprime. Para cubrir ese caso, el cuerpo se envuelve en un closure que se llama en el acto. Con funciones `async` hace falta además un bloque `async move`.

---

## Attribute Macro con Argumentos

```rust,ignore
// Uso: #[retry(times = 3, delay_ms = 100)]
#[proc_macro_attribute]
pub fn retry(attr: TokenStream, item: TokenStream) -> TokenStream {
    // Parsear los argumentos del atributo
    let args = parse_macro_input!(attr as RetryArgs);
    let funcion = parse_macro_input!(item as ItemFn);
    impl_retry(args, funcion).into()
}

// Definir la estructura de argumentos
struct RetryArgs {
    times: u32,
    delay_ms: u64,
}

// Implementar el parsing manual de argumentos
impl syn::parse::Parse for RetryArgs {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let mut times = 3u32;
        let mut delay_ms = 0u64;

        while !input.is_empty() {
            let clave: syn::Ident = input.parse()?;
            let _: syn::Token![=] = input.parse()?;

            match clave.to_string().as_str() {
                "times" => {
                    let lit: syn::LitInt = input.parse()?;
                    times = lit.base10_parse()?;
                }
                "delay_ms" => {
                    let lit: syn::LitInt = input.parse()?;
                    delay_ms = lit.base10_parse()?;
                }
                otro => {
                    return Err(syn::Error::new(
                        clave.span(),
                        format!("argumento desconocido: {}", otro),
                    ));
                }
            }

            // Consumir coma separadora si hay más argumentos
            if input.peek(syn::Token![,]) {
                let _: syn::Token![,] = input.parse()?;
            }
        }

        Ok(RetryArgs { times, delay_ms })
    }
}
```

---

## Diagrama Visual

![Macros Avanzadas](../0-assets/05-macros-avanzadas.svg)

---

## Function-like Proc-Macros

Se invocan con la sintaxis de llamada a macro `nombre!(...)` pero procesan tokens arbitrarios (pueden no ser código Rust válido):

```rust,ignore
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    // input puede ser: SELECT * FROM users WHERE id = ?
    // que no es código Rust válido pero la macro lo interpreta
    let tokens: Vec<_> = input.into_iter().collect();
    // ... procesar tokens y generar código Rust
    todo!()
}
```

```rust,ignore
// Uso en el crate consumidor
let query = sql!(SELECT nombre, edad FROM usuarios WHERE activo = true);
// La macro puede generar código de validación en compilación
// y retornar un objeto Query tipado
```

---

## Attribute Macro en Structs

```rust,ignore
// getters-macro/src/lib.rs — genera un método de lectura por campo
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_attribute]
pub fn getters(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    impl_getters(&input).into()
}

fn impl_getters(ast: &DeriveInput) -> TokenStream2 {
    let nombre = &ast.ident;

    let campos = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => return error(ast, "getters solo soporta campos con nombre"),
        },
        _ => return error(ast, "getters solo soporta structs"),
    };

    // Un fragmento de código por cada campo
    let metodos = campos.iter().map(|f| {
        let campo = &f.ident;
        let tipo = &f.ty;
        quote! {
            pub fn #campo(&self) -> &#tipo {
                &self.#campo
            }
        }
    });

    quote! {
        // Una attribute macro reemplaza el item: hay que volver a emitirlo
        #ast

        impl #nombre {
            #(#metodos)*
        }
    }
}

/// Un error de compilación que señala el struct, en lugar de un panic
fn error(ast: &DeriveInput, mensaje: &str) -> TokenStream2 {
    syn::Error::new_spanned(&ast.ident, mensaje).to_compile_error()
}
```

---

## `format_ident!` — Crear Identificadores

```rust
use quote::format_ident;

let nombre = format_ident!("Usuario");  // en una macro sería &ast.ident

let getter = format_ident!("get_{}", nombre);  // "get_Usuario"
let builder = format_ident!("{}Builder", nombre);  // "UsuarioBuilder"
let test_fn = format_ident!("test_{}", nombre.to_string().to_lowercase());
```

---

## Comparación: Tres tipos de Proc-Macros

| Característica | Custom Derive | Attribute | Function-like |
|----------------|---------------|-----------|---------------|
| Firma `attr` arg | ❌ No | ✅ Sí | ❌ No |
| Firma `item` arg | ✅ Sí | ✅ Sí | ❌ No |
| Firma `input` arg | ❌ No | ❌ No | ✅ Sí |
| Aplica a | Structs/Enums | Cualquier item | Cualquier tokens |
| Puede reemplazar item | ❌ Solo añade | ✅ Sí | N/A |
| Decorador `#[proc_macro_*]` | `_derive` | `_attribute` | `_` |

---

## Errores y Spans

```rust,ignore
use proc_macro2::Span;
use syn::Error;

// Error genérico (apunta al inicio del archivo)
return Error::new(Span::call_site(), "mensaje de error").to_compile_error().into();

// Error con span específico (apunta al token problemático)
return Error::new_spanned(&campo.ident, "este campo no es válido").to_compile_error().into();

// Múltiples errores acumulados (mejor UX)
let mut errores = Vec::new();
// ... recopilar errores ...
if !errores.is_empty() {
    let combined = errores.into_iter()
        .reduce(|mut a, b| { a.combine(b); a })
        .unwrap();
    return combined.to_compile_error().into();
}
```

---

## Buenas Prácticas

```rust,ignore
// ✅ Separar la lógica de la firma pública (para tests)
#[proc_macro_attribute]
pub fn mi_attr(attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(item as ItemFn);
    impl_mi_attr(attr.into(), parsed)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

fn impl_mi_attr(
    attr: TokenStream2,
    item: ItemFn,
) -> Result<TokenStream2, syn::Error> {
    // lógica testeable aquí
    todo!()
}
```

---

## Resumen

Las macros de atributo reciben dos `TokenStream`: los argumentos del atributo y el item transformado. Las function-like proc-macros procesan tokens arbitrarios. Ambas pueden transformar completamente el código de entrada. Las buenas prácticas incluyen separar la lógica en funciones testeables con `proc_macro2` y emitir errores con spans precisos.

---

## Próximo Nivel

Con estas bases estás listo para explorar:
- [darling](https://docs.rs/darling) — parsing ergonómico de atributos
- [trybuild](https://docs.rs/trybuild) — testing de errores de compilación

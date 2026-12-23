// practice-03-custom-derive-macro/src/lib.rs
//
// Implementa el derive macro `Describe` que genera automáticamente:
//
//   impl Describe for MiStruct {
//       fn describe(&self) -> String {
//           "MiStruct { campo1: <valor>, campo2: <valor> }".to_string()
//       }
//   }
//
// Para structs con campos nombrados, posicionales y unit, y para enums.
// Completa los todo!(). La función pública ya está dada.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, Data, DataEnum, DeriveInput, Fields, Ident};

/// Punto de entrada del custom derive `#[derive(Describe)]`.
///
/// No modificar esta función — delega a `impl_describe`.
#[proc_macro_derive(Describe)]
pub fn describe_derive(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    impl_describe(&ast).into()
}

/// Genera la implementación de `Describe` para el tipo recibido.
///
/// # Pasos a implementar:
///
/// 1. `Fields::Named`: una expresión `format!("campo: {:?}", ...)` por campo.
/// 2. `Fields::Unnamed`: igual, con el índice (0, 1, ...) como nombre.
/// 3. Enums: `describe_enum`.
fn impl_describe(ast: &DeriveInput) -> TokenStream2 {
    let name = &ast.ident;

    let fields_expr: TokenStream2 = match &ast.data {
        Data::Struct(data_struct) => match &data_struct.fields {
            Fields::Named(fields) => {
                // TODO: genera una expresión que una las partes con ", "
                let _ = fields;
                todo!("implementar Fields::Named")
            }

            Fields::Unnamed(fields) => {
                // TODO: self.0 necesita un syn::Index, no un usize
                let _ = fields;
                todo!("implementar Fields::Unnamed")
            }

            Fields::Unit => {
                // Struct sin campos: solo retornar el nombre del tipo
                quote! { String::new() }
            }
        },

        Data::Enum(data_enum) => return describe_enum(name, data_enum),

        Data::Union(_) => {
            return syn::Error::new_spanned(
                name,
                "#[derive(Describe)] no admite unions",
            )
            .to_compile_error();
        }
    };

    let name_str = name.to_string();

    // Sin campos se muestra solo el nombre
    quote! {
        impl Describe for #name {
            fn describe(&self) -> String {
                let fields = #fields_expr;
                if fields.is_empty() {
                    #name_str.to_string()
                } else {
                    format!("{} {{ {} }}", #name_str, fields)
                }
            }
        }
    }
}

/// Genera la implementación de `Describe` para un enum: un `match self`
/// con una rama por variante.
fn describe_enum(name: &Ident, data: &DataEnum) -> TokenStream2 {
    // TODO: recorre data.variants; cada variante tiene ident y fields
    let _ = (name, data);
    todo!("implementar enums")
}

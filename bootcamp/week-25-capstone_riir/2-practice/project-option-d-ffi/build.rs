//! Genera `capstone_d.h` a partir de las funciones `extern "C"`.

fn main() {
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=cbindgen.toml");

    // Si src/ tiene un error de sintaxis, es mejor que lo explique el compilador
    match cbindgen::generate(env!("CARGO_MANIFEST_DIR")) {
        Ok(bindings) => {
            bindings.write_to_file("capstone_d.h");
        }
        Err(error) => println!("cargo::warning=no se generó capstone_d.h: {error}"),
    }
}

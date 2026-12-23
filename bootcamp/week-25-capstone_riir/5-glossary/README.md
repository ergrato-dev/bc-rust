# Glosario — Semana 25: Capstone RIIR

| Término | Definición |
|---------|-----------|
| **RIIR** | "Rewrite It In Rust" — costumbre de reescribir en Rust herramientas que ya existen |
| **Capstone** | Proyecto final que reúne lo aprendido en el bootcamp |
| **Núcleo** | Parte del proyecto en Rust puro, que no sabe quién la usa |
| **Frontera** | Parte que traduce tipos y errores entre el núcleo y otro lenguaje |
| **maturin** | Compila y empaqueta módulos de Python escritos en Rust |
| **Módulo de extensión** | Módulo de Python compilado: un archivo `.so` o `.pyd` |
| **Wheel** | Paquete de Python ya compilado, con extensión `.whl` |
| **clap** | Crate para leer los argumentos de un programa de terminal |
| **Código de salida** | Número que devuelve un programa al terminar. 0 significa que todo fue bien |
| **cbindgen** | Genera el header de C a partir de las funciones `extern "C"` |
| **Gramática** | Reglas que describen qué textos son válidos en un lenguaje |
| **Descenso recursivo** | Forma de analizar un texto con una función por cada regla de la gramática |
| **FNV-1a** | Hash no criptográfico, muy sencillo: XOR y multiplicación por cada byte |
| **CRC-32** | Suma de comprobación de ZIP y PNG. Detecta errores accidentales, no ataques |
| **Correlación de Pearson** | Medida, de -1 a 1, de cuánto se parecen dos series a una relación lineal |
| **`#![deny(missing_docs)]`** | Convierte en error un elemento público sin documentar |
| **Yank** | Retirar una versión de crates.io para proyectos nuevos, sin borrarla |

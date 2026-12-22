# Práctica 04: Conversión de Errores

## 🎯 Objetivo

Dominar técnicas de conversión entre tipos de error y agregar contexto.

## 📋 Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: map_err

Convierte errores a mensajes descriptivos:

```rust
fn parse_port(s: &str) -> Result<u16, String>
```

### Ejercicio 2: Box<dyn Error>

Maneja errores heterogéneos:

```rust
fn read_and_parse(path: &str) -> Result<i32, Box<dyn Error>>
```

### Ejercicio 3: Agregar Contexto

Envuelve errores con información adicional:

```rust
fn read_with_context(path: &str) -> Result<i32, ErrorWithContext>
```

### Ejercicio 4: Múltiples Operaciones

Procesa varios archivos con manejo de errores:

```rust
fn sum_files(paths: &[&str]) -> Result<i64, String>
```

### Bonus: Collect Results

```rust
fn parse_all(strings: &[&str]) -> Result<Vec<i32>, String>
```

## ▶️ Ejecución

```bash
cargo run
cargo test
```

## 💡 Pistas

```rust
// map_err convierte el tipo de error
.map_err(|e| format!("Error: {}", e))

// Box<dyn Error> acepta cualquier error
fn foo() -> Result<T, Box<dyn Error>> {
    let x = operacion_io()?;      // io::Error → Box<dyn Error>
    let y = operacion_parse()?;   // ParseError → Box<dyn Error>
    Ok(...)
}

// collect() puede recolectar Results
let nums: Result<Vec<i32>, _> = strings.iter()
    .map(|s| s.parse())
    .collect();
```

## ✅ Criterios de Éxito

- [ ] Conversiones de error correctas
- [ ] Mensajes con contexto útil
- [ ] Tests pasan

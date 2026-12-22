# Práctica 03: Errores Personalizados

## 🎯 Objetivo

Crear tipos de error expresivos que proporcionen contexto útil para debugging.

## 📋 Ejercicios

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Conocer el Enum

Revisa el enum `ConfigError`, ya definido, con variantes para diferentes tipos de errores:

```rust
enum ConfigError {
    FileNotFound(String),
    ReadError(io::Error),
    MissingField(String),
    InvalidValue { field, value, message },
}
```

### Ejercicio 2: Implementar Display

Mensajes legibles para cada variante:

```rust
impl fmt::Display for ConfigError { ... }
```

### Ejercicio 3: Implementar Error

Con `source()` para encadenar errores:

```rust
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> { ... }
}
```

### Ejercicio 4: Implementar From

Para conversión automática con `?`:

```rust
impl From<io::Error> for ConfigError { ... }
```

### Ejercicio 5: Usar el Tipo

Función que usa el tipo de error:

```rust
fn load_config(path: &str) -> Result<Config, ConfigError>
```

## ▶️ Ejecución

```bash
cargo run
cargo test
```

## 💡 Pistas

- `#[derive(Debug)]` para Debug automático
- `write!(f, "mensaje")` para Display
- `Some(err)` para source()

## ✅ Criterios de Éxito

- [ ] Todas las variantes se usan en `load_config`
- [ ] Display muestra mensajes útiles
- [ ] source() retorna la causa cuando aplica
- [ ] From permite usar ? con io::Error

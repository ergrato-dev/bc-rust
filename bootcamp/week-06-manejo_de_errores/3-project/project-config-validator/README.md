# 🔧 Proyecto: Validador de Configuración

## 📋 Descripción

Sistema robusto para cargar, validar y procesar archivos de configuración con manejo completo de errores. El sistema reporta **todos** los errores encontrados, no solo el primero.

## 🎯 Objetivos de Aprendizaje

- Crear tipos de error expresivos con contexto
- Acumular múltiples errores en lugar de fallar en el primero
- Proporcionar valores por defecto cuando sea apropiado
- Validar tipos y rangos de valores
- Implementar Display para errores legibles

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
`Config::load` ya está resuelto: muestra cómo se acumulan los errores. Implementa en orden
`parse_content`, `validate_required`, los `extract_*` y `Display` de `ConfigError`.

## 📁 Formato del Archivo

```ini
# Comentario
name = MyApp
version = 1.0.0
port = 8080
host = localhost
max_connections = 100
timeout_ms = 5000
debug = true
```

## 🏗️ Estructura

```
Config
├── name: String (requerido)
├── version: String (default: "0.0.0")
├── port: u16 (requerido)
├── host: String (default: "localhost")
├── max_connections: u32 (default: 100, rango: 1-10000)
├── timeout_ms: u64 (default: 3000)
└── debug: bool (default: false)
```

## 🔴 Tipos de Error

| Error | Descripción |
|-------|-------------|
| `IoError` | Error al leer el archivo |
| `InvalidFormat` | Línea sin formato `clave=valor` |
| `MissingField` | Campo requerido no presente |
| `EmptyValue` | Campo presente pero sin valor |
| `WrongType` | Valor no es del tipo esperado |
| `OutOfRange` | Valor fuera del rango permitido |

## ▶️ Ejecución

```bash
# Ejecutar demo
cargo run

# Ejecutar tests
cargo test

# Ver output detallado
cargo test -- --nocapture
```

## 📊 Ejemplo de Salida

### Configuración válida:
```
✓ Configuration loaded successfully:

  Name:            MyApp
  Version:         1.0.0
  Host:            localhost
  Port:            8080
  Max connections: 100
  Timeout:         5000ms
  Debug:           true
```

### Configuración con errores:
```
✗ Found 3 errors:
  • Empty value for field 'name'
  • Field 'port': expected integer 0-65535, found 'abc'
  • Field 'max_connections': value -50 out of range (1-10000)
```

## ✅ Criterios de Evaluación

| Criterio | Peso | Descripción |
|----------|------|-------------|
| Tipos de error | 25% | Enum con variantes apropiadas |
| Display | 20% | Mensajes claros y útiles |
| Validación | 25% | Campos requeridos, tipos, rangos |
| Acumulación | 15% | Reporta todos los errores |
| Tests | 15% | Cobertura de casos edge |

## 💡 Extensiones Opcionales

1. **Soporte para includes**: `include = other.config`
2. **Variables de entorno**: `port = ${PORT:8080}`
3. **Secciones**: `[database]`, `[server]`
4. **Serialización**: Guardar config modificada

## 📚 Conceptos Aplicados

- `enum` con datos asociados
- `impl Display` y `impl Error`
- `HashMap` para almacenamiento
- Pattern matching exhaustivo
- Validación de datos

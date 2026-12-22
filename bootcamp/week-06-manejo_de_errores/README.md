# 🚨 Semana 06: Manejo de Errores

## 📋 Información General

| Campo | Detalle |
|-------|---------|
| **Tema** | Manejo de Errores en Rust |
| **Duración** | 4 horas |
| **Nivel** | Intermedio |
| **Prerequisitos** | Semana 05 (Enums, Option, Result) |

## 🎯 Objetivos de Aprendizaje

Al finalizar esta semana, serás capaz de:

1. ✅ Diferenciar entre errores recuperables e irrecuperables
2. ✅ Usar `Result<T, E>` para manejo robusto de errores
3. ✅ Propagar errores con el operador `?`
4. ✅ Crear tipos de error personalizados
5. ✅ Implementar el trait `Error`
6. ✅ Usar `panic!` apropiadamente
7. ✅ Aplicar patrones de manejo de errores idiomáticos

## 📚 Contenido

### Teoría

| # | Tema | Archivo | Tiempo |
|---|------|---------|--------|
| 1 | Errores Recuperables vs Irrecuperables | [01-tipos-de-errores.md](1-theory/01-tipos-de-errores.md) | 30 min |
| 2 | Result en Profundidad | [02-result-profundidad.md](1-theory/02-result-profundidad.md) | 35 min |
| 3 | Propagación con ? | [03-propagacion-errores.md](1-theory/03-propagacion-errores.md) | 30 min |
| 4 | Errores Personalizados | [04-errores-personalizados.md](1-theory/04-errores-personalizados.md) | 35 min |
| 5 | Patrones y Buenas Prácticas | [05-patrones-practicas.md](1-theory/05-patrones-practicas.md) | 30 min |

### Prácticas

| # | Práctica | Descripción | Tiempo |
|---|----------|-------------|--------|
| 1 | [Result Básico](2-practice/practice-01-basic-result/) | Funciones que retornan Result | 30 min |
| 2 | [Propagación](2-practice/practice-02-propagation/) | Uso del operador ? | 30 min |
| 3 | [Errores Custom](2-practice/practice-03-custom-errors/) | Crear tipos de error | 35 min |
| 4 | [Conversión](2-practice/practice-04-conversion/) | From, Into para errores | 30 min |

### Proyecto Semanal

| Proyecto | Descripción | Tiempo |
|----------|-------------|--------|
| [Validador de Configuración](3-project/project-config-validator/) | Sistema que parsea y valida archivos de configuración | 60 min |

## 📊 Distribución del Tiempo

```text
Total: 4 horas (240 minutos)

Teoría:          160 min (67%)
├── Lectura:      80 min
└── Ejemplos:     80 min

Práctica:        125 min (52%)
├── Ejercicios:   65 min
└── Proyecto:     60 min
```

## 🔑 Conceptos Clave

```rust,ignore
// Errores recuperables
fn leer_archivo(ruta: &str) -> Result<String, io::Error> {
    std::fs::read_to_string(ruta)
}

// Propagación con ?
fn procesar() -> Result<(), Error> {
    let contenido = leer_archivo("config.txt")?;
    let config = parsear(&contenido)?;
    validar(&config)?;
    Ok(())
}

// Error personalizado
#[derive(Debug)]
enum MiError {
    Io(io::Error),
    Parse(String),
    Validacion { campo: String, mensaje: String },
}
```

## 📦 Recursos

- [E-books gratuitos](4-resources/ebook-free/)
- [Videografía](4-resources/videografia/)
- [Webgrafía](4-resources/webgrafia/)

## 📖 Glosario

Ver [Glosario de la Semana](5-glossary/glosario.md)

## ✅ Criterios de Evaluación

Ver [Rúbrica de Evaluación](RUBRICA_EVALUACION.md)

---

## 🧭 Navegación

| ← Anterior | Inicio | Siguiente → |
|------------|--------|-------------|
| [Semana 05: Enums](../week-05-enums_y_pattern_matching/) | [Bootcamp](../../README.md) | [Semana 07: Módulos](../week-07-modulos_y_crates/) |

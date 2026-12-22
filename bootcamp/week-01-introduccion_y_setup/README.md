# 🦀 Semana 01: Introducción a Rust y Setup del Entorno

![Bootcamp Rust](../../assets/bootcamp-header.svg)

## 📋 Información General

| Aspecto | Detalle |
|---------|---------|
| **Duración** | 4 horas |
| **Nivel** | 🟢 Básico |
| **Prerrequisitos** | Conocimientos básicos de programación |
| **Tema** | Introducción a Rust, instalación y primer programa |

---

## 🎯 Objetivos de Aprendizaje

Al finalizar esta semana, el estudiante será capaz de:

1. **Comprender** qué es Rust y por qué es relevante en el desarrollo moderno
2. **Configurar** un entorno de desarrollo funcional con Docker
3. **Utilizar** Cargo para crear y gestionar proyectos
4. **Escribir** y ejecutar un programa básico en Rust
5. **Identificar** la estructura de un proyecto Rust

---

## 📚 Contenido

### 1️⃣ Teoría (1.5 horas)

| Archivo | Tema | Duración |
|---------|------|----------|
| [01-que-es-rust.md](1-theory/01-que-es-rust.md) | ¿Qué es Rust? Historia y filosofía | 25 min |
| [02-porque-rust.md](1-theory/02-porque-rust.md) | ¿Por qué aprender Rust? | 20 min |
| [03-setup-entorno.md](1-theory/03-setup-entorno.md) | Configuración del entorno con Docker | 25 min |
| [04-cargo-basics.md](1-theory/04-cargo-basics.md) | Introducción a Cargo | 20 min |

### 2️⃣ Práctica (2 horas)

| Ejercicio | Descripción | Dificultad |
|-----------|-------------|------------|
| [practice-01](2-practice/practice-01-setup-docker/) | Setup del entorno Docker | ⭐ |
| [practice-02](2-practice/practice-02-cargo-basics/) | Proyecto con Cargo | ⭐ |
| [practice-03](2-practice/practice-03-custom-hello/) | Hello personalizado con `println!` | ⭐ |
| [practice-04](2-practice/practice-04-exploration/) | Explorar errores del compilador | ⭐⭐ |
| [exercise-01](2-practice/exercise-01-hello-world/) | Hello, World! | ⭐ |

### 3️⃣ Proyecto Semanal (30 min)

| Proyecto | Descripción |
|----------|-------------|
| [Tarjeta de Presentación](3-project/) | CLI que muestra información personal formateada |

---

## 🗓️ Cronograma de la Sesión

| Tiempo | Actividad | Tipo |
|--------|-----------|------|
| 0:00 - 0:30 | Introducción a Rust y su ecosistema | 📖 Teoría |
| 0:30 - 0:50 | ¿Por qué Rust? Casos de uso | 📖 Teoría |
| 0:50 - 1:00 | **Descanso** | ☕ |
| 1:00 - 1:30 | Setup del entorno con Docker | 💻 Demo |
| 1:30 - 2:00 | Cargo: crear y ejecutar proyectos | 💻 Demo |
| 2:00 - 2:15 | **Descanso** | ☕ |
| 2:15 - 3:00 | Prácticas 1 a 4 | 🛠️ Práctica |
| 3:00 - 3:45 | Proyecto: Tarjeta de Presentación | 🎯 Proyecto |
| 3:45 - 4:00 | Revisión y cierre | 📝 Evaluación |

---

## 📊 Evaluación

Ver [rúbrica de evaluación](RUBRICA_EVALUACION.md) para criterios detallados.

| Tipo | Peso | Descripción |
|------|------|-------------|
| **Conocimiento** | 30% | Cuestionario teórico |
| **Desempeño** | 40% | Ejercicios completados |
| **Producto** | 30% | Proyecto semanal funcional |

---

## 🔗 Recursos

- [Glosario de la semana](5-glossary/README.md)
- [Referencias y enlaces](4-resources/README.md)

---

## 🔑 Conceptos Clave

```text
┌─────────────────────────────────────────────────────────────┐
│  CONCEPTOS SEMANA 01                                        │
├─────────────────────────────────────────────────────────────┤
│  • Rust          - Lenguaje de sistemas seguro y rápido     │
│  • Cargo         - Gestor de paquetes y build system        │
│  • Crate         - Unidad de compilación (librería/binario) │
│  • rustc         - Compilador de Rust                       │
│  • Cargo.toml    - Archivo de configuración del proyecto    │
│  • src/main.rs   - Punto de entrada del programa            │
│  • fn main()     - Función principal                        │
│  • println!      - Macro para imprimir en consola           │
└─────────────────────────────────────────────────────────────┘
```

---

## ➡️ Siguiente Semana

**[Semana 02: Variables, Tipos y Mutabilidad](../week-02-variables_y_tipos_de_datos/)** - Exploraremos el sistema de tipos de Rust y el concepto de mutabilidad.

---

**Última actualización**: Diciembre 2026  
**Bootcamp**: Rust Zero to Hero - Semana 01/25

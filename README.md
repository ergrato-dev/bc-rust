# 🦀 Bootcamp Rust: Zero to Hero

![Bootcamp Rust Header](assets/bootcamp-header.svg)

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

> 🎓 Bootcamp intensivo de **25 semanas (100 horas de clase)** para dominar Rust desde cero hasta el nivel de **Rust Library/Systems Author**.  
> 🐳 Entorno containerizado con Docker para desarrollo consistente.

<p align="center">
  <a href="README.en.md">
    <img src="https://img.shields.io/badge/🇺🇸_English_Version-Click_Here-blue?style=for-the-badge" alt="English Version">
  </a>
</p>

---

## 📋 Descripción

Este bootcamp está diseñado para llevar a los estudiantes desde los fundamentos de Rust hasta poder **diseñar y publicar librerías de producción** con bindings para Python, Node.js, C y WebAssembly. Utilizamos Docker para garantizar un entorno de desarrollo idéntico para todos los participantes.

### ¿Por qué Rust?

- 🚀 **Rendimiento** - Velocidad comparable a C/C++
- 🔒 **Seguridad** - Prevención de errores de memoria en tiempo de compilación
- 🧵 **Concurrencia** - Fearless concurrency sin data races
- 🛠️ **Herramientas** - Cargo, rustfmt, clippy, excelente documentación
- 💼 **Demanda** - Lenguaje más admirado (72 %) en la [encuesta de Stack Overflow de 2025](https://survey.stackoverflow.co/2025/technology/)

---

<!-- uso-ia:inicio -->
## 🤖 Uso de IA e integridad académica

> [!IMPORTANT]
> **Puedes usar IA, pero es obligatorio declararla y citarla.** Toda entrega incluye un archivo
> `USO-IA.md`, también si no usaste IA. Sin esa declaración, la entrega no se evalúa. Ocultar el uso de
> IA se trata como plagio.

- 📜 [Política de uso de IA](docs/uso-de-ia.md): qué se declara, cómo se cita y cómo afecta la evaluación.
- 📝 [Plantilla `USO-IA.md`](docs/plantillas/USO-IA.md): cópiala en cada entrega.

Este material se elaboró con asistencia de IA generativa. El historial de commits registra la participación de Claude (Anthropic). El autor del bootcamp responde por su contenido.
<!-- uso-ia:fin -->

---

## 🗓️ Estructura del Bootcamp

Cada semana tiene **4 horas de clase**. El trabajo autónomo es aparte y orientativo.

| Ruta | Semanas | Horas de clase | Trabajo autónomo |
| --- | --- | --- | --- |
| **Base** | 1-17 | 68 h | unas 4 h por semana |
| **Especialización** | 18-25 | 32 h | unas 8 h por semana |

### Ruta base (semanas 1-17)

De cero a una API REST con PostgreSQL. Se puede cursar sola.

| Semana | Tema | Nivel | Estado |
| --- | --- | --- | --- |
| [1](bootcamp/week-01-introduccion_y_setup/README.md) | [Setup y Hello World](bootcamp/week-01-introduccion_y_setup/README.md) | 🟢 | ✅ |
| [2](bootcamp/week-02-variables_y_tipos_de_datos/README.md) | [Variables y Tipos](bootcamp/week-02-variables_y_tipos_de_datos/README.md) | 🟢 | ✅ |
| [3](bootcamp/week-03-ownership_y_borrowing/README.md) | [Ownership y Borrowing](bootcamp/week-03-ownership_y_borrowing/README.md) | 🟢 | ✅ |
| [4](bootcamp/week-04-structs_y_metodos/README.md) | [Structs y Métodos](bootcamp/week-04-structs_y_metodos/README.md) | 🟡 | ✅ |
| [5](bootcamp/week-05-enums_y_pattern_matching/README.md) | [Enums y Pattern Matching](bootcamp/week-05-enums_y_pattern_matching/README.md) | 🟡 | ✅ |
| [6](bootcamp/week-06-manejo_de_errores/README.md) | [Error Handling](bootcamp/week-06-manejo_de_errores/README.md) | 🟡 | ✅ |
| [7](bootcamp/week-07-modulos_y_crates/README.md) | [Módulos y Crates](bootcamp/week-07-modulos_y_crates/README.md) | 🟢 | ✅ |
| [8](bootcamp/week-08-colecciones/README.md) | [Colecciones](bootcamp/week-08-colecciones/README.md) | 🟡 | ✅ |
| [9](bootcamp/week-09-traits_basicos/README.md) | [Traits Básicos](bootcamp/week-09-traits_basicos/README.md) | 🟡 | ✅ |
| [10](bootcamp/week-10-generics/README.md) | [Generics](bootcamp/week-10-generics/README.md) | 🟡 | ✅ |
| [11](bootcamp/week-11-lifetimes/README.md) | [Lifetimes](bootcamp/week-11-lifetimes/README.md) | 🔴 | ✅ |
| [12](bootcamp/week-12-closures_e_iteradores/README.md) | [Closures e Iteradores](bootcamp/week-12-closures_e_iteradores/README.md) | 🟡 | ✅ |
| [13](bootcamp/week-13-smart_pointers/README.md) | [Smart Pointers](bootcamp/week-13-smart_pointers/README.md) | 🔴 | ✅ |
| [14](bootcamp/week-14-concurrencia/README.md) | [Concurrencia](bootcamp/week-14-concurrencia/README.md) | 🔴 | ✅ |
| [15](bootcamp/week-15-async_await/README.md) | [Async/Await](bootcamp/week-15-async_await/README.md) | 🔴 | ✅ |
| [16](bootcamp/week-16-testing_y_documentacion/README.md) | [Testing y Documentación](bootcamp/week-16-testing_y_documentacion/README.md) | 🟡 | ✅ |
| [17](bootcamp/week-17-api_rest_con_axum/README.md) | [API REST con Axum](bootcamp/week-17-api_rest_con_axum/README.md) | 🔴 | ✅ |

### Especialización (semanas 18-25)

Autoría de librerías y sistemas: macros, `unsafe`, FFI, WebAssembly y `no_std`. Requiere la ruta base.
Las semanas son más densas: reserva más trabajo autónomo.

| Semana | Tema | Nivel | Estado |
| --- | --- | --- | --- |
| [18](bootcamp/week-18-macros/README.md) | [Macros: declarativas y proc](bootcamp/week-18-macros/README.md) | 🔴 | ✅ |
| [19](bootcamp/week-19-unsafe_rust/README.md) | [`unsafe` Rust y raw pointers](bootcamp/week-19-unsafe_rust/README.md) | 🔴 | ✅ |
| [20](bootcamp/week-20-ffi_y_bindings/README.md) | [FFI y Language Bindings](bootcamp/week-20-ffi_y_bindings/README.md) | 🔴 | ✅ |
| [21](bootcamp/week-21-api_design_y_crates/README.md) | [API Design + `crates.io`](bootcamp/week-21-api_design_y_crates/README.md) | 🔴 | ✅ |
| [22](bootcamp/week-22-webassembly/README.md) | [WebAssembly](bootcamp/week-22-webassembly/README.md) | 🔴 | ✅ |
| [23](bootcamp/week-23-benchmarking_y_profiling/README.md) | [Benchmarking y Profiling](bootcamp/week-23-benchmarking_y_profiling/README.md) | 🔴 | ✅ |
| [24](bootcamp/week-24-no_std_y_embedded/README.md) | [`no_std` e Intro a Embedded](bootcamp/week-24-no_std_y_embedded/README.md) | 🔴 | ✅ |
| [25](bootcamp/week-25-capstone_riir/README.md) | [Capstone — Rewrite It In Rust (RIIR)](bootcamp/week-25-capstone_riir/README.md) | 🔴 | ✅ |

**Leyenda**: 🟢 Básico | 🟡 Intermedio | 🔴 Avanzado | ✅ Publicada

---

## 🚀 Inicio Rápido

### Prerrequisitos

- [Docker](https://docs.docker.com/get-docker/) instalado
- [VS Code](https://code.visualstudio.com/) con extensión [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
- Git

### Opción 1: Dev Container (Recomendado)

```bash
# Clonar repositorio
git clone https://github.com/ergrato-dev/bc-rust.git
cd bc-rust

# Abrir en VS Code
code .

# VS Code detectará el Dev Container automáticamente
# Click en "Reopen in Container"
```

### Opción 2: Docker Compose

```bash
# Clonar repositorio
git clone https://github.com/ergrato-dev/bc-rust.git
cd bc-rust

# Construir imagen
docker compose build

# Iniciar contenedor interactivo
docker compose run --rm rust-dev

# Dentro del contenedor
cargo --version

# O ejecutar un ejercicio directamente
docker compose run --rm rust-dev cargo run -p practice-01-hello-axum
```

---

## 📁 Estructura del Repositorio

```
bc-rust/
├── .devcontainer/           # Configuración Dev Container
├── .github/                 # CI, plantillas e instrucciones
├── assets/                  # Recursos visuales
├── bootcamp/
│   ├── week-01-introduccion_y_setup/
│   ├── ...
│   └── week-25-capstone_riir/
├── scripts/
│   ├── check.sh             # Verificación completa (CI)
│   └── check-links.py       # Enlaces internos
├── Cargo.toml               # Workspace y versiones de dependencias
├── docker-compose.yml       # Rust y PostgreSQL
├── Dockerfile
└── rust-toolchain.toml      # Versión de Rust
```

Cada semana contiene:

```
week-NN-slug/
├── README.md                # Guía principal
├── RUBRICA_EVALUACION.md    # Criterios de evaluación
├── 0-assets/                # Diagramas SVG (dark mode)
├── 1-theory/                # Material teórico
├── 2-practice/              # Ejercicios guiados
│   └── practice-01-xxx/
│       ├── Cargo.toml
│       ├── README.md
│       └── src/
├── 3-project/               # Proyecto semanal (*)
├── 4-resources/             # Enlaces y referencias
└── 5-glossary/              # Glosario (*)
```

(*) Desde la semana 14 el proyecto está en `2-practice/project-xxx/`. En las semanas 13 a 17 el glosario
está en `4-resources/GLOSARIO.md`.

---

## 📈 El Proyecto en Cifras

- **97 prácticas** y **25 proyectos**, uno por semana. El de la semana 25 se elige entre 4 opciones.
- **Unos 1.000 tests**. Los de los ejercicios fallan hasta que los resuelves: ese es su propósito.
- **126 diagramas** SVG.

```bash
# Verificación completa, la misma del CI: compilación, tests y enlaces.
# Informa aparte de los ejercicios pendientes de resolver.
docker compose run --rm rust-check
```

---

## 🛠️ Comandos Útiles

### Docker

```bash
# Desarrollo interactivo
docker compose run --rm rust-dev

# Ejecutar un ejercicio
docker compose run --rm rust-dev cargo run -p practice-01-hello-axum

# Tests de un ejercicio
docker compose run --rm rust-dev cargo test -p project-task-api

# Recompilar al guardar
docker compose run --rm rust-dev bacon -- -p practice-01-hello-axum

# Verificación completa, la misma del CI
docker compose run --rm rust-check
```

### Cargo (dentro del contenedor)

```bash
cargo build          # Compilar
cargo run            # Ejecutar
cargo test           # Tests
cargo clippy         # Linter
cargo fmt            # Formatear
cargo doc --open     # Documentación
```

---

## 📊 Metodología de Aprendizaje

Cada sesión de 4 horas sigue esta estructura:

| Tiempo      | Actividad           | Tipo          |
| ----------- | ------------------- | ------------- |
| 0:00 - 0:45 | Teoría y conceptos  | 📖 Exposición |
| 0:45 - 1:15 | Demo en vivo        | 💻 Código     |
| 1:15 - 1:30 | **Descanso**        | ☕            |
| 1:30 - 2:30 | Ejercicios guiados  | 🛠️ Práctica   |
| 2:30 - 3:30 | Proyecto individual | 🎯 Aplicación |
| 3:30 - 4:00 | Revisión y cierre   | 📝 Evaluación |

---

## 🎓 Evaluación

| Tipo             | Peso | Descripción            |
| ---------------- | ---- | ---------------------- |
| **Conocimiento** | 30%  | Cuestionarios teóricos |
| **Desempeño**    | 40%  | Ejercicios en clase    |
| **Producto**     | 30%  | Código funcional       |

### Criterios de Código

- ✅ Compila sin warnings (`cargo clippy`)
- ✅ Pasa todos los tests (`cargo test`)
- ✅ Código formateado (`cargo fmt --check`)
- ✅ Manejo correcto de errores (no `unwrap()` en producción)

---

## 📚 Recursos Adicionales

### Documentación Oficial

- [The Rust Book](https://doc.rust-lang.org/book/) - Libro oficial
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Ejemplos prácticos
- [Rust Reference](https://doc.rust-lang.org/reference/) - Referencia del lenguaje
- [Standard Library](https://doc.rust-lang.org/std/) - Documentación std
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - unsafe Rust (fases 6-7)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) - Diseño de APIs
- [The Embedded Rust Book](https://doc.rust-lang.org/stable/embedded-book/) - Sem. 24

### Ecosistema y Bindings

- [PyO3 User Guide](https://pyo3.rs/) - Bindings Python (sem. 20)
- [napi-rs](https://napi.rs/) - Bindings Node.js (sem. 20)
- [wasm-bindgen Guide](https://wasm-bindgen.github.io/wasm-bindgen/) - WASM (sem. 22)
- [Criterion.rs](https://criterion-rs.github.io/book/) - Benchmarking (sem. 23)

### Práctica

- [Rustlings](https://github.com/rust-lang/rustlings) - Ejercicios interactivos
- [Exercism Rust](https://exercism.org/tracks/rust) - Mentored exercises
- [Advent of Code](https://adventofcode.com/) - Desafíos de programación

### Comunidad

- [Rust Users Forum](https://users.rust-lang.org/)
- [Rust Discord](https://discord.gg/rust-lang)
- [r/rust](https://reddit.com/r/rust)

---

## 🤝 Contribuir

Este es un proyecto **open source**. Las sugerencias y los errores se reciben por **Issues**: el repositorio cierra automáticamente los pull requests externos.

### Formas de Contribuir

- 📚 **Contenido**: Mejorar explicaciones, agregar ejemplos
- 💻 **Código**: Nuevos ejercicios, mejoras, tests
- 🐛 **Bugs**: Reportar errores en contenido o código
- 🎨 **Diseño**: Crear diagramas SVG educativos
- 🌐 **Traducciones**: Traducir contenido a otros idiomas

### Primeros Pasos

1. Lee nuestra [Guía de Contribución](CONTRIBUTING.md)
2. Revisa el [Código de Conducta](CODE_OF_CONDUCT.md)
3. Abre un [Issue](https://github.com/ergrato-dev/bc-rust/issues) con tu propuesta o el error

---

## 🔒 Seguridad

Para reportar vulnerabilidades de seguridad, consulta nuestra [Política de Seguridad](SECURITY.md).

---

## 📄 Licencia

Este proyecto está bajo la licencia **MIT**. Ver [LICENSE](LICENSE) para más detalles.

Esto significa que puedes:
- ✅ Usar el material libremente
- ✅ Modificar y adaptar
- ✅ Distribuir copias
- ✅ Uso comercial

---

## 🙏 Agradecimientos

- 🦀 [Rust Community](https://www.rust-lang.org/community) por el increíble lenguaje
- 📚 [The Rust Book](https://doc.rust-lang.org/book/) como referencia principal
- 🐳 [Docker](https://www.docker.com/) por el entorno containerizado
- 💜 Todos los contribuidores del proyecto

---

## ⭐ Apoya el Proyecto

Si este bootcamp te es útil:

- ⭐ Dale una estrella al repositorio
- 🔀 Compártelo con otros
- 🤝 Contribuye con mejoras
- 📢 Menciónalo en redes sociales

---

**Última actualización**: Diciembre 2026  
**Versión**: 2.1  
**Autor**: [ergrato-dev](https://github.com/ergrato-dev)  
**Licencia**: MIT

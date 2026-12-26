# 🦀 Rust Bootcamp: Zero to Hero

![Bootcamp Rust Header](assets/bootcamp-header.svg)

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

> 🎓 Intensive **25-week (100 class hours)** bootcamp to master Rust from zero to **Rust Library/Systems Author**.  
> 🐳 Containerized environment with Docker for consistent development.

<p align="center">
  <a href="README.md">
    <img src="https://img.shields.io/badge/🇪🇸_Versión_en_Español-Click_Aquí-red?style=for-the-badge" alt="Versión en Español">
  </a>
</p>

---

## 📋 Description

This bootcamp is designed to take students from Rust fundamentals to **designing and publishing production libraries** with bindings for Python, Node.js, C and WebAssembly. We use Docker to ensure an identical development environment for all participants.

### Why Rust?

- 🚀 **Performance** - Speed comparable to C/C++
- 🔒 **Safety** - Memory error prevention at compile time
- 🧵 **Concurrency** - Fearless concurrency without data races
- 🛠️ **Tooling** - Cargo, rustfmt, clippy, excellent documentation
- 💼 **Demand** - Most admired language (72%) in the [2025 Stack Overflow survey](https://survey.stackoverflow.co/2025/technology/)

---

<!-- uso-ia:inicio -->
## 🤖 AI Use and Academic Integrity

> [!IMPORTANT]
> **You may use AI, but you must disclose and cite it.** Every submission includes a `USO-IA.md` file,
> even if you did not use AI. Submissions without it are not graded. Concealing AI use is treated as
> plagiarism.

- 📜 [AI use policy](docs/uso-de-ia.md) (in Spanish): what to disclose, how to cite it and how it affects grading.
- 📝 [`USO-IA.md` template](docs/plantillas/USO-IA.md) (in Spanish): copy it into every submission.

This material was developed with the assistance of generative AI. The commit history records the participation of Claude (Anthropic). The bootcamp author is responsible for its content.
<!-- uso-ia:fin -->

---

## 🗓️ Bootcamp Structure

Each week has **4 class hours**. Independent work is extra, and the figures are a guideline.
Course content is in Spanish; code identifiers are in English.

| Track | Weeks | Class hours | Independent work |
| --- | --- | --- | --- |
| **Core** | 1-17 | 68 h | about 4 h per week |
| **Specialization** | 18-25 | 32 h | about 8 h per week |

### Core track (weeks 1-17)

From zero to a REST API with PostgreSQL. It can be taken on its own.

| Week | Topic | Level | Status |
| --- | --- | --- | --- |
| [1](bootcamp/week-01-introduccion_y_setup/README.md) | [Setup & Hello World](bootcamp/week-01-introduccion_y_setup/README.md) | 🟢 | ✅ |
| [2](bootcamp/week-02-variables_y_tipos_de_datos/README.md) | [Variables & Types](bootcamp/week-02-variables_y_tipos_de_datos/README.md) | 🟢 | ✅ |
| [3](bootcamp/week-03-ownership_y_borrowing/README.md) | [Ownership & Borrowing](bootcamp/week-03-ownership_y_borrowing/README.md) | 🟢 | ✅ |
| [4](bootcamp/week-04-structs_y_metodos/README.md) | [Structs & Methods](bootcamp/week-04-structs_y_metodos/README.md) | 🟡 | ✅ |
| [5](bootcamp/week-05-enums_y_pattern_matching/README.md) | [Enums & Pattern Matching](bootcamp/week-05-enums_y_pattern_matching/README.md) | 🟡 | ✅ |
| [6](bootcamp/week-06-manejo_de_errores/README.md) | [Error Handling](bootcamp/week-06-manejo_de_errores/README.md) | 🟡 | ✅ |
| [7](bootcamp/week-07-modulos_y_crates/README.md) | [Modules & Crates](bootcamp/week-07-modulos_y_crates/README.md) | 🟢 | ✅ |
| [8](bootcamp/week-08-colecciones/README.md) | [Collections](bootcamp/week-08-colecciones/README.md) | 🟡 | ✅ |
| [9](bootcamp/week-09-traits_basicos/README.md) | [Basic Traits](bootcamp/week-09-traits_basicos/README.md) | 🟡 | ✅ |
| [10](bootcamp/week-10-generics/README.md) | [Generics](bootcamp/week-10-generics/README.md) | 🟡 | ✅ |
| [11](bootcamp/week-11-lifetimes/README.md) | [Lifetimes](bootcamp/week-11-lifetimes/README.md) | 🔴 | ✅ |
| [12](bootcamp/week-12-closures_e_iteradores/README.md) | [Closures & Iterators](bootcamp/week-12-closures_e_iteradores/README.md) | 🟡 | ✅ |
| [13](bootcamp/week-13-smart_pointers/README.md) | [Smart Pointers](bootcamp/week-13-smart_pointers/README.md) | 🔴 | ✅ |
| [14](bootcamp/week-14-concurrencia/README.md) | [Concurrency](bootcamp/week-14-concurrencia/README.md) | 🔴 | ✅ |
| [15](bootcamp/week-15-async_await/README.md) | [Async/Await](bootcamp/week-15-async_await/README.md) | 🔴 | ✅ |
| [16](bootcamp/week-16-testing_y_documentacion/README.md) | [Testing & Documentation](bootcamp/week-16-testing_y_documentacion/README.md) | 🟡 | ✅ |
| [17](bootcamp/week-17-api_rest_con_axum/README.md) | [REST API with Axum](bootcamp/week-17-api_rest_con_axum/README.md) | 🔴 | ✅ |

### Specialization (weeks 18-25)

Library and systems authoring: macros, `unsafe`, FFI, WebAssembly and `no_std`. Requires the core track.
These weeks are denser: set aside more independent work.

| Week | Topic | Level | Status |
| --- | --- | --- | --- |
| [18](bootcamp/week-18-macros/README.md) | [Macros: declarative & proc](bootcamp/week-18-macros/README.md) | 🔴 | ✅ |
| [19](bootcamp/week-19-unsafe_rust/README.md) | [`unsafe` Rust & raw pointers](bootcamp/week-19-unsafe_rust/README.md) | 🔴 | ✅ |
| [20](bootcamp/week-20-ffi_y_bindings/README.md) | [FFI & Language Bindings](bootcamp/week-20-ffi_y_bindings/README.md) | 🔴 | ✅ |
| [21](bootcamp/week-21-api_design_y_crates/README.md) | [API Design + `crates.io`](bootcamp/week-21-api_design_y_crates/README.md) | 🔴 | ✅ |
| [22](bootcamp/week-22-webassembly/README.md) | [WebAssembly](bootcamp/week-22-webassembly/README.md) | 🔴 | ✅ |
| [23](bootcamp/week-23-benchmarking_y_profiling/README.md) | [Benchmarking & Profiling](bootcamp/week-23-benchmarking_y_profiling/README.md) | 🔴 | ✅ |
| [24](bootcamp/week-24-no_std_y_embedded/README.md) | [`no_std` & Intro to Embedded](bootcamp/week-24-no_std_y_embedded/README.md) | 🔴 | ✅ |
| [25](bootcamp/week-25-capstone_riir/README.md) | [Capstone — Rewrite It In Rust (RIIR)](bootcamp/week-25-capstone_riir/README.md) | 🔴 | ✅ |

**Legend**: 🟢 Beginner | 🟡 Intermediate | 🔴 Advanced | ✅ Published

---

## 🚀 Quick Start

### Prerequisites

- [Docker](https://docs.docker.com/get-docker/) installed
- [VS Code](https://code.visualstudio.com/) with [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers) extension
- Git

### Option 1: Dev Container (Recommended)

```bash
# Clone repository
git clone https://github.com/ergrato-dev/bc-rust.git
cd bc-rust

# Open in VS Code
code .

# VS Code will detect the Dev Container automatically
# Click "Reopen in Container"
```

### Option 2: Docker Compose

```bash
# Clone repository
git clone https://github.com/ergrato-dev/bc-rust.git
cd bc-rust

# Build image
docker compose build

# Start interactive container
docker compose run --rm rust-dev

# Inside the container
cargo --version

# Or run an exercise directly
docker compose run --rm rust-dev cargo run -p practice-01-hello-axum
```

---

## 📁 Repository Structure

```
bc-rust/
├── .devcontainer/           # Dev Container configuration
├── .github/                 # CI, templates and instructions
├── assets/                  # Visual resources
├── bootcamp/
│   ├── week-01-introduccion_y_setup/
│   ├── ...
│   └── week-25-capstone_riir/
├── scripts/
│   ├── check.sh             # Full check (CI)
│   └── check-links.py       # Internal links
├── Cargo.toml               # Workspace and dependency versions
├── docker-compose.yml       # Rust and PostgreSQL
├── Dockerfile
└── rust-toolchain.toml      # Rust version
```

Each week contains:

```
week-NN-slug/
├── README.md                # Main guide
├── RUBRICA_EVALUACION.md    # Evaluation criteria
├── 0-assets/                # SVG diagrams (dark mode)
├── 1-theory/                # Theory material
├── 2-practice/              # Guided exercises
│   └── practice-01-xxx/
│       ├── Cargo.toml
│       ├── README.md
│       └── src/
├── 3-project/               # Weekly project (*)
├── 4-resources/             # Links and references
└── 5-glossary/              # Glossary (*)
```

(*) From week 14 on, the project is in `2-practice/project-xxx/`. In weeks 13 to 17 the glossary is in
`4-resources/GLOSARIO.md`.

---

## 📈 Project Figures

- **97 practices** and **25 projects**, one per week. The week 25 project is chosen from 4 options.
- **About 1,000 tests**. Exercise tests fail until you solve them: that is their purpose.
- **126 SVG diagrams**.

```bash
# Full check, same as CI: build, tests and links.
# Exercises still to be solved are reported separately.
docker compose run --rm rust-check
```

---

## 🛠️ Useful Commands

### Docker

```bash
# Interactive development
docker compose run --rm rust-dev

# Run an exercise
docker compose run --rm rust-dev cargo run -p practice-01-hello-axum

# Test an exercise
docker compose run --rm rust-dev cargo test -p project-task-api

# Rebuild on save
docker compose run --rm rust-dev bacon -- -p practice-01-hello-axum

# Full check, same as CI
docker compose run --rm rust-check
```

### Cargo (inside container)

```bash
cargo build          # Compile
cargo run            # Execute
cargo test           # Tests
cargo clippy         # Linter
cargo fmt            # Format
cargo doc --open     # Documentation
```

---

## 📊 Learning Methodology

Each 4-hour session follows this structure:

| Time        | Activity            | Type          |
| ----------- | ------------------- | ------------- |
| 0:00 - 0:45 | Theory & concepts   | 📖 Lecture    |
| 0:45 - 1:15 | Live demo           | 💻 Code       |
| 1:15 - 1:30 | **Break**           | ☕            |
| 1:30 - 2:30 | Guided exercises    | 🛠️ Practice   |
| 2:30 - 3:30 | Individual project  | 🎯 Application|
| 3:30 - 4:00 | Review & wrap-up    | 📝 Evaluation |

---

## 🎓 Evaluation

| Type           | Weight | Description          |
| -------------- | ------ | -------------------- |
| **Knowledge**  | 30%    | Theoretical quizzes  |
| **Performance**| 40%    | In-class exercises   |
| **Product**    | 30%    | Functional code      |

### Code Criteria

- ✅ Compiles without warnings (`cargo clippy`)
- ✅ Passes all tests (`cargo test`)
- ✅ Formatted code (`cargo fmt --check`)
- ✅ Proper error handling (no `unwrap()` in production)

---

## 📚 Additional Resources

### Official Documentation

- [The Rust Book](https://doc.rust-lang.org/book/) - Official book
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Practical examples
- [Rust Reference](https://doc.rust-lang.org/reference/) - Language reference
- [Standard Library](https://doc.rust-lang.org/std/) - std documentation

### Practice

- [Rustlings](https://github.com/rust-lang/rustlings) - Interactive exercises
- [Exercism Rust](https://exercism.org/tracks/rust) - Mentored exercises
- [Advent of Code](https://adventofcode.com/) - Programming challenges

### Community

- [Rust Users Forum](https://users.rust-lang.org/)
- [Rust Discord](https://discord.gg/rust-lang)
- [r/rust](https://reddit.com/r/rust)

---

## 🤝 Contributing

This is an **open source** project. Suggestions and bug reports are received as **Issues**: the repository automatically closes external pull requests.

### Ways to Contribute

- 📚 **Content**: Improve explanations, add examples
- 💻 **Code**: New exercises, improvements, tests
- 🐛 **Bugs**: Report content or code errors
- 🎨 **Design**: Create educational SVG diagrams
- 🌐 **Translations**: Translate content to other languages

### Getting Started

1. Read our [Contributing Guide](CONTRIBUTING.md)
2. Review the [Code of Conduct](CODE_OF_CONDUCT.md)
3. Open an [Issue](https://github.com/ergrato-dev/bc-rust/issues) with your proposal or the bug

---

## 🔒 Security

To report security vulnerabilities, see our [Security Policy](SECURITY.md).

---

## 📄 License

This project is under the **MIT** license. See [LICENSE](LICENSE) for details.

This means you can:
- ✅ Use the material freely
- ✅ Modify and adapt
- ✅ Distribute copies
- ✅ Commercial use

---

## 🙏 Acknowledgments

- 🦀 [Rust Community](https://www.rust-lang.org/community) for the amazing language
- 📚 [The Rust Book](https://doc.rust-lang.org/book/) as main reference
- 🐳 [Docker](https://www.docker.com/) for containerized environment
- 💜 All project contributors

---

## ⭐ Support the Project

If this bootcamp is useful to you:

- ⭐ Star the repository
- 🔀 Share it with others
- 🤝 Contribute improvements
- 📢 Mention it on social media

---

**Last updated**: December 2026  
**Version**: 2.1  
**Author**: [ergrato-dev](https://github.com/ergrato-dev)  
**License**: MIT

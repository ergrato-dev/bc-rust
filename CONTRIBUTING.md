# 🤝 Guía de Contribución

¡Gracias por tu interés en contribuir al **Bootcamp Rust: Zero to Hero**! 🦀

Este documento proporciona las directrices para contribuir al proyecto de manera efectiva.

> ⚠️ **Las contribuciones se reciben por Issues.** El repositorio cierra automáticamente los pull requests
> externos.

---

## 📋 Tabla de Contenidos

- [Código de Conducta](#código-de-conducta)
- [¿Cómo Puedo Contribuir?](#cómo-puedo-contribuir)
- [Configuración del Entorno](#configuración-del-entorno)
- [Guía de Estilo](#guía-de-estilo)
- [Commits](#commits)
- [Reportar Bugs](#reportar-bugs)
- [Sugerir Mejoras](#sugerir-mejoras)

---

## 📜 Código de Conducta

Este proyecto adhiere a un [Código de Conducta](CODE_OF_CONDUCT.md). Al participar, se espera que respetes este código. Por favor, reporta comportamientos inaceptables a los mantenedores del proyecto.

---

## 🎯 ¿Cómo Puedo Contribuir?

### 📚 Contenido Educativo

- Mejorar explicaciones teóricas
- Agregar ejemplos de código
- Crear diagramas SVG (siguiendo la guía de estilo)
- Traducir contenido
- Corregir errores tipográficos

### 💻 Código

- Agregar ejercicios prácticos
- Mejorar ejercicios existentes
- Agregar tests
- Optimizar código de ejemplo

### 🐛 Bugs y Mejoras

- Reportar errores en el contenido
- Sugerir nuevos temas
- Proponer mejoras en la estructura

### 📖 Documentación

- Mejorar README y guías
- Documentar procesos
- Crear tutoriales adicionales

---

## ⚙️ Configuración del Entorno

### Prerrequisitos

- [Docker](https://docs.docker.com/get-docker/)
- [Git](https://git-scm.com/)
- [VS Code](https://code.visualstudio.com/) (recomendado)

### Clonar el Repositorio

```bash
git clone https://github.com/ergrato-dev/bc-rust.git
cd bc-rust
```

### Configurar Entorno de Desarrollo

```bash
# Opción 1: Dev Container (recomendado)
# Abrir en VS Code y usar "Reopen in Container"

# Opción 2: Docker Compose
docker compose build
docker compose run --rm rust-dev

# Verificar instalación
cargo --version
rustc --version
```

---

## 🎨 Guía de Estilo

### Código Rust

```bash
# Antes de hacer commit
cargo fmt          # Formatear código
cargo clippy       # Verificar linting
cargo test         # Ejecutar tests
```

- Usar `snake_case` para funciones y variables
- Usar `PascalCase` para tipos y traits
- Documentar funciones públicas con `///`
- Evitar `unwrap()` en código de producción

### Archivos Markdown

- Usar encabezados jerárquicos (`#`, `##`, `###`)
- Incluir emojis para mejor legibilidad
- Agregar ejemplos de código con syntax highlighting
- Mantener líneas menores a 100 caracteres

### Diagramas SVG

| Aspecto | Especificación |
|---------|----------------|
| **Tema** | Dark mode obligatorio |
| **Degradados** | ❌ No usar |
| **Fuentes** | Sans-serif únicamente |
| **Fondo principal** | `#1e1e1e` |
| **Texto principal** | `#d4d4d4` |
| **Color acento** | `#CE422B` (Rust Orange) |

---

## 📝 Commits

Usamos [Conventional Commits](https://www.conventionalcommits.org/):

```
tipo(scope): descripción corta

Cuerpo opcional con más detalles.

Footer opcional (referencias a issues, breaking changes, etc.)
```

### Tipos de Commit

| Tipo | Descripción |
|------|-------------|
| `feat` | Nueva funcionalidad |
| `fix` | Corrección de bug |
| `docs` | Cambios en documentación |
| `style` | Cambios de formato (no afectan código) |
| `refactor` | Refactorización de código |
| `test` | Agregar o modificar tests |
| `chore` | Tareas de mantenimiento |
| `build` | Cambios en build o dependencias |

### Scopes Comunes

- `week-01` a `week-25` - Contenido por semana
- `docker` - Configuración Docker
- `assets` - Recursos visuales
- `docs` - Documentación general

### Ejemplos

```bash
git commit -m "docs(week-02): add ownership diagram"
git commit -m "feat(week-05): add error handling exercises"
git commit -m "fix(week-03): correct struct example syntax"
git commit -m "chore(docker): update rust version to 1.99.1"
```

---

## 🐛 Reportar Bugs

### Antes de Reportar

- Verificar que el bug no haya sido reportado antes
- Intentar reproducir el bug con la última versión
- Recopilar información relevante

### Crear Issue

Usa la plantilla de bug report e incluye:

- **Descripción clara** del problema
- **Pasos para reproducir**
- **Comportamiento esperado**
- **Comportamiento actual**
- **Capturas de pantalla** (si aplica)
- **Entorno**: OS, versión de Docker, etc.

---

## 💡 Sugerir Mejoras

### Crear Feature Request

- Describir la mejora propuesta
- Explicar el problema que resuelve
- Proporcionar ejemplos o mockups
- Indicar si estás dispuesto a implementarla

---

## 🏆 Reconocimientos

Los contribuidores serán reconocidos en:

- README principal del proyecto
- Sección de agradecimientos
- Release notes cuando aplique

---

## ❓ ¿Preguntas?

- Abre un [Issue](https://github.com/ergrato-dev/bc-rust/issues) con la etiqueta `question`
- Revisa los [Discussions](https://github.com/ergrato-dev/bc-rust/discussions)

---

¡Gracias por contribuir al Bootcamp Rust! 🦀❤️

# 📦 Semana 04: Structs y Métodos

## 🎯 Objetivos de Aprendizaje

Al finalizar esta semana, serás capaz de:

- Definir y crear estructuras (`struct`) para agrupar datos
- Implementar métodos y funciones asociadas con `impl`
- Usar diferentes tipos de structs (named, tuple, unit)
- Aplicar el patrón constructor con `new()`
- Entender `self`, `&self` y `&mut self`

---

## 📚 Contenido

| Sección | Tema | Duración |
|---------|------|----------|
| 1 | Definición de Structs | 30 min |
| 2 | Instanciación y Acceso | 20 min |
| 3 | Métodos con impl | 40 min |
| 4 | Funciones Asociadas | 20 min |
| 5 | Tipos de Structs | 30 min |

---

## 📁 Estructura de la Semana

```text
week-04-structs_y_metodos/
├── README.md                    # Este archivo
├── RUBRICA_EVALUACION.md        # Criterios de evaluación
├── 0-assets/                    # Diagramas SVG
├── 1-theory/                    # Material teórico
│   ├── 01-definicion-structs.md
│   ├── 02-instanciacion-acceso.md
│   ├── 03-metodos-impl.md
│   ├── 04-funciones-asociadas.md
│   └── 05-tipos-structs.md
├── 2-practice/                  # Ejercicios guiados
│   ├── practice-01-basic-struct/
│   ├── practice-02-methods/
│   ├── practice-03-constructors/
│   └── practice-04-advanced-structs/
├── 3-project/                   # Proyecto semanal
│   └── project-user-system/
├── 4-resources/                 # Material adicional
│   ├── ebook-free/
│   ├── videografia/
│   └── webgrafia/
└── 5-glossary/                  # Términos clave
```

---

## ⏱️ Distribución del Tiempo (4 horas)

| Actividad | Tiempo | Descripción |
|-----------|--------|-------------|
| **Teoría** | 60 min | Lectura y comprensión de conceptos |
| **Prácticas** | 90 min | Ejercicios guiados (4 prácticas) |
| **Proyecto** | 60 min | Sistema de gestión de usuarios |
| **Repaso** | 30 min | Glosario y recursos adicionales |

---

## 🔑 Conceptos Clave

### Struct Básico

```rust
struct Usuario {
    nombre: String,
    email: String,
    edad: u32,
    activo: bool,
}
```

### Métodos con impl

```rust,ignore
impl Usuario {
    // Función asociada (constructor)
    fn new(nombre: String, email: String) -> Self {
        Self {
            nombre,
            email,
            edad: 0,
            activo: true,
        }
    }

    // Método (usa &self)
    fn saludar(&self) {
        println!("Hola, soy {}", self.nombre);
    }

    // Método que modifica (&mut self)
    fn cumplir_anios(&mut self) {
        self.edad += 1;
    }
}
```

### Uso

```rust,ignore
let mut usuario = Usuario::new(
    String::from("Ana"),
    String::from("ana@email.com")
);

usuario.saludar();
usuario.cumplir_anios();
```

---

## ✅ Requisitos Previos

- [x] Semana 01: Setup completado
- [x] Semana 02: Variables y tipos de datos
- [x] Semana 03: Ownership y borrowing (`&self` y `&mut self` son préstamos)

---

## 📋 Evaluación

| Componente | Peso | Criterio |
|------------|------|----------|
| **Conocimiento** | 30% | Quiz sobre structs y métodos |
| **Desempeño** | 40% | Prácticas completadas |
| **Producto** | 30% | Proyecto funcional con tests |

---

## 🚀 Próxima Semana

**Semana 05**: Enums y Pattern Matching - Modelar alternativas

---

*Bootcamp Rust: Zero to Hero*

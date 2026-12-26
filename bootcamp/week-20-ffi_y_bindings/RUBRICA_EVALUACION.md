# 📊 Rúbrica de Evaluación — Semana 20: FFI y Language Bindings

<!-- uso-ia:inicio -->
> [!IMPORTANT]
> **Condición para evaluar:** la entrega incluye `USO-IA.md` completo, según la
> [política de uso de IA](../../docs/uso-de-ia.md). Si falta, se devuelve sin nota y se puede corregir una vez. Ocultar
> el uso de IA se trata como plagio. Declararlo no baja la nota.
<!-- uso-ia:fin -->

## 🎯 Competencias a Evaluar

| Competencia | Descripción |
|-------------|-------------|
| **C1** | Consumir funciones C desde Rust con `extern "C"` |
| **C2** | Exportar funciones Rust a C con `#[unsafe(no_mangle)]` y `#[repr(C)]` |
| **C3** | Crear una extensión Python básica con PyO3 |
| **C4** | Gestionar strings y ownership en la frontera FFI |
| **C5** | Documentar invariantes de seguridad en código FFI |
| **C6** | Usar `CStr`/`CString` correctamente para strings interop |

---

## 📋 Distribución de Puntos

| Tipo | Peso | Puntos |
|------|------|--------|
| **Conocimiento** | 30% | 30 pts |
| **Desempeño** | 40% | 40 pts |
| **Producto** | 30% | 30 pts |
| **Total** | 100% | 100 pts |

---

## 🧠 Evaluación de Conocimiento (30 pts)

1. ¿Qué hace `#[repr(C)]`? ¿Cuándo es obligatorio en FFI y cuándo no? (5 pts)
2. ¿Cuál es la diferencia entre `CStr` y `CString`? (5 pts)
3. ¿Qué es el ABI y por qué importa en `extern "C"`? (5 pts)
4. ¿Cómo se gestiona la memoria cuando Rust crea un objeto y lo pasa a C? (5 pts)
5. ¿Qué hace `#[unsafe(no_mangle)]`? ¿Qué problema resuelve? (5 pts)
6. ¿Qué ocurre si un `panic!` llega al borde de una función `extern "C"`, y cómo se evita? (5 pts)

---

## ⚙️ Evaluación de Desempeño (40 pts)

### Ejercicio: Envolver librería C (20 pts)

Crear un wrapper seguro sobre `libc::strstr`. Retorna `None` si alguna cadena contiene un byte nulo:

```rust
pub fn contains_c(text: &str, pattern: &str) -> Option<bool> { ... }
```

- [ ] Usa `CString::new` correctamente (5 pts)
- [ ] Tiene `// SAFETY:` en el bloque unsafe (5 pts)
- [ ] Tests que verifican strings con y sin bytes nulos (10 pts)

### Ejercicio: Exportar a C (20 pts)

Crear una función `add_vectors` que C pueda llamar:

- [ ] `#[repr(C)]` en el struct `Vector` (5 pts)
- [ ] `#[unsafe(no_mangle)] pub extern "C" fn` (5 pts)
- [ ] Manejo de puntero null (5 pts)
- [ ] Header C generado con `cbindgen` o escrito manualmente (5 pts)

---

## 🏗️ Evaluación de Producto (30 pts)

### Proyecto: `project-ffi-library` (30 pts)

Implementar una librería Rust que exponga una API C completa:

| Criterio | Puntos |
|----------|--------|
| `DataSet` opaco y resultados que C entiende (`FfiError`, `out`) | 6 pts |
| Pares `dataset_new`/`dataset_free` y `dataset_label`/`dataset_string_free` con ownership claro | 8 pts |
| Manejo de errores via código de retorno (no panic) | 6 pts |
| `# Safety` en cada función y `// SAFETY:` en cada bloque unsafe | 5 pts |
| Pasan los 6 tests dados y `examples/main.c` funciona | 5 pts |

---

## 📈 Escala de Calificación

| Rango | Nota |
|-------|------|
| 90-100 | Sobresaliente |
| 75-89 | Notable |
| 60-74 | Aprobado |
| < 60 | Suspendido |

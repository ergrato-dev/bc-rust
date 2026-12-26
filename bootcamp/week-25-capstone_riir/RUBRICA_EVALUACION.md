# 📊 Rúbrica de Evaluación — Semana 25: Capstone RIIR

<!-- uso-ia:inicio -->
> [!IMPORTANT]
> **Condición para evaluar:** la entrega incluye `USO-IA.md` completo, según la
> [política de uso de IA](../../docs/uso-de-ia.md). Si falta, se devuelve sin nota y se puede corregir una vez. Ocultar
> el uso de IA se trata como plagio. Declararlo no baja la nota.
<!-- uso-ia:fin -->

## 📋 Distribución de Puntos

| Tipo | Peso | Puntos |
|------|------|--------|
| **Conocimiento** | 20% | 20 pts |
| **Desempeño** | 30% | 30 pts |
| **Producto** | 50% | 50 pts |

---

## 🧠 Conocimiento (20 pts)

Se responden sobre tu propio código:

1. ¿Dónde está la frontera entre el núcleo y el otro lenguaje, y qué ganas al separarlos? (5 pts)
2. Elige un error. ¿Qué camino sigue desde que ocurre hasta que lo ve quien usa el programa? (5 pts)
3. ¿Qué cambio de tu API rompería el código de quien la usa, y qué versión publicarías? (5 pts)
4. ¿Qué entrada creías que funcionaba y no lo hacía? ¿Cómo la encontraste? (5 pts)

---

## ⚙️ Desempeño (30 pts)

| Criterio | Puntos |
|----------|--------|
| Plan completo, escrito antes que el código | 10 pts |
| Demo de extremo a extremo, con un caso que falla | 10 pts |
| Explica tres decisiones técnicas y sus alternativas | 10 pts |

---

## 🏗️ Producto (50 pts)

| Criterio | Puntos |
|----------|--------|
| Pasan todos los tests del código base | 15 pts |
| Funciona desde el otro lado: `check.py`, `check.cjs`, `demo.c` o la terminal | 10 pts |
| Ampliación al dominio asignado, con tests | 12 pts |
| API pública documentada, con ejemplos que se ejecutan | 5 pts |
| README que otra persona puede seguir | 4 pts |
| `cargo clippy -- -D warnings` y `cargo fmt --check` limpios | 4 pts |

Una entrada que cierra el proceso, en lugar de devolver un error, resta hasta 5 puntos.

---

## 📈 Escala de Calificación

| Rango | Nota |
|-------|------|
| 90-100 | Sobresaliente |
| 75-89 | Notable |
| 60-74 | Aprobado |
| < 60 | Suspendido |

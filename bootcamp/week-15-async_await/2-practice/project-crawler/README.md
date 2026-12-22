# Proyecto Final: Web Crawler Asíncrono

## 🎯 Objetivo

Implementar un web crawler asíncrono que explore páginas web de forma concurrente, respetando límites de rate limiting y profundidad.

## 📋 Requisitos

### Funcionalidades Principales

1. **Crawler Básico**
   - Descargar páginas web de forma asíncrona
   - Extraer enlaces de las páginas
   - Seguir enlaces hasta una profundidad máxima

2. **Control de Concurrencia**
   - Limitar número de requests concurrentes
   - Implementar rate limiting (requests por segundo)
   - Evitar visitar URLs duplicadas

3. **Manejo de Errores**
   - Timeouts por request
   - Contar los errores sin detener el crawl

4. **Estadísticas**
   - Contar páginas visitadas
   - Medir tiempo total
   - Reportar errores encontrados

## 🏗️ Estructura Sugerida

```rust
/// Configuración del crawler.
pub struct CrawlerConfig {
    pub max_depth: u32,
    pub max_concurrent: usize,
    pub timeout_ms: u64,
    pub rate_limit_ms: u64,
    pub max_pages: usize,
}

/// Resultado de crawlear una página.
pub struct PageResult {
    pub url: String,
    pub status: u16,
    pub links: Vec<String>,
    pub depth: u32,
}

/// El crawler principal.
pub struct Crawler {
    config: CrawlerConfig,
    client: reqwest::Client,
}

impl Crawler {
    /// Inicia el crawl desde una URL semilla.
    pub async fn crawl(&self, seed_url: &str) -> CrawlResult {
        todo!()
    }
}
```

## 📊 Ejemplo de Uso

```rust
#[tokio::main]
async fn main() {
    let config = CrawlerConfig {
        max_depth: 2,
        max_concurrent: 5,
        timeout_ms: 5000,
        rate_limit_ms: 100,
        max_pages: 100,
    };
    
    let crawler = Crawler::new(config);
    let result = crawler.crawl("https://example.com").await;
    
    println!("Páginas visitadas: {}", result.pages_visited);
    println!("Enlaces encontrados: {}", result.links_found);
    println!("Errores: {}", result.errors);
    println!("Tiempo: {:?}", result.duration);
}
```

## ✅ Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Crawling básico funciona | 20 |
| Extracción de enlaces correcta | 15 |
| Control de profundidad | 15 |
| Limita concurrencia | 15 |
| Rate limiting | 10 |
| Manejo de errores | 10 |
| No visita duplicados | 10 |
| Estadísticas correctas | 5 |

## 💡 Pistas de Implementación

Los tipos, `Crawler::new`, la demo y los tests ya están. Completa los `todo!()` en este orden:

1. **`extract_links`**: `Html::parse_document` y `Selector` encuentran los enlaces; `Url::join` resuelve los relativos. Quita el fragmento (`#seccion`): apunta a la misma página.
2. **`fetch_page`**: el timeout ya está en el cliente. Tras una redirección, los enlaces relativos parten de `response.url()`.
3. **`crawl`**: un solo loop controla todo y no necesita `Mutex`:
   - una cola de tareas pendientes y un `HashSet` con las URLs ya encoladas;
   - un `JoinSet` con los requests en curso, cuyo tamaño limita la concurrencia;
   - un `interval` que marca el ritmo de los requests;
   - `tokio::select!` para atender lo que ocurra antes. Una rama se puede desactivar con `, if condición`.

**La parte difícil es terminar.** El crawl acaba cuando la cola está vacía y no hay requests en curso. Si llevas un contador de pendientes, un request fallido también debe descontarse; si no, el programa espera para siempre.

## 🧪 Testing

```bash
cargo test -p project-crawler
```

Los tests levantan un servidor local con `wiremock`: no usan internet. Comprueban profundidad, duplicados y ciclos, errores, concurrencia, rate limiting y `max_pages`.

## 🚀 Extensiones Opcionales

- [ ] Reintentos con espera creciente en errores temporales
- [ ] Respetar robots.txt
- [ ] Guardar páginas a disco
- [ ] Extraer texto además de enlaces
- [ ] Interfaz de línea de comandos
- [ ] Exportar resultados a JSON

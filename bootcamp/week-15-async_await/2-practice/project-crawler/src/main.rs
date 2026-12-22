//! Proyecto Final: Web Crawler Asíncrono
//!
//! Un crawler que explora páginas web de forma concurrente.

use scraper::{Html, Selector};
use std::collections::{HashSet, VecDeque};
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::task::JoinSet;
use tokio::time::interval;
use url::Url;

// =============================================================================
// TIPOS Y ERRORES
// =============================================================================

/// Errores del crawler.
#[derive(Error, Debug)]
pub enum CrawlerError {
    #[error("Error de red: {0}")]
    Network(#[from] reqwest::Error),

    #[error("URL inválida: {0}")]
    InvalidUrl(#[from] url::ParseError),
}

/// Configuración del crawler.
#[derive(Clone, Debug)]
pub struct CrawlerConfig {
    /// Profundidad máxima de crawling.
    pub max_depth: u32,
    /// Número máximo de requests concurrentes.
    pub max_concurrent: usize,
    /// Timeout por request en milisegundos.
    pub timeout_ms: u64,
    /// Delay mínimo entre requests, mayor que 0 (rate limiting).
    pub rate_limit_ms: u64,
    /// Número máximo de páginas a pedir en total.
    pub max_pages: usize,
}

impl Default for CrawlerConfig {
    fn default() -> Self {
        CrawlerConfig {
            max_depth: 2,
            max_concurrent: 5,
            timeout_ms: 5000,
            rate_limit_ms: 100,
            max_pages: 100,
        }
    }
}

/// Resultado de crawlear una página individual.
#[derive(Debug, Clone)]
pub struct PageResult {
    pub url: String,
    pub status: u16,
    pub links: Vec<String>,
    pub depth: u32,
}

/// Resultado final del crawling.
#[derive(Debug)]
pub struct CrawlResult {
    pub pages_visited: usize,
    pub links_found: usize,
    pub errors: usize,
    pub duration: Duration,
    pub pages: Vec<PageResult>,
}

/// Tarea de crawling pendiente.
#[derive(Debug)]
struct CrawlTask {
    url: String,
    depth: u32,
}

// =============================================================================
// CRAWLER
// =============================================================================

/// Web crawler asíncrono.
pub struct Crawler {
    config: CrawlerConfig,
    client: reqwest::Client,
}

impl Crawler {
    /// Crea un nuevo crawler con la configuración dada.
    pub fn new(config: CrawlerConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(config.timeout_ms))
            .user_agent("RustBootcampCrawler/1.0")
            .build()
            .expect("Error creando cliente HTTP");

        Crawler { config, client }
    }

    /// Inicia el crawling desde una URL semilla.
    ///
    /// Termina cuando no quedan tareas en la cola ni requests en curso.
    pub async fn crawl(&self, seed_url: &str) -> CrawlResult {
        todo!("Cola + JoinSet + select!; termina cuando no quedan tareas ni requests en curso")
    }

    /// Descarga una página y extrae sus enlaces.
    async fn fetch_page(
        client: reqwest::Client,
        task: CrawlTask,
    ) -> Result<PageResult, CrawlerError> {
        todo!("GET, status, URL final y cuerpo; luego extract_links")
    }

    /// Extrae los enlaces HTTP(S) del mismo dominio, absolutos y sin fragmento.
    fn extract_links(html: &str, base_url: &Url) -> Vec<String> {
        todo!("Selector a[href], join con base_url, mismo host y sin fragmento")
    }
}

// =============================================================================
// MAIN
// =============================================================================

#[tokio::main]
async fn main() {
    println!("=== Web Crawler Asíncrono ===\n");

    let config = CrawlerConfig {
        max_depth: 1,
        max_concurrent: 3,
        timeout_ms: 10000,
        rate_limit_ms: 500,
        ..Default::default()
    };

    println!("Configuración:");
    println!("  Profundidad máxima: {}", config.max_depth);
    println!("  Concurrencia máxima: {}", config.max_concurrent);
    println!("  Timeout: {}ms", config.timeout_ms);
    println!("  Rate limit: {}ms\n", config.rate_limit_ms);

    let crawler = Crawler::new(config);

    // URL de prueba (example.com es seguro para testing)
    let seed_url = "https://example.com";
    println!("Iniciando crawl desde: {}\n", seed_url);

    let result = crawler.crawl(seed_url).await;

    println!("=== Resultados ===");
    println!("Páginas visitadas: {}", result.pages_visited);
    println!("Enlaces encontrados: {}", result.links_found);
    println!("Errores: {}", result.errors);
    println!("Tiempo total: {:?}", result.duration);

    if !result.pages.is_empty() {
        println!("\nPáginas procesadas:");
        for page in &result.pages {
            println!(
                "  [{}] {} (depth={}, links={})",
                page.status,
                page.url,
                page.depth,
                page.links.len()
            );
        }
    }
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_links_absolute() {
        let html = r#"
            <html>
                <body>
                    <a href="https://example.com/page1">Link 1</a>
                    <a href="https://example.com/page2">Link 2</a>
                </body>
            </html>
        "#;

        let base = Url::parse("https://example.com").unwrap();
        let links = Crawler::extract_links(html, &base);

        assert_eq!(links.len(), 2);
        assert!(links.contains(&"https://example.com/page1".to_string()));
        assert!(links.contains(&"https://example.com/page2".to_string()));
    }

    #[test]
    fn test_extract_links_relative() {
        let html = r#"
            <html>
                <body>
                    <a href="/page1">Link 1</a>
                    <a href="page2">Link 2</a>
                </body>
            </html>
        "#;

        let base = Url::parse("https://example.com/dir/").unwrap();
        let links = Crawler::extract_links(html, &base);

        assert!(links.contains(&"https://example.com/page1".to_string()));
        assert!(links.contains(&"https://example.com/dir/page2".to_string()));
    }

    #[test]
    fn test_extract_links_filters_other_domains() {
        let html = r#"
            <html>
                <body>
                    <a href="https://example.com/internal">Internal</a>
                    <a href="https://other.com/external">External</a>
                </body>
            </html>
        "#;

        let base = Url::parse("https://example.com").unwrap();
        let links = Crawler::extract_links(html, &base);

        // Solo debe incluir enlaces del mismo dominio
        assert_eq!(links.len(), 1);
        assert!(links.contains(&"https://example.com/internal".to_string()));
    }

    #[test]
    fn test_config_default() {
        let config = CrawlerConfig::default();

        assert_eq!(config.max_depth, 2);
        assert_eq!(config.max_concurrent, 5);
        assert_eq!(config.timeout_ms, 5000);
        assert_eq!(config.rate_limit_ms, 100);
    }

    #[test]
    fn test_extract_links_removes_fragment() {
        let base = Url::parse("https://example.com/").unwrap();
        let links = Crawler::extract_links(r##"<a href="/a#intro">A</a>"##, &base);
        assert_eq!(links, ["https://example.com/a"]);
    }

    // ---------------------------------------------------------------------
    // Crawling contra un servidor local simulado con wiremock
    // ---------------------------------------------------------------------

    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// Sirve cada (ruta, html) con la latencia indicada; lo demás es 404.
    async fn serve(pages: &[(&str, &str)], delay_ms: u64) -> MockServer {
        let server = MockServer::start().await;
        for (route, html) in pages {
            Mock::given(path(*route))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_string(*html)
                        .set_delay(Duration::from_millis(delay_ms)),
                )
                .mount(&server)
                .await;
        }
        server
    }

    fn fast_config() -> CrawlerConfig {
        CrawlerConfig {
            rate_limit_ms: 1,
            ..Default::default()
        }
    }

    /// Un crawl que no termina falla en lugar de bloquear los tests.
    async fn crawl(config: CrawlerConfig, url: &str) -> CrawlResult {
        tokio::time::timeout(Duration::from_secs(10), Crawler::new(config).crawl(url))
            .await
            .expect("el crawl no terminó")
    }

    #[tokio::test]
    async fn test_crawl_respects_max_depth() {
        let pages = [
            ("/", r#"<a href="/1">1</a>"#),
            ("/1", r#"<a href="/2">2</a>"#),
            ("/2", r#"<a href="/3">3</a>"#),
            ("/3", ""),
        ];
        let server = serve(&pages, 0).await;
        let config = CrawlerConfig { max_depth: 1, ..fast_config() };

        let result = crawl(config, &server.uri()).await;

        assert_eq!(result.pages_visited, 2);
        assert_eq!(result.links_found, 2);
        assert!(result.pages.iter().all(|p| p.depth <= 1 && p.status == 200));
    }

    #[tokio::test]
    async fn test_crawl_skips_duplicates_and_cycles() {
        let pages = [
            ("/", r#"<a href="/a">A</a><a href="/a">A</a><a href="/b">B</a>"#),
            ("/a", r#"<a href="/">Inicio</a><a href="/b">B</a>"#),
            ("/b", r#"<a href="/a">A</a>"#),
        ];
        let server = serve(&pages, 0).await;
        let config = CrawlerConfig { max_depth: 10, ..fast_config() };

        let result = crawl(config, &server.uri()).await;

        assert_eq!(result.pages_visited, 3);
        assert_eq!(server.received_requests().await.unwrap().len(), 3);
    }

    #[tokio::test]
    async fn test_crawl_counts_errors_and_finishes() {
        let server = serve(&[("/", "")], 300).await;
        let config = CrawlerConfig { timeout_ms: 50, ..fast_config() };

        let result = crawl(config, &server.uri()).await;

        assert_eq!((result.pages_visited, result.errors), (0, 1));
    }

    #[tokio::test]
    async fn test_crawl_invalid_seed() {
        let result = crawl(fast_config(), "no es una url").await;
        assert_eq!((result.pages_visited, result.errors), (0, 1));
    }

    #[tokio::test]
    async fn test_crawl_limits_concurrency() {
        let pages = [
            ("/", r#"<a href="/1">1</a><a href="/2">2</a><a href="/3">3</a>"#),
            ("/1", ""),
            ("/2", ""),
            ("/3", ""),
        ];
        let server = serve(&pages, 200).await;

        let config = CrawlerConfig { max_concurrent: 1, ..fast_config() };
        let one = crawl(config, &server.uri()).await;
        let config = CrawlerConfig { max_concurrent: 3, ..fast_config() };
        let three = crawl(config, &server.uri()).await;

        // De una en una: 4 x 200 ms. De tres en tres: 2 x 200 ms
        assert!(one.duration >= Duration::from_millis(800));
        assert!(three.duration < one.duration);
    }

    #[tokio::test]
    async fn test_crawl_rate_limit_and_max_pages() {
        let pages = [
            ("/", r#"<a href="/1">1</a><a href="/2">2</a><a href="/3">3</a>"#),
            ("/1", ""),
            ("/2", ""),
            ("/3", ""),
        ];
        let server = serve(&pages, 0).await;
        let config = CrawlerConfig {
            rate_limit_ms: 150,
            max_pages: 3,
            ..Default::default()
        };

        let result = crawl(config, &server.uri()).await;

        assert_eq!(result.pages_visited, 3);
        // El primer request sale de inmediato; los otros dos esperan
        assert!(result.duration >= Duration::from_millis(300));
    }
}

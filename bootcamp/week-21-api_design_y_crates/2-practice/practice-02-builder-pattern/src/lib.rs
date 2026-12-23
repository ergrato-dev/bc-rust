//! Práctica 02: Builder con typestate
//!
//! El tipo del builder dice si ya hay URL: sin ella, `build` no debe existir.

/// Estado: todavía no hay URL.
#[derive(Debug)]
pub struct NoUrl;

/// Estado: la URL ya está indicada.
#[derive(Debug)]
pub struct WithUrl(String);

/// Petición HTTP lista para enviar.
#[derive(Debug, PartialEq)]
pub struct HttpRequest {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// Builder de [`HttpRequest`]. `U` es el estado: [`NoUrl`] o [`WithUrl`].
///
/// Sin URL no compila:
///
/// ```compile_fail
/// use practice_02_builder_pattern::HttpRequestBuilder;
///
/// let request = HttpRequestBuilder::new().method("POST").build();
/// ```
///
/// TODO: añade un doctest que construya una petición válida
#[derive(Debug)]
pub struct HttpRequestBuilder<U> {
    url: U,
    method: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl HttpRequestBuilder<NoUrl> {
    /// Petición `GET` sin URL, cabeceras ni cuerpo.
    pub fn new() -> Self {
        HttpRequestBuilder {
            url: NoUrl,
            method: "GET".to_string(),
            headers: Vec::new(),
            body: None,
        }
    }

    /// Indica la URL y cambia el estado a [`WithUrl`].
    pub fn url(self, url: impl Into<String>) -> HttpRequestBuilder<WithUrl> {
        todo!("Crea un builder nuevo con WithUrl y mueve los demás campos")
    }
}

impl Default for HttpRequestBuilder<NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

/// Métodos disponibles en cualquier estado.
impl<U> HttpRequestBuilder<U> {
    /// Cambia el método HTTP.
    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = method.into();
        self
    }

    /// Añade una cabecera. Se conservan todas, en orden.
    pub fn header(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        todo!("Añade la cabecera y devuelve el builder")
    }

    /// Indica el cuerpo.
    pub fn body(self, body: impl Into<String>) -> Self {
        todo!("Guarda el cuerpo y devuelve el builder")
    }

    // TODO: aquí `build` existe también sin URL. Muévelo a un bloque `impl`
    // donde solo exista con ella; entonces podrás leer la URL del estado.
    /// Construye la petición.
    pub fn build(self) -> HttpRequest {
        todo!("Construye el HttpRequest")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_get_without_body() {
        let request = HttpRequestBuilder::new().url("https://example.com").build();
        assert_eq!(request.method, "GET");
        assert_eq!(request.url, "https://example.com");
        assert_eq!(request.body, None);
    }

    #[test]
    fn url_keeps_previous_data() {
        let request = HttpRequestBuilder::new()
            .method("POST")
            .header("Accept", "text/plain")
            .body("data")
            .url("https://example.com")
            .build();
        assert_eq!(request.method, "POST");
        assert_eq!(request.headers.len(), 1);
        assert_eq!(request.body.as_deref(), Some("data"));
    }

    #[test]
    fn headers_keep_order() {
        let request = HttpRequestBuilder::new()
            .url("https://example.com")
            .header("Accept", "application/json")
            .header("X-Request-Id", "42")
            .build();
        let keys: Vec<_> = request.headers.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["Accept", "X-Request-Id"]);
    }
}

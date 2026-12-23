# 📖 Autenticación: argon2 y JWT

Esta lectura explica **cuándo y cómo** usar contraseñas y tokens. No forma parte del proyecto de la semana.

---

## Tres Preguntas Distintas

| Pregunta | Nombre | Respuesta HTTP si falla |
|----------|--------|-------------------------|
| ¿Quién eres? | Autenticación | `401 Unauthorized` |
| ¿Qué puedes hacer? | Autorización | `403 Forbidden` |
| ¿Cómo lo recuerdo en el siguiente request? | Sesión o token | `401 Unauthorized` |

`argon2` sirve para la primera. JWT es una de las opciones para la tercera.

---

## Guardar Contraseñas: argon2

Una contraseña nunca se guarda en texto plano, ni cifrada, ni con un hash rápido como SHA-256: una GPU prueba miles de millones de hashes rápidos por segundo. Hace falta un hash **lento y con uso intensivo de memoria**, diseñado para contraseñas. Argon2id es la opción recomendada hoy.

```toml
[dependencies]
argon2 = { version = "0.5.3", features = ["std"] }
```

```rust,ignore
use argon2::{
    password_hash::{rand_core::OsRng, Error, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// Devuelve el texto que se guarda en la base de datos
fn hash_password(password: &str) -> Result<String, Error> {
    // Una sal aleatoria por usuario: dos contraseñas iguales dan hashes distintos
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default().hash_password(password.as_bytes(), &salt)?.to_string())
}

fn verify_password(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored)
        .and_then(|hash| Argon2::default().verify_password(password.as_bytes(), &hash))
        .is_ok()
}
```

El texto guardado incluye el algoritmo, sus parámetros y la sal (`$argon2id$v=19$m=19456,t=2,p=1$...`). No necesitas una columna aparte para la sal.

### Dos Detalles que Importan

**1. No bloquees el runtime.** El hash tarda decenas de milisegundos de CPU a propósito. Dentro de un handler, ejecútalo en un hilo aparte:

```rust,ignore
let hash = tokio::task::spawn_blocking(move || hash_password(&password)).await??;
```

**2. No reveles si el usuario existe.** Responde lo mismo, y en un tiempo parecido, cuando falla el email que cuando falla la contraseña. Si el email no existe, verifica igualmente contra un hash de relleno. Limita además el número de intentos por usuario y por IP.

---

## Recordar al Usuario: ¿Sesión o JWT?

| | Sesión en el servidor | JWT |
|---|----------------------|-----|
| Qué recibe el cliente | Un ID aleatorio | Datos firmados |
| Dónde está el estado | Base de datos o caché | En el propio token |
| Cerrar sesión de inmediato | Sí: se borra la fila | No: vale hasta que expira |
| Consulta por request | Una | Ninguna |
| Buen uso | Web con un solo backend | Varios servicios que confían en un emisor |

**Recomendación:** para una web con su propio backend, empieza con sesiones en una cookie `HttpOnly`, `Secure` y `SameSite=Lax`. Elige JWT cuando varios servicios deban validar al usuario sin consultar una base de datos común.

---

## Emitir y Validar un JWT

Un JWT tiene tres partes: cabecera, datos (*claims*) y firma. Va **firmado, no cifrado**: cualquiera puede leer su contenido, así que nunca pongas en él datos sensibles.

```toml
[dependencies]
jsonwebtoken = { version = "11.1.0", features = ["rust_crypto"] }
serde = { version = "1", features = ["derive"] }
```

```rust,ignore
use jsonwebtoken::{
    decode, encode, errors::Error, get_current_timestamp, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String, // A quién identifica
    exp: u64,    // Cuándo expira, en segundos Unix
}

fn issue_token(user_id: &str, secret: &[u8]) -> Result<String, Error> {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: get_current_timestamp() + 15 * 60, // 15 minutos
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(secret))
}

fn verify_token(token: &str, secret: &[u8]) -> Result<Claims, Error> {
    // El algoritmo lo fija el servidor; nunca se toma del token recibido
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &DecodingKey::from_secret(secret), &validation)?;
    Ok(data.claims)
}
```

`decode` comprueba la firma y `exp`. Con el margen por defecto (`leeway`), acepta tokens hasta 60 segundos después de expirar.

### Usarlo en Axum

Es el extractor personalizado de [03-extractores.md](03-extractores.md), ahora con validación real. Al pedir `Claims`, un handler queda protegido:

```rust,ignore
impl FromRequestParts<AppState> for Claims {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(StatusCode::UNAUTHORIZED)?;

        verify_token(token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)
    }
}

async fn profile(claims: Claims) -> String {
    format!("Usuario {}", claims.sub)
}
```

---

## Lista de Comprobación

- [ ] El secreto llega por variable de entorno, tiene al menos 32 bytes aleatorios y no está en git
- [ ] Los tokens expiran en minutos, no en meses
- [ ] Ni las contraseñas ni los tokens aparecen en los logs
- [ ] Todo el tráfico va por HTTPS
- [ ] Los handlers comprueban también la **autorización**: que la tarea 42 sea de quien la pide
- [ ] Si el producto lo permite, delegas el login en un proveedor OpenID Connect en lugar de programarlo

---

## Resumen

| Concepto | Descripción |
|----------|-------------|
| **argon2id** | Hash lento para contraseñas |
| **Sal** | Valor aleatorio por usuario, incluido en el hash |
| **Sesión** | Estado en el servidor, revocable |
| **JWT** | Datos firmados con expiración, difíciles de revocar |

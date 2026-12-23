//! Práctica 01: API ergonómica con Builder y errores tipados
//!
//! `UserBuilder::name` está resuelto y sirve de modelo.

use thiserror::Error;

/// Motivos por los que `UserBuilder::build` rechaza los datos.
#[derive(Debug, Error, PartialEq)]
pub enum UserError {
    #[error("el nombre no puede estar vacío")]
    EmptyName,
    // TODO: el mensaje debe incluir la edad y el rango válido
    #[error("TODO")]
    InvalidAge(u32),
    // TODO: el mensaje debe incluir el correo recibido
    #[error("TODO")]
    InvalidEmail(String),
}

/// Usuario ya validado.
#[derive(Debug, PartialEq)]
pub struct User {
    pub name: String,
    pub age: u32,
    pub email: String,
}

/// Builder de [`User`]. Los datos se validan en [`UserBuilder::build`].
#[derive(Debug, Default)]
pub struct UserBuilder {
    name: String,
    age: u32,
    email: String,
}

impl UserBuilder {
    /// Crea un builder vacío.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nombre del usuario. Es obligatorio.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Edad en años, de 0 a 150. Si no se indica, es 0.
    pub fn age(self, age: u32) -> Self {
        todo!("Guarda la edad y devuelve el builder")
    }

    /// Correo electrónico. Es obligatorio y debe contener `@`.
    pub fn email(self, email: impl Into<String>) -> Self {
        todo!("Guarda el correo y devuelve el builder")
    }

    /// Valida los datos en este orden: nombre, edad y correo.
    ///
    /// TODO: escribe la sección `# Errors` y un doctest en `# Examples`
    pub fn build(self) -> Result<User, UserError> {
        todo!("Valida cada dato y construye el User")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> UserBuilder {
        UserBuilder::new()
            .name("Ana")
            .age(25)
            .email("ana@example.com")
    }

    #[test]
    fn builds_a_valid_user() {
        let user = valid().build().unwrap();
        assert_eq!(user.name, "Ana");
        assert_eq!(user.age, 25);
        assert_eq!(user.email, "ana@example.com");
    }

    #[test]
    fn accepts_str_and_string() {
        let owned = String::from("Ana");
        let user = valid()
            .name(owned)
            .email(String::from("a@b.co"))
            .build()
            .unwrap();
        assert_eq!(user.email, "a@b.co");
    }

    #[test]
    fn rejects_empty_name() {
        assert_eq!(valid().name("  ").build(), Err(UserError::EmptyName));
        assert_eq!(UserBuilder::new().build(), Err(UserError::EmptyName));
    }

    #[test]
    fn checks_age_limit() {
        assert!(valid().age(150).build().is_ok());
        assert_eq!(valid().age(151).build(), Err(UserError::InvalidAge(151)));
    }

    #[test]
    fn rejects_email_without_at() {
        let err = valid().email("no-es-email").build().unwrap_err();
        assert_eq!(err, UserError::InvalidEmail("no-es-email".into()));
    }

    #[test]
    fn messages_include_the_value() {
        assert!(UserError::InvalidAge(200).to_string().contains("200"));
        assert!(
            UserError::InvalidEmail("x".into())
                .to_string()
                .contains('x')
        );
    }
}

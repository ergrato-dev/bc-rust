# Práctica 02: Visibilidad y Encapsulación

## 🎯 Objetivo

Dominar los niveles de visibilidad en Rust (`pub`, `pub(crate)`, `pub(super)`, privado) para crear APIs bien encapsuladas.

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Cuenta Bancaria Segura

Implementa una cuenta bancaria donde el saldo esté protegido:

```rust
mod bank {
    pub struct BankAccount {
        holder: String,           // privado - solo el módulo bank
        balance: f64,                // privado - protegido
        pub account_number: String, // público - visible externamente
    }
    
    impl BankAccount {
        pub fn new(holder: &str, number: &str) -> Self {
            // TODO: Crear cuenta con saldo inicial 0.0
            todo!()
        }
        
        pub fn deposit(&mut self, amount: f64) -> Result<(), &'static str> {
            // TODO: Validar que cantidad > 0, incrementar saldo
            todo!()
        }
        
        pub fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
            // TODO: Validar fondos suficientes
            todo!()
        }
        
        pub fn check_balance(&self) -> f64 {
            // Acceso controlado de lectura
            self.balance
        }
        
        // Método privado - solo uso interno
        fn validate_amount(amount: f64) -> bool {
            amount > 0.0 && amount.is_finite()
        }
    }
}
```

### Ejercicio 2: API con Niveles de Visibilidad

Crea un módulo con diferentes niveles de acceso:

```rust
pub mod api {
    // Público a todo el mundo
    pub const VERSION: &str = "1.0.0";
    
    // Solo visible dentro del crate
    pub(crate) fn internal_log(message: &str) {
        println!("[LOG] {}", message);
    }
    
    pub mod endpoints {
        // Público
        pub fn get_data() -> Vec<String> {
            // TODO: Usar helper interno y log
            todo!()
        }
        
        // Solo visible para el módulo padre (api)
        pub(super) fn internal_helper() -> String {
            "datos internos".to_string()
        }
        
        mod implementation {
            // Solo visible dentro de endpoints
            pub(super) fn process() -> String {
                // TODO: Implementar
                todo!()
            }
        }
    }
}
```

### Ejercicio 3: Struct con Campos Mixtos

Implementa un usuario con campos de diferentes visibilidades:

```rust
mod users {
    pub struct User {
        pub id: u64,
        pub name: String,
        pub(crate) email: String,        // visible en el crate
        pub(super) rol: String,          // visible en el módulo padre
        password_hash: String,           // completamente privado
    }
    
    impl User {
        pub fn new(name: &str, email: &str, password: &str) -> Self {
            // TODO: Usar NEXT_ID y hash_password()
            todo!()
        }
        
        pub fn verify_password(&self, password: &str) -> bool {
            // TODO: Comparar hash
            todo!()
        }
        
        // Solo administradores del crate pueden cambiar roles
        pub(crate) fn change_role(&mut self, new_role: &str) {
            self.rol = new_role.to_string();
        }
    }
}
```

## ✅ Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_deposit() {
        let mut account = bank::BankAccount::new("Juan", "ES1234");
        assert!(account.deposit(100.0).is_ok());
        assert_eq!(account.check_balance(), 100.0);
    }

    #[test]
    fn test_account_insufficient_withdrawal() {
        let mut account = bank::BankAccount::new("Ana", "ES5678");
        account.deposit(50.0).unwrap();
        assert!(account.withdraw(100.0).is_err());
    }

    #[test]
    fn test_api_public_version() {
        assert_eq!(api::VERSION, "1.0.0");
    }

    #[test]
    fn test_api_internal_log_accessible_in_crate() {
        // Este test funciona porque estamos en el mismo crate
        api::internal_log("test");
    }

    #[test]
    fn test_user_protected_password() {
        let user = users::User::new("test", "test@mail.com", "secret123");
        assert!(user.verify_password("secret123"));
        assert!(!user.verify_password("wrong"));
    }
}
```

## 🎯 Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Encapsulación de `BankAccount` | 30% |
| Niveles de visibilidad correctos | 25% |
| Usuario con campos protegidos | 25% |
| Tests pasan | 20% |

## 💡 Pistas

1. `pub` = público para todos
2. `pub(crate)` = público solo dentro del crate actual
3. `pub(super)` = público solo para el módulo padre
4. Sin modificador = privado (solo el módulo actual)
5. Los campos de struct son privados por defecto
6. Usa métodos públicos para acceso controlado a campos privados

// Práctica 02: Visibilidad y Encapsulación
// Semana 07 - Módulos y Crates

// =============================================================================
// EJERCICIO 1: Cuenta Bancaria Segura
// =============================================================================

mod bank {
    pub struct BankAccount {
        holder: String,           // privado - solo el módulo banco
        balance: f64,                // privado - protegido
        pub account_number: String, // público - visible externamente
    }

    impl BankAccount {
        pub fn new(holder: &str, number: &str) -> Self {
            Self {
                holder: holder.to_string(),
                balance: 0.0,
                account_number: number.to_string(),
            }
        }

        pub fn deposit(&mut self, amount: f64) -> Result<(), &'static str> {
            if !Self::validate_amount(amount) {
                return Err("Cantidad inválida");
            }
            self.balance += amount;
            Ok(())
        }

        pub fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
            if !Self::validate_amount(amount) {
                return Err("Cantidad inválida");
            }
            if amount > self.balance {
                return Err("Fondos insuficientes");
            }
            self.balance -= amount;
            Ok(())
        }

        pub fn check_balance(&self) -> f64 {
            self.balance
        }

        pub fn get_holder(&self) -> &str {
            &self.holder
        }

        // Método privado - solo uso interno
        fn validate_amount(amount: f64) -> bool {
            amount > 0.0 && amount.is_finite()
        }
    }
}

// =============================================================================
// EJERCICIO 2: API con Niveles de Visibilidad
// =============================================================================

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
            super::internal_log("Obteniendo datos...");
            let internal = internal_helper();
            let processed = implementation::process();
            vec![internal, processed]
        }

        // Solo visible para el módulo padre (api)
        pub(super) fn internal_helper() -> String {
            "datos internos".to_string()
        }

        mod implementation {
            // Solo visible dentro de endpoints
            pub(super) fn process() -> String {
                "datos procesados".to_string()
            }
        }
    }

    // Esta función puede usar internal_helper porque está en el módulo padre
    pub fn demo_helper() -> String {
        endpoints::internal_helper()
    }
}

// =============================================================================
// EJERCICIO 3: Usuario con Campos Mixtos
// =============================================================================

mod users {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    pub struct User {
        pub id: u64,
        pub name: String,
        pub(crate) email: String,  // visible en el crate
        pub(super) rol: String,    // visible en el módulo padre
        password_hash: String,     // completamente privado
    }

    impl User {
        pub fn new(name: &str, email: &str, password: &str) -> Self {
            static mut ID_COUNTER: u64 = 0;

            let id = unsafe {
                ID_COUNTER += 1;
                ID_COUNTER
            };

            Self {
                id,
                name: name.to_string(),
                email: email.to_string(),
                rol: "user".to_string(),
                password_hash: Self::hash_password(password),
            }
        }

        pub fn verify_password(&self, password: &str) -> bool {
            self.password_hash == Self::hash_password(password)
        }

        // Solo administradores del crate pueden cambiar roles
        pub(crate) fn change_role(&mut self, new_role: &str) {
            self.rol = new_role.to_string();
        }

        pub fn get_role(&self) -> &str {
            &self.rol
        }

        // Función privada para hashear
        fn hash_password(password: &str) -> String {
            let mut hasher = DefaultHasher::new();
            password.hash(&mut hasher);
            format!("hash_{:x}", hasher.finish())
        }
    }
}

// Función en el módulo raíz que puede acceder a pub(crate) y pub(super)
fn manage_user(user: &mut users::User) {
    // Podemos acceder a email porque es pub(crate)
    println!("Email: {}", user.email);

    // Podemos acceder a rol porque estamos en el módulo padre (crate root)
    println!("Rol actual: {}", user.rol);

    // Podemos cambiar el rol porque change_role es pub(crate)
    user.change_role("admin");
}

// =============================================================================
// FUNCIÓN PRINCIPAL
// =============================================================================

fn main() {
    println!("=== Práctica 02: Visibilidad y Encapsulación ===\n");

    // Ejercicio 1: Cuenta Bancaria
    println!("--- Ejercicio 1: Cuenta Bancaria ---");
    let mut account = bank::BankAccount::new("Juan Pérez", "ES1234567890");

    println!("Cuenta: {}", account.account_number);
    println!("Titular: {}", account.get_holder());
    println!("Saldo inicial: {:.2}€", account.check_balance());

    account.deposit(1000.0).unwrap();
    println!("Después de depositar 1000€: {:.2}€", account.check_balance());

    account.withdraw(250.0).unwrap();
    println!("Después de retirar 250€: {:.2}€", account.check_balance());

    match account.withdraw(10000.0) {
        Ok(_) => println!("Retiro exitoso"),
        Err(e) => println!("Error al retirar: {}", e),
    }

    // Ejercicio 2: API
    println!("\n--- Ejercicio 2: API ---");
    println!("Versión API: {}", api::VERSION);

    // internal_log es pub(crate), así que podemos llamarlo desde aquí
    api::internal_log("Mensaje desde main");

    let data = api::endpoints::get_data();
    println!("Datos obtenidos: {:?}", data);

    // Ejercicio 3: Usuario
    println!("\n--- Ejercicio 3: Usuario ---");
    let mut user = users::User::new("alice", "alice@example.com", "secreto123");

    println!("ID: {}", user.id);
    println!("Nombre: {}", user.name);
    println!("Email: {}", user.email); // Accesible porque es pub(crate)
    println!("Rol: {}", user.get_role());

    // Verificar password
    println!(
        "Password correcto: {}",
        user.verify_password("secreto123")
    );
    println!(
        "Password incorrecto: {}",
        user.verify_password("wrong")
    );

    // Administrar usuario (accede a campos pub(crate) y pub(super))
    println!("\n--- Administración ---");
    manage_user(&mut user);
    println!("Nuevo rol: {}", user.get_role());
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_account() {
        let account = bank::BankAccount::new("Test", "ES0000");
        assert_eq!(account.check_balance(), 0.0);
        assert_eq!(account.account_number, "ES0000");
    }

    #[test]
    fn test_account_deposit() {
        let mut account = bank::BankAccount::new("Juan", "ES1234");
        assert!(account.deposit(100.0).is_ok());
        assert_eq!(account.check_balance(), 100.0);
    }

    #[test]
    fn test_account_invalid_deposit() {
        let mut account = bank::BankAccount::new("Juan", "ES1234");
        assert!(account.deposit(-50.0).is_err());
        assert!(account.deposit(0.0).is_err());
    }

    #[test]
    fn test_account_successful_withdrawal() {
        let mut account = bank::BankAccount::new("Ana", "ES5678");
        account.deposit(100.0).unwrap();
        assert!(account.withdraw(50.0).is_ok());
        assert_eq!(account.check_balance(), 50.0);
    }

    #[test]
    fn test_account_insufficient_withdrawal() {
        let mut account = bank::BankAccount::new("Ana", "ES5678");
        account.deposit(50.0).unwrap();
        assert!(account.withdraw(100.0).is_err());
        assert_eq!(account.check_balance(), 50.0); // Saldo sin cambios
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
    fn test_api_endpoints() {
        let data = api::endpoints::get_data();
        assert_eq!(data.len(), 2);
        assert!(data.contains(&"datos internos".to_string()));
    }

    #[test]
    fn test_user_public_fields() {
        let user = users::User::new("test", "test@mail.com", "pass");
        assert!(!user.name.is_empty());
        assert!(user.id > 0);
    }

    #[test]
    fn test_user_email_pub_crate() {
        // Podemos acceder a email porque es pub(crate)
        let user = users::User::new("test", "test@mail.com", "pass");
        assert_eq!(user.email, "test@mail.com");
    }

    #[test]
    fn test_user_protected_password() {
        let user = users::User::new("test", "test@mail.com", "secret123");
        assert!(user.verify_password("secret123"));
        assert!(!user.verify_password("wrong"));
    }

    #[test]
    fn test_user_change_role() {
        let mut user = users::User::new("test", "test@mail.com", "pass");
        assert_eq!(user.get_role(), "user");

        // change_role es pub(crate), así que podemos llamarlo
        user.change_role("admin");
        assert_eq!(user.get_role(), "admin");
    }
}

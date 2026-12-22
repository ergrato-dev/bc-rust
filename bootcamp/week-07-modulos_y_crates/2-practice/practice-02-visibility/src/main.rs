// Práctica 02: Visibilidad y Encapsulación
// Semana 07 - Módulos y Crates

// =============================================================================
// EJERCICIO 1: Cuenta Bancaria Segura
// =============================================================================

mod bank {
    pub struct BankAccount {
        holder: String,           // privado - solo el módulo bank
        balance: f64,                // privado - protegido
        pub account_number: String, // público - visible externamente
    }

    impl BankAccount {
        pub fn new(holder: &str, number: &str) -> Self {
            todo!("Saldo inicial 0.0")
        }

        pub fn deposit(&mut self, amount: f64) -> Result<(), &'static str> {
            todo!("Valida con validate_amount() (Err \"Cantidad inválida\") y suma al saldo")
        }

        pub fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
            todo!("Valida la cantidad y los fondos (Err \"Fondos insuficientes\") antes de restar")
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
            todo!("Llama a super::internal_log() y devuelve vec![internal_helper(), implementation::process()]")
        }

        // Solo visible para el módulo padre (api)
        pub(super) fn internal_helper() -> String {
            "datos internos".to_string()
        }

        mod implementation {
            // Solo visible dentro de endpoints
            pub(super) fn process() -> String {
                todo!("Devuelve \"datos procesados\"")
            }
        }
    }

    // Esta función puede usar internal_helper porque está en el módulo padre
    pub fn demo_helper() -> String {
        todo!("Llama a la función pub(super) de endpoints")
    }
}

// =============================================================================
// EJERCICIO 3: Usuario con Campos Mixtos
// =============================================================================

mod users {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};

    // Contador compartido sin `static mut`: seguro también con varios hilos
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    pub struct User {
        pub id: u64,
        pub name: String,
        pub(crate) email: String,  // visible en el crate
        pub(super) rol: String,    // visible en el módulo padre
        password_hash: String,     // completamente privado
    }

    impl User {
        pub fn new(name: &str, email: &str, password: &str) -> Self {
            todo!("Rol inicial \"user\"; id con NEXT_ID.fetch_add(1, Ordering::Relaxed); guarda hash_password(password), nunca la contraseña")
        }

        pub fn verify_password(&self, password: &str) -> bool {
            todo!("Compara el hash guardado con el de la contraseña recibida")
        }

        // Solo administradores del crate pueden cambiar roles
        pub(crate) fn change_role(&mut self, new_role: &str) {
            todo!("Reemplaza el rol")
        }

        pub fn get_role(&self) -> &str {
            &self.rol
        }

        // Función privada para hashear.
        // Solo simula un hash: en producción usa argon2 (semana 17), nunca DefaultHasher.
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

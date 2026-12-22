// Practice 01: Basic Modules
// Week 07 - Modules and Crates

// =============================================================================
// EXERCISE 1: Inline Modules - Calculator
// =============================================================================

mod operations {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtract(a: i32, b: i32) -> i32 {
        todo!("See add()")
    }

    pub mod advanced {
        pub fn multiply(a: i32, b: i32) -> i32 {
            todo!("Multiply a and b")
        }

        pub fn divide(a: i32, b: i32) -> Option<i32> {
            todo!("None if b == 0; otherwise Some(a / b)")
        }
    }
}

// =============================================================================
// EXERCISE 2: Navigation with super and self
// =============================================================================

mod library {
    pub const NAME: &str = "Rust Library";

    pub mod books {
        pub fn full_title(title: &str) -> String {
            todo!("Use super::NAME. Format: \"NAME: title\"")
        }

        mod internal {
            pub fn process(title: &str) -> String {
                todo!("Use super::full_title(). Format: \"[Processed] NAME: title\"")
            }
        }

        pub fn process_public(title: &str) -> String {
            todo!("Use self:: to call internal::process")
        }
    }
}

// =============================================================================
// EXERCISE 3: Module Tree - Vehicles
// =============================================================================

mod vehicles {
    pub mod ground {
        pub mod car {
            pub struct Car {
                brand: String,
            }

            impl Car {
                pub fn new(brand: &str) -> Self {
                    Self {
                        brand: brand.to_string(),
                    }
                }

                pub fn describe(&self) -> String {
                    format!("Car brand: {}", self.brand)
                }
            }
        }

        pub mod motorcycle {
            pub struct Motorcycle {
                brand: String,
            }

            impl Motorcycle {
                pub fn new(brand: &str) -> Self {
                    todo!("See Car::new")
                }

                pub fn describe(&self) -> String {
                    todo!("\"Motorcycle brand: ...\"")
                }
            }
        }
    }

    pub mod aerial {
        pub mod airplane {
            pub struct Airplane {
                brand: String,
            }

            impl Airplane {
                pub fn new(brand: &str) -> Self {
                    todo!("See Car::new")
                }

                pub fn describe(&self) -> String {
                    todo!("\"Airplane brand: ...\"")
                }
            }
        }
    }
}

// =============================================================================
// MAIN FUNCTION
// =============================================================================

fn main() {
    println!("=== Practice 01: Basic Modules ===\n");

    // Exercise 1: Operations
    println!("--- Exercise 1: Calculator ---");
    let sum = crate::operations::add(10, 5);
    let diff = crate::operations::subtract(10, 5);
    let product = crate::operations::advanced::multiply(3, 4);
    let quotient = crate::operations::advanced::divide(20, 4);
    let division_zero = crate::operations::advanced::divide(10, 0);

    println!("10 + 5 = {}", sum);
    println!("10 - 5 = {}", diff);
    println!("3 * 4 = {}", product);
    println!("20 / 4 = {:?}", quotient);
    println!("10 / 0 = {:?}", division_zero);

    // Exercise 2: Library
    println!("\n--- Exercise 2: Library ---");
    let title = library::books::full_title("Don Quixote");
    let processed = library::books::process_public("Don Quixote");

    println!("Title: {}", title);
    println!("Processed: {}", processed);

    // Exercise 3: Vehicles
    println!("\n--- Exercise 3: Vehicles ---");
    use vehicles::ground::car::Car;
    use vehicles::ground::motorcycle::Motorcycle;
    use vehicles::aerial::airplane::Airplane;

    let car = Car::new("Toyota");
    let motorcycle = Motorcycle::new("Honda");
    let airplane = Airplane::new("Boeing");

    println!("{}", car.describe());
    println!("{}", motorcycle.describe());
    println!("{}", airplane.describe());
}

// =============================================================================
// TESTS
// =============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(operations::add(2, 3), 5);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(operations::subtract(10, 4), 6);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(operations::advanced::multiply(3, 4), 12);
    }

    #[test]
    fn test_divide_ok() {
        assert_eq!(operations::advanced::divide(10, 2), Some(5));
    }

    #[test]
    fn test_divide_by_zero() {
        assert_eq!(operations::advanced::divide(10, 0), None);
    }

    #[test]
    fn test_full_title() {
        let title = library::books::full_title("Test Book");
        assert!(title.contains("Rust Library"));
        assert!(title.contains("Test Book"));
    }

    #[test]
    fn test_process_public() {
        let processed = library::books::process_public("Test");
        assert!(processed.contains("[Processed]"));
    }

    #[test]
    fn test_motorcycle_describe() {
        let motorcycle = vehicles::ground::motorcycle::Motorcycle::new("Honda");
        assert_eq!(motorcycle.describe(), "Motorcycle brand: Honda");
    }

    #[test]
    fn test_airplane_describe() {
        let airplane = vehicles::aerial::airplane::Airplane::new("Boeing");
        assert_eq!(airplane.describe(), "Airplane brand: Boeing");
    }

    #[test]
    fn test_car_describe() {
        let car = vehicles::ground::car::Car::new("Ford");
        assert!(car.describe().contains("Ford"));
    }
}

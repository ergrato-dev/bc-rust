// src/products/inventory.rs
// Product inventory management

/// Represents a product in the inventory
#[derive(Debug, Clone)]
pub struct Product {
    pub id: u32,
    pub name: String,
    price: f64,
    pub quantity: u32,
}

impl Product {
    /// Creates a new product
    pub fn new(id: u32, name: &str, price: f64) -> Self {
        todo!("quantity starts at 0")
    }

    /// Returns the base price
    pub fn base_price(&self) -> f64 {
        self.price
    }

    /// Adds stock to the product
    pub fn add_stock(&mut self, quantity: u32) {
        todo!("Increase quantity")
    }

    /// Removes stock from the product; fails if there is not enough
    pub fn reduce_stock(&mut self, quantity: u32) -> Result<(), &'static str> {
        todo!("Err(\"Not enough stock\") if quantity > self.quantity; otherwise subtract")
    }

    /// Returns the total value of the stock
    pub fn stock_value(&self) -> f64 {
        todo!("price * quantity")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_product() {
        let p = Product::new(1, "Test", 100.0);
        assert_eq!(p.id, 1);
        assert_eq!(p.name, "Test");
        assert_eq!(p.base_price(), 100.0);
        assert_eq!(p.quantity, 0);
    }

    #[test]
    fn test_stock() {
        let mut p = Product::new(1, "Test", 100.0);
        p.add_stock(10);
        assert_eq!(p.stock_value(), 1000.0);

        assert!(p.reduce_stock(5).is_ok());
        assert_eq!(p.quantity, 5);

        assert!(p.reduce_stock(10).is_err());
        assert_eq!(p.quantity, 5);
    }
}

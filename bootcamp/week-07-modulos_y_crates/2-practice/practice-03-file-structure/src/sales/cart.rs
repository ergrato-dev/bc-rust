// src/sales/cart.rs
// Shopping cart

use crate::products::inventory::Product;
use crate::products::pricing;

/// Item in the cart
#[derive(Debug, Clone)]
pub struct CartItem {
    pub product: Product,
    pub quantity: u32,
}

impl CartItem {
    pub fn subtotal(&self) -> f64 {
        todo!("base_price * quantity")
    }

    pub fn total_with_tax(&self) -> f64 {
        todo!("Use pricing::calculate_final_price")
    }
}

/// Shopping cart
#[derive(Debug, Default)]
pub struct Cart {
    items: Vec<CartItem>,
}

impl Cart {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, product: Product, quantity: u32) {
        todo!("If the product id is already in the cart, add to its quantity; otherwise push a CartItem")
    }

    pub fn remove(&mut self, product_id: u32) -> bool {
        todo!("Find the position by product id; return whether it was removed")
    }

    pub fn items(&self) -> &[CartItem] {
        &self.items
    }

    pub fn item_count(&self) -> usize {
        todo!("Sum of the quantities")
    }

    pub fn subtotal(&self) -> f64 {
        todo!("Sum of the item subtotals")
    }

    pub fn total_tax(&self) -> f64 {
        todo!("Use pricing::calculate_tax")
    }

    pub fn total(&self) -> f64 {
        todo!("Sum of the item totals with tax")
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn summary(&self) -> String {
        let mut summary = String::new();
        summary.push_str("Shopping Cart:\n");
        summary.push_str("--------------\n");
        
        for item in &self.items {
            summary.push_str(&format!(
                "  {} x {} = {:.2}€\n",
                item.quantity,
                item.product.name,
                item.subtotal()
            ));
        }
        
        summary.push_str("--------------\n");
        summary.push_str(&format!("Subtotal: {:.2}€\n", self.subtotal()));
        summary.push_str(&format!("Tax ({}%): {:.2}€\n", (pricing::TAX * 100.0) as u32, self.total_tax()));
        summary.push_str(&format!("Total: {:.2}€", self.total()));
        
        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_product(id: u32, name: &str, price: f64) -> Product {
        Product::new(id, name, price)
    }

    #[test]
    fn test_cart_new() {
        let cart = Cart::new();
        assert!(cart.is_empty());
        assert_eq!(cart.item_count(), 0);
    }

    #[test]
    fn test_cart_add() {
        let mut cart = Cart::new();
        let product = create_product(1, "Test", 100.0);
        cart.add(product, 2);
        
        assert!(!cart.is_empty());
        assert_eq!(cart.item_count(), 2);
    }

    #[test]
    fn test_cart_add_same_product() {
        let mut cart = Cart::new();
        let product = create_product(1, "Test", 100.0);
        cart.add(product.clone(), 2);
        cart.add(product, 3);
        
        assert_eq!(cart.items().len(), 1);
        assert_eq!(cart.item_count(), 5);
    }

    #[test]
    fn test_cart_remove() {
        let mut cart = Cart::new();
        let product = create_product(1, "Test", 100.0);
        cart.add(product, 2);
        
        assert!(cart.remove(1));
        assert!(cart.is_empty());
    }

    #[test]
    fn test_cart_subtotal() {
        let mut cart = Cart::new();
        let product = create_product(1, "Test", 100.0);
        cart.add(product, 2);
        
        assert_eq!(cart.subtotal(), 200.0);
    }
}

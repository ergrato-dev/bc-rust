//! Main inventory module

use std::collections::HashMap;
use crate::product::Product;
use crate::transaction::{Transaction, TransactionType};

/// Inventory management system
#[derive(Debug)]
pub struct Inventory {
    products: HashMap<u32, Product>,
    transactions: Vec<Transaction>,
    next_product_id: u32,
    next_transaction_id: u32,
}

impl Inventory {
    /// Creates a new empty inventory
    pub fn new() -> Self {
        Self {
            products: HashMap::new(),
            transactions: Vec::new(),
            next_product_id: 1,
            next_transaction_id: 1,
        }
    }

    // ========== Product CRUD ==========

    /// Adds a new product and returns its ID
    pub fn add_product(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        price: f64,
        category: impl Into<String>,
        initial_stock: u32,
    ) -> u32 {
        todo!("Use next_product_id; insert the product; if initial_stock > 0 register an Entry with the note \"Initial stock\"")
    }

    /// Gets a product by ID
    pub fn get_product(&self, id: u32) -> Option<&Product> {
        todo!("get()")
    }

    /// Gets a mutable product by ID
    pub fn get_product_mut(&mut self, id: u32) -> Option<&mut Product> {
        todo!("get_mut()")
    }

    /// Updates the price of a product
    pub fn update_price(&mut self, id: u32, new_price: f64) -> bool {
        todo!("Return whether the product exists")
    }

    /// Deletes a product
    pub fn delete_product(&mut self, id: u32) -> Option<Product> {
        todo!("remove()")
    }

    /// Returns all products
    pub fn list_products(&self) -> Vec<&Product> {
        todo!("values() and collect()")
    }

    /// Returns products sorted by name
    pub fn products_sorted_by_name(&self) -> Vec<&Product> {
        todo!("Sort references, ignoring case")
    }

    // ========== Searches ==========

    /// Searches products by name (partial match)
    pub fn search_by_name(&self, text: &str) -> Vec<&Product> {
        todo!("Partial match, ignoring case")
    }

    /// Searches products by exact category
    pub fn search_by_category(&self, category: &str) -> Vec<&Product> {
        todo!("Exact match")
    }

    /// Searches products with low stock
    pub fn low_stock_products(&self, threshold: u32) -> Vec<&Product> {
        todo!("Reuse Product::low_stock()")
    }

    /// Searches products without stock
    pub fn out_of_stock_products(&self) -> Vec<&Product> {
        todo!("stock == 0")
    }

    // ========== Categories ==========

    /// Gets all unique categories
    pub fn categories(&self) -> Vec<String> {
        todo!("Collect, sort() and dedup()")
    }

    /// Counts products by category
    pub fn count_by_category(&self) -> HashMap<String, usize> {
        todo!("Entry API")
    }

    // ========== Stock Transactions ==========

    /// Registers a stock entry
    pub fn stock_entry(&mut self, product_id: u32, quantity: u32, note: &str) -> bool {
        todo!("Update the stock and register the transaction; false if the product does not exist")
    }

    /// Registers a stock exit
    pub fn stock_exit(&mut self, product_id: u32, quantity: u32, note: &str) -> bool {
        todo!("Like stock_entry(), but false also if there is not enough stock")
    }

    /// Registers an internal transaction
    fn register_transaction(
        &mut self,
        product_id: u32,
        transaction_type: TransactionType,
        quantity: u32,
        note: &str,
    ) {
        let id = self.next_transaction_id;
        self.next_transaction_id += 1;

        let date = get_current_date();
        let mut transaction = Transaction::new(id, product_id, transaction_type, quantity, date);
        if !note.is_empty() {
            transaction = transaction.with_note(note);
        }
        self.transactions.push(transaction);
    }

    /// Gets the transaction history
    pub fn transaction_history(&self) -> &[Transaction] {
        &self.transactions
    }

    /// Gets transactions for a specific product
    pub fn product_transactions(&self, product_id: u32) -> Vec<&Transaction> {
        todo!("Filter by product_id")
    }

    // ========== Statistics ==========

    /// Total number of products
    pub fn total_products(&self) -> usize {
        self.products.len()
    }

    /// Total units in stock
    pub fn total_units(&self) -> u32 {
        todo!("Sum of the stock")
    }

    /// Total inventory value
    pub fn total_value(&self) -> f64 {
        todo!("Sum of inventory_value()")
    }

    /// Average product price
    pub fn average_price(&self) -> f64 {
        todo!("0.0 if there are no products")
    }

    /// Most expensive product
    pub fn most_expensive_product(&self) -> Option<&Product> {
        todo!("max_by() with total_cmp()")
    }

    /// Cheapest product
    pub fn cheapest_product(&self) -> Option<&Product> {
        todo!("min_by() with total_cmp()")
    }

    /// Top N products by inventory value
    pub fn top_products_by_value(&self, n: usize) -> Vec<&Product> {
        todo!("Sort from highest to lowest value and take(n)")
    }

    /// Value by category
    pub fn value_by_category(&self) -> HashMap<String, f64> {
        todo!("Entry API with inventory_value()")
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

/// Gets the current date as string (simplified)
fn get_current_date() -> String {
    // In a real project we would use the time crate (week 07)
    "2025-01-15".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_inventory() -> Inventory {
        let mut inv = Inventory::new();
        inv.add_product("Laptop", "15\" Laptop", 999.99, "Electronics", 10);
        inv.add_product("Mouse", "Wireless mouse", 29.99, "Electronics", 50);
        inv.add_product("Chair", "Ergonomic chair", 199.99, "Furniture", 5);
        inv
    }

    #[test]
    fn test_add_product() {
        let mut inv = Inventory::new();
        let id = inv.add_product("Test", "Desc", 10.0, "Cat", 5);
        assert_eq!(id, 1);
        assert!(inv.get_product(1).is_some());
    }

    #[test]
    fn test_delete_product() {
        let mut inv = create_test_inventory();
        let deleted = inv.delete_product(1);
        assert!(deleted.is_some());
        assert!(inv.get_product(1).is_none());
    }

    #[test]
    fn test_search_by_name() {
        let inv = create_test_inventory();
        let results = inv.search_by_name("lap");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Laptop");
    }

    #[test]
    fn test_search_by_category() {
        let inv = create_test_inventory();
        let results = inv.search_by_category("Electronics");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_categories() {
        let inv = create_test_inventory();
        let cats = inv.categories();
        assert_eq!(cats.len(), 2);
        assert!(cats.contains(&"Electronics".to_string()));
        assert!(cats.contains(&"Furniture".to_string()));
    }

    #[test]
    fn test_stock_entry() {
        let mut inv = create_test_inventory();
        let stock_before = inv.get_product(1).unwrap().stock;
        
        assert!(inv.stock_entry(1, 5, "Restocking"));
        
        let stock_after = inv.get_product(1).unwrap().stock;
        assert_eq!(stock_after, stock_before + 5);
    }

    #[test]
    fn test_stock_exit_success() {
        let mut inv = create_test_inventory();
        let stock_before = inv.get_product(1).unwrap().stock;
        
        assert!(inv.stock_exit(1, 3, "Sale"));
        
        let stock_after = inv.get_product(1).unwrap().stock;
        assert_eq!(stock_after, stock_before - 3);
    }

    #[test]
    fn test_stock_exit_insufficient() {
        let mut inv = create_test_inventory();
        let stock_before = inv.get_product(1).unwrap().stock;
        
        assert!(!inv.stock_exit(1, 100, "Large sale"));
        
        let stock_after = inv.get_product(1).unwrap().stock;
        assert_eq!(stock_after, stock_before); // No change
    }

    #[test]
    fn test_transaction_history() {
        let mut inv = Inventory::new();
        inv.add_product("Test", "Desc", 10.0, "Cat", 10);
        inv.stock_entry(1, 5, "Entry");
        inv.stock_exit(1, 3, "Exit");
        
        let history = inv.transaction_history();
        // 1 initial entry + 1 entry + 1 exit = 3
        assert_eq!(history.len(), 3);
    }

    #[test]
    fn test_total_value() {
        let inv = create_test_inventory();
        // Laptop: 999.99 * 10 = 9999.90
        // Mouse: 29.99 * 50 = 1499.50
        // Chair: 199.99 * 5 = 999.95
        // Total: 12499.35
        let value = inv.total_value();
        assert!((value - 12499.35).abs() < 0.01);
    }

    #[test]
    fn test_most_expensive_product() {
        let inv = create_test_inventory();
        let most_expensive = inv.most_expensive_product().unwrap();
        assert_eq!(most_expensive.name, "Laptop");
    }

    #[test]
    fn test_top_products_by_value() {
        let inv = create_test_inventory();
        let top = inv.top_products_by_value(2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].name, "Laptop"); // Highest value: 9999.90
    }

    #[test]
    fn test_low_stock_products() {
        let inv = create_test_inventory();
        let low = inv.low_stock_products(10);
        assert_eq!(low.len(), 1); // Only Chair (5 units)
    }

    #[test]
    fn test_update_price_and_average() {
        let mut inv = Inventory::new();
        assert_eq!(inv.average_price(), 0.0);
        let id = inv.add_product("A", "", 10.0, "X", 1);
        inv.add_product("B", "", 20.0, "Y", 0);

        assert!(inv.update_price(id, 40.0));
        assert!(!inv.update_price(999, 1.0));
        assert_eq!(inv.average_price(), 30.0);
        assert_eq!(inv.cheapest_product().unwrap().name, "B");
        assert_eq!(inv.out_of_stock_products().len(), 1);
    }

    #[test]
    fn test_groups_and_order() {
        let inv = create_test_inventory();
        assert_eq!(inv.products_sorted_by_name()[0].name, "Chair");
        assert_eq!(inv.count_by_category()["Electronics"], 2);
        assert!((inv.value_by_category()["Furniture"] - 999.95).abs() < 0.01);
        assert_eq!(inv.total_units(), 65);
        assert_eq!(inv.product_transactions(1).len(), 1);
    }
}

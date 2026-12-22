//! Report generation module

use crate::inventory::Inventory;

/// Report generator for the inventory
pub struct ReportGenerator<'a> {
    inventory: &'a Inventory,
}

impl<'a> ReportGenerator<'a> {
    /// Creates a new report generator
    pub fn new(inventory: &'a Inventory) -> Self {
        Self { inventory }
    }

    /// Generates a summary report of the inventory
    pub fn summary_report(&self) -> String {
        let mut report = String::new();

        report.push_str("╔══════════════════════════════════════════════════════╗\n");
        report.push_str("║         📊 INVENTORY REPORT                          ║\n");
        report.push_str("╠══════════════════════════════════════════════════════╣\n");

        // General statistics
        report.push_str(&format!(
            "║ Total products:      {:>10}                     ║\n",
            self.inventory.total_products()
        ));
        report.push_str(&format!(
            "║ Total units:         {:>10}                     ║\n",
            self.inventory.total_units()
        ));
        report.push_str(&format!(
            "║ Total value:         ${:>9.2}                     ║\n",
            self.inventory.total_value()
        ));
        report.push_str(&format!(
            "║ Average price:       ${:>9.2}                     ║\n",
            self.inventory.average_price()
        ));

        report.push_str("╚══════════════════════════════════════════════════════╝\n");

        report
    }

    /// Generates a report of products by category
    pub fn category_report(&self) -> String {
        todo!("For each category: name, number of products, value, and one line per product")
    }

    /// Generates a stock alerts report
    pub fn alerts_report(&self, low_threshold: u32) -> String {
        todo!("Header \"STOCK ALERTS\", products without stock, products below the threshold, or a message if there are none")
    }

    /// Generates a top products by value report
    pub fn top_value_report(&self, n: usize) -> String {
        todo!("One numbered line per product of top_products_by_value(n)")
    }

    /// Generates a transaction history report
    pub fn transactions_report(&self) -> String {
        let mut report = String::new();

        report.push_str("\n📋 TRANSACTION HISTORY\n");
        report.push_str("─".repeat(50).as_str());
        report.push('\n');

        let transactions = self.inventory.transaction_history();

        if transactions.is_empty() {
            report.push_str("\nNo transactions recorded.\n");
        } else {
            for transaction in transactions.iter().rev().take(10) {
                let product_name = self.inventory
                    .get_product(transaction.product_id)
                    .map(|p| p.name.as_str())
                    .unwrap_or("Deleted product");

                report.push_str(&format!(
                    "\n   {} | {} {} units of {}\n",
                    transaction.date,
                    transaction.transaction_type,
                    transaction.quantity,
                    product_name
                ));

                if let Some(note) = &transaction.note {
                    report.push_str(&format!("      📝 {}\n", note));
                }
            }

            if transactions.len() > 10 {
                report.push_str(&format!(
                    "\n   ... and {} more transactions\n",
                    transactions.len() - 10
                ));
            }
        }

        report
    }

    /// Generates a full report
    pub fn full_report(&self) -> String {
        let mut report = String::new();

        report.push_str(&self.summary_report());
        report.push_str(&self.category_report());
        report.push_str(&self.alerts_report(10));
        report.push_str(&self.top_value_report(5));
        report.push_str(&self.transactions_report());

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_inventory() -> Inventory {
        let mut inv = Inventory::new();
        inv.add_product("Laptop", "Portable", 999.99, "Electronics", 10);
        inv.add_product("Mouse", "Wireless", 29.99, "Electronics", 50);
        inv.add_product("Chair", "Ergonomic", 199.99, "Furniture", 3);
        inv
    }

    #[test]
    fn test_summary_report() {
        let inv = create_test_inventory();
        let generator = ReportGenerator::new(&inv);
        let report = generator.summary_report();
        
        assert!(report.contains("INVENTORY REPORT"));
        assert!(report.contains("Total products"));
    }

    #[test]
    fn test_category_report() {
        let inv = create_test_inventory();
        let generator = ReportGenerator::new(&inv);
        let report = generator.category_report();
        
        assert!(report.contains("Electronics"));
        assert!(report.contains("Furniture"));
    }

    #[test]
    fn test_alerts_report() {
        let inv = create_test_inventory();
        let generator = ReportGenerator::new(&inv);
        let report = generator.alerts_report(5);
        
        assert!(report.contains("STOCK ALERTS"));
        assert!(report.contains("Chair")); // Stock = 3 < 5
    }

    #[test]
    fn test_top_value_report() {
        let inv = create_test_inventory();
        let report = ReportGenerator::new(&inv).top_value_report(1);

        assert!(report.contains("Laptop"));
        assert!(!report.contains("Mouse"));
    }
}

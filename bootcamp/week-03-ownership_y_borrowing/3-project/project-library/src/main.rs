// Project: Library System
// ================================
// A lent book MOVES from one collection to another, just like ownership.
//
// - Available books: Vec<String>            (titles)
// - Loaned books:    Vec<(String, String)>  (title, user)

/// Adds a book to the collection (takes ownership of the title).
fn add_book(available: &mut Vec<String>, title: String) {
    available.push(title);
}

/// Prints the available books (read only).
fn print_available(available: &[String]) {
    println!("📖 Available books ({}):", available.len());
    for title in available {
        println!("   - {title}");
    }
}

/// Prints the loaned books and who has them (read only).
fn print_loaned(loaned: &[(String, String)]) {
    println!("🔄 Loaned books ({}):", loaned.len());
    for loan in loaned {
        println!("   - {} (with {})", loan.0, loan.1);
    }
}

/// Checks if a book is available.
fn is_available(available: &[String], title: &str) -> bool {
    for book in available {
        if book == title {
            return true;
        }
    }
    false
}

/// Loans a book: MOVES it from `available` to `loaned`.
/// Returns `false` if the book is not available.
fn loan_book(
    available: &mut Vec<String>,
    loaned: &mut Vec<(String, String)>,
    title: &str,
    user: &str,
) -> bool {
    for i in 0..available.len() {
        if available[i] == title {
            let book = available.remove(i); // the Vec gives us ownership
            loaned.push((book, user.to_string())); // and we give it away
            return true;
        }
    }
    false
}

/// Returns a book: MOVES it back from `loaned` to `available`.
/// Returns `false` if the book was not loaned.
fn return_book(
    available: &mut Vec<String>,
    loaned: &mut Vec<(String, String)>,
    title: &str,
) -> bool {
    for i in 0..loaned.len() {
        if loaned[i].0 == title {
            let (book, _user) = loaned.remove(i);
            available.push(book);
            return true;
        }
    }
    false
}

/// Counts the books a user has on loan.
fn count_loans_of(loaned: &[(String, String)], user: &str) -> usize {
    let mut count = 0;
    for loan in loaned {
        if loan.1 == user {
            count += 1;
        }
    }
    count
}

fn main() {
    println!("=== Library System ===\n");

    let mut available: Vec<String> = Vec::new();
    let mut loaned: Vec<(String, String)> = Vec::new();

    let title = String::from("The Rust Programming Language");
    add_book(&mut available, title);
    // `title` is no longer valid here: it moved into the library
    add_book(&mut available, String::from("The C Programming Language"));
    add_book(&mut available, String::from("The Linux Command Line"));
    print_available(&available);

    println!("\nLoaning 'The Rust Programming Language' to Ana...");
    let ok = loan_book(
        &mut available,
        &mut loaned,
        "The Rust Programming Language",
        "Ana",
    );
    println!("   Loaned: {ok}");
    print_available(&available);
    print_loaned(&loaned);
    println!("   Ana has {} book(s)", count_loans_of(&loaned, "Ana"));

    println!("\nLoaning the same book to Carlos...");
    let ok = loan_book(
        &mut available,
        &mut loaned,
        "The Rust Programming Language",
        "Carlos",
    );
    println!("   Loaned: {ok}");

    println!("\nAna returns the book...");
    let ok = return_book(&mut available, &mut loaned, "The Rust Programming Language");
    println!("   Returned: {ok}");
    println!(
        "   Available again: {}",
        is_available(&available, "The Rust Programming Language")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_library() -> Vec<String> {
        vec![
            String::from("Book A"),
            String::from("Book B"),
            String::from("Book C"),
        ]
    }

    #[test]
    fn test_add_book() {
        let mut available = Vec::new();
        add_book(&mut available, String::from("Book A"));
        assert_eq!(available, ["Book A"]);
    }

    #[test]
    fn test_loan_moves_book() {
        let mut available = create_test_library();
        let mut loaned = Vec::new();

        assert!(loan_book(&mut available, &mut loaned, "Book A", "Ana"));
        assert!(!is_available(&available, "Book A"));
        assert_eq!(available.len(), 2);
        assert_eq!(loaned, [(String::from("Book A"), String::from("Ana"))]);
    }

    #[test]
    fn test_loan_unavailable_book() {
        let mut available = create_test_library();
        let mut loaned = Vec::new();
        loan_book(&mut available, &mut loaned, "Book A", "Ana");

        assert!(!loan_book(&mut available, &mut loaned, "Book A", "Carlos"));
        assert!(!loan_book(&mut available, &mut loaned, "Missing", "Carlos"));
        assert_eq!(loaned.len(), 1);
    }

    #[test]
    fn test_return_book() {
        let mut available = create_test_library();
        let mut loaned = Vec::new();
        loan_book(&mut available, &mut loaned, "Book A", "Ana");

        assert!(return_book(&mut available, &mut loaned, "Book A"));
        assert!(is_available(&available, "Book A"));
        assert!(loaned.is_empty());
    }

    #[test]
    fn test_return_book_not_loaned() {
        let mut available = create_test_library();
        let mut loaned = Vec::new();
        assert!(!return_book(&mut available, &mut loaned, "Book A"));
        assert_eq!(available.len(), 3);
    }

    #[test]
    fn test_count_loans_of() {
        let mut available = create_test_library();
        let mut loaned = Vec::new();
        loan_book(&mut available, &mut loaned, "Book A", "Ana");
        loan_book(&mut available, &mut loaned, "Book B", "Ana");

        assert_eq!(count_loans_of(&loaned, "Ana"), 2);
        assert_eq!(count_loans_of(&loaned, "Carlos"), 0);
    }
}

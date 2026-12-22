// Practice 03: Borrow Checker
// ============================
// Learn to resolve borrow checker errors

fn main() {
    println!("=== Practice 03: Borrow Checker ===\n");
    
    exercise1_reorganize();
    exercise1_copy();
    exercise2();
    exercise3();
    exercise4();
}

// Exercise 1A: Reorganize code
fn exercise1_reorganize() {
    println!("--- Exercise 1A: Reorganize ---");
    
    let mut numbers = vec![1, 2, 3, 4, 5];
    
    // TODO: This version does not compile. Uncomment it, read the error
    // and reorder the lines so that the borrow ends before push().
    // let first = &numbers[0];
    // numbers.push(6);
    // println!("  First: {}", first);
    numbers.push(6); // <- delete this line when you uncomment the block
    
    println!("  Vector: {:?}", numbers);
    println!();
}

// Exercise 1B: Copy the value
fn exercise1_copy() {
    println!("--- Exercise 1B: Copy ---");
    
    let mut numbers = vec![1, 2, 3, 4, 5];
    
    // TODO: Same goal, but store the VALUE instead of a reference,
    // so push() can go before println!. (Do you need clone() for an i32?)
    // let first = ...;
    
    numbers.push(6);
    
    // println!("  First (copied): {}", first);
    println!("  Vector: {:?}", numbers);
    println!();
}

// Exercise 2: Conflicting Borrows
fn exercise2() {
    println!("--- Exercise 2: Conflicting Borrows ---");
    
    let mut text = String::from("Hello");
    
    // TODO: Uncomment and reorganize to compile. The goal is to print
    // the original text AND then modify it.
    // let r1 = &text;
    // let r2 = &text;
    // let r3 = &mut text;  // ERROR: conflict
    // println!("  Immutable refs: {}, {}", r1, r2);
    // r3.push_str(" world");
    // println!("  Mutable ref: {}", r3);
    text.push('!'); // <- delete this line when you uncomment the block
    
    println!("  Text: {}", text);
    println!();
}

// Exercise 3: Return ownership instead of reference
// This function CANNOT return &String to a local variable
fn create_message() -> String {
    todo!("Return \"Hello from the function\" as an owned String")
}

fn exercise3() {
    println!("--- Exercise 3: Return Ownership ---");
    
    let message = create_message();
    println!("  Message: {}", message);
    println!();
}

// Exercise 4: Lifetime Analysis (NLL)
fn exercise4() {
    println!("--- Exercise 4: Non-Lexical Lifetimes ---");
    
    let mut s = String::from("hello");
    
    let r1 = &s;           // Where does this borrow end?
    println!("  r1: {}", r1);
    
    let r2 = &s;           // And this one?
    let r3 = &s;
    println!("  r2: {}, r3: {}", r2, r3);
    
    let r4 = &mut s;       // TODO: Why does this compile? Write your answer here
    r4.push_str("!");
    println!("  r4: {}", r4);
    
    println!("  Final: {}", s);
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_message() {
        let msg = create_message();
        assert_eq!(msg, "Hello from the function");
    }
    
    #[test]
    fn test_nll_allows_sequential() {
        let mut s = String::from("test");
        
        let r1 = &s;
        let _ = r1.len(); // Use r1
        // r1 is no longer used
        
        let r2 = &mut s; // OK thanks to NLL
        r2.push('!');
        
        assert_eq!(s, "test!");
    }
}

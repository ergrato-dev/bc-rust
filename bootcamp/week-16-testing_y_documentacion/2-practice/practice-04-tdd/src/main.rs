//! Practica 04: Test-Driven Development
//!
//! Implementa una Pila (Stack) usando TDD.

fn main() {
    println!("=== Practica 04: TDD ===\n");

    let mut stack: Stack<i32> = Stack::new();
    println!("Stack vacia: {}", stack.is_empty());

    stack.push(10);
    stack.push(20);
    stack.push(30);

    println!("Despues de push 10, 20, 30:");
    println!("  len: {}", stack.len());
    println!("  peek: {:?}", stack.peek());

    println!("Pop: {:?}", stack.pop());
    println!("Pop: {:?}", stack.pop());

    println!("len despues de 2 pops: {}", stack.len());
}

/// Una pila generica (LIFO - Last In First Out).
///
/// # Example
///
/// ```ignore
/// let mut stack = Stack::new();
/// stack.push(1);
/// stack.push(2);
/// assert_eq!(stack.pop(), Some(2));
/// assert_eq!(stack.pop(), Some(1));
/// ```
#[derive(Debug)]
pub struct Stack<T> {
    elements: Vec<T>,
}

impl<T> Stack<T> {
    /// Crea una pila vacia.
    pub fn new() -> Self {
        todo!("Test 1")
    }

    /// Agrega un elemento al tope.
    pub fn push(&mut self, item: T) {
        todo!("Test 2")
    }

    /// Quita y retorna el elemento del tope.
    pub fn pop(&mut self) -> Option<T> {
        todo!("Test 3")
    }

    /// Retorna referencia al tope sin quitarlo.
    pub fn peek(&self) -> Option<&T> {
        todo!("Test 5")
    }

    /// Verifica si la pila esta vacia.
    pub fn is_empty(&self) -> bool {
        todo!("Test 1")
    }

    /// Retorna la cantidad de elementos.
    pub fn len(&self) -> usize {
        todo!("Test 2")
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================
// TESTS (uno a la vez, en orden)
// ============================================

#[cfg(test)]
mod tests {
    use super::*;

    // Test 1: escrito como ejemplo. Ejecutalo, mira como falla (RED) e
    // implementa solo new() e is_empty() hasta que pase (GREEN)
    #[test]
    fn test_new_stack_is_empty() {
        let stack: Stack<i32> = Stack::new();
        assert!(stack.is_empty());
    }

    // Test 2
    #[test]
    fn test_push_increments_len() {
        todo!("Tras un push, len es 1 y la pila no esta vacia")
    }

    // Test 3
    #[test]
    fn test_pop_returns_last_pushed() {
        todo!("Con tres elementos, pop los devuelve en orden inverso")
    }

    // Test 4
    #[test]
    fn test_pop_empty_stack() {
        todo!("Que devuelve pop en una pila vacia?")
    }

    // Test 5
    #[test]
    fn test_peek_does_not_consume() {
        todo!("Dos peek seguidos devuelven lo mismo y len no cambia")
    }

    // Test 6
    #[test]
    fn test_peek_empty_stack() {
        todo!("Que devuelve peek en una pila vacia?")
    }

    // Test 7
    #[test]
    fn test_stack_of_strings() {
        todo!("La pila es generica: repite un caso con String")
    }
}

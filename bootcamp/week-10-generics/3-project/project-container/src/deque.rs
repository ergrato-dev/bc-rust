//! Generic Deque (Double-Ended Queue)
//!
//! Allows inserting and removing elements from both ends.
//!
//! # Example
//!
//! ```
//! use project_container::Deque;
//!
//! let mut deque = Deque::new();
//! deque.push_front(1);
//! deque.push_back(2);
//! assert_eq!(deque.pop_front(), Some(1));
//! ```

use std::collections::VecDeque;
use std::fmt::Debug;

/// Generic double-ended queue.
///
/// Supports efficient operations at both ends.
pub struct Deque<T> {
    elements: VecDeque<T>,
}

impl<T> Deque<T> {
    /// Creates a new empty deque.
    pub fn new() -> Self {
        Deque {
            elements: VecDeque::new(),
        }
    }

    /// Adds an element to the front of the deque.
    pub fn push_front(&mut self, value: T) {
        todo!("See Queue: VecDeque already works at both ends")
    }

    /// Adds an element to the back of the deque.
    pub fn push_back(&mut self, value: T) {
        todo!("Add at the back")
    }

    /// Removes and returns the front element.
    pub fn pop_front(&mut self) -> Option<T> {
        todo!("Remove from the front")
    }

    /// Removes and returns the back element.
    pub fn pop_back(&mut self) -> Option<T> {
        todo!("Remove from the back")
    }

    /// Returns a reference to the front element.
    pub fn front(&self) -> Option<&T> {
        todo!("Reference to the first element")
    }

    /// Returns a reference to the back element.
    pub fn back(&self) -> Option<&T> {
        todo!("Reference to the last element")
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        todo!("Number of elements")
    }

    /// Checks if the deque is empty.
    pub fn is_empty(&self) -> bool {
        todo!("true if there are no elements")
    }
}

impl<T> Default for Deque<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Debug> Debug for Deque<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("See Queue: f.debug_struct()")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let deque: Deque<i32> = Deque::new();
        assert!(deque.is_empty());
    }

    #[test]
    fn test_push_pop_front() {
        let mut deque = Deque::new();
        deque.push_front(1);
        deque.push_front(2);
        deque.push_front(3);

        assert_eq!(deque.pop_front(), Some(3));
        assert_eq!(deque.pop_front(), Some(2));
        assert_eq!(deque.pop_front(), Some(1));
    }

    #[test]
    fn test_push_pop_back() {
        let mut deque = Deque::new();
        deque.push_back(1);
        deque.push_back(2);
        deque.push_back(3);

        assert_eq!(deque.pop_back(), Some(3));
        assert_eq!(deque.pop_back(), Some(2));
        assert_eq!(deque.pop_back(), Some(1));
    }

    #[test]
    fn test_mixed_operations() {
        let mut deque = Deque::new();
        deque.push_back(2);
        deque.push_front(1);
        deque.push_back(3);

        // Deque: [1, 2, 3]
        assert_eq!(deque.front(), Some(&1));
        assert_eq!(deque.back(), Some(&3));

        assert_eq!(deque.pop_front(), Some(1));
        assert_eq!(deque.pop_back(), Some(3));
        assert_eq!(deque.pop_front(), Some(2));
    }

    #[test]
    fn test_front_back() {
        let mut deque = Deque::new();
        assert_eq!(deque.front(), None);
        assert_eq!(deque.back(), None);

        deque.push_back(1);
        assert_eq!(deque.front(), Some(&1));
        assert_eq!(deque.back(), Some(&1));

        deque.push_back(2);
        assert_eq!(deque.front(), Some(&1));
        assert_eq!(deque.back(), Some(&2));
    }

    #[test]
    fn test_len() {
        let mut deque = Deque::new();
        assert_eq!(deque.len(), 0);

        deque.push_front(1);
        deque.push_back(2);
        assert_eq!(deque.len(), 2);

        deque.pop_front();
        assert_eq!(deque.len(), 1);
    }

    #[test]
    fn test_default() {
        let deque: Deque<char> = Deque::default();
        assert!(deque.is_empty());
    }
}

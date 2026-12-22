//! # Generic Containers Library
//!
//! This library provides reusable generic data structures
//! for different use cases.
//!
//! ## Available Containers
//!
//! - [`Queue`] - FIFO (First In, First Out) Queue
//! - [`Deque`] - Double-ended Queue
//! - [`Bounded`] - Fixed capacity container
//! - [`Cache`] - Simplified LRU Cache

pub mod cache;
pub mod queue;
pub mod deque;
pub mod bounded;

pub use cache::Cache;
pub use queue::Queue;
pub use deque::Deque;
pub use bounded::Bounded;

//! # Spell Checker Crate
//! 
//! A comprehensive spell checker implementation in Rust with the following features:
//! - Basic dictionary-based spell checking using HashMap
//! - Unicode text processing support
//! - Bloom filter for memory optimization
//! - Fuzzy matching for word suggestions
//! - High-performance implementation with benchmarking
//! 
//! ## Quick Start
//! 
//! ```rust
//! use spell_checker::{SpellChecker, SpellCheckerBuilder};
//! 
//! let mut checker = SpellCheckerBuilder::new()
//!     .add_word("hello")
//!     .add_word("world")
//!     .build();
//! 
//! assert!(checker.is_correct("hello"));
//! assert!(!checker.is_correct("helo"));
//! 
//! let suggestions = checker.suggestions("helo", 3);
//! println!("Suggestions: {:?}", suggestions);
//! ```

pub mod dictionary;
pub mod bloom_filter;
pub mod fuzzy_matcher;
pub mod spell_checker;
pub mod errors;

pub use dictionary::Dictionary;
pub use spell_checker::{SpellChecker, SpellCheckerBuilder};
pub use errors::SpellCheckerError;

/// Result type for spell checker operations
pub type Result<T> = std::result::Result<T, SpellCheckerError>;

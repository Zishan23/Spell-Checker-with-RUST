//! Error types for the spell checker crate

use std::fmt;

/// Errors that can occur during spell checking operations
#[derive(Debug, Clone, PartialEq)]
pub enum SpellCheckerError {
    /// Error when a word cannot be processed
    WordProcessingError(String),
    /// Error when dictionary operations fail
    DictionaryError(String),
    /// Error when bloom filter operations fail
    BloomFilterError(String),
    /// Error when fuzzy matching fails
    FuzzyMatchingError(String),
    /// General I/O error
    IoError(String),
}

impl fmt::Display for SpellCheckerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpellCheckerError::WordProcessingError(msg) => {
                write!(f, "Word processing error: {}", msg)
            }
            SpellCheckerError::DictionaryError(msg) => {
                write!(f, "Dictionary error: {}", msg)
            }
            SpellCheckerError::BloomFilterError(msg) => {
                write!(f, "Bloom filter error: {}", msg)
            }
            SpellCheckerError::FuzzyMatchingError(msg) => {
                write!(f, "Fuzzy matching error: {}", msg)
            }
            SpellCheckerError::IoError(msg) => {
                write!(f, "I/O error: {}", msg)
            }
        }
    }
}

impl std::error::Error for SpellCheckerError {}

impl From<std::io::Error> for SpellCheckerError {
    fn from(err: std::io::Error) -> Self {
        SpellCheckerError::IoError(err.to_string())
    }
}

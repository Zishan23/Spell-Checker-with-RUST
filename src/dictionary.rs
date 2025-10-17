//! Dictionary implementation for storing and managing word lists

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use unicode_segmentation::UnicodeSegmentation;
use crate::errors::{SpellCheckerError, Result};

/// A dictionary that stores words and provides lookup functionality
#[derive(Debug, Clone)]
pub struct Dictionary {
    words: HashSet<String>,
    case_sensitive: bool,
}

impl Dictionary {
    /// Create a new empty dictionary
    pub fn new() -> Self {
        Self {
            words: HashSet::new(),
            case_sensitive: false,
        }
    }

    /// Create a new dictionary with case sensitivity setting
    pub fn with_case_sensitivity(case_sensitive: bool) -> Self {
        Self {
            words: HashSet::new(),
            case_sensitive,
        }
    }

    /// Add a word to the dictionary
    pub fn add_word(&mut self, word: &str) -> Result<()> {
        let processed_word = self.process_word(word)?;
        self.words.insert(processed_word);
        Ok(())
    }

    /// Add multiple words to the dictionary
    pub fn add_words<I>(&mut self, words: I) -> Result<()>
    where
        I: IntoIterator<Item = String>,
    {
        for word in words {
            self.add_word(&word)?;
        }
        Ok(())
    }

    /// Load words from a file (one word per line)
    pub fn load_from_file(&mut self, path: &str) -> Result<()> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            let word = line.trim();
            if !word.is_empty() {
                self.add_word(word)?;
            }
        }
        Ok(())
    }

    /// Check if a word exists in the dictionary
    pub fn contains(&self, word: &str) -> Result<bool> {
        let processed_word = self.process_word(word)?;
        Ok(self.words.contains(&processed_word))
    }

    /// Get the number of words in the dictionary
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// Check if the dictionary is empty
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Get all words in the dictionary
    pub fn words(&self) -> &HashSet<String> {
        &self.words
    }

    /// Process a word according to the dictionary's settings
    fn process_word(&self, word: &str) -> Result<String> {
        // Normalize unicode characters
        let normalized = word.nfc().collect::<String>();
        
        // Apply case sensitivity
        let processed = if self.case_sensitive {
            normalized
        } else {
            normalized.to_lowercase()
        };

        // Validate the word contains only letters
        if !processed.chars().all(|c| c.is_alphabetic()) {
            return Err(SpellCheckerError::WordProcessingError(
                format!("Word '{}' contains non-alphabetic characters", word)
            ));
        }

        Ok(processed)
    }

    /// Get words that start with a given prefix
    pub fn words_with_prefix(&self, prefix: &str) -> Result<Vec<String>> {
        let processed_prefix = self.process_word(prefix)?;
        let matching_words: Vec<String> = self.words
            .iter()
            .filter(|word| word.starts_with(&processed_prefix))
            .cloned()
            .collect();
        Ok(matching_words)
    }
}

impl Default for Dictionary {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_contains() {
        let mut dict = Dictionary::new();
        dict.add_word("hello").unwrap();
        dict.add_word("world").unwrap();

        assert!(dict.contains("hello").unwrap());
        assert!(dict.contains("HELLO").unwrap()); // case insensitive
        assert!(!dict.contains("goodbye").unwrap());
    }

    #[test]
    fn test_case_sensitive() {
        let mut dict = Dictionary::with_case_sensitivity(true);
        dict.add_word("Hello").unwrap();

        assert!(dict.contains("Hello").unwrap());
        assert!(!dict.contains("hello").unwrap());
    }

    #[test]
    fn test_invalid_word() {
        let mut dict = Dictionary::new();
        let result = dict.add_word("hello123");
        assert!(result.is_err());
    }
}

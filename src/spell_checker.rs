//! Main spell checker implementation

use unicode_segmentation::UnicodeSegmentation;
use crate::dictionary::Dictionary;
use crate::bloom_filter::BloomFilterDictionary;
use crate::fuzzy_matcher::{FuzzyMatcher, FuzzyAlgorithm};
use crate::errors::{SpellCheckerError, Result};

/// Configuration options for the spell checker
#[derive(Debug, Clone)]
pub struct SpellCheckerConfig {
    pub case_sensitive: bool,
    pub use_bloom_filter: bool,
    pub bloom_filter_expected_words: usize,
    pub bloom_filter_false_positive_rate: f64,
    pub max_suggestions: usize,
    pub fuzzy_algorithms: Vec<FuzzyAlgorithm>,
}

impl Default for SpellCheckerConfig {
    fn default() -> Self {
        Self {
            case_sensitive: false,
            use_bloom_filter: false,
            bloom_filter_expected_words: 10000,
            bloom_filter_false_positive_rate: 0.01,
            max_suggestions: 5,
            fuzzy_algorithms: vec![
                FuzzyAlgorithm::Levenshtein,
                FuzzyAlgorithm::DamerauLevenshtein,
            ],
        }
    }
}

/// Main spell checker struct
#[derive(Debug)]
pub struct SpellChecker {
    dictionary: Dictionary,
    bloom_filter: Option<BloomFilterDictionary>,
    fuzzy_matcher: FuzzyMatcher,
    config: SpellCheckerConfig,
}

impl SpellChecker {
    /// Create a new spell checker with default configuration
    pub fn new() -> Self {
        Self::with_config(SpellCheckerConfig::default())
    }

    /// Create a new spell checker with custom configuration
    pub fn with_config(config: SpellCheckerConfig) -> Self {
        let dictionary = Dictionary::with_case_sensitivity(config.case_sensitive);
        let bloom_filter = if config.use_bloom_filter {
            Some(BloomFilterDictionary::with_fallback(
                config.bloom_filter_expected_words,
                config.bloom_filter_false_positive_rate,
            ))
        } else {
            None
        };
        let fuzzy_matcher = FuzzyMatcher::with_settings(
            config.max_suggestions,
            config.fuzzy_algorithms.clone(),
        );

        Self {
            dictionary,
            bloom_filter,
            fuzzy_matcher,
            config,
        }
    }

    /// Add a word to the dictionary
    pub fn add_word(&mut self, word: &str) -> Result<()> {
        self.dictionary.add_word(word)?;
        
        if let Some(ref mut bf) = self.bloom_filter {
            bf.add_word(word)?;
        }
        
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

    /// Load words from a file
    pub fn load_from_file(&mut self, path: &str) -> Result<()> {
        self.dictionary.load_from_file(path)?;
        
        // Rebuild bloom filter if it exists
        if let Some(ref mut bf) = self.bloom_filter {
            for word in self.dictionary.words() {
                bf.add_word(word)?;
            }
        }
        
        Ok(())
    }

    /// Check if a word is spelled correctly
    pub fn is_correct(&self, word: &str) -> Result<bool> {
        // First check bloom filter if available
        if let Some(ref bf) = self.bloom_filter {
            return Ok(bf.might_contain(word));
        }
        
        // Fall back to dictionary
        self.dictionary.contains(word)
    }

    /// Get suggestions for a misspelled word
    pub fn suggestions(&self, word: &str, max_suggestions: Option<usize>) -> Result<Vec<String>> {
        let max_suggestions = max_suggestions.unwrap_or(self.config.max_suggestions);
        
        // Get all words from dictionary
        let all_words: Vec<String> = self.dictionary.words().iter().cloned().collect();
        
        // Find fuzzy matches
        self.fuzzy_matcher.find_suggestions(word, &all_words, max_suggestions)
    }

    /// Check spelling of a text and return results
    pub fn check_text(&self, text: &str) -> Result<Vec<WordCheck>> {
        let words = self.extract_words(text);
        let mut results = Vec::new();

        for word in words {
            let is_correct = self.is_correct(&word)?;
            let suggestions = if !is_correct {
                self.suggestions(&word, Some(self.config.max_suggestions))?
            } else {
                Vec::new()
            };

            results.push(WordCheck {
                word: word.clone(),
                is_correct,
                suggestions,
            });
        }

        Ok(results)
    }

    /// Extract words from text using unicode segmentation
    fn extract_words(&self, text: &str) -> Vec<String> {
        text.unicode_words()
            .map(|word| word.to_string())
            .collect()
    }

    /// Get the number of words in the dictionary
    pub fn dictionary_size(&self) -> usize {
        self.dictionary.len()
    }

    /// Get configuration
    pub fn config(&self) -> &SpellCheckerConfig {
        &self.config
    }

    /// Get estimated false positive rate (if using bloom filter)
    pub fn estimated_false_positive_rate(&self) -> Option<f64> {
        self.bloom_filter.as_ref().map(|bf| bf.estimated_false_positive_rate())
    }
}

/// Result of checking a single word
#[derive(Debug, Clone, PartialEq)]
pub struct WordCheck {
    pub word: String,
    pub is_correct: bool,
    pub suggestions: Vec<String>,
}

/// Builder for creating spell checkers with a fluent API
#[derive(Debug)]
pub struct SpellCheckerBuilder {
    config: SpellCheckerConfig,
    words: Vec<String>,
}

impl SpellCheckerBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            config: SpellCheckerConfig::default(),
            words: Vec::new(),
        }
    }

    /// Set case sensitivity
    pub fn case_sensitive(mut self, case_sensitive: bool) -> Self {
        self.config.case_sensitive = case_sensitive;
        self
    }

    /// Enable bloom filter
    pub fn with_bloom_filter(mut self, expected_words: usize, false_positive_rate: f64) -> Self {
        self.config.use_bloom_filter = true;
        self.config.bloom_filter_expected_words = expected_words;
        self.config.bloom_filter_false_positive_rate = false_positive_rate;
        self
    }

    /// Set maximum number of suggestions
    pub fn max_suggestions(mut self, max_suggestions: usize) -> Self {
        self.config.max_suggestions = max_suggestions;
        self
    }

    /// Set fuzzy matching algorithms
    pub fn fuzzy_algorithms(mut self, algorithms: Vec<FuzzyAlgorithm>) -> Self {
        self.config.fuzzy_algorithms = algorithms;
        self
    }

    /// Add a word to the dictionary
    pub fn add_word(mut self, word: &str) -> Self {
        self.words.push(word.to_string());
        self
    }

    /// Add multiple words to the dictionary
    pub fn add_words<I>(mut self, words: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.words.extend(words);
        self
    }

    /// Build the spell checker
    pub fn build(mut self) -> Result<SpellChecker> {
        let mut checker = SpellChecker::with_config(self.config);
        
        for word in self.words {
            checker.add_word(&word)?;
        }
        
        Ok(checker)
    }
}

impl Default for SpellCheckerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_spell_checking() {
        let mut checker = SpellChecker::new();
        checker.add_word("hello").unwrap();
        checker.add_word("world").unwrap();

        assert!(checker.is_correct("hello").unwrap());
        assert!(checker.is_correct("world").unwrap());
        assert!(!checker.is_correct("goodbye").unwrap());
    }

    #[test]
    fn test_suggestions() {
        let mut checker = SpellChecker::new();
        checker.add_word("hello").unwrap();
        checker.add_word("help").unwrap();
        checker.add_word("held").unwrap();

        let suggestions = checker.suggestions("helo", None).unwrap();
        assert!(suggestions.len() > 0);
    }

    #[test]
    fn test_text_checking() {
        let mut checker = SpellChecker::new();
        checker.add_word("hello").unwrap();
        checker.add_word("world").unwrap();

        let results = checker.check_text("hello world goodbye").unwrap();
        assert_eq!(results.len(), 3);
        assert!(results[0].is_correct);
        assert!(results[1].is_correct);
        assert!(!results[2].is_correct);
    }

    #[test]
    fn test_builder_pattern() {
        let checker = SpellCheckerBuilder::new()
            .add_word("hello")
            .add_word("world")
            .max_suggestions(3)
            .build()
            .unwrap();

        assert!(checker.is_correct("hello").unwrap());
        assert_eq!(checker.dictionary_size(), 2);
    }
}

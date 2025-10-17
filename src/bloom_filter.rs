//! Bloom filter implementation for memory-efficient dictionary storage

use bit_vec::BitVec;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use crate::errors::{SpellCheckerError, Result};

/// A bloom filter for efficient membership testing
#[derive(Debug, Clone)]
pub struct BloomFilter {
    bit_vec: BitVec,
    hash_count: usize,
    size: usize,
}

impl BloomFilter {
    /// Create a new bloom filter with specified capacity and false positive rate
    /// 
    /// # Arguments
    /// * `expected_items` - Expected number of items to be inserted
    /// * `false_positive_rate` - Desired false positive rate (0.0 to 1.0)
    pub fn new(expected_items: usize, false_positive_rate: f64) -> Self {
        let size = Self::calculate_size(expected_items, false_positive_rate);
        let hash_count = Self::calculate_hash_count(size, expected_items);
        
        Self {
            bit_vec: BitVec::from_elem(size, false),
            hash_count,
            size,
        }
    }

    /// Add an item to the bloom filter
    pub fn insert(&mut self, item: &str) {
        for i in 0..self.hash_count {
            let hash = self.hash(item, i);
            let index = hash % self.size;
            self.bit_vec.set(index, true);
        }
    }

    /// Check if an item might be in the bloom filter
    /// Returns false if definitely not present, true if might be present
    pub fn might_contain(&self, item: &str) -> bool {
        for i in 0..self.hash_count {
            let hash = self.hash(item, i);
            let index = hash % self.size;
            if !self.bit_vec[index] {
                return false;
            }
        }
        true
    }

    /// Get the current false positive rate estimate
    pub fn estimated_false_positive_rate(&self) -> f64 {
        let bits_set = self.bit_vec.iter().filter(|&bit| bit).count();
        let ratio = bits_set as f64 / self.size as f64;
        1.0 - (1.0 - ratio).powi(self.hash_count as i32)
    }

    /// Clear all items from the bloom filter
    pub fn clear(&mut self) {
        self.bit_vec.clear();
    }

    /// Get the number of bits in the filter
    pub fn size(&self) -> usize {
        self.size
    }

    /// Get the number of hash functions used
    pub fn hash_count(&self) -> usize {
        self.hash_count
    }

    /// Calculate the optimal size for the bit vector
    fn calculate_size(expected_items: usize, false_positive_rate: f64) -> usize {
        let ln2 = std::f64::consts::LN_2;
        let ln_fp = false_positive_rate.ln();
        ((-(expected_items as f64) * ln_fp) / (ln2 * ln2)).ceil() as usize
    }

    /// Calculate the optimal number of hash functions
    fn calculate_hash_count(size: usize, expected_items: usize) -> usize {
        let ln2 = std::f64::consts::LN_2;
        ((size as f64 / expected_items as f64) * ln2).ceil() as usize
    }

    /// Generate a hash for the given item and hash function index
    fn hash(&self, item: &str, hash_index: usize) -> usize {
        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        (hash_index as u64).hash(&mut hasher);
        hasher.finish() as usize
    }
}

/// A bloom filter-based dictionary for memory-efficient word storage
#[derive(Debug, Clone)]
pub struct BloomFilterDictionary {
    bloom_filter: BloomFilter,
    fallback_dictionary: Option<crate::dictionary::Dictionary>,
    use_fallback: bool,
}

impl BloomFilterDictionary {
    /// Create a new bloom filter dictionary
    pub fn new(expected_words: usize, false_positive_rate: f64) -> Self {
        Self {
            bloom_filter: BloomFilter::new(expected_words, false_positive_rate),
            fallback_dictionary: None,
            use_fallback: false,
        }
    }

    /// Create a bloom filter dictionary with fallback to regular dictionary
    pub fn with_fallback(expected_words: usize, false_positive_rate: f64) -> Self {
        Self {
            bloom_filter: BloomFilter::new(expected_words, false_positive_rate),
            fallback_dictionary: Some(crate::dictionary::Dictionary::new()),
            use_fallback: true,
        }
    }

    /// Add a word to the bloom filter
    pub fn add_word(&mut self, word: &str) -> Result<()> {
        self.bloom_filter.insert(word);
        
        if let Some(ref mut dict) = self.fallback_dictionary {
            dict.add_word(word)?;
        }
        
        Ok(())
    }

    /// Check if a word might be in the dictionary
    pub fn might_contain(&self, word: &str) -> bool {
        if !self.bloom_filter.might_contain(word) {
            return false;
        }

        // If we have a fallback dictionary, use it for definitive answer
        if let Some(ref dict) = self.fallback_dictionary {
            dict.contains(word).unwrap_or(false)
        } else {
            true // We can only say "might contain" without fallback
        }
    }

    /// Get the estimated false positive rate
    pub fn estimated_false_positive_rate(&self) -> f64 {
        self.bloom_filter.estimated_false_positive_rate()
    }

    /// Get the bloom filter size in bits
    pub fn bloom_filter_size(&self) -> usize {
        self.bloom_filter.size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bloom_filter_basic() {
        let mut bf = BloomFilter::new(100, 0.01);
        bf.insert("hello");
        bf.insert("world");

        assert!(bf.might_contain("hello"));
        assert!(bf.might_contain("world"));
        assert!(!bf.might_contain("goodbye"));
    }

    #[test]
    fn test_bloom_filter_dictionary() {
        let mut bf_dict = BloomFilterDictionary::with_fallback(100, 0.01);
        bf_dict.add_word("hello").unwrap();
        bf_dict.add_word("world").unwrap();

        assert!(bf_dict.might_contain("hello"));
        assert!(bf_dict.might_contain("world"));
        assert!(!bf_dict.might_contain("goodbye"));
    }
}

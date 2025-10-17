//! Fuzzy matching algorithms for word suggestions

use std::collections::HashMap;
use crate::errors::{SpellCheckerError, Result};

/// A fuzzy matcher that provides word suggestions based on various algorithms
#[derive(Debug, Clone)]
pub struct FuzzyMatcher {
    max_distance: usize,
    algorithms: Vec<FuzzyAlgorithm>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FuzzyAlgorithm {
    Levenshtein,
    DamerauLevenshtein,
    JaroWinkler,
    Soundex,
}

impl FuzzyMatcher {
    /// Create a new fuzzy matcher with default settings
    pub fn new() -> Self {
        Self {
            max_distance: 3,
            algorithms: vec![
                FuzzyAlgorithm::Levenshtein,
                FuzzyAlgorithm::DamerauLevenshtein,
            ],
        }
    }

    /// Create a fuzzy matcher with custom settings
    pub fn with_settings(max_distance: usize, algorithms: Vec<FuzzyAlgorithm>) -> Self {
        Self {
            max_distance,
            algorithms,
        }
    }

    /// Find suggestions for a given word from a list of candidates
    pub fn find_suggestions(
        &self,
        word: &str,
        candidates: &[String],
        max_suggestions: usize,
    ) -> Result<Vec<String>> {
        let mut scored_candidates: Vec<(String, f64)> = Vec::new();

        for candidate in candidates {
            let score = self.calculate_similarity(word, candidate)?;
            if score > 0.0 {
                scored_candidates.push((candidate.clone(), score));
            }
        }

        // Sort by score (descending) and take the top suggestions
        scored_candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        scored_candidates.truncate(max_suggestions);

        Ok(scored_candidates.into_iter().map(|(word, _)| word).collect())
    }

    /// Calculate similarity score between two words using multiple algorithms
    fn calculate_similarity(&self, word1: &str, word2: &str) -> Result<f64> {
        let mut total_score = 0.0;
        let mut algorithm_count = 0;

        for &algorithm in &self.algorithms {
            let score = match algorithm {
                FuzzyAlgorithm::Levenshtein => {
                    self.levenshtein_similarity(word1, word2)
                }
                FuzzyAlgorithm::DamerauLevenshtein => {
                    self.damerau_levenshtein_similarity(word1, word2)
                }
                FuzzyAlgorithm::JaroWinkler => {
                    self.jaro_winkler_similarity(word1, word2)
                }
                FuzzyAlgorithm::Soundex => {
                    self.soundex_similarity(word1, word2)
                }
            };
            total_score += score;
            algorithm_count += 1;
        }

        Ok(if algorithm_count > 0 {
            total_score / algorithm_count as f64
        } else {
            0.0
        })
    }

    /// Calculate Levenshtein distance similarity
    fn levenshtein_similarity(&self, word1: &str, word2: &str) -> f64 {
        let distance = self.levenshtein_distance(word1, word2);
        let max_len = word1.len().max(word2.len());
        
        if max_len == 0 {
            1.0
        } else {
            1.0 - (distance as f64 / max_len as f64)
        }
    }

    /// Calculate Damerau-Levenshtein distance similarity
    fn damerau_levenshtein_similarity(&self, word1: &str, word2: &str) -> f64 {
        let distance = self.damerau_levenshtein_distance(word1, word2);
        let max_len = word1.len().max(word2.len());
        
        if max_len == 0 {
            1.0
        } else {
            1.0 - (distance as f64 / max_len as f64)
        }
    }

    /// Calculate Jaro-Winkler similarity
    fn jaro_winkler_similarity(&self, word1: &str, word2: &str) -> f64 {
        let jaro = self.jaro_similarity(word1, word2);
        let winkler = self.winkler_bonus(word1, word2);
        jaro + (0.1 * winkler * (1.0 - jaro))
    }

    /// Calculate Soundex similarity
    fn soundex_similarity(&self, word1: &str, word2: &str) -> f64 {
        let soundex1 = self.soundex(word1);
        let soundex2 = self.soundex(word2);
        
        if soundex1 == soundex2 {
            1.0
        } else {
            0.0
        }
    }

    /// Calculate Levenshtein distance between two strings
    fn levenshtein_distance(&self, word1: &str, word2: &str) -> usize {
        let chars1: Vec<char> = word1.chars().collect();
        let chars2: Vec<char> = word2.chars().collect();
        let len1 = chars1.len();
        let len2 = chars2.len();

        if len1 == 0 {
            return len2;
        }
        if len2 == 0 {
            return len1;
        }

        let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];

        for i in 0..=len1 {
            matrix[i][0] = i;
        }
        for j in 0..=len2 {
            matrix[0][j] = j;
        }

        for i in 1..=len1 {
            for j in 1..=len2 {
                let cost = if chars1[i - 1] == chars2[j - 1] { 0 } else { 1 };
                matrix[i][j] = (matrix[i - 1][j] + 1)
                    .min(matrix[i][j - 1] + 1)
                    .min(matrix[i - 1][j - 1] + cost);
            }
        }

        matrix[len1][len2]
    }

    /// Calculate Damerau-Levenshtein distance
    fn damerau_levenshtein_distance(&self, word1: &str, word2: &str) -> usize {
        let chars1: Vec<char> = word1.chars().collect();
        let chars2: Vec<char> = word2.chars().collect();
        let len1 = chars1.len();
        let len2 = chars2.len();

        if len1 == 0 {
            return len2;
        }
        if len2 == 0 {
            return len1;
        }

        let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];

        for i in 0..=len1 {
            matrix[i][0] = i;
        }
        for j in 0..=len2 {
            matrix[0][j] = j;
        }

        for i in 1..=len1 {
            for j in 1..=len2 {
                let cost = if chars1[i - 1] == chars2[j - 1] { 0 } else { 1 };
                matrix[i][j] = (matrix[i - 1][j] + 1)
                    .min(matrix[i][j - 1] + 1)
                    .min(matrix[i - 1][j - 1] + cost);

                // Check for transposition
                if i > 1 && j > 1 && chars1[i - 1] == chars2[j - 2] && chars1[i - 2] == chars2[j - 1] {
                    matrix[i][j] = matrix[i][j].min(matrix[i - 2][j - 2] + cost);
                }
            }
        }

        matrix[len1][len2]
    }

    /// Calculate Jaro similarity
    fn jaro_similarity(&self, word1: &str, word2: &str) -> f64 {
        let chars1: Vec<char> = word1.chars().collect();
        let chars2: Vec<char> = word2.chars().collect();
        let len1 = chars1.len();
        let len2 = chars2.len();

        if len1 == 0 && len2 == 0 {
            return 1.0;
        }
        if len1 == 0 || len2 == 0 {
            return 0.0;
        }

        let match_window = (len1.max(len2) / 2) - 1;
        let match_window = match_window.max(0);

        let mut matches1 = vec![false; len1];
        let mut matches2 = vec![false; len2];

        let mut matches = 0;
        let mut transpositions = 0;

        // Find matches
        for i in 0..len1 {
            let start = if i >= match_window { i - match_window } else { 0 };
            let end = (i + match_window + 1).min(len2);

            for j in start..end {
                if matches2[j] || chars1[i] != chars2[j] {
                    continue;
                }
                matches1[i] = true;
                matches2[j] = true;
                matches += 1;
                break;
            }
        }

        if matches == 0 {
            return 0.0;
        }

        // Count transpositions
        let mut k = 0;
        for i in 0..len1 {
            if !matches1[i] {
                continue;
            }
            while !matches2[k] {
                k += 1;
            }
            if chars1[i] != chars2[k] {
                transpositions += 1;
            }
            k += 1;
        }

        let jaro = (matches as f64 / len1 as f64
            + matches as f64 / len2 as f64
            + (matches as f64 - transpositions as f64 / 2.0) / matches as f64)
            / 3.0;

        jaro
    }

    /// Calculate Winkler bonus for Jaro-Winkler
    fn winkler_bonus(&self, word1: &str, word2: &str) -> f64 {
        let chars1: Vec<char> = word1.chars().collect();
        let chars2: Vec<char> = word2.chars().collect();
        let min_len = chars1.len().min(chars2.len()).min(4);

        let mut common_prefix = 0;
        for i in 0..min_len {
            if chars1[i] == chars2[i] {
                common_prefix += 1;
            } else {
                break;
            }
        }

        common_prefix as f64
    }

    /// Calculate Soundex code for a word
    fn soundex(&self, word: &str) -> String {
        let chars: Vec<char> = word.to_uppercase().chars().collect();
        if chars.is_empty() {
            return String::new();
        }

        let mut result = String::new();
        result.push(chars[0]);

        let mut prev_code = self.soundex_code(chars[0]);
        let mut code_count = 0;

        for &ch in &chars[1..] {
            let code = self.soundex_code(ch);
            if code != '0' && code != prev_code {
                result.push(code);
                code_count += 1;
                if code_count == 3 {
                    break;
                }
            }
            prev_code = code;
        }

        // Pad with zeros if necessary
        while result.len() < 4 {
            result.push('0');
        }

        result
    }

    /// Get Soundex code for a character
    fn soundex_code(&self, ch: char) -> char {
        match ch {
            'B' | 'F' | 'P' | 'V' => '1',
            'C' | 'G' | 'J' | 'K' | 'Q' | 'S' | 'X' | 'Z' => '2',
            'D' | 'T' => '3',
            'L' => '4',
            'M' | 'N' => '5',
            'R' => '6',
            _ => '0',
        }
    }
}

impl Default for FuzzyMatcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein_distance() {
        let matcher = FuzzyMatcher::new();
        assert_eq!(matcher.levenshtein_distance("hello", "hello"), 0);
        assert_eq!(matcher.levenshtein_distance("hello", "helo"), 1);
        assert_eq!(matcher.levenshtein_distance("hello", "world"), 4);
    }

    #[test]
    fn test_soundex() {
        let matcher = FuzzyMatcher::new();
        assert_eq!(matcher.soundex("Robert"), "R163");
        assert_eq!(matcher.soundex("Rupert"), "R163");
        assert_eq!(matcher.soundex("Rubin"), "R150");
    }

    #[test]
    fn test_find_suggestions() {
        let matcher = FuzzyMatcher::new();
        let candidates = vec![
            "hello".to_string(),
            "world".to_string(),
            "help".to_string(),
            "held".to_string(),
        ];
        
        let suggestions = matcher.find_suggestions("helo", &candidates, 2).unwrap();
        assert!(suggestions.contains(&"hello".to_string()));
        assert!(suggestions.contains(&"help".to_string()));
    }
}

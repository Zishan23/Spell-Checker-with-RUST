# Spell Checker Crate

A comprehensive, high-performance spell checker implementation in Rust with advanced features including fuzzy matching, bloom filters for memory optimization, and Unicode text processing.

## Features

- **Basic Spell Checking**: Fast dictionary-based spell checking using HashMap
- **Unicode Support**: Proper text processing with `unicode-segmentation`
- **Memory Optimization**: Optional bloom filter for large dictionaries
- **Fuzzy Matching**: Multiple algorithms for word suggestions:
  - Levenshtein distance
  - Damerau-Levenshtein distance
  - Jaro-Winkler similarity
  - Soundex phonetic matching
- **High Performance**: Benchmarked and optimized for speed
- **Flexible API**: Builder pattern for easy configuration
- **Comprehensive Testing**: Full test coverage with examples

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
spell-checker = "0.1.0"
```

### Basic Usage

```rust
use spell_checker::{SpellChecker, SpellCheckerBuilder};

// Create a spell checker
let mut checker = SpellCheckerBuilder::new()
    .add_word("hello")
    .add_word("world")
    .build()?;

// Check if a word is correct
assert!(checker.is_correct("hello")?);
assert!(!checker.is_correct("helo")?);

// Get suggestions for misspelled words
let suggestions = checker.suggestions("helo", Some(3))?;
println!("Suggestions: {:?}", suggestions);
```

### Advanced Usage with Bloom Filter

```rust
use spell_checker::{SpellCheckerBuilder, FuzzyAlgorithm};

// Create a memory-efficient spell checker
let mut checker = SpellCheckerBuilder::new()
    .with_bloom_filter(10000, 0.01)  // 10k words, 1% false positive rate
    .fuzzy_algorithms(vec![
        FuzzyAlgorithm::Levenshtein,
        FuzzyAlgorithm::DamerauLevenshtein,
        FuzzyAlgorithm::JaroWinkler,
    ])
    .max_suggestions(5)
    .build()?;

// Load words from a file
checker.load_from_file("dictionary.txt")?;

// Check text
let results = checker.check_text("Hello world! This is a test.")?;
for result in results {
    if !result.is_correct {
        println!("'{}' is misspelled", result.word);
        println!("Suggestions: {:?}", result.suggestions);
    }
}
```

## API Reference

### SpellCheckerBuilder

The main entry point for creating spell checkers with a fluent API:

```rust
let checker = SpellCheckerBuilder::new()
    .case_sensitive(false)                    // Case sensitivity (default: false)
    .with_bloom_filter(1000, 0.01)           // Enable bloom filter
    .max_suggestions(5)                       // Max suggestions per word
    .fuzzy_algorithms(vec![...])              // Fuzzy matching algorithms
    .add_word("word")                         // Add individual words
    .add_words(vec!["word1", "word2"])        // Add multiple words
    .build()?;                                // Build the checker
```

### SpellChecker

Main spell checker struct with methods:

- `is_correct(word: &str) -> Result<bool>`: Check if a word is spelled correctly
- `suggestions(word: &str, max: Option<usize>) -> Result<Vec<String>>`: Get suggestions
- `check_text(text: &str) -> Result<Vec<WordCheck>>`: Check entire text
- `add_word(word: &str) -> Result<()>`: Add a word to the dictionary
- `load_from_file(path: &str) -> Result<()>`: Load words from a file

### Fuzzy Matching Algorithms

- **Levenshtein**: Edit distance algorithm
- **DamerauLevenshtein**: Edit distance with transpositions
- **JaroWinkler**: String similarity with prefix bonus
- **Soundex**: Phonetic matching

## Performance

The crate is designed for high performance:

- **Memory Efficient**: Optional bloom filter reduces memory usage
- **Fast Lookups**: HashMap-based dictionary for O(1) average lookup time
- **Optimized Algorithms**: Efficient fuzzy matching implementations
- **Benchmarked**: Comprehensive benchmarks included

### Benchmarking

Run benchmarks with:

```bash
cargo bench
```

Benchmarks include:
- Basic spell checking performance
- Fuzzy matching algorithm comparison
- Bloom filter vs dictionary performance
- Text processing speed
- Memory usage analysis

## Examples

See the `examples/` directory for complete usage examples:

- `basic_usage.rs`: Basic spell checking and text processing
- More examples coming soon!

## Testing

Run tests with:

```bash
cargo test
```

Run examples with:

```bash
cargo run --example basic_usage
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Unicode text processing powered by `unicode-segmentation`
- Bloom filter implementation using `bit-vec`
- Fuzzy matching algorithms inspired by various sources
- Performance optimizations based on benchmarking results

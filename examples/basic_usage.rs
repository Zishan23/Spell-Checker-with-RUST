//! Basic usage example of the spell checker crate

use spell_checker::{SpellChecker, SpellCheckerBuilder, FuzzyAlgorithm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Basic Spell Checker Example ===\n");

    // Create a spell checker using the builder pattern
    let mut checker = SpellCheckerBuilder::new()
        .add_word("hello")
        .add_word("world")
        .add_word("rust")
        .add_word("programming")
        .add_word("language")
        .add_word("computer")
        .add_word("science")
        .add_word("algorithm")
        .add_word("data")
        .add_word("structure")
        .max_suggestions(5)
        .fuzzy_algorithms(vec![
            FuzzyAlgorithm::Levenshtein,
            FuzzyAlgorithm::DamerauLevenshtein,
            FuzzyAlgorithm::JaroWinkler,
        ])
        .build()?;

    // Test individual words
    println!("Testing individual words:");
    let test_words = vec!["hello", "helo", "world", "wrold", "rust", "rst"];
    
    for word in test_words {
        let is_correct = checker.is_correct(word)?;
        println!("  '{}' is {}correct", word, if is_correct { "" } else { "in" });
        
        if !is_correct {
            let suggestions = checker.suggestions(word, None)?;
            println!("    Suggestions: {:?}", suggestions);
        }
    }

    println!("\n=== Text Processing Example ===");
    
    // Test text processing
    let text = "Hello world! This is a test of the spell cheker. It shuld find errors.";
    println!("Original text: {}", text);
    
    let results = checker.check_text(text)?;
    
    println!("\nSpell check results:");
    for result in results {
        if !result.is_correct {
            println!("  '{}' is misspelled", result.word);
            if !result.suggestions.is_empty() {
                println!("    Suggestions: {:?}", result.suggestions);
            }
        }
    }

    println!("\n=== Bloom Filter Example ===");
    
    // Create a spell checker with bloom filter for memory efficiency
    let mut bloom_checker = SpellCheckerBuilder::new()
        .with_bloom_filter(1000, 0.01)
        .add_word("hello")
        .add_word("world")
        .add_word("rust")
        .build()?;

    println!("Testing with bloom filter:");
    println!("  'hello' is {}correct", if bloom_checker.is_correct("hello")? { "" } else { "in" });
    println!("  'helo' is {}correct", if bloom_checker.is_correct("helo")? { "" } else { "in" });
    
    if let Some(fp_rate) = bloom_checker.estimated_false_positive_rate() {
        println!("  Estimated false positive rate: {:.4}", fp_rate);
    }

    println!("\n=== Performance Information ===");
    println!("Dictionary size: {} words", checker.dictionary_size());
    
    Ok(())
}

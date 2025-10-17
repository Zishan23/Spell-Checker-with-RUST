use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use spell_checker::{SpellChecker, SpellCheckerBuilder, SpellCheckerConfig, FuzzyAlgorithm};
use std::collections::HashSet;

fn create_test_dictionary() -> Vec<String> {
    vec![
        "hello", "world", "rust", "programming", "language", "computer", "science",
        "algorithm", "data", "structure", "memory", "performance", "optimization",
        "crate", "library", "function", "variable", "constant", "string", "integer",
        "boolean", "array", "vector", "hashmap", "dictionary", "spell", "checker",
        "fuzzy", "matching", "levenshtein", "distance", "similarity", "suggestion",
        "bloom", "filter", "unicode", "text", "processing", "segmentation"
    ].into_iter().map(|s| s.to_string()).collect()
}

fn bench_basic_spell_checking(c: &mut Criterion) {
    let mut group = c.benchmark_group("basic_spell_checking");
    
    let mut checker = SpellChecker::new();
    for word in create_test_dictionary() {
        checker.add_word(&word).unwrap();
    }
    
    group.bench_function("is_correct_true", |b| {
        b.iter(|| checker.is_correct(black_box("hello")))
    });
    
    group.bench_function("is_correct_false", |b| {
        b.iter(|| checker.is_correct(black_box("helo")))
    });
    
    group.finish();
}

fn bench_suggestions(c: &mut Criterion) {
    let mut group = c.benchmark_group("suggestions");
    
    let mut checker = SpellChecker::new();
    for word in create_test_dictionary() {
        checker.add_word(&word).unwrap();
    }
    
    group.bench_function("suggestions_levenshtein", |b| {
        b.iter(|| checker.suggestions(black_box("helo"), Some(5)))
    });
    
    group.finish();
}

fn bench_bloom_filter_vs_dictionary(c: &mut Criterion) {
    let mut group = c.benchmark_group("bloom_filter_comparison");
    
    // Regular dictionary
    let mut regular_checker = SpellChecker::new();
    for word in create_test_dictionary() {
        regular_checker.add_word(&word).unwrap();
    }
    
    // Bloom filter dictionary
    let mut bloom_checker = SpellCheckerBuilder::new()
        .with_bloom_filter(1000, 0.01)
        .build()
        .unwrap();
    for word in create_test_dictionary() {
        bloom_checker.add_word(&word).unwrap();
    }
    
    group.bench_function("regular_dictionary", |b| {
        b.iter(|| regular_checker.is_correct(black_box("hello")))
    });
    
    group.bench_function("bloom_filter", |b| {
        b.iter(|| bloom_checker.is_correct(black_box("hello")))
    });
    
    group.finish();
}

fn bench_fuzzy_algorithms(c: &mut Criterion) {
    let mut group = c.benchmark_group("fuzzy_algorithms");
    
    let algorithms = vec![
        (vec![FuzzyAlgorithm::Levenshtein], "levenshtein"),
        (vec![FuzzyAlgorithm::DamerauLevenshtein], "damerau_levenshtein"),
        (vec![FuzzyAlgorithm::JaroWinkler], "jaro_winkler"),
        (vec![FuzzyAlgorithm::Soundex], "soundex"),
        (vec![
            FuzzyAlgorithm::Levenshtein,
            FuzzyAlgorithm::DamerauLevenshtein,
            FuzzyAlgorithm::JaroWinkler,
        ], "combined"),
    ];
    
    for (algs, name) in algorithms {
        let mut checker = SpellCheckerBuilder::new()
            .fuzzy_algorithms(algs)
            .build()
            .unwrap();
        
        for word in create_test_dictionary() {
            checker.add_word(&word).unwrap();
        }
        
        group.bench_function(BenchmarkId::new("fuzzy_matching", name), |b| {
            b.iter(|| checker.suggestions(black_box("helo"), Some(5)))
        });
    }
    
    group.finish();
}

fn bench_text_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("text_processing");
    
    let mut checker = SpellChecker::new();
    for word in create_test_dictionary() {
        checker.add_word(&word).unwrap();
    }
    
    let test_texts = vec![
        "hello world",
        "hello world this is a test",
        "hello world this is a longer test with more words to process",
        "hello world this is a very long test with many words to process and check for spelling errors",
    ];
    
    for text in test_texts {
        group.bench_function(BenchmarkId::new("check_text", text.len()), |b| {
            b.iter(|| checker.check_text(black_box(text)))
        });
    }
    
    group.finish();
}

fn bench_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_usage");
    
    // Test with different dictionary sizes
    let sizes = vec![100, 1000, 10000];
    
    for size in sizes {
        let mut checker = SpellChecker::new();
        for i in 0..size {
            checker.add_word(&format!("word{}", i)).unwrap();
        }
        
        group.bench_function(BenchmarkId::new("dictionary_size", size), |b| {
            b.iter(|| checker.dictionary_size())
        });
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_basic_spell_checking,
    bench_suggestions,
    bench_bloom_filter_vs_dictionary,
    bench_fuzzy_algorithms,
    bench_text_processing,
    bench_memory_usage
);
criterion_main!(benches);

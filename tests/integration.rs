use std::time::{Duration, Instant};

use rs_regex_engine::parser::parse_regex;
use rs_regex_engine::Regex;

#[test]
fn parser_rejects_malformed_patterns() {
    assert!(parse_regex("(abc").is_err());
    assert!(parse_regex("[a-z").is_err());
    assert!(parse_regex("*abc").is_err());
    assert!(parse_regex("abc\\").is_err());
}

#[test]
fn nfa_and_dfa_agree_across_operators_and_classes() {
    let cases = [
        ("^ab+c?$", "abbb", true),
        ("^ab+c?$", "abbbc", true),
        ("^ab+c?$", "ac", false),
        (r"^\d?\w+\s+[^0-9]+$", "a_1   hello", true),
        (r"^\d?\w+\s+[^0-9]+$", "9a_1   hello", true),
        ("cat|dog", "my dog runs", true),
        ("[a-f0-9]+", "deadbeef99", true),
        ("[a-f0-9]+", "xyz", false),
    ];

    for (pat, input, expected) in cases {
        let re = Regex::compile(pat).unwrap();
        assert_eq!(
            re.is_match(input),
            expected,
            "NFA failed on {pat} vs {input}"
        );
        assert_eq!(
            re.is_match_dfa(input),
            expected,
            "DFA failed on {pat} vs {input}"
        );
    }
    assert!(
        Regex::compile("cat|dog")
            .unwrap()
            .dfa_state_count()
            .unwrap()
            > 1
    );
}

#[test]
fn find_and_find_all_extract_exact_spans() {
    let re = Regex::compile(r"\d+").unwrap();
    let text = "port 8080 and 443 and 22";
    let spans = re.find_all(text);
    let slices: Vec<&str> = spans.iter().map(|&(s, e)| &text[s..e]).collect();
    assert_eq!(slices, vec!["8080", "443", "22"]);
}

#[test]
fn pathological_redos_pattern_runs_in_linear_time() {
    let re = Regex::compile("(a+)+b").unwrap();
    let evil = "a".repeat(10_000);

    let start = Instant::now();
    let nfa_hit = re.is_match(&evil);
    let dfa_hit = re.is_match_dfa(&evil);
    let elapsed = start.elapsed();

    assert!(!nfa_hit);
    assert!(!dfa_hit);
    assert!(
        elapsed < Duration::from_millis(500),
        "expected linear time matching (<500ms), got {elapsed:?}"
    );
}

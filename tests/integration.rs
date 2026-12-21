use std::process::Command;
use std::time::{Duration, Instant};

use rs_regex_engine::parser::parse_regex;
use rs_regex_engine::Regex;

#[test]
fn parser_rejects_malformed_patterns() {
    assert!(parse_regex("(abc").is_err());
    assert!(parse_regex("[a-z").is_err());
    assert!(parse_regex("*abc").is_err());
    assert!(parse_regex("abc\\").is_err());
    assert!(parse_regex("[z-a]").is_err());
    assert!(parse_regex("abc)").is_err());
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
        (r"^\D+\S+$", "abc_!@#", true),
        (r"a\tb\nc", "a\tb\nc", true),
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

#[test]
fn cli_binary_reports_spans_and_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_rs-regex-engine");

    let ok = Command::new(bin)
        .args([r"\d+", "v12 and v345"])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));
    let stdout = String::from_utf8(ok.stdout).unwrap();
    assert!(stdout.contains("1..3: 12"));
    assert!(stdout.contains("9..12: 345"));

    let miss = Command::new(bin).args(["xyz", "abc"]).output().unwrap();
    assert_eq!(miss.status.code(), Some(1));

    let err = Command::new(bin).args(["(bad", "abc"]).output().unwrap();
    assert_eq!(err.status.code(), Some(2));
}

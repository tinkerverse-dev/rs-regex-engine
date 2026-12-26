# rs-regex-engine

[![CI](https://github.com/tinkerverse-dev/rs-regex-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/tinkerverse-dev/rs-regex-engine/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A regular expression engine implemented from scratch in pure Rust (`std` only, zero external crates) using Thompson NFA construction and subset-construction DFA compilation. Because neither simulator uses backtracking, pathological inputs such as `(a+)+b` against 10,000 repeated `'a'` characters finish in linear time with zero ReDoS blowup.

## Architecture

```text
  Pattern string
        |
        v
  src/parser.rs     Recursive-descent parser (|, concat, *, +, ?, (), [], ^, $, \d/\D/\w/\W/\s/\S)
        |
        v
  src/ast.rs        Expr AST + CharClass matcher
        |
        +-------------------------------+
        |                               |
        v                               v
  src/nfa.rs                      src/dfa.rs
  Thompson NFA fragments          Subset construction (ASCII 0..=127,
  Single-pass leftmost-longest    <= 2048 states, unanchored init retention)
  BTreeMap start-tracking O(n|V|)       |
        |                               |
        +---------------+---------------+
                        v
                  src/engine.rs
                  Regex API (compile, is_match, is_match_dfa, find, find_all)
```

## Module Layout

- `src/ast.rs`: `Expr` AST and `CharClass` (wildcard `.`, literals, ranges, negated sets, `\d`/`\D`/`\w`/`\W`/`\s`/`\S`)
- `src/parser.rs`: Recursive-descent regex parser with malformed syntax rejection (unclosed groups/classes, reversed ranges, dangling quantifiers, trailing escapes)
- `src/nfa.rs`: Thompson NFA compiler and linear-time single-pass `search_first_from` simulator tracking earliest start indices in a `BTreeMap`
- `src/dfa.rs`: Subset-construction DFA over ASCII transitions with outer `^`/`$` anchor handling and 2048-state cap
- `src/engine.rs`: High-level `Regex` API with automatic NFA fallback for non-ASCII inputs or mid-pattern anchors
- `src/main.rs`: CLI span extractor (`0` match, `1` no match, `2` usage/compile error)
- `tests/integration.rs`: Differential NFA/DFA, ReDoS linear-time, and CLI binary tests

## Usage

```sh
cargo run -- "^[a-z]+([0-9]+)$" "item42"
cargo run -- "\d+" "port 8080 and 443"
```

Example output:

```text
5..9: 8080
14..17: 443
```

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## Design Trade-offs

- **Linear-time guarantee over backreferences**: Backreferences (`\1`) and lookaround assertions make regular expression matching NP-complete in the general case. Omitting them guarantees strict $O(n \cdot |V|)$ NFA and $O(n)$ DFA execution.
- **ASCII DFA with transparent NFA fallback**: Precomputing a 128-entry transition table per DFA state makes ASCII matching fast and cache-friendly, while non-ASCII strings, mid-pattern anchors (`^a|b$`), or patterns exceeding 2048 DFA states fall back cleanly to the Thompson NFA.
- **Scope limits**: Bounded repetitions (`{m,n}`), capture groups, and Unicode property classes (`\p{...}`) are omitted to keep the automata compact and readable.

## License

MIT License. See [LICENSE](LICENSE).

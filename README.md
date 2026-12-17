# rs-regex-engine

A regular expression engine implemented from scratch in pure Rust (`std` only) using Thompson NFA construction and subset-construction DFA compilation. Because neither simulator uses backtracking, pathological inputs such as `(a+)+b` against thousands of repeated `'a'` characters finish in linear time without catastrophic ReDoS slowdowns.

## Architecture

- `src/ast.rs`: Regular expression AST nodes and character classes
- `src/parser.rs`: Recursive-descent parser for alternation (`|`), concatenation, quantifiers (`*`, `+`, `?`), grouping `(...)`, wildcard `.`, anchors (`^`, `$`), escapes (`\d`, `\w`, `\s`), and character classes (`[a-z]`, `[^...]`)
- `src/nfa.rs`: Thompson NFA compiler and epsilon-closure linear simulator
- `src/dfa.rs`: Determinized finite automaton via subset construction over ASCII transitions
- `src/engine.rs`: High-level `Regex` API (`compile`, `is_match`, `is_match_dfa`, `find`, `find_all`)
- `src/main.rs`: CLI matcher and ReDoS sanity runner

## Running and Testing

```sh
cargo run -- "^[a-z]+([0-9]+)$" "item42"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## License

MIT

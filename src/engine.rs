use crate::dfa::Dfa;
use crate::nfa::Nfa;
use crate::parser::parse_regex;

/// Compiled regular expression backed by Thompson NFA and optional ASCII DFA.
#[derive(Debug, Clone)]
pub struct Regex {
    nfa: Nfa,
    dfa: Option<Dfa>,
}

impl Regex {
    pub fn compile(pattern: &str) -> Result<Self, String> {
        let ast = parse_regex(pattern)?;
        let nfa = Nfa::from_expr(&ast);
        let dfa = Dfa::compile(&ast);
        Ok(Self { nfa, dfa })
    }

    pub fn is_match(&self, input: &str) -> bool {
        self.find(input).is_some()
    }

    pub fn is_match_dfa(&self, input: &str) -> bool {
        if let Some(ref dfa) = self.dfa {
            if let Some(res) = dfa.is_match(input) {
                return res;
            }
        }
        self.is_match(input)
    }

    pub fn dfa_state_count(&self) -> Option<usize> {
        self.dfa.as_ref().map(Dfa::num_states)
    }

    pub fn find(&self, input: &str) -> Option<(usize, usize)> {
        let chars: Vec<(usize, char)> = input.char_indices().collect();
        let (s_idx, e_idx) = self.nfa.search_first_from(&chars, 0)?;
        let start_byte = if s_idx < chars.len() {
            chars[s_idx].0
        } else {
            input.len()
        };
        let end_byte = if e_idx < chars.len() {
            chars[e_idx].0
        } else {
            input.len()
        };
        Some((start_byte, end_byte))
    }

    pub fn find_all(&self, input: &str) -> Vec<(usize, usize)> {
        let chars: Vec<(usize, char)> = input.char_indices().collect();
        let mut out = Vec::new();
        let mut idx = 0;
        while idx <= chars.len() {
            let Some((s_idx, e_idx)) = self.nfa.search_first_from(&chars, idx) else {
                break;
            };
            let start_byte = if s_idx < chars.len() {
                chars[s_idx].0
            } else {
                input.len()
            };
            let end_byte = if e_idx < chars.len() {
                chars[e_idx].0
            } else {
                input.len()
            };
            out.push((start_byte, end_byte));
            idx = if e_idx > s_idx { e_idx } else { s_idx + 1 };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Regex;

    #[test]
    fn nfa_and_dfa_match_equivalently_on_edge_cases() {
        let patterns = [
            "",
            "^$",
            "^",
            "$",
            "a*",
            "^a*$",
            "a*$",
            "^a*",
            "(a|b)*abb",
            r"^\D+\d+\S$",
            r"[\]\-]+",
            "cat|dog|bird",
            "^a|b$",
            "a|ab",
            r"foo\nbar",
            r"[\d_]+",
            r"^[\w-]+$",
            r"[^\d]+",
        ];
        let inputs = [
            "", "a", "aaa", "b", "ab", "abb", "babba", "xyz99!", "123", "]--]", "my bird",
            "foo\nbar", "fooXbar",
        ];

        for pat in patterns {
            let re = Regex::compile(pat).unwrap();
            for input in inputs {
                assert_eq!(
                    re.is_match(input),
                    re.is_match_dfa(input),
                    "NFA vs DFA mismatch for pattern={pat:?} input={input:?}"
                );
            }
        }
    }

    #[test]
    fn find_and_find_all_handle_utf8_and_zero_length_matches() {
        let re = Regex::compile("café").unwrap();
        let text = "a café and café!";
        let spans = re.find_all(text);
        let parts: Vec<&str> = spans.iter().map(|&(s, e)| &text[s..e]).collect();
        assert_eq!(parts, vec!["café", "café"]);

        let empty_re = Regex::compile("a*").unwrap();
        assert_eq!(
            empty_re.find_all("aba"),
            vec![(0, 1), (1, 1), (2, 3), (3, 3)]
        );
    }
}

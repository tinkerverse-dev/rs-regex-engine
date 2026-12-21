use std::collections::{BTreeSet, HashMap, VecDeque};

use crate::ast::{CharClass, Expr};
use crate::nfa::Nfa;

/// Determinized finite automaton built via subset construction over ASCII 0..=127.
#[derive(Debug, Clone)]
pub struct Dfa {
    pub transitions: Vec<[Option<usize>; 128]>,
    pub accepting: Vec<bool>,
    pub start: usize,
    pub anchored_start: bool,
    pub anchored_end: bool,
}

impl Dfa {
    /// Attempts subset construction for an AST without mid-pattern anchors.
    pub fn compile(expr: &Expr) -> Option<Self> {
        let (anchored_start, anchored_end, core) = strip_outer_anchors(expr);
        if contains_anchor(&core) {
            return None;
        }
        let nfa = Nfa::from_expr(&core);
        let init = nfa.epsilon_closure(BTreeSet::from([nfa.start]), true, false);
        let mut state_map: HashMap<BTreeSet<usize>, usize> = HashMap::new();
        let mut transitions = Vec::new();
        let mut accepting = Vec::new();
        let mut queue = VecDeque::new();

        state_map.insert(init.clone(), 0);
        accepting.push(init.contains(&nfa.accept));
        transitions.push([None; 128]);
        queue.push_back((init.clone(), 0usize));

        while let Some((nfa_set, dfa_id)) = queue.pop_front() {
            if transitions.len() > 2048 {
                return None;
            }
            let mut row = [None; 128];
            for byte in 0u8..=127u8 {
                let ch = byte as char;
                let mut next_set = nfa.step(&nfa_set, ch, false);
                if !anchored_start {
                    next_set.extend(&init);
                }
                if next_set.is_empty() {
                    continue;
                }
                let next_id = if let Some(&existing) = state_map.get(&next_set) {
                    existing
                } else {
                    let id = transitions.len();
                    state_map.insert(next_set.clone(), id);
                    accepting.push(next_set.contains(&nfa.accept));
                    transitions.push([None; 128]);
                    queue.push_back((next_set, id));
                    id
                };
                row[usize::from(byte)] = Some(next_id);
            }
            transitions[dfa_id] = row;
        }

        Some(Self {
            transitions,
            accepting,
            start: 0,
            anchored_start,
            anchored_end,
        })
    }

    pub fn is_match(&self, input: &str) -> Option<bool> {
        if !input.is_ascii() {
            return None;
        }
        let bytes = input.as_bytes();
        let mut state = self.start;
        if !self.anchored_end && self.accepting[state] {
            return Some(true);
        }
        for &b in bytes {
            let Some(next) = self.transitions[state][usize::from(b)] else {
                return Some(false);
            };
            state = next;
            if !self.anchored_end && self.accepting[state] {
                return Some(true);
            }
        }
        Some(self.accepting[state])
    }

    pub fn num_states(&self) -> usize {
        self.transitions.len()
    }
}

fn strip_outer_anchors(expr: &Expr) -> (bool, bool, Expr) {
    match expr {
        Expr::AnchorStart => (true, false, Expr::Empty),
        Expr::AnchorEnd => (false, true, Expr::Empty),
        Expr::Concat(parts) if !parts.is_empty() => {
            let mut slice = parts.as_slice();
            let mut start = false;
            let mut end = false;
            if matches!(slice.first(), Some(Expr::AnchorStart)) {
                start = true;
                slice = &slice[1..];
            }
            if matches!(slice.last(), Some(Expr::AnchorEnd)) {
                end = true;
                slice = &slice[..slice.len() - 1];
            }
            let inner = match slice.len() {
                0 => Expr::Empty,
                1 => slice[0].clone(),
                _ => Expr::Concat(slice.to_vec()),
            };
            (start, end, inner)
        }
        other => (false, false, other.clone()),
    }
}

fn contains_anchor(expr: &Expr) -> bool {
    match expr {
        Expr::AnchorStart | Expr::AnchorEnd => true,
        Expr::Empty
        | Expr::Class(
            CharClass::Any
            | CharClass::Literal(_)
            | CharClass::Digit
            | CharClass::NotDigit
            | CharClass::Word
            | CharClass::NotWord
            | CharClass::Space
            | CharClass::NotSpace
            | CharClass::Set { .. },
        ) => false,
        Expr::Concat(parts) => parts.iter().any(contains_anchor),
        Expr::Alt(a, b) => contains_anchor(a) || contains_anchor(b),
        Expr::Repeat { inner, .. } => contains_anchor(inner),
    }
}

#[cfg(test)]
mod tests {
    use super::Dfa;
    use crate::parser::parse_regex;

    #[test]
    fn compiles_anchored_and_unanchored_patterns_and_skips_mid_anchors() {
        let dfa = Dfa::compile(&parse_regex("^ab+$").unwrap()).unwrap();
        assert_eq!(dfa.is_match("abbb"), Some(true));
        assert_eq!(dfa.is_match("xabbb"), Some(false));
        assert_eq!(dfa.is_match("abbbx"), Some(false));
        // Non-ASCII input returns None so Regex falls back to NFA.
        assert_eq!(dfa.is_match("abé"), None);

        let end_only = Dfa::compile(&parse_regex("ab$").unwrap()).unwrap();
        assert_eq!(end_only.is_match("zzab"), Some(true));
        assert_eq!(end_only.is_match("zzabc"), Some(false));

        // Mid-pattern anchors inside alternation fall back to NFA.
        assert!(Dfa::compile(&parse_regex("^a|b$").unwrap()).is_none());
    }
}

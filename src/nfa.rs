use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{CharClass, Expr};

#[derive(Debug, Clone)]
pub enum Edge {
    Epsilon(usize),
    Match(CharClass, usize),
    AnchorStart(usize),
    AnchorEnd(usize),
}

#[derive(Debug, Clone)]
pub struct Nfa {
    pub states: Vec<Vec<Edge>>,
    pub start: usize,
    pub accept: usize,
}

impl Nfa {
    pub fn from_expr(expr: &Expr) -> Self {
        let mut states = Vec::new();
        let (start, accept) = build_fragment(expr, &mut states);
        Self {
            states,
            start,
            accept,
        }
    }

    pub fn epsilon_closure(
        &self,
        seed: BTreeSet<usize>,
        at_start: bool,
        at_end: bool,
    ) -> BTreeSet<usize> {
        let mut out = seed.clone();
        let mut stack: Vec<usize> = seed.into_iter().collect();
        while let Some(s) = stack.pop() {
            for edge in &self.states[s] {
                let next_state = match edge {
                    Edge::Epsilon(t) => Some(*t),
                    Edge::AnchorStart(t) if at_start => Some(*t),
                    Edge::AnchorEnd(t) if at_end => Some(*t),
                    _ => None,
                };
                if let Some(t) = next_state {
                    if out.insert(t) {
                        stack.push(t);
                    }
                }
            }
        }
        out
    }

    pub fn step(&self, current: &BTreeSet<usize>, ch: char, at_end: bool) -> BTreeSet<usize> {
        let mut moved = BTreeSet::new();
        for &s in current {
            for edge in &self.states[s] {
                if let Edge::Match(class, target) = edge {
                    if class.matches(ch) {
                        moved.insert(*target);
                    }
                }
            }
        }
        if moved.is_empty() {
            return moved;
        }
        self.epsilon_closure(moved, false, at_end)
    }

    pub fn epsilon_closure_starts(
        &self,
        seed: BTreeMap<usize, usize>,
        at_start: bool,
        at_end: bool,
    ) -> BTreeMap<usize, usize> {
        let mut out = seed.clone();
        let mut stack: Vec<(usize, usize)> = seed.into_iter().collect();
        while let Some((s, start_pos)) = stack.pop() {
            for edge in &self.states[s] {
                let next_state = match edge {
                    Edge::Epsilon(t) => Some(*t),
                    Edge::AnchorStart(t) if at_start => Some(*t),
                    Edge::AnchorEnd(t) if at_end => Some(*t),
                    _ => None,
                };
                if let Some(t) = next_state {
                    let updated = match out.get(&t) {
                        Some(&existing) if existing <= start_pos => false,
                        _ => {
                            out.insert(t, start_pos);
                            true
                        }
                    };
                    if updated {
                        stack.push((t, start_pos));
                    }
                }
            }
        }
        out
    }

    /// Finds the leftmost-longest `(start_char_idx, end_char_idx)` match starting at or after `start_pos` in linear O(n * |V|) time.
    pub fn search_first_from(
        &self,
        chars: &[(usize, char)],
        start_pos: usize,
    ) -> Option<(usize, usize)> {
        if start_pos > chars.len() {
            return None;
        }
        let mut cur = self.epsilon_closure_starts(
            BTreeMap::from([(self.start, start_pos)]),
            start_pos == 0,
            start_pos == chars.len(),
        );
        let mut best: Option<(usize, usize)> = cur.get(&self.accept).map(|&s| (s, start_pos));
        if let Some((bs, _)) = best {
            cur.retain(|_, &mut st| st <= bs);
        }

        for pos in start_pos..chars.len() {
            let ch = chars[pos].1;
            let at_end = pos + 1 == chars.len();
            let mut moved: BTreeMap<usize, usize> = BTreeMap::new();

            for (&s, &thread_start) in &cur {
                if let Some((bs, _)) = best {
                    if thread_start > bs {
                        continue;
                    }
                }
                for edge in &self.states[s] {
                    if let Edge::Match(class, target) = edge {
                        if class.matches(ch) {
                            moved
                                .entry(*target)
                                .and_modify(|e| {
                                    if thread_start < *e {
                                        *e = thread_start;
                                    }
                                })
                                .or_insert(thread_start);
                        }
                    }
                }
            }

            let mut next_cur = if moved.is_empty() {
                BTreeMap::new()
            } else {
                self.epsilon_closure_starts(moved, false, at_end)
            };

            if best.is_none() {
                let fresh = self.epsilon_closure_starts(
                    BTreeMap::from([(self.start, pos + 1)]),
                    false,
                    at_end,
                );
                for (st, sp) in fresh {
                    next_cur
                        .entry(st)
                        .and_modify(|e| {
                            if sp < *e {
                                *e = sp;
                            }
                        })
                        .or_insert(sp);
                }
            }

            if let Some(&hit_start) = next_cur.get(&self.accept) {
                let replace = match best {
                    None => true,
                    Some((bs, be)) => hit_start < bs || (hit_start == bs && pos + 1 > be),
                };
                if replace {
                    best = Some((hit_start, pos + 1));
                }
            }

            if let Some((bs, _)) = best {
                next_cur.retain(|_, &mut st| st <= bs);
                if next_cur.is_empty() {
                    break;
                }
            }
            cur = next_cur;
        }
        best
    }
}

fn new_state(states: &mut Vec<Vec<Edge>>) -> usize {
    let id = states.len();
    states.push(Vec::new());
    id
}

fn build_fragment(expr: &Expr, states: &mut Vec<Vec<Edge>>) -> (usize, usize) {
    match expr {
        Expr::Empty => {
            let s = new_state(states);
            let e = new_state(states);
            states[s].push(Edge::Epsilon(e));
            (s, e)
        }
        Expr::AnchorStart => {
            let s = new_state(states);
            let e = new_state(states);
            states[s].push(Edge::AnchorStart(e));
            (s, e)
        }
        Expr::AnchorEnd => {
            let s = new_state(states);
            let e = new_state(states);
            states[s].push(Edge::AnchorEnd(e));
            (s, e)
        }
        Expr::Class(cc) => {
            let s = new_state(states);
            let e = new_state(states);
            states[s].push(Edge::Match(cc.clone(), e));
            (s, e)
        }
        Expr::Concat(parts) => {
            if parts.is_empty() {
                return build_fragment(&Expr::Empty, states);
            }
            let (first_s, mut prev_e) = build_fragment(&parts[0], states);
            for part in &parts[1..] {
                let (ns, ne) = build_fragment(part, states);
                states[prev_e].push(Edge::Epsilon(ns));
                prev_e = ne;
            }
            (first_s, prev_e)
        }
        Expr::Alt(a, b) => {
            let s = new_state(states);
            let e = new_state(states);
            let (as_, ae) = build_fragment(a, states);
            let (bs, be) = build_fragment(b, states);
            states[s].push(Edge::Epsilon(as_));
            states[s].push(Edge::Epsilon(bs));
            states[ae].push(Edge::Epsilon(e));
            states[be].push(Edge::Epsilon(e));
            (s, e)
        }
        Expr::Repeat { inner, min, max } => {
            let (is, ie) = build_fragment(inner, states);
            let s = new_state(states);
            let e = new_state(states);
            match (min, max) {
                (0, None) => {
                    states[s].push(Edge::Epsilon(is));
                    states[s].push(Edge::Epsilon(e));
                    states[ie].push(Edge::Epsilon(is));
                    states[ie].push(Edge::Epsilon(e));
                }
                (1, None) => {
                    states[s].push(Edge::Epsilon(is));
                    states[ie].push(Edge::Epsilon(is));
                    states[ie].push(Edge::Epsilon(e));
                }
                (0, Some(1)) => {
                    states[s].push(Edge::Epsilon(is));
                    states[s].push(Edge::Epsilon(e));
                    states[ie].push(Edge::Epsilon(e));
                }
                _ => {
                    states[s].push(Edge::Epsilon(is));
                    states[ie].push(Edge::Epsilon(e));
                }
            }
            (s, e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Nfa;
    use crate::parser::parse_regex;

    fn search_str(pat: &str, text: &str) -> Option<(usize, usize)> {
        let ast = parse_regex(pat).unwrap();
        let nfa = Nfa::from_expr(&ast);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        nfa.search_first_from(&chars, 0)
    }

    #[test]
    fn leftmost_longest_prefers_earlier_start_even_when_later_finishes_first() {
        assert_eq!(search_str("abc|b", "abc"), Some((0, 3)));
        assert_eq!(search_str("abcd|bc", "xabcd"), Some((1, 5)));
        assert_eq!(search_str("a|ab", "ab"), Some((0, 2)));
    }

    #[test]
    fn handles_empty_matches_epsilon_loops_and_anchors() {
        assert_eq!(search_str("", ""), Some((0, 0)));
        assert_eq!(search_str("^$", ""), Some((0, 0)));
        assert_eq!(search_str("^$", "x"), None);
        assert_eq!(search_str("(a*)*", "aaa"), Some((0, 3)));
        assert_eq!(search_str("()*", "x"), Some((0, 0)));
    }
}

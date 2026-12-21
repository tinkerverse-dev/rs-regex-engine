use crate::ast::{CharClass, Expr};

struct Parser<'a> {
    chars: &'a [char],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(chars: &'a [char]) -> Self {
        Self { chars, pos: 0 }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn parse_alt(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_concat()?;
        while self.peek() == Some('|') {
            self.next();
            let right = self.parse_concat()?;
            left = Expr::Alt(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, String> {
        let mut parts = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            parts.push(self.parse_quantified()?);
        }
        match parts.len() {
            0 => Ok(Expr::Empty),
            1 => Ok(parts.remove(0)),
            _ => Ok(Expr::Concat(parts)),
        }
    }

    fn parse_quantified(&mut self) -> Result<Expr, String> {
        let mut atom = self.parse_atom()?;
        while let Some(q) = self.peek() {
            match q {
                '*' => {
                    self.next();
                    atom = Expr::Repeat {
                        inner: Box::new(atom),
                        min: 0,
                        max: None,
                    };
                }
                '+' => {
                    self.next();
                    atom = Expr::Repeat {
                        inner: Box::new(atom),
                        min: 1,
                        max: None,
                    };
                }
                '?' => {
                    self.next();
                    atom = Expr::Repeat {
                        inner: Box::new(atom),
                        min: 0,
                        max: Some(1),
                    };
                }
                _ => break,
            }
        }
        Ok(atom)
    }

    fn parse_atom(&mut self) -> Result<Expr, String> {
        let c = self
            .next()
            .ok_or_else(|| "unexpected end of pattern".to_string())?;
        match c {
            '^' => Ok(Expr::AnchorStart),
            '$' => Ok(Expr::AnchorEnd),
            '.' => Ok(Expr::Class(CharClass::Any)),
            '(' => {
                let inner = self.parse_alt()?;
                if self.next() != Some(')') {
                    return Err("unclosed '(' group".to_string());
                }
                Ok(inner)
            }
            '[' => self.parse_char_class(),
            '\\' => {
                let esc = self
                    .next()
                    .ok_or_else(|| "trailing backslash in regex".to_string())?;
                match esc {
                    'd' => Ok(Expr::Class(CharClass::Digit)),
                    'D' => Ok(Expr::Class(CharClass::NotDigit)),
                    'w' => Ok(Expr::Class(CharClass::Word)),
                    'W' => Ok(Expr::Class(CharClass::NotWord)),
                    's' => Ok(Expr::Class(CharClass::Space)),
                    'S' => Ok(Expr::Class(CharClass::NotSpace)),
                    'n' => Ok(Expr::Class(CharClass::Literal('\n'))),
                    't' => Ok(Expr::Class(CharClass::Literal('\t'))),
                    'r' => Ok(Expr::Class(CharClass::Literal('\r'))),
                    other => Ok(Expr::Class(CharClass::Literal(other))),
                }
            }
            '*' | '+' | '?' => Err(format!("dangling quantifier '{c}'")),
            literal => Ok(Expr::Class(CharClass::Literal(literal))),
        }
    }

    fn parse_class_atom(&mut self, first: char) -> Result<Result<char, CharClass>, String> {
        if first != '\\' {
            return Ok(Ok(first));
        }
        let esc = self
            .next()
            .ok_or_else(|| "trailing backslash in character class".to_string())?;
        Ok(match esc {
            'd' => Err(CharClass::Digit),
            'D' => Err(CharClass::NotDigit),
            'w' => Err(CharClass::Word),
            'W' => Err(CharClass::NotWord),
            's' => Err(CharClass::Space),
            'S' => Err(CharClass::NotSpace),
            'n' => Ok('\n'),
            't' => Ok('\t'),
            'r' => Ok('\r'),
            other => Ok(other),
        })
    }

    fn parse_char_class(&mut self) -> Result<Expr, String> {
        let mut negated = false;
        if self.peek() == Some('^') {
            self.next();
            negated = true;
        }
        let mut chars = Vec::new();
        let mut ranges = Vec::new();
        let mut shorthands = Vec::new();
        let mut closed = false;

        while let Some(raw_c) = self.next() {
            if raw_c == ']' && (!chars.is_empty() || !ranges.is_empty() || !shorthands.is_empty()) {
                closed = true;
                break;
            }
            match self.parse_class_atom(raw_c)? {
                Err(sh) => shorthands.push(sh),
                Ok(c) => {
                    if self.peek() == Some('-')
                        && self.chars.get(self.pos + 1).is_some_and(|&n| n != ']')
                    {
                        self.next();
                        let raw_hi = self
                            .next()
                            .ok_or_else(|| "unterminated character class range".to_string())?;
                        let Ok(hi) = self.parse_class_atom(raw_hi)? else {
                            return Err("shorthand class cannot be a range endpoint".to_string());
                        };
                        if hi < c {
                            return Err(format!("reversed range {c}-{hi}"));
                        }
                        ranges.push((c, hi));
                    } else {
                        chars.push(c);
                    }
                }
            }
        }
        if !closed {
            return Err("unclosed '[' character class".to_string());
        }
        Ok(Expr::Class(CharClass::Set {
            negated,
            ranges,
            chars,
            shorthands,
        }))
    }
}

pub fn parse_regex(pattern: &str) -> Result<Expr, String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut parser = Parser::new(&chars);
    let expr = parser.parse_alt()?;
    if let Some(tok) = parser.peek() {
        return Err(format!(
            "unexpected token '{tok}' at position {}",
            parser.pos
        ));
    }
    Ok(expr)
}

#[cfg(test)]
mod tests {
    use super::parse_regex;
    use crate::ast::{CharClass, Expr};

    #[test]
    fn parses_empty_alternation_escapes_and_class_escapes() {
        assert_eq!(parse_regex("").unwrap(), Expr::Empty);
        assert_eq!(
            parse_regex(r"\n\t\D\W\S").unwrap(),
            Expr::Concat(vec![
                Expr::Class(CharClass::Literal('\n')),
                Expr::Class(CharClass::Literal('\t')),
                Expr::Class(CharClass::NotDigit),
                Expr::Class(CharClass::NotWord),
                Expr::Class(CharClass::NotSpace),
            ])
        );
        assert_eq!(
            parse_regex(r"[\]\-\\]").unwrap(),
            Expr::Class(CharClass::Set {
                negated: false,
                ranges: vec![],
                chars: vec![']', '-', '\\'],
                shorthands: vec![],
            })
        );
    }

    #[test]
    fn rejects_all_malformed_regex_constructs() {
        for bad in [
            "(abc", "abc)", "[a-z", "[z-a]", "[]", "[^]", "*", "+", "?", "a|*", "abc\\", r"[a\]",
            r"[a-\d]",
        ] {
            assert!(parse_regex(bad).is_err(), "expected error for {bad}");
        }
    }
}

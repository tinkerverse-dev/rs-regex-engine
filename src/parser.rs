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
                    'w' => Ok(Expr::Class(CharClass::Word)),
                    's' => Ok(Expr::Class(CharClass::Space)),
                    other => Ok(Expr::Class(CharClass::Literal(other))),
                }
            }
            '*' | '+' | '?' => Err(format!("dangling quantifier '{c}'")),
            literal => Ok(Expr::Class(CharClass::Literal(literal))),
        }
    }

    fn parse_char_class(&mut self) -> Result<Expr, String> {
        let mut negated = false;
        if self.peek() == Some('^') {
            self.next();
            negated = true;
        }
        let mut chars = Vec::new();
        let mut ranges = Vec::new();
        let mut closed = false;

        while let Some(c) = self.next() {
            if c == ']' && (!chars.is_empty() || !ranges.is_empty()) {
                closed = true;
                break;
            }
            if self.peek() == Some('-') && self.chars.get(self.pos + 1).is_some_and(|&n| n != ']') {
                self.next();
                let hi = self
                    .next()
                    .ok_or_else(|| "unterminated character class range".to_string())?;
                if hi < c {
                    return Err(format!("reversed range {c}-{hi}"));
                }
                ranges.push((c, hi));
            } else {
                chars.push(c);
            }
        }
        if !closed {
            return Err("unclosed '[' character class".to_string());
        }
        Ok(Expr::Class(CharClass::Set {
            negated,
            ranges,
            chars,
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

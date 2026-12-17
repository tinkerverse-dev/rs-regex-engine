#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CharClass {
    Any,
    Literal(char),
    Digit,
    Word,
    Space,
    Set {
        negated: bool,
        ranges: Vec<(char, char)>,
        chars: Vec<char>,
    },
}

impl CharClass {
    pub fn matches(&self, ch: char) -> bool {
        match self {
            CharClass::Any => ch != '\n',
            CharClass::Literal(c) => ch == *c,
            CharClass::Digit => ch.is_ascii_digit(),
            CharClass::Word => ch.is_ascii_alphanumeric() || ch == '_',
            CharClass::Space => ch.is_ascii_whitespace(),
            CharClass::Set {
                negated,
                ranges,
                chars,
            } => {
                let mut hit = chars.contains(&ch);
                if !hit {
                    hit = ranges.iter().any(|(lo, hi)| ch >= *lo && ch <= *hi);
                }
                if *negated {
                    !hit
                } else {
                    hit
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Empty,
    AnchorStart,
    AnchorEnd,
    Class(CharClass),
    Concat(Vec<Expr>),
    Alt(Box<Expr>, Box<Expr>),
    Repeat {
        inner: Box<Expr>,
        min: usize,
        max: Option<usize>,
    },
}

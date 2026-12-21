#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CharClass {
    Any,
    Literal(char),
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
    Set {
        negated: bool,
        ranges: Vec<(char, char)>,
        chars: Vec<char>,
        shorthands: Vec<CharClass>,
    },
}

impl CharClass {
    pub fn matches(&self, ch: char) -> bool {
        match self {
            CharClass::Any => ch != '\n',
            CharClass::Literal(c) => ch == *c,
            CharClass::Digit => ch.is_ascii_digit(),
            CharClass::NotDigit => !ch.is_ascii_digit(),
            CharClass::Word => ch.is_ascii_alphanumeric() || ch == '_',
            CharClass::NotWord => !(ch.is_ascii_alphanumeric() || ch == '_'),
            CharClass::Space => ch.is_ascii_whitespace(),
            CharClass::NotSpace => !ch.is_ascii_whitespace(),
            CharClass::Set {
                negated,
                ranges,
                chars,
                shorthands,
            } => {
                let mut hit = chars.contains(&ch);
                if !hit {
                    hit = ranges.iter().any(|(lo, hi)| ch >= *lo && ch <= *hi);
                }
                if !hit {
                    hit = shorthands.iter().any(|sh| sh.matches(ch));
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

#[cfg(test)]
mod tests {
    use super::CharClass;

    #[test]
    fn char_class_matching_covers_shorthands_negation_and_newlines() {
        assert!(CharClass::Any.matches('x'));
        assert!(!CharClass::Any.matches('\n'));
        assert!(CharClass::Digit.matches('7'));
        assert!(CharClass::NotDigit.matches('a'));
        assert!(CharClass::Word.matches('_'));
        assert!(CharClass::NotWord.matches('-'));
        assert!(CharClass::Space.matches('\t'));
        assert!(CharClass::NotSpace.matches('Z'));

        let negated_set = CharClass::Set {
            negated: true,
            ranges: vec![('0', '9')],
            chars: vec!['x'],
            shorthands: vec![],
        };
        assert!(!negated_set.matches('5'));
        assert!(!negated_set.matches('x'));
        assert!(negated_set.matches('a'));
    }
}

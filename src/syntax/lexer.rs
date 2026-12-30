use super::keywords as kw;
use crate::{Diagnostic, Position};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Word(String),
    Text(String),
    Number(f64),
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Power,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    DoubleOr,
    Not,
    Open,
    Close,
    Comma,
    Colon,
    Semicolon,
    Newline,
    Eof,
}

pub(crate) struct Token {
    pub kind: Kind,
    pub at: Position,
    pub spaced: bool,
    pub end_column: usize,
}

fn is_letter(ch: char) -> bool {
    ch.is_ascii_alphabetic() || "_áéíóúüñÁÉÍÓÚÜÑ".contains(ch)
}

pub(crate) fn lex(source: &str) -> Result<Vec<Token>, Diagnostic> {
    lex_with_regions(source, |_, _, _, _| {})
}

pub(crate) fn lex_with_regions(
    source: &str,
    region: impl FnMut(usize, std::ops::Range<usize>, bool, bool),
) -> Result<Vec<Token>, Diagnostic> {
    lex_with_options(source, region, &|| false, false)
}

pub(crate) fn lex_for_highlight(source: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> {
    lex_with_options(source, |_, _, _, _| {}, cancelled, true).ok()
        .filter(|_| !cancelled())
}

fn lex_with_options(
    source: &str,
    mut region: impl FnMut(usize, std::ops::Range<usize>, bool, bool),
    cancelled: &dyn Fn() -> bool,
    recover: bool,
) -> Result<Vec<Token>, Diagnostic> {
    use Kind::*;
    let mut tokens = Vec::new();
    let mut at = Position { line: 1, column: 1 };
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    for (line, raw) in source.split('\n').enumerate() {
        let raw = raw.trim_end_matches('\r');
        let content = raw.trim_end_matches(' ');
        let trailing_spaces = raw.len() - content.len();
        let mut chars = content.chars().enumerate().peekable();
        let mut spaced = false;
        'tokens: while let Some((column, ch)) = chars.next() {
            if column % 4096 == 0 && cancelled() {
                return Err(at.error("lexing cancelled"));
            }
            at = Position {
                line: line + 1,
                column: column + 1,
            };
            let mut eat = |next| chars.next_if(|(_, c)| *c == next).is_some();
            let kind = match ch {
                ' ' | '\t' => {
                    spaced = true;
                    continue;
                }
                '/' if eat('/') => {
                    region(line, column..raw.chars().count(), false, false);
                    break;
                }
                ';' => Semicolon,
                ',' => Comma,
                '(' | '[' => Open,
                ')' | ']' => Close,
                '<' if eat('-') => Assign,
                ':' if eat('=') => Assign,
                ':' => Colon,
                '<' if eat('>') => Ne,
                '<' if eat('=') => Le,
                '>' if eat('=') => Ge,
                '!' if eat('=') => Ne,
                '=' => {
                    eat('=');
                    Eq
                }
                '<' => Lt,
                '>' => Gt,
                '+' => Plus,
                '-' => Minus,
                '*' => Star,
                '/' => Slash,
                '^' => Power,
                '%' => Mod,
                '&' => {
                    eat('&');
                    And
                }
                '|' if eat('|') => DoubleOr,
                '|' => Or,
                '~' | '!' => Not,
                '"' | '\'' => {
                    let mut value = String::new();
                    let end = loop {
                        match chars.next() {
                            Some((end, '"' | '\'')) => break end + 1,
                            Some((_, next)) => value.push(next),
                            None => {
                                region(line, column..raw.chars().count(), true, false);
                                if recover {
                                    break 'tokens;
                                }
                                return Err(at.error("unterminated string"));
                            }
                        }
                    };
                    region(line, column..end, true, true);
                    Text(value)
                }
                '0'..='9' | '.' => {
                    let mut value = String::from(ch);
                    let mut dot = ch == '.';
                    while let Some((_, next)) =
                        chars.next_if(|(_, c)| c.is_ascii_digit() || (*c == '.' && !dot))
                    {
                        dot |= next == '.';
                        value.push(next);
                    }
                    if let Some((_, exponent)) = chars.next_if(|(_, c)| matches!(c, 'e' | 'E')) {
                        value.push(exponent);
                        if let Some((_, sign @ ('+' | '-'))) = chars.next_if(|(_, c)| matches!(c, '+' | '-')) {
                            value.push(sign);
                        }
                        let mut exponent_digits = 0;
                        while let Some((_, digit)) = chars.next_if(|(_, c)| c.is_ascii_digit()) {
                            value.push(digit);
                            exponent_digits += 1;
                        }
                        if exponent_digits == 0 {
                            return Err(at.error("invalid number"));
                        }
                    }
                    if recover && value.parse::<f64>().is_err() {
                        continue 'tokens;
                    }
                    Number(
                        value
                            .parse::<f64>()
                            .ok()
                            .ok_or_else(|| at.error("invalid number"))?,
                    )
                }
                c if is_letter(c) => {
                    let mut value = String::from(c);
                    while let Some((_, next)) =
                        chars.next_if(|(_, c)| is_letter(*c) || c.is_ascii_digit())
                    {
                        value.push(next);
                    }
                    let word = value.to_uppercase();
                    match word.as_str() {
                        kw::Y => And,
                        kw::O => Or,
                        kw::NO => Not,
                        kw::MOD => Mod,
                        _ => Word(word),
                    }
                }
                _ if recover => continue 'tokens,
                c => return Err(at.error(format!("unsupported character {c:?}"))),
            };
            let end_column = chars.peek().map_or_else(|| content.chars().count() + 1, |(column, _)| column + 1);
            tokens.push(Token { kind, at, spaced, end_column });
            spaced = false;
        }
        at = Position {
            line: line + 1,
            column: content.chars().count() + trailing_spaces + 1,
        };
        tokens.push(Token {
            kind: Newline,
            at,
            spaced: false,
            end_column: at.column,
        });
    }
    tokens.push(Token {
        kind: Eof,
        at,
        spaced: false,
        end_column: at.column,
    });
    Ok(tokens)
}

/// Masks comments and, optionally, literals using the parser's lexer.
pub(crate) fn source_view(source: &str, preserve_literals: bool) -> Result<String, Diagnostic> {
    let mut regions = Vec::new();
    lex_with_regions(source, |line, range, literal, _| {
        if !literal || !preserve_literals {
            regions.push((line, range, literal));
        }
    })?;
    let (bom, body) = source
        .strip_prefix('\u{feff}')
        .map_or(("", source), |body| ("\u{feff}", body));
    let mut lines = body
        .split('\n')
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    for (line, range, literal) in regions {
        for character in &mut lines[line][range] {
            if if literal {
                !matches!(*character, '\n' | '\r' | '\t')
            } else {
                !character.is_whitespace()
            } {
                *character = ' ';
            }
        }
    }
    let mut view = String::with_capacity(source.len());
    view.push_str(bom);
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            view.push('\n');
        }
        view.extend(line);
    }
    Ok(view)
}

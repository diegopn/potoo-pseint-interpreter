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
    pub alphabetic: bool,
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
    lex_with_options::<true>(source, region, &|| false, false)
}

pub(crate) fn lex_for_highlight(source: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> {
    lex_with_options::<true>(source, |_, _, _, _| {}, cancelled, true)
        .ok()
        .filter(|_| !cancelled())
}

pub(crate) fn visit_editor_regions(
    source: &str,
    cancelled: &dyn Fn() -> bool,
    region: impl FnMut(usize, std::ops::Range<usize>, bool, bool),
) -> Option<()> {
    lex_with_options::<false>(source, region, cancelled, true).ok()?;
    (!cancelled()).then_some(())
}

fn lex_with_options<const COLLECT: bool>(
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
                            Some((column, next)) => {
                                if column % 4096 == 0 && cancelled() {
                                    return Err(at.error("lexing cancelled"));
                                }
                                if COLLECT {
                                    value.push(next);
                                }
                            }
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
                    while let Some((column, next)) =
                        chars.next_if(|(_, c)| c.is_ascii_digit() || (*c == '.' && !dot))
                    {
                        if column % 4096 == 0 && cancelled() {
                            return Err(at.error("lexing cancelled"));
                        }
                        dot |= next == '.';
                        value.push(next);
                    }
                    if chars.peek().is_some_and(|(_, c)| matches!(c, 'e' | 'E')) {
                        if recover {
                            chars.next();
                            chars.next_if(|(_, c)| matches!(c, '+' | '-'));
                            while let Some((column, _)) = chars.next_if(|(_, c)| c.is_ascii_digit())
                            {
                                if column % 4096 == 0 && cancelled() {
                                    return Err(at.error("lexing cancelled"));
                                }
                            }
                            continue 'tokens;
                        }
                        return Err(at.error(
                            "la notación científica no es válida. Use un decimal o una potencia de 10",
                        ));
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
                    let mut value = String::new();
                    if COLLECT {
                        value.push(c);
                    }
                    while let Some((column, next)) =
                        chars.next_if(|(_, c)| is_letter(*c) || c.is_ascii_digit())
                    {
                        if column % 4096 == 0 && cancelled() {
                            return Err(at.error("lexing cancelled"));
                        }
                        if COLLECT {
                            value.push(next);
                        }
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
            let end_column = chars
                .peek()
                .map_or_else(|| content.chars().count() + 1, |(column, _)| column + 1);
            if COLLECT {
                tokens.push(Token {
                    kind,
                    at,
                    spaced,
                    alphabetic: ch.is_alphabetic(),
                    end_column,
                });
            }
            spaced = false;
        }
        at = Position {
            line: line + 1,
            column: content.chars().count() + trailing_spaces + 1,
        };
        if COLLECT {
            tokens.push(Token {
                kind: Newline,
                at,
                spaced: false,
                alphabetic: false,
                end_column: at.column,
            });
        }
    }
    if COLLECT {
        tokens.push(Token {
            kind: Eof,
            at,
            spaced: false,
            alphabetic: false,
            end_column: at.column,
        });
    }
    Ok(tokens)
}

/// Masks comments and, optionally, literals using the parser's lexer.
pub(crate) fn source_view(source: &str, preserve_literals: bool) -> Result<String, Diagnostic> {
    let mut regions = Vec::new();
    lex_with_options::<false>(
        source,
        |line, range, literal, _| {
            if !literal || !preserve_literals {
                regions.push((line, range, literal));
            }
        },
        &|| false,
        false,
    )?;
    let (bom, body) = source
        .strip_prefix('\u{feff}')
        .map_or(("", source), |body| ("\u{feff}", body));
    let mut regions = regions.into_iter().peekable();
    let mut view = String::with_capacity(source.len());
    view.push_str(bom);
    for (line_index, line) in body.split('\n').enumerate() {
        if line_index > 0 {
            view.push('\n');
        }
        if !regions
            .peek()
            .is_some_and(|(line, _, _)| *line == line_index)
        {
            view.push_str(line);
            continue;
        }
        let ascii = line.is_ascii();
        let (mut byte, mut column) = (0, 0);
        while regions
            .peek()
            .is_some_and(|(line, _, _)| *line == line_index)
        {
            let (_, range, literal) = regions.next().expect("region on this line");
            let offset = |byte: usize, column: usize, target: usize| {
                if ascii {
                    target
                } else {
                    byte + line[byte..]
                        .char_indices()
                        .nth(target - column)
                        .map_or(line.len() - byte, |(offset, _)| offset)
                }
            };
            let start = offset(byte, column, range.start);
            view.push_str(&line[byte..start]);
            let end = offset(start, range.start, range.end);
            for character in line[start..end].chars() {
                let mask = if literal {
                    !matches!(character, '\n' | '\r' | '\t')
                } else {
                    !character.is_whitespace()
                };
                view.push(if mask { ' ' } else { character });
            }
            byte = end;
            column = range.end;
        }
        view.push_str(&line[byte..]);
    }
    Ok(view)
}

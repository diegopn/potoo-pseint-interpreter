use crate::syntax::ast::{Line, Statement};
use crate::syntax::{
    keywords as kw,
    lexer::{self, Kind, Token},
    parser,
};

/// Original text used to explain a selected statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditorExpression {
    pub text: Option<String>,
    pub target: Option<String>,
    /// UTF-8 byte range of the first decimal integer literal in text, excluding its sign.
    pub integer_range: Option<std::ops::Range<usize>>,
}

// Native number tokens have character positions. Convert those positions to
// byte ranges and keep only decimal integers representable by the presenter.
fn integer_range(text: &str) -> Option<std::ops::Range<usize>> {
    let tokens = lexer::lex(text).ok()?;
    let mut characters = text.char_indices().peekable();
    let (mut line, mut column) = (1, 1);
    for token in tokens {
        if !matches!(token.kind, Kind::Number(_)) {
            continue;
        }
        while (line, column) < (token.at.line, token.at.column) {
            let (_, character) = characters.next()?;
            if character == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        let (start, _) = *characters.peek()?;
        let digits = text[start..].bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0
            || matches!(
                text.as_bytes().get(start + digits),
                Some(b'.' | b'e' | b'E')
            )
        {
            continue;
        }
        if text[start..start + digits].parse::<i64>().is_ok() {
            return Some(start..start + digits);
        }
    }
    None
}

struct LineText<'a> {
    original: &'a str,
    masked: &'a str,
    tokens: Vec<&'a Token>,
    end_column: usize,
}

impl<'a> LineText<'a> {
    fn new(
        original: &'a str,
        masked: &'a str,
        tokens: &'a [Token],
        line: usize,
        column: usize,
    ) -> Option<Self> {
        let start = tokens
            .iter()
            .position(|t| (t.at.line, t.at.column) == (line, column))?;
        let remaining = &tokens[start..];
        let tokens = remaining
            .iter()
            .take_while(|t| {
                t.at.line == line && !matches!(t.kind, Kind::Newline | Kind::Semicolon | Kind::Eof)
            })
            .collect::<Vec<_>>();
        let end_column = remaining
            .get(tokens.len())
            .filter(|t| t.at.line == line)
            .map(|t| t.at.column.saturating_sub(1))
            .unwrap_or_else(|| {
                masked
                    .lines()
                    .nth(line - 1)
                    .map_or(0, |s| s.chars().count())
            });
        Some(Self {
            original: original.lines().nth(line - 1)?,
            masked: masked.lines().nth(line - 1)?,
            tokens,
            end_column,
        })
    }

    fn part(&self, start: usize, end: usize) -> Option<String> {
        let first = self.tokens.get(start)?.at.column.checked_sub(1)?;
        let last = self
            .tokens
            .get(end)
            .map_or(self.end_column, |t| t.at.column - 1);
        let value: String = self
            .masked
            .chars()
            .skip(first)
            .take(last.checked_sub(first)?)
            .collect();
        let count = value.trim_end().chars().count();
        let result: String = self.original.chars().skip(first).take(count).collect();
        let result = result.trim();
        (!result.is_empty()).then(|| result.to_owned())
    }

    fn header(&self, endings: &[&str]) -> Option<String> {
        let end = self
            .tokens
            .iter()
            .position(|t| matches!(&t.kind, Kind::Word(w) if endings.contains(&w.as_str())))
            .unwrap_or(self.tokens.len());
        self.part(1, end)
    }
}

/// Returns original text for a statement starting at a one-based position.
/// Incomplete programs may be inspected. Unsupported constructs return None.
pub fn editor_expression(source: &str, line: usize, column: usize) -> Option<EditorExpression> {
    let tokens = lexer::lex(source).ok()?;
    let program = parser::parse(&tokens)
        .or_else(|_| parser::parse_for_editor(&tokens))
        .ok()?;
    let mut statements: Vec<_> = program.main.body.iter().collect();
    for routine in &program.routines {
        statements.extend(&routine.body);
    }
    while let Some(Line(statement, at)) = statements.pop() {
        if (at.line, at.column) == (line, column) {
            let masked = lexer::source_view(source, true).ok()?;
            let text = LineText::new(source, &masked, &tokens, line, column)?;
            let mut result = EditorExpression::default();
            match statement {
                Statement::If(..) => result.text = text.header(&[kw::ENTONCES]),
                Statement::While(..) => result.text = text.header(&[kw::HACER]),
                Statement::Read(_) => result.target = text.part(1, text.tokens.len()),
                Statement::Write(..) => result.text = text.part(1, text.tokens.len()),
                Statement::Assign(..) => {
                    let index = text.tokens.iter().position(|t| t.kind == Kind::Assign)?;
                    result.target = text.part(0, index);
                    result.text = text.part(index + 1, text.tokens.len());
                }
                _ => return None,
            }
            result.integer_range = result.text.as_deref().and_then(integer_range);
            return Some(result);
        }
        match statement {
            Statement::If(_, yes, no) => {
                statements.extend(yes);
                statements.extend(no);
            }
            Statement::While(_, body)
            | Statement::Repeat(body, _, _)
            | Statement::For(_, _, _, _, body)
            | Statement::ForEach(_, _, body) => statements.extend(body),
            Statement::Switch(_, cases) => {
                for (_, body) in cases {
                    statements.extend(body);
                }
            }
            _ => {}
        }
    }
    None
}

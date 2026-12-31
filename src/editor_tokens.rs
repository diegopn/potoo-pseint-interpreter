use std::ops::Range;

/// A native lexical token for source highlighting. Ranges count Unicode characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorToken {
    pub range: Range<usize>,
    pub kind: EditorTokenKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorTokenKind {
    Keyword,
    Number,
    Identifier,
}

/// Returns native tokens for highlighting, including from incomplete source.
/// Comments and literals are omitted. Cancellation returns None.
pub fn editor_tokens(source: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<EditorToken>> {
    use crate::syntax::{
        keywords,
        lexer::{Kind, lex_for_highlight},
    };
    let tokens = lex_for_highlight(source, cancelled)?;
    let mut starts = vec![usize::from(source.starts_with('\u{feff}'))];
    let mut length = 0;
    for (index, c) in source.chars().enumerate() {
        if index % 4096 == 0 && cancelled() {
            return None;
        }
        length = index + 1;
        if c == '\n' {
            starts.push(index + 1);
        }
    }
    let mut result = Vec::new();
    for token in tokens {
        if cancelled() {
            return None;
        }
        let Some(&line_start) = starts.get(token.at.line.saturating_sub(1)) else {
            continue;
        };
        let start = line_start + token.at.column.saturating_sub(1);
        let end = line_start + token.end_column.saturating_sub(1);
        let kind = match token.kind {
            Kind::Number(_) => EditorTokenKind::Number,
            Kind::Word(word) if keywords::is_keyword(&word) => EditorTokenKind::Keyword,
            Kind::Word(_) => EditorTokenKind::Identifier,
            Kind::And | Kind::Or | Kind::Not | Kind::Mod if token.alphabetic => {
                EditorTokenKind::Keyword
            }
            _ => continue,
        };
        if start < end && end <= length {
            result.push(EditorToken {
                range: start..end,
                kind,
            });
        }
    }
    (!cancelled()).then_some(result)
}

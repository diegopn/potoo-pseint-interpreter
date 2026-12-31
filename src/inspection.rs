use crate::syntax::ast::{
    Expression, Line, Name, Passage, Place, Program, Routine, Statement, Type, Value,
};
use crate::{Diagnostic, Position, lexer, parser};

/// A source construct identified by the PSeInt parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceConstruct {
    Program,
    Function,
    Procedure,
    VariableDeclaration,
    Assignment,
    Call,
    Input,
    Output,
    Decision,
    Loop,
}

/// A declared symbol and its available type and dimension information.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceSymbol {
    pub name: String,
    pub type_name: Option<String>,
    pub by_reference: bool,
    pub dimensions: Vec<Option<i64>>,
}

/// Information about the first construct on a source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceInfo {
    pub line: usize,
    pub column: usize,
    /// The surrounding program could not be parsed, but this fragment was valid.
    pub recovered: bool,
    pub construct: SourceConstruct,
    pub name: Option<String>,
    pub result_name: Option<String>,
    pub parameters: Vec<SourceSymbol>,
    pub variables: Vec<SourceSymbol>,
}

struct SourceLines<'a>(Vec<&'a str>, std::collections::HashMap<usize, Vec<usize>>);

impl<'a> SourceLines<'a> {
    fn new(source: &'a str) -> Self {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        let lines: Vec<_> = source
            .split('\n')
            .map(|line| line.trim_end_matches('\r'))
            .collect();
        let unicode_offsets = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.len() > 256 && !line.is_ascii())
            .map(|(index, line)| {
                let offsets = line
                    .char_indices()
                    .map(|(byte, _)| byte)
                    .chain(std::iter::once(line.len()))
                    .collect();
                (index, offsets)
            })
            .collect();
        Self(lines, unicode_offsets)
    }

    fn line(&self, line: usize) -> &str {
        self.0.get(line.saturating_sub(1)).copied().unwrap_or("")
    }

    fn name(&self, name: Name<'_>) -> String {
        let line_index = name.1.line.saturating_sub(1);
        let line = self.line(name.1.line);
        let start = name.1.column.saturating_sub(1);
        let length = name.0.chars().count();
        let (start, end) = match self.1.get(&line_index) {
            Some(offsets) => (offsets[start], offsets[start + length]),
            None if line.len() <= 256 && !line.is_ascii() => {
                return line.chars().skip(start).take(length).collect();
            }
            None => (start, start + length),
        };
        line[start..end].to_owned()
    }
}

fn head(tokens: &[lexer::Token], at: Position) -> Option<String> {
    let index =
        tokens.partition_point(|token| (token.at.line, token.at.column) < (at.line, at.column));
    match tokens.get(index) {
        Some(token) if (token.at.line, token.at.column) == (at.line, at.column) => {
            match &token.kind {
                lexer::Kind::Word(word) => Some(word.to_lowercase()),
                _ => None,
            }
        }
        _ => None,
    }
}

fn type_name(ty: Type) -> &'static str {
    match ty {
        Type::Integer => "Entero",
        Type::Real => "Real",
        Type::Logic => "Logico",
        Type::Text => "Caracter",
    }
}

fn symbol(lines: &SourceLines<'_>, name: Name<'_>) -> SourceSymbol {
    SourceSymbol {
        name: lines.name(name),
        type_name: None,
        by_reference: false,
        dimensions: Vec::new(),
    }
}

fn info(at: Position, construct: SourceConstruct) -> SourceInfo {
    SourceInfo {
        line: at.line,
        column: at.column,
        recovered: false,
        construct,
        name: None,
        result_name: None,
        parameters: Vec::new(),
        variables: Vec::new(),
    }
}

fn routine_info(lines: &SourceLines<'_>, routine: &Routine<'_>, main: bool) -> SourceInfo {
    let at = routine.name.1;
    let header = lines.line(at.line);
    let trimmed = header.trim_start();
    let column = header.chars().count() - trimmed.chars().count() + 1;
    let construct = if main {
        SourceConstruct::Program
    } else if routine.is_function {
        SourceConstruct::Function
    } else {
        SourceConstruct::Procedure
    };
    let mut result = info(
        Position {
            line: at.line,
            column,
        },
        construct,
    );
    result.name = Some(lines.name(routine.name));
    result.result_name = routine.result.map(|name| lines.name(name));
    result.parameters = routine
        .params
        .iter()
        .map(|(name, passage)| {
            let mut result = symbol(lines, *name);
            result.by_reference = *passage == Passage::Reference;
            result
        })
        .collect();
    result
}

fn place_symbol(lines: &SourceLines<'_>, place: &Place<'_>) -> SourceSymbol {
    let mut result = symbol(lines, place.0);
    result.dimensions = place
        .1
        .iter()
        .flatten()
        .map(|expr| match &expr.0 {
            Expression::Literal(Value::Number(n))
                if n.is_finite() && *n >= 0.0 && n.fract() == 0.0 && *n < i64::MAX as f64 =>
            {
                Some(*n as i64)
            }
            _ => None,
        })
        .collect();
    result
}

fn visit_lines(
    lines: &SourceLines<'_>,
    tokens: &[lexer::Token],
    body: &[Line<'_>],
    output: &mut Vec<SourceInfo>,
) {
    for Line(statement, at) in body {
        let construct = match statement {
            Statement::Define(..) | Statement::Dimension(..) => {
                SourceConstruct::VariableDeclaration
            }
            Statement::Assign(..) => SourceConstruct::Assignment,
            Statement::Read(..) => SourceConstruct::Input,
            Statement::Write(..) => SourceConstruct::Output,
            Statement::If(..) | Statement::Switch(..) => SourceConstruct::Decision,
            Statement::While(..)
            | Statement::Repeat(..)
            | Statement::For(..)
            | Statement::ForEach(..) => SourceConstruct::Loop,
            Statement::Call(..) | Statement::Clear | Statement::WaitKey | Statement::Wait(..) => {
                SourceConstruct::Call
            }
        };
        let mut item = info(*at, construct);
        item.name = head(tokens, *at);
        match statement {
            Statement::Define(names, ty) => {
                item.variables = names
                    .iter()
                    .map(|name| {
                        let mut value = symbol(lines, *name);
                        value.type_name = Some(type_name(*ty).to_owned());
                        value
                    })
                    .collect();
            }
            Statement::Dimension(places) => {
                item.variables = places
                    .iter()
                    .map(|place| place_symbol(lines, place))
                    .collect();
            }
            Statement::Assign(place, _) | Statement::Call(place) => {
                item.name = Some(lines.name(place.0));
            }
            _ => {}
        }
        output.push(item);
        match statement {
            Statement::If(_, yes, no) => {
                visit_lines(lines, tokens, yes, output);
                visit_lines(lines, tokens, no, output);
            }
            Statement::While(_, body)
            | Statement::Repeat(body, _, _)
            | Statement::For(_, _, _, _, body)
            | Statement::ForEach(_, _, body) => {
                visit_lines(lines, tokens, body, output);
            }
            Statement::Switch(_, cases) => {
                for (_, body) in cases {
                    visit_lines(lines, tokens, body, output);
                }
            }
            _ => {}
        }
    }
}

fn inspect_program(source: &str) -> Result<Vec<SourceInfo>, Diagnostic> {
    let tokens = lexer::lex(source)?;
    let program: Program<'_> = parser::parse(&tokens)?;
    let lines = SourceLines::new(source);
    let mut result = vec![routine_info(&lines, &program.main, true)];
    visit_lines(&lines, &tokens, &program.main.body, &mut result);
    for routine in &program.routines {
        result.push(routine_info(&lines, routine, false));
        visit_lines(&lines, &tokens, &routine.body, &mut result);
    }
    result.sort_by_key(|item| (item.line, item.column));
    Ok(result)
}

// Each fragment is accepted only after the normal parser validates it.
// Synthetic closers allow a partially typed block header to be inspected.
fn inspect_fragment(line: &str) -> Option<SourceInfo> {
    if line.trim().is_empty() {
        return None;
    }
    for close in [
        "",
        "FinSi",
        "FinMientras",
        "FinPara",
        "FinSegun",
        "Hasta Que Verdadero",
    ] {
        let fragment = format!("Algoritmo Editor\n{line}\n{close}\nFinAlgoritmo\n");
        if let Ok(items) = inspect_program(&fragment)
            && let Some(item) = items.into_iter().find(|item| item.line == 2)
        {
            return Some(item);
        }
    }
    for (fragment, line_number) in [
        (format!("{line}\nFinAlgoritmo\n"), 1),
        (
            format!("{line}\nFinFuncion\nAlgoritmo Editor\nFinAlgoritmo\n"),
            1,
        ),
    ] {
        if let Ok(items) = inspect_program(&fragment)
            && let Some(item) = items.into_iter().find(|item| item.line == line_number)
        {
            return Some(item);
        }
    }
    None
}

/// Inspects a line using the parser, including a validated fragment when the
/// surrounding program is incomplete.
pub fn source_info(source: &str, line: usize) -> Option<SourceInfo> {
    if let Ok(items) = inspect_program(source) {
        return items.into_iter().find(|item| item.line == line);
    }
    if line == 0 {
        return None;
    }
    let lines = SourceLines::new(source);
    let mut item = inspect_fragment(lines.line(line))?;
    item.line = line;
    item.recovered = true;
    Some(item)
}

fn append_names(item: SourceInfo, names: &mut Vec<String>) {
    if item.construct == SourceConstruct::Program {
        return;
    }
    let routine = matches!(
        item.construct,
        SourceConstruct::Function | SourceConstruct::Procedure
    );
    if routine {
        names.extend(item.result_name);
        names.extend(item.name);
        names.extend(item.parameters.into_iter().map(|symbol| symbol.name));
    } else if item.construct == SourceConstruct::VariableDeclaration {
        names.extend(item.variables.into_iter().map(|symbol| symbol.name));
    }
}

// Check only the starts of statements before invoking the parser. This keeps
// incomplete large files linear and avoids trying block closers on ordinary
// statements and comments.
fn declaration_fragments(line: &str) -> Vec<SourceInfo> {
    use crate::lexer::Kind;
    use crate::syntax::keywords as kw;

    let Ok(tokens) = lexer::lex(line) else {
        return Vec::new();
    };
    fn word(token: &crate::lexer::Token) -> Option<&str> {
        match &token.kind {
            Kind::Word(word) => Some(word.as_str()),
            _ => None,
        }
    }
    let mut routine = false;
    let mut declaration = false;
    for segment in
        tokens.split(|token| matches!(token.kind, Kind::Semicolon | Kind::Newline | Kind::Eof))
    {
        let Some(first) = segment.first().and_then(word) else {
            continue;
        };
        if matches!(
            first,
            kw::FUNCION | kw::FUNCIÓN | kw::SUBPROCESO | kw::SUBALGORITMO
        ) {
            routine = true;
        } else if matches!(first, kw::DEFINIR | kw::DIMENSION | kw::DIMENSIÓN)
            || segment
                .iter()
                .skip(1)
                .filter_map(word)
                .any(|word| matches!(word, kw::ES | kw::SON))
        {
            declaration = true;
        }
    }
    let (fragment, target_line) = if routine {
        (
            format!(
                "{line}\n{}\n{} Editor\n{}\n",
                kw::FINFUNCION,
                kw::ALGORITMO,
                kw::FINALGORITMO
            ),
            1,
        )
    } else if declaration {
        (
            format!("{} Editor\n{line}\n{}\n", kw::ALGORITMO, kw::FINALGORITMO),
            2,
        )
    } else {
        return Vec::new();
    };
    inspect_program(&fragment)
        .unwrap_or_default()
        .into_iter()
        .filter(|item| item.line == target_line)
        .collect()
}

/// Returns declared names in source order, using validated fragments when
/// source is incomplete.
pub fn declared_names(source: &str) -> Vec<String> {
    let items = inspect_program(source).unwrap_or_else(|_| {
        SourceLines::new(source)
            .0
            .into_iter()
            .flat_map(declaration_fragments)
            .collect()
    });
    let mut candidates = Vec::new();
    for item in items {
        append_names(item, &mut candidates);
    }
    let mut seen = std::collections::HashSet::new();
    candidates
        .into_iter()
        .filter(|name| seen.insert(name.to_uppercase()))
        .collect()
}

/// A lexical region for source presentation. Ranges count Unicode characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRegion {
    pub range: std::ops::Range<usize>,
    pub kind: SourceRegionKind,
    pub closed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceRegionKind {
    Literal,
    Comment,
}

/// Returns the parser's literal and comment regions, including unfinished
/// literals. Invalid characters do not hide regions later on the same line.
pub fn editor_regions(source: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<SourceRegion>> {
    let body = source.strip_prefix('\u{feff}').unwrap_or(source);
    if body.contains('\u{feff}') {
        return editor_regions_with_bom(source, cancelled);
    }
    let mut result = Vec::new();
    let mut lines = body.split('\n');
    let (mut current_line, mut base) = (0, usize::from(body.len() != source.len()));
    lexer::visit_editor_regions(source, cancelled, |line, range, literal, closed| {
        while current_line < line {
            base += lines.next().expect("lexer line exists").chars().count() + 1;
            current_line += 1;
        }
        result.push(SourceRegion {
            range: base + range.start..base + range.end,
            kind: if literal {
                SourceRegionKind::Literal
            } else {
                SourceRegionKind::Comment
            },
            closed,
        });
    })?;
    Some(result)
}

fn editor_regions_with_bom(
    source: &str,
    cancelled: &dyn Fn() -> bool,
) -> Option<Vec<SourceRegion>> {
    let mut result = Vec::new();
    let mut base = 0;
    for line in source.split('\n') {
        if cancelled() {
            return None;
        }
        let (mut text, mut offset) = (line, 0);
        loop {
            // The lexer removes a leading BOM from each input slice.
            if let Some(rest) = text.strip_prefix('\u{feff}') {
                text = rest;
                offset += 1;
            }
            let status = crate::lexer::lex_with_regions(text, |_, range, literal, closed| {
                result.push(SourceRegion {
                    range: base + offset + range.start..base + offset + range.end,
                    kind: if literal {
                        SourceRegionKind::Literal
                    } else {
                        SourceRegionKind::Comment
                    },
                    closed,
                });
            });
            let Err(error) = status else { break };
            if error.message == "unterminated string" {
                break;
            }
            let skip = error.column;
            let Some((byte, character)) = text.char_indices().nth(skip.saturating_sub(1)) else {
                break;
            };
            text = &text[byte + character.len_utf8()..];
            offset += skip;
            if text.is_empty() || cancelled() {
                if cancelled() {
                    return None;
                }
                break;
            }
        }
        base += line.chars().count() + 1;
    }
    (!cancelled()).then_some(result)
}

#![forbid(unsafe_code)]

//! Interpreter for PSeInt’s default command-line profile.

mod constant_conditions;
pub use constant_conditions::{ConstantCondition, constant_conditions};
/// Canonical spelling of the assignment operator for source presentation.
pub const ASSIGNMENT_OPERATOR: &str = "<-";

mod editor_line;
pub use editor_line::{
    EditorCall, EditorConstruct, EditorDimension, EditorLineAnalysis, EditorSymbol, editor_line,
};
mod editor_tokens;
pub use editor_tokens::{EditorToken, EditorTokenKind, editor_tokens};
mod editor_expression;
pub use editor_expression::{EditorExpression, editor_expression};
mod analysis;
mod call_arguments;
mod inspection;
mod runtime;
mod syntax;

pub use call_arguments::call_arguments;
pub use inspection::{
    SourceConstruct, SourceInfo, SourceRegion, SourceRegionKind, SourceSymbol, declared_names,
    editor_regions, source_info,
};

pub(crate) use analysis::check;
pub(crate) use runtime::builtins;
pub use runtime::builtins::BUILTIN_FUNCTIONS;
pub use syntax::keywords::LANGUAGE_KEYWORDS;

/// Masks comments and optionally literals while preserving character positions.
/// Returns a lexical diagnostic for incomplete or invalid source.
pub fn source_view(source: &str, preserve_literals: bool) -> Result<String, Diagnostic> {
    lexer::source_view(source, preserve_literals)
        .map_err(|error| error.in_phase(DiagnosticKind::Lexical))
}
pub(crate) use syntax::{lexer, parser};

use std::fmt;
use std::io::{self, BufRead, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// Parser and evaluator recursion share this bound with the expression tree height.
const MAX_NESTING: usize = 64;

#[derive(Clone, Copy, Debug)]
struct Position {
    line: usize,
    column: usize,
}

/// The phase in which a diagnostic was produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    Lexical,
    Syntax,
    Semantic,
    Type,
    Runtime,
}

/// A source error with a one-based line and column.
#[derive(Debug)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub backtrace: Vec<CallSite>,
}

impl Position {
    fn error(self, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            kind: DiagnosticKind::Syntax,
            line: self.line,
            column: self.column,
            message: message.into(),
            backtrace: Vec::new(),
        }
    }

    fn type_error(self, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            kind: DiagnosticKind::Type,
            ..self.error(message)
        }
    }
}

impl Diagnostic {
    fn in_phase(mut self, kind: DiagnosticKind) -> Self {
        if self.kind == DiagnosticKind::Syntax {
            self.kind = kind;
        }
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, writer: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(writer, "{}:{}: {}", self.line, self.column, self.message)?;
        for frame in &self.backtrace {
            write!(
                writer,
                "\n...dentro del subproceso {}, invocado desde la línea {}.",
                frame.routine, frame.line
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for Diagnostic {}

/// The caller location of a subprogram on a diagnostic's stack.
#[derive(Debug)]
pub struct CallSite {
    pub routine: String,
    pub line: usize,
    pub column: usize,
}

/// A line about to execute and the current invocation's local variables.
pub struct Step<'a> {
    pub line: usize,
    pub column: usize,
    pub routine: &'a str,
    pub call_depth: usize,
    pub(crate) visit_variables: &'a dyn Fn(&mut dyn FnMut(&str)),
    pub(crate) inspect: &'a dyn Fn(&str, Option<Subscript<'_>>) -> Option<Variable>,
}

pub(crate) enum Subscript<'a> {
    Integer(&'a [i32]),
    Key(&'a [&'a str]),
}

impl Step<'_> {
    /// Reads a variable or an array element using one-based indices.
    ///
    /// Returns `None` for an unknown name or an invalid subscript. Without a
    /// subscript, an array reports its dimensions; an uninitialized element
    /// has a `None` value. A reference to an element behaves as a scalar.
    /// The step and its borrowed runtime state are available only during
    /// [`Host::on_line`]. Returned values are owned snapshots.
    pub fn variable(&self, name: &str, index: Option<&[i32]>) -> Option<Variable> {
        (self.inspect)(name, index.map(Subscript::Integer))
    }

    /// Reads a stored array element by its exact displayed subscript keys.
    ///
    /// Keys such as `"1"`, `"1.5"`, and `"01"` can identify different elements.
    /// Returns `None` for a missing element, unknown name, or non-array variable.
    /// A reference to an element behaves as a scalar.
    pub fn variable_by_key(&self, name: &str, keys: &[&str]) -> Option<Variable> {
        (self.inspect)(name, Some(Subscript::Key(keys)))
    }

    /// Reads all currently visible scalar variables and arrays.
    pub fn variables(&self) -> Vec<(String, Variable)> {
        let mut variables = Vec::new();
        let inspect = self.inspect;
        (self.visit_variables)(&mut |name| {
            if let Some(value) = inspect(name, None) {
                variables.push((name.to_owned(), value));
            }
        });
        variables
    }
}

/// A runtime value as displayed by PSeInt, together with its current array bounds.
#[derive(Debug)]
pub struct Variable {
    pub value: Option<String>,
    pub dimensions: Vec<i32>,
}

/// Environment services used by a running program.
pub trait Host {
    /// Called after parsing and type checking, before execution starts.
    fn on_start(&mut self, _output: &mut dyn Write) -> io::Result<()> {
        Ok(())
    }

    /// Called when the main process finishes successfully.
    fn on_finish(&mut self, _output: &mut dyn Write) -> io::Result<()> {
        Ok(())
    }

    /// Clears the console and returns the cursor to its home position.
    fn clear_screen(&mut self, output: &mut dyn Write) -> io::Result<()> {
        output.write_all(b"\x1b[2J\x1b[1;1H")?;
        output.flush()
    }

    /// Reads one line for `Leer` after the prompt is flushed, decoding UTF-8 or ISO-8859-1.
    fn read_line(
        &mut self,
        input: &mut dyn BufRead,
        _output: &mut dyn Write,
        line: &mut String,
    ) -> io::Result<usize> {
        read_line_utf8_or_latin1(input, line)
    }

    /// Suspends execution until a key is available.
    fn wait_for_key(&mut self, input: &mut dyn BufRead) -> io::Result<()> {
        let mut key = [0];
        input.read_exact(&mut key)
    }

    /// Suspends execution for a numeric `Esperar` instruction.
    fn wait(&mut self, duration: Duration) -> io::Result<()> {
        std::thread::sleep(duration);
        Ok(())
    }

    /// Reports the next source location, allowing a debugger to pause or cancel execution.
    fn on_line(&mut self, _step: &Step<'_>) -> io::Result<()> {
        Ok(())
    }

    /// Whether execution should build and report source-line events. Read once per run.
    /// Defaults to `true` for hosts that use [`Host::on_line`].
    fn line_events_enabled(&self) -> bool {
        true
    }

    /// Provides the initial seed for `Azar` and `Aleatorio`. The sequence follows
    /// the Linux reference, including draws made during syntax checking.
    fn random_seed(&mut self) -> u32 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u32
    }
}

fn read_line_utf8_or_latin1(input: &mut dyn BufRead, line: &mut String) -> io::Result<usize> {
    let mut bytes = Vec::new();
    let count = input.read_until(b'\n', &mut bytes)?;
    if count == 0 {
        return Ok(0);
    }
    match String::from_utf8(bytes) {
        Ok(value) => line.push_str(&value),
        Err(error) => line.extend(error.into_bytes().into_iter().map(char::from)),
    }
    Ok(count)
}

struct Console;
impl Host for Console {
    fn line_events_enabled(&self) -> bool {
        false
    }
}

/// Parses and checks a UTF-8 program, then executes it with console behavior.
pub fn run(
    source: &str,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<(), Diagnostic> {
    run_with_host(source, input, output, &mut Console)
}

/// Runs a UTF-8 program with caller-supplied streams and environment services.
pub fn run_with_host(
    source: &str,
    input: &mut impl BufRead,
    output: &mut impl Write,
    host: &mut impl Host,
) -> Result<(), Diagnostic> {
    let tokens = lexer::lex(source).map_err(|error| error.in_phase(DiagnosticKind::Lexical))?;
    let program = parser::parse(&tokens)?;
    let types = check::check(&program).map_err(|error| error.in_phase(DiagnosticKind::Semantic))?;
    let at = program.main.name.1;
    host.on_start(output)
        .map_err(|err| at.error(err.to_string()).in_phase(DiagnosticKind::Runtime))?;
    runtime::execute(&program, &types, input, output, host)
        .map_err(|error| error.in_phase(DiagnosticKind::Runtime))?;
    host.on_finish(output)
        .map_err(|err| at.error(err.to_string()).in_phase(DiagnosticKind::Runtime))
}

/// Checks syntax and inferred types without executing the program.
pub fn check(source: &str) -> Result<(), Diagnostic> {
    let tokens = lexer::lex(source).map_err(|error| error.in_phase(DiagnosticKind::Lexical))?;
    let program = parser::parse(&tokens)?;
    check::check(&program)
        .map(|_| ())
        .map_err(|error| error.in_phase(DiagnosticKind::Semantic))
}

/// A direct boolean literal used as a decision condition.
/// Positions are one-based character positions of the literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantCondition {
    pub value: bool,
    pub line: usize,
    pub column: usize,
}

use crate::syntax::ast::{Expression, Line, Statement, Value};
use crate::syntax::{lexer, parser};

/// Returns direct boolean conditions in decisions in a complete program.
pub fn constant_conditions(source: &str) -> Vec<ConstantCondition> {
    let Ok(tokens) = lexer::lex(source) else {
        return Vec::new();
    };
    let Ok(program) = parser::parse(&tokens) else {
        return Vec::new();
    };
    let mut statements: Vec<_> = program.main.body.iter().collect();
    for routine in &program.routines {
        statements.extend(&routine.body);
    }
    let mut output = Vec::new();
    while let Some(Line(statement, _)) = statements.pop() {
        match statement {
            Statement::If(condition, yes, no) => {
                if let Expression::Literal(Value::Logic(value)) = condition.0 {
                    output.push(ConstantCondition {
                        value,
                        line: condition.1.line,
                        column: condition.1.column,
                    });
                }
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
    output.sort_by_key(|item| (item.line, item.column));
    output
}

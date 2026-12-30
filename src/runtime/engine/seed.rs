use super::*;

// Model only expression values needed to advance the generator during syntax
// checking. User subprograms and statements never run here.
pub(super) fn advance(program: &Program<'_>, random: &mut Random) {
    let mut routines: Vec<_> = std::iter::once(&program.main)
        .chain(&program.routines)
        .collect();
    routines.sort_unstable_by_key(|routine| (routine.name.1.line, routine.name.1.column));
    let mut replay = Replay { program, random };
    for routine in routines {
        replay.block(&routine.body);
    }
}

struct Replay<'a, 'run> {
    program: &'run Program<'a>,
    random: &'run mut Random,
}

impl<'a> Replay<'a, '_> {
    fn callable(&self, name: &str) -> bool {
        builtins::signature(name).is_some()
            || self
                .program
                .routines
                .iter()
                .any(|routine| routine.name.0 == name)
    }

    fn block(&mut self, lines: &[Line<'a>]) {
        for Line(statement, _) in lines {
            match statement {
                Statement::Define(..) | Statement::Clear | Statement::WaitKey => {}
                Statement::Dimension(places) | Statement::Read(places) => {
                    for place in places {
                        self.indexes(place);
                    }
                }
                Statement::Assign(place, value) => {
                    self.indexes(place);
                    self.expression(value);
                }
                Statement::Write(values, _) => {
                    for value in values {
                        self.expression(value);
                    }
                }
                Statement::Call(Place(_, args)) => {
                    for arg in args.iter().flatten() {
                        // A direct variable or array argument is checked as a reference.
                        if !matches!(&arg.0, Expression::Variable(place)
                            if !self.callable(place.0.0)
                                && arg.1.line == place.0.1.line
                                && arg.1.column == place.0.1.column)
                        {
                            self.expression(arg);
                        }
                    }
                }
                Statement::If(condition, yes, no) => {
                    self.expression(condition);
                    self.block(yes);
                    self.block(no);
                }
                Statement::While(condition, body) => {
                    self.expression(condition);
                    self.block(body);
                }
                Statement::Repeat(body, condition, _) => {
                    self.block(body);
                    self.expression(condition);
                }
                Statement::For(_, start, end, step, body) => {
                    self.expression(start);
                    self.expression(end);
                    if let Some(step) = step {
                        self.expression(step);
                    }
                    self.block(body);
                }
                Statement::ForEach(_, _, body) => self.block(body),
                Statement::Switch(_, cases) => {
                    // The pinned checker visits options, but skips the selector.
                    for (labels, body) in cases {
                        for label in labels {
                            self.expression(label);
                        }
                        self.block(body);
                    }
                }
                Statement::Wait(time, _) => {
                    self.expression(time);
                }
            }
        }
    }

    fn indexes(&mut self, place: &Place<'a>) {
        for index in place.1.iter().flatten() {
            self.expression(index);
        }
    }

    fn expression(&mut self, expr: &Expr<'a>) {
        self.value(expr, false);
    }

    fn value(&mut self, expr: &Expr<'a>, needed: bool) -> Value {
        let at = expr.1;
        match &expr.0 {
            Expression::Literal(value) if needed => value.clone(),
            Expression::Literal(_) => Value::Empty,
            Expression::Variable(place) => {
                let builtin = builtins::signature(place.0.0).is_some();
                let random = matches!(place.0.0, "AZAR" | "ALEATORIO");
                let needed = builtin && (needed || random);
                let values: Vec<_> = place
                    .1
                    .iter()
                    .flatten()
                    .map(|arg| self.value(arg, needed))
                    .collect();
                if needed {
                    builtins::evaluate(place.0.0, &values, at, self.random).unwrap_or(Value::Empty)
                } else {
                    // Variables and user functions have no values during checking.
                    Value::Empty
                }
            }
            Expression::IsInteger(operand) => {
                let left = self.value(operand, needed).as_number(at).unwrap_or(0.0);
                let right = self.value(operand, needed).as_number(at).unwrap_or(0.0);
                Value::Logic((left - f64::from(builtins::trunc(right))).abs() < 1e-11)
            }
            Expression::Unary(op, operand) => {
                let value = self.value(operand, needed);
                if !needed {
                    return Value::Empty;
                }
                match op {
                    Op::Not => Value::Logic(!value.as_bool(at).unwrap_or(false)),
                    Op::Minus => Value::Number(-value.as_number(at).unwrap_or(0.0)),
                    _ => Value::Number(value.as_number(at).unwrap_or(0.0)),
                }
            }
            Expression::Binary(op, left, right) => {
                let left = self.value(left, needed);
                let right = self.value(right, needed);
                if !needed {
                    return Value::Empty;
                }
                match op {
                    Op::And | Op::Or => {
                        let left = left.as_bool(at).unwrap_or(false);
                        let right = right.as_bool(at).unwrap_or(false);
                        Value::Logic(if *op == Op::And {
                            left && right
                        } else {
                            left || right
                        })
                    }
                    Op::Plus
                        if matches!(left, Value::Text(_)) || matches!(right, Value::Text(_)) =>
                    {
                        Value::Text(format!(
                            "{}{}",
                            left.as_text(at).unwrap_or(""),
                            right.as_text(at).unwrap_or("")
                        ))
                    }
                    Op::Plus => Value::Number(
                        left.as_number(at).unwrap_or(0.0) + right.as_number(at).unwrap_or(0.0),
                    ),
                    _ => operators::binary(*op, left, right, at).unwrap_or(Value::Empty),
                }
            }
        }
    }
}

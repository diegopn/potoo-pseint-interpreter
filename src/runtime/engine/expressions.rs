use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn evaluate(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
    ) -> Result<Value, Diagnostic> {
        self.nested(expr.1, |runtime| runtime.evaluate_inner(frame, expr))
    }

    pub(super) fn evaluate_inner(
        &mut self,
        frame: &mut Frame<'a>,
        Expr(expr, at, _): &Expr<'a>,
    ) -> Result<Value, Diagnostic> {
        Ok(match expr {
            Expression::Literal(value) => value.clone(),
            Expression::Variable(place) => {
                if self.is_callable(place.0.0) {
                    self.call(frame, place)?
                } else {
                    self.address(frame, place, false)?.get(*at)?
                }
            }
            Expression::IsInteger(operand) => {
                let left = self
                    .evaluate_as(frame, operand, Type::Real)?
                    .as_number(*at)?;
                let right = self.evaluate(frame, operand)?.as_number(*at)?;
                Value::Logic((left - f64::from(builtins::trunc(right))).abs() < 1e-11)
            }
            Expression::Unary(op, operand) => {
                let allowed = if *op == Op::Not {
                    TypeSet::LOGIC
                } else {
                    TypeSet::NUMBER
                };
                let candidates = self.determine_types(frame, operand)?;
                if candidates == TypeSet::EMPTY {
                    self.evaluate(frame, operand)?;
                    return Err(at.error("No coinciden los tipos."));
                }
                if candidates != allowed {
                    self.apply_expected_type(frame, operand, allowed)?;
                }
                let value = self.evaluate_operand(frame, operand, allowed)?;
                match op {
                    Op::Not => Value::Logic(!value.as_bool(*at)?),
                    Op::Plus => Value::Number(value.as_number(*at)?),
                    Op::Minus => Value::Number(-value.as_number(*at)?),
                    _ => unreachable!("invalid unary operator"),
                }
            }
            Expression::Binary(op @ (Op::And | Op::Or), left, right) => {
                let (left_types, right_types) =
                    self.operator_operand_types(frame, left, right, *at)?;
                let allowed = TypeSet::LOGIC;
                if left_types != allowed {
                    self.apply_expected_type(frame, left, allowed)?;
                }
                if right_types != allowed {
                    self.apply_expected_type(frame, right, allowed)?;
                }
                let left_value = self
                    .evaluate_operand(frame, left, allowed)?
                    .as_bool(left.1)?;
                let value = if left_value == (*op == Op::Or) {
                    left_value
                } else {
                    self.evaluate_operand(frame, right, allowed)?
                        .as_bool(right.1)?
                };
                Value::Logic(value)
            }
            Expression::Binary(Op::Plus, left, right) => {
                self.evaluate_sum(frame, left, right, *at)?
            }
            Expression::Binary(op, left, right) => {
                self.evaluate_binary(frame, *op, left, right, *at)?
            }
        })
    }
}

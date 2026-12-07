use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn condition(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
    ) -> Result<bool, Diagnostic> {
        self.evaluate_as(frame, expr, Type::Logic)?.as_bool(expr.1)
    }

    pub(super) fn is_callable(&self, name: &str) -> bool {
        builtins::signature(name).is_some() || self.routine_indices.contains_key(name)
    }

    pub(super) fn constrain_expression(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
        allowed: TypeSet,
    ) -> Result<(), Diagnostic> {
        self.nested(expr.1, |runtime| match &expr.0 {
            Expression::Variable(place) if !runtime.is_callable(place.0.0) => {
                Self::slot(frame, place.0)
                    .slot
                    .borrow_mut()
                    .constrain(allowed, expr.1)
            }
            Expression::Unary(Op::Plus | Op::Minus, operand) => {
                runtime.constrain_expression(frame, operand, allowed)
            }
            Expression::Binary(Op::Plus, left, right) => {
                let current = runtime.determine_sum_types(frame, left, right)?;
                if current == TypeSet::EMPTY || current.intersection(allowed) == Some(current) {
                    return Ok(());
                }
                runtime.constrain_expression(frame, left, allowed)?;
                runtime.constrain_expression(frame, right, allowed)
            }
            _ => Ok(()),
        })
    }

    pub(super) fn apply_expected_type(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
        allowed: TypeSet,
    ) -> Result<(), Diagnostic> {
        if self
            .determine_types(frame, expr)?
            .intersection(allowed)
            .is_none()
        {
            return Err(expr.1.error("No coinciden los tipos."));
        }
        use Op::*;
        match &expr.0 {
            Expression::Unary(Plus | Minus, operand) => self.nested(expr.1, |runtime| {
                runtime.apply_type_if_needed(frame, operand, allowed)
            }),
            Expression::Binary(
                Plus | Minus | Times | Divide | Power | Mod | And | Or,
                left,
                right,
            ) => self.nested(expr.1, |runtime| {
                runtime.apply_type_if_needed(frame, left, allowed)?;
                runtime.apply_type_if_needed(frame, right, allowed)
            }),
            _ => self.constrain_expression(frame, expr, allowed),
        }
    }

    pub(super) fn apply_type_if_needed(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
        allowed: TypeSet,
    ) -> Result<(), Diagnostic> {
        if self.determine_types(frame, expr)? != allowed {
            self.apply_expected_type(frame, expr, allowed)?;
        }
        Ok(())
    }

    pub(super) fn evaluate_as(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
        ty: Type,
    ) -> Result<Value, Diagnostic> {
        let allowed = TypeSet::of(ty);
        self.apply_expected_type(frame, expr, allowed)?;
        self.evaluate_operand(frame, expr, allowed)
    }
}

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn determine_types(
        &mut self,
        frame: &Frame<'a>,
        expr: &Expr<'a>,
    ) -> Result<TypeSet, Diagnostic> {
        self.nested(expr.1, |runtime| {
            use Op::*;
            Ok(match &expr.0 {
                Expression::Literal(value) => value.possible_types(),
                Expression::Variable(Place(Name(name, _), _)) => {
                    if let Some(signature) = builtins::signature(name) {
                        TypeSet::of(signature.result)
                    } else if let Some(&returns) = runtime.return_types.get(name) {
                        returns
                    } else {
                        frame
                            .get(name)
                            .map_or(TypeSet::ANY, |address| address.slot.borrow().types)
                    }
                }
                Expression::Unary(Not, _)
                | Expression::IsInteger(_)
                | Expression::Binary(And | Or | Eq | Ne | Lt | Le | Gt | Ge, _, _) => {
                    TypeSet::LOGIC
                }
                Expression::Binary(Plus, left, right) => {
                    runtime.determine_sum_types(frame, left, right)?
                }
                Expression::Unary(..) | Expression::Binary(..) => TypeSet::NUMBER,
            })
        })
    }

    pub(super) fn determine_sum_types(
        &mut self,
        frame: &Frame<'a>,
        left: &Expr<'a>,
        right: &Expr<'a>,
    ) -> Result<TypeSet, Diagnostic> {
        let left = self.determine_types(frame, left)?;
        let right = self.determine_types(frame, right)?;
        Ok(addition_types(left, right).unwrap_or(TypeSet::EMPTY))
    }

    pub(super) fn evaluate_operand(
        &mut self,
        frame: &mut Frame<'a>,
        expr: &Expr<'a>,
        allowed: TypeSet,
    ) -> Result<Value, Diagnostic> {
        let value = self.evaluate(frame, expr)?;
        if let Expression::Variable(Place(Name(name, _), _)) = &expr.0
            && self.is_callable(name)
            && value.possible_types().intersection(allowed).is_none()
        {
            return Err(expr.1.error("No coinciden los tipos."));
        }
        Ok(value)
    }

    pub(super) fn operator_operand_types(
        &mut self,
        frame: &mut Frame<'a>,
        left: &Expr<'a>,
        right: &Expr<'a>,
        at: Position,
    ) -> Result<(TypeSet, TypeSet), Diagnostic> {
        let left_types = self.determine_types(frame, left)?;
        let right_types = self.determine_types(frame, right)?;
        if left_types == TypeSet::EMPTY || right_types == TypeSet::EMPTY {
            // Let the invalid operand report its error after the preceding operand has run.
            self.evaluate(frame, left)?;
            self.evaluate(frame, right)?;
            return Err(at.error("No coinciden los tipos."));
        }
        Ok((left_types, right_types))
    }

    pub(super) fn evaluate_sum(
        &mut self,
        frame: &mut Frame<'a>,
        left: &Expr<'a>,
        right: &Expr<'a>,
        at: Position,
    ) -> Result<Value, Diagnostic> {
        let (left_types, right_types) = self.operator_operand_types(frame, left, right, at)?;
        let allowed =
            addition_types(left_types, right_types).ok_or_else(|| addition_type_error(at))?;
        if left_types != allowed {
            self.constrain_expression(frame, left, allowed)?;
        }
        if right_types != allowed {
            self.constrain_expression(frame, right, allowed)?;
        }

        let left = self.evaluate_operand(frame, left, allowed)?;
        let right = self.evaluate_operand(frame, right, allowed)?;
        if left
            .possible_types()
            .intersection(right.possible_types())
            .and_then(|possible| possible.intersection(allowed))
            .is_none()
        {
            return Err(addition_type_error(at));
        }
        // When both candidates remain, the reference adds numerically.
        if allowed == TypeSet::TEXT {
            Ok(Value::Text(
                [left.as_text(at)?, right.as_text(at)?].concat(),
            ))
        } else {
            Ok(Value::Number(
                addition_number(&left, at)? + addition_number(&right, at)?,
            ))
        }
    }

    pub(super) fn evaluate_binary(
        &mut self,
        frame: &mut Frame<'a>,
        op: Op,
        left: &Expr<'a>,
        right: &Expr<'a>,
        at: Position,
    ) -> Result<Value, Diagnostic> {
        let (left_types, right_types) = self.operator_operand_types(frame, left, right, at)?;
        if matches!(op, Op::Minus | Op::Times | Op::Divide | Op::Power | Op::Mod) {
            let allowed = TypeSet::NUMBER;
            if left_types != allowed {
                self.apply_expected_type(frame, left, allowed)?;
            }
            if right_types != allowed {
                self.apply_expected_type(frame, right, allowed)?;
            }
            let left = self.evaluate_operand(frame, left, allowed)?;
            let right = self.evaluate_operand(frame, right, allowed)?;
            return binary(op, left, right, at);
        }
        let left_value = self.evaluate(frame, left)?;
        let right_value = self.evaluate(frame, right)?;
        if let Some(ty) = left_value.ty().or_else(|| right_value.ty()) {
            let allowed = TypeSet::of(ty);
            self.constrain_expression(frame, left, allowed)?;
            self.constrain_expression(frame, right, allowed)?;
        }
        binary(op, left_value, right_value, at)
    }
}

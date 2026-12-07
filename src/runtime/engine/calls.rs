use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn call(
        &mut self,
        frame: &mut Frame<'a>,
        Place(Name(name, at), args): &Place<'a>,
    ) -> Result<Value, Diagnostic> {
        let args = args.as_deref().unwrap_or(&[]);
        if let Some(signature) = builtins::signature(name) {
            let mut values = Vec::with_capacity(args.len());
            for (arg, ty) in args.iter().zip(signature.params) {
                let expected = if *ty == Type::Integer {
                    Type::Real
                } else {
                    *ty
                };
                let value = self.evaluate_as(frame, arg, expected)?;
                if !(match ty {
                    Type::Integer => value.as_number(arg.1).is_ok(),
                    ty => ty.accepts(&value),
                }) {
                    return Err(arg.1.error("Tipo de dato incorrecto en el argumento."));
                }
                values.push(value);
            }
            return builtins::evaluate(name, &values, *at, &mut self.random);
        }
        let routine_index = *self
            .routine_indices
            .get(name)
            .ok_or_else(|| at.error(format!("Subproceso no definido ({name}).")))?;
        let routine = &self.program.routines[routine_index];
        // Explicit declarations and expression types take effect as this invocation executes.
        let mut locals = Frame::new();
        for (arg, (param, passage)) in args.iter().zip(&routine.params) {
            let place = match &arg.0 {
                Expression::Variable(place) if !self.is_callable(place.0.0) => Some(place),
                _ => None,
            };
            let is_array = place
                .is_some_and(|place| place.1.is_none() && Self::slot(frame, place.0).is_array());
            let actual = if is_array || *passage == Passage::Reference {
                if *passage == Passage::Value {
                    return Err(arg
                        .1
                        .error("Los arreglos solo pueden pasarse por referencia."));
                }
                let reference = place.ok_or_else(|| {
                    arg.1
                        .error("No puede utilizar una expresión en un pasaje por referencia.")
                })?;
                self.address(frame, reference, true)?
            } else if let Some(place) = place {
                self.address(frame, place, false)?.copy(arg.1)?
            } else {
                let value = self.evaluate(frame, arg)?;
                Address::new(value.ty(), value)
            };
            locals.insert(param.0, actual);
        }
        let caller = std::mem::replace(&mut self.routine, name);
        self.call_depth += 1;
        let result = self.block(&mut locals, &routine.body);
        self.call_depth -= 1;
        self.routine = caller;
        result.map_err(|mut diagnostic| {
            diagnostic.backtrace.push(CallSite {
                routine: (*name).to_owned(),
                line: at.line,
                column: at.column,
            });
            diagnostic
        })?;
        match routine.result {
            Some(name) => Self::slot(&mut locals, name).get(name.1),
            None => Ok(Value::Empty),
        }
    }
}

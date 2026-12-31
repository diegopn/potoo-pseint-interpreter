use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn nested<T>(
        &mut self,
        at: Position,
        run: impl FnOnce(&mut Self) -> Result<T, Diagnostic>,
    ) -> Result<T, Diagnostic> {
        if self.nesting >= MAX_NESTING {
            return Err(at.error("Se superó el límite de anidamiento durante la ejecución."));
        }
        self.nesting += 1;
        let result = run(self);
        self.nesting -= 1;
        result
    }

    pub(super) fn block(
        &mut self,
        frame: &mut Frame<'a>,
        statements: &[Line<'a>],
    ) -> Result<(), Diagnostic> {
        let Some(first) = statements.first() else {
            return Ok(());
        };
        self.nested(first.1, |runtime| runtime.block_inner(frame, statements))
    }

    pub(super) fn block_inner(
        &mut self,
        frame: &mut Frame<'a>,
        statements: &[Line<'a>],
    ) -> Result<(), Diagnostic> {
        for Line(statement, at) in statements {
            self.on_line(frame, *at)?;
            match statement {
                Statement::Define(names, ty) => {
                    for &name in names {
                        let address = Self::slot(frame, name);
                        let mut slot = address.slot.borrow_mut();
                        if slot.declared || slot.used || !matches!(slot.scalar, Value::Empty) {
                            return Err(name
                                .1
                                .error(format!("La variable ({}) ya estaba definida.", name.0)));
                        }
                        slot.types = TypeSet::of(*ty);
                        slot.integer = *ty == Type::Integer;
                        slot.declared = true;
                    }
                }
                Statement::Dimension(arrays) => {
                    for Place(name, dims) in arrays {
                        let dims = dims.as_ref().expect("dimensions required by parser");
                        let mut dimensions = Vec::with_capacity(dims.len());
                        for expr in dims {
                            let dim = self.evaluate(frame, expr)?.as_number(expr.1)? as i32;
                            if dim <= 0 {
                                return Err(expr.1.error("Las dimensiones deben ser mayores a 0."));
                            }
                            dimensions.push(dim);
                        }
                        let address = Self::slot(frame, *name);
                        let mut slot = address.slot.borrow_mut();
                        if slot.used || slot.array.is_some() {
                            return Err(name.1.error("Identificador en uso."));
                        }
                        slot.array = Some(Array {
                            dimensions: dimensions.into(),
                            values: HashMap::new(),
                        });
                    }
                }
                Statement::Assign(place, expr) => {
                    let address = self.address(frame, place, false)?;
                    let value = self.evaluate(frame, expr)?;
                    address.set(value, place.0.1)?;
                }
                Statement::Read(places) => {
                    for place in places {
                        let address = self.address(frame, place, false)?;
                        let value = self.read(address.ty(), place.0.1)?;
                        // Input checks integer syntax without imposing an i32 range.
                        address.store(value, place.0.1, false)?;
                    }
                }
                Statement::Write(expressions, newline) => {
                    for expr in expressions {
                        let value = self.evaluate(frame, expr)?;
                        value
                            .write_display(self.output)
                            .map_err(|err| expr.1.error(format!("cannot write output: {err}")))?;
                    }
                    if *newline {
                        self.output
                            .write_all(b"\n")
                            .map_err(|err| at.error(format!("cannot write output: {err}")))?;
                    }
                    self.flush(*at)?;
                }
                Statement::Call(place) => {
                    self.call(frame, place)?;
                }
                Statement::If(expr, yes, no) => {
                    let body = if self.condition(frame, expr)? {
                        yes
                    } else {
                        no
                    };
                    self.block(frame, body)?;
                }
                Statement::While(expr, body) => {
                    while self.condition(frame, expr)? {
                        self.block(frame, body)?;
                        self.on_line(frame, *at)?;
                    }
                }
                Statement::Repeat(body, expr, while_true) => loop {
                    self.block(frame, body)?;
                    self.on_line(frame, expr.1)?;
                    if self.condition(frame, expr)? != *while_true {
                        break;
                    }
                },
                Statement::For(name, first, last, step, body) => {
                    let start = self
                        .evaluate_as(frame, first, Type::Real)?
                        .as_number(first.1)?;
                    let stop = self
                        .evaluate_as(frame, last, Type::Real)?
                        .as_number(last.1)?;
                    let step = match step {
                        Some(expr) => self
                            .evaluate_as(frame, expr, Type::Real)?
                            .as_number(expr.1)?,
                        None if start > stop => -1.0,
                        None => 1.0,
                    };
                    let address = self.address(frame, &Place(*name, None), false)?;
                    address.store(Value::Number(start), name.1, false)?;
                    loop {
                        let counter = address.get(name.1)?.as_number(name.1)?;
                        if if step >= 0.0 {
                            counter > stop
                        } else {
                            counter < stop
                        } {
                            break;
                        }
                        self.block(frame, body)?;
                        self.on_line(frame, *at)?;
                        let counter = address.get(name.1)?.as_number(name.1)?;
                        address.store(Value::Number(counter + step), name.1, false)?;
                    }
                }
                Statement::ForEach(name, array, body) => {
                    let element = self.address(frame, &Place(*name, None), false)?;
                    let address = Self::slot(frame, *array);
                    if !address.is_array() {
                        return Err(array
                            .1
                            .error(format!("La variable ({}) no es un arreglo.", array.0)));
                    }
                    let slot = address.slot;
                    let bounds = slot
                        .borrow()
                        .array
                        .as_ref()
                        .map(|array| array.dimensions.clone())
                        .ok_or_else(|| {
                            array
                                .1
                                .error(format!("La variable ({}) no es un arreglo.", array.0))
                        })?;
                    let mut index = vec![1; bounds.len()];
                    loop {
                        let entry = Address {
                            slot: slot.clone(),
                            index: Some(ArrayIndex::integers(&index)),
                        };
                        element.set(entry.get(name.1)?, name.1)?;
                        self.block(frame, body)?;
                        entry.set(element.get(name.1)?, name.1)?;
                        let Some(last) = index
                            .iter()
                            .zip(bounds.iter())
                            .rposition(|(i, bound)| i < bound)
                        else {
                            break;
                        };
                        index[last] += 1;
                        index[last + 1..].fill(1);
                        self.on_line(frame, *at)?;
                    }
                    let mut slot = element.slot.borrow_mut();
                    if let Some(index) = &element.index {
                        slot.array
                            .as_mut()
                            .expect("indexed slot has an array")
                            .values
                            .remove(index);
                    } else {
                        slot.scalar = Value::Empty;
                    }
                }
                Statement::Switch(selector, cases) => {
                    let selected = self.evaluate(frame, selector)?;
                    if matches!(selected, Value::Logic(_)) {
                        return Err(selector.1.error(
                            "La expresión del SEGUN debe ser de tipo numérica o caracter.",
                        ));
                    }
                    'cases: for (labels, body) in cases {
                        for label in labels {
                            self.on_line(frame, label.1)?;
                            self.evaluate(frame, label)?;
                            if self
                                .evaluate_binary(frame, Op::Eq, selector, label, label.1)?
                                .as_bool(label.1)?
                            {
                                self.block(frame, body)?;
                                break 'cases;
                            }
                        }
                        if labels.is_empty() {
                            self.block(frame, body)?;
                            break;
                        }
                    }
                }
                Statement::Clear => {
                    self.host
                        .clear_screen(self.output)
                        .map_err(|err| at.error(err.to_string()))?;
                }
                Statement::WaitKey => {
                    self.flush(*at)?;
                    self.host
                        .wait_for_key(self.input)
                        .map_err(|err| at.error(err.to_string()))?;
                }
                Statement::Wait(expr, factor) => {
                    let millis = self.evaluate(frame, expr)?.as_number(expr.1)? as i32;
                    if millis > 0 {
                        self.host
                            .wait(Duration::from_millis(millis as u64 * factor))
                            .map_err(|err| at.error(err.to_string()))?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn on_line(&mut self, frame: &Frame<'a>, at: Position) -> Result<(), Diagnostic> {
        if !self.line_events_enabled {
            return Ok(());
        }
        let visit_variables = |visit: &mut dyn FnMut(&str)| {
            for name in frame.keys() {
                visit(name);
            }
        };
        let inspect = |name: &str, subscript: Option<Subscript<'_>>| {
            let address = frame.get(name.to_uppercase().as_str())?;
            let slot = address.slot.borrow();
            let (value, dimensions) = if let Some(array) = &slot.array {
                if let Some(index) = &address.index {
                    if subscript.is_some() {
                        return None;
                    }
                    (array.values.get(index), Vec::new())
                } else if let Some(index) = subscript {
                    let value = match index {
                        Subscript::Integer(index) => {
                            if index.len() != array.dimensions.len()
                                || index
                                    .iter()
                                    .zip(array.dimensions.iter())
                                    .any(|(index, end)| !(1..=*end).contains(index))
                            {
                                return None;
                            }
                            array.values.get(&ArrayIndex::integers(index))
                        }
                        Subscript::Key(keys) => {
                            if keys.len() != array.dimensions.len() {
                                return None;
                            }
                            let key = keys.iter().map(|key| (*key).to_owned()).collect::<Vec<_>>();
                            Some(array.values.get(&ArrayIndex::displayed(key))?)
                        }
                    };
                    (value, Vec::new())
                } else {
                    (None, array.dimensions.to_vec())
                }
            } else {
                if subscript.is_some() {
                    return None;
                }
                (Some(&slot.scalar), Vec::new())
            };
            let value = value
                .filter(|v| !matches!(v, Value::Empty))
                .map(Value::display);
            Some(Variable { value, dimensions })
        };
        let step = Step {
            line: at.line,
            column: at.column,
            routine: self.routine,
            call_depth: self.call_depth,
            visit_variables: &visit_variables,
            inspect: &inspect,
        };
        self.host
            .on_line(&step)
            .map_err(|err| at.error(err.to_string()))
    }
}

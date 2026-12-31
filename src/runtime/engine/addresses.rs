use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn slot(frame: &mut Frame<'a>, Name(name, _): Name<'a>) -> Address {
        frame
            .entry(name)
            .or_insert_with(|| Address::new(None, Value::Empty))
            .clone()
    }

    pub(super) fn address(
        &mut self,
        frame: &mut Frame<'a>,
        Place(name, indexes): &Place<'a>,
        pass_array: bool,
    ) -> Result<Address, Diagnostic> {
        let mut address = Self::slot(frame, *name);
        let Some(indexes) = indexes else {
            if !pass_array && address.is_array() {
                return Err(name
                    .1
                    .error(format!("Faltan subíndices para el arreglo ({}).", name.0)));
            }
            return Ok(address);
        };
        if !address.is_array() {
            return Err(name
                .1
                .error(format!("La variable ({}) no es un arreglo.", name.0)));
        }
        // Keep the original bounds across index expressions without copying them.
        let bounds = address
            .slot
            .borrow()
            .array
            .as_ref()
            .expect("array exists")
            .dimensions
            .clone();
        if indexes.len() != bounds.len() {
            return Err(name.1.error(format!(
                "Cantidad de índices incorrecta para el arreglo ({}).",
                name.0
            )));
        }
        if let [expr] = indexes.as_slice() {
            let value = self.evaluate(frame, expr)?;
            let truncated = value.as_number(expr.1)? as i32;
            let upper = bounds[0];
            if truncated < 1 || truncated > upper {
                let subscript = value.display();
                return Err(expr.1.error(format!(
                    "Subíndice ({subscript}) fuera de rango (1...{upper})."
                )));
            }
            // Numeric integer keys need no string allocation.
            address.index = Some(
                if matches!(&value, Value::Number(number) if *number == f64::from(truncated)) {
                    ArrayIndex::Integer(truncated)
                } else {
                    ArrayIndex::displayed(vec![value.display()])
                },
            );
            return Ok(address);
        }
        let mut index = Vec::with_capacity(indexes.len());
        for (expr, &upper) in indexes.iter().zip(bounds.iter()) {
            let value = self.evaluate(frame, expr)?;
            let truncated = value.as_number(expr.1)? as i32;
            let subscript = value.display();
            if truncated < 1 || truncated > upper {
                return Err(expr.1.error(format!(
                    "Subíndice ({subscript}) fuera de rango (1...{upper})."
                )));
            }
            // The reference checks the truncated index and uses the displayed value as its key.
            index.push(subscript);
        }
        address.index = Some(ArrayIndex::displayed(index));
        Ok(address)
    }
}

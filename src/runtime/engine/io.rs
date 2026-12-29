use super::*;

impl<'a, R: BufRead, W: Write, H: Host> Runtime<'a, '_, R, W, H> {
    pub(super) fn flush(&mut self, at: Position) -> Result<(), Diagnostic> {
        self.output
            .flush()
            .map_err(|err| at.error(format!("cannot flush output: {err}")))
    }

    pub(super) fn read(&mut self, ty: Option<Type>, at: Position) -> Result<Value, Diagnostic> {
        self.output
            .write_all(b"> ")
            .map_err(|err| at.error(format!("cannot write prompt: {err}")))?;
        self.flush(at)?;
        self.line.clear();
        if self
            .host
            .read_line(self.input, self.output, &mut self.line)
            .map_err(|err| at.error(format!("cannot read input: {err}")))?
            == 0
        {
            return Err(at.error("Sin entradas disponibles."));
        }
        let line = self.line.trim_end_matches(['\r', '\n']);
        let upper = line.to_ascii_uppercase();
        let text = if matches!(upper.as_str(), "VERDADERO" | "FALSO") {
            &upper
        } else {
            line
        };
        let bad_type = || at.error("No coinciden los tipos.");
        match ty {
            Some(Type::Logic) => match upper.as_str() {
                "VERDADERO" | "V" | "1" => Ok(Value::Logic(true)),
                "FALSO" | "F" | "0" | "" => Ok(Value::Logic(false)),
                _ => Err(bad_type()),
            },
            Some(ty @ (Type::Integer | Type::Real)) => {
                let number = Value::input_number(text).ok_or_else(bad_type)?;
                if ty == Type::Integer && line.contains('.') {
                    return Err(
                        at.error("No coinciden los tipos, el valor ingresado debe ser un entero.")
                    );
                }
                Ok(Value::Number(number))
            }
            Some(Type::Text) => Ok(Value::Text(text.to_owned())),
            None => {
                let possible = match text {
                    "" | "VERDADERO" | "FALSO" => TypeSet::ANY,
                    text if decimal(text).is_some() => TypeSet::TEXT_OR_NUMBER,
                    _ => TypeSet::TEXT,
                };
                Ok(Value::Input(text.to_owned(), possible))
            }
        }
    }
}

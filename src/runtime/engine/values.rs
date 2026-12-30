use super::*;

impl Type {
    pub(crate) fn default_value(self) -> Value {
        match self {
            Self::Integer | Self::Real => Value::Number(0.0),
            Self::Logic => Value::Logic(false),
            Self::Text => Value::Text(String::new()),
        }
    }

    pub(super) fn accepts(self, value: &Value) -> bool {
        if !value.allows(self) {
            return false;
        }
        if self == Self::Integer && !matches!(value, Value::Empty) {
            let number = match value {
                Value::Number(n) => Some(*n),
                Value::Input(text, _) => Value::input_number(text),
                _ => None,
            };
            return number.is_some_and(|n| {
                n.fract() == 0.0 && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&n)
            });
        }
        true
    }
}

impl Value {
    pub(super) fn input_number(text: &str) -> Option<f64> {
        match text {
            // Logical input remains ambiguous until its context chooses a type.
            "VERDADERO" | "FALSO" => Some(0.0),
            _ => decimal(text),
        }
    }

    pub(super) fn possible_types(&self) -> TypeSet {
        match self {
            Self::Number(_) => TypeSet::NUMBER,
            Self::Logic(_) => TypeSet::LOGIC,
            Self::Text(_) => TypeSet::TEXT,
            Self::Input(_, types) => *types,
            Self::Empty => TypeSet::ANY,
        }
    }

    pub(super) fn allows(&self, ty: Type) -> bool {
        self.possible_types()
            .intersection(TypeSet::of(ty))
            .is_some()
    }

    pub(super) fn ty(&self) -> Option<Type> {
        self.possible_types().known()
    }

    pub(super) fn display(&self) -> String {
        match self {
            Self::Number(value) => display_number(*value),
            Self::Logic(true) => String::from("VERDADERO"),
            Self::Logic(false) => String::from("FALSO"),
            Self::Text(text) | Self::Input(text, _) => text.clone(),
            Self::Empty => String::new(),
        }
    }

    pub(super) fn write_display(&self, output: &mut impl Write) -> std::io::Result<()> {
        match self {
            Self::Number(value) => {
                let display = display_number(*value);
                output.write_all(display.as_bytes())
            }
            Self::Logic(true) => output.write_all(b"VERDADERO"),
            Self::Logic(false) => output.write_all(b"FALSO"),
            Self::Text(text) | Self::Input(text, _) => output.write_all(text.as_bytes()),
            Self::Empty => Ok(()),
        }
    }

    pub(crate) fn as_bool(&self, at: Position) -> Result<bool, Diagnostic> {
        match self {
            Self::Logic(value) => Ok(*value),
            Self::Input(text, _) if self.allows(Type::Logic) => Ok(text == "VERDADERO"),
            Self::Empty => Ok(false),
            _ => Err(at.error("Se esperaba un valor lógico.")),
        }
    }

    pub(crate) fn as_number(&self, at: Position) -> Result<f64, Diagnostic> {
        match self {
            Self::Number(value) => Ok(*value),
            Self::Input(text, _) if self.allows(Type::Real) => {
                Self::input_number(text).ok_or_else(|| at.error("Se esperaba un valor numérico."))
            }
            Self::Empty => Ok(0.0),
            _ => Err(at.error("Se esperaba un valor numérico.")),
        }
    }

    pub(crate) fn as_text(&self, at: Position) -> Result<&str, Diagnostic> {
        match self {
            Self::Text(value) => Ok(value),
            Self::Input(value, _) if self.allows(Type::Text) => Ok(value),
            Self::Empty => Ok(""),
            _ => Err(at.error("Se esperaba una cadena de caracteres.")),
        }
    }
}

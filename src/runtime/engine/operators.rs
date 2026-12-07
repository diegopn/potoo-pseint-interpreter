use super::*;

pub(super) fn addition_types(left: TypeSet, right: TypeSet) -> Option<TypeSet> {
    left.intersection(right)
        .and_then(|possible| possible.intersection(TypeSet::TEXT_OR_NUMBER))
}

pub(super) fn addition_type_error(at: Position) -> Diagnostic {
    at.error("No coinciden los tipos (+). Los operandos deben ser de igual tipo.")
}

pub(super) fn addition_number(value: &Value, at: Position) -> Result<f64, Diagnostic> {
    let text = match value {
        Value::Text(text) | Value::Input(text, _) => text,
        _ => return value.as_number(at),
    };
    // Numeric addition uses numeric string conversion after choosing a compatible operand type.
    Ok(c_atof(text))
}

pub(super) fn binary(op: Op, left: Value, right: Value, at: Position) -> Result<Value, Diagnostic> {
    use Op::*;
    use Value::*;
    let ty = match op {
        Minus | Times | Divide | Power | Mod => Type::Real,
        _ => left.ty().or_else(|| right.ty()).unwrap_or_else(|| {
            if Type::Real.accepts(&left) && Type::Real.accepts(&right) {
                Type::Real
            } else if matches!(op, Eq | Ne)
                && Type::Logic.accepts(&left)
                && Type::Logic.accepts(&right)
            {
                Type::Logic
            } else {
                Type::Text
            }
        }),
    };
    let typed = |value: Value| match value {
        Empty | Input(..) => match ty {
            Type::Real | Type::Integer => value.as_number(at).map(Number),
            Type::Logic => value.as_bool(at).map(Logic),
            Type::Text => value.as_text(at).map(|text| Text(text.to_owned())),
        },
        value => Ok(value),
    };
    let left = typed(left)?;
    let right = typed(right)?;
    match (left, right) {
        (Number(left), Number(right)) => {
            let epsilon = 1e-11;
            let result = match op {
                Eq => return Ok(Logic((left - right).abs() < epsilon)),
                Ne => return Ok(Logic((left - right).abs() >= epsilon)),
                Lt => return Ok(Logic(left + epsilon < right)),
                Le => return Ok(Logic(left - epsilon <= right)),
                Gt => return Ok(Logic(left - epsilon > right)),
                Ge => return Ok(Logic(left + epsilon >= right)),
                Minus => left - right,
                Times => left * right,
                Divide if right == 0.0 => return Err(at.error("División por cero.")),
                Divide => left / right,
                Mod if right.floor() == 0.0 => {
                    return Err(
                        at.error("El segundo operando para el operador MOD no puede ser cero.")
                    );
                }
                Mod if left.fract() == 0.0 && right.fract() == 0.0 => {
                    (left as i64).checked_rem(right as i64).unwrap_or(0) as f64
                }
                Mod => {
                    return Err(at.error("Los operandos para el operador MOD deben ser enteros."));
                }
                Power => left.powf(right),
                _ => return Err(at.error("Operador numérico inválido.")),
            };
            Ok(Number(result))
        }
        (Text(left), Text(right)) => Ok(match op {
            Eq => Logic(left == right),
            Ne => Logic(left != right),
            Lt => Logic(left < right),
            Le => Logic(left <= right),
            Gt => Logic(left > right),
            Ge => Logic(left >= right),
            _ => return Err(at.error("Operador inválido para cadenas de caracteres.")),
        }),
        (Logic(left), Logic(right)) => Ok(match op {
            Eq => Logic(left == right),
            Ne => Logic(left != right),
            _ => return Err(at.error("Operador inválido para valores lógicos.")),
        }),
        _ => Err(at.error("No coinciden los tipos.")),
    }
}

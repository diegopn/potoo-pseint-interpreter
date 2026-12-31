use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::rc::Rc;
use std::time::Duration;

use crate::builtins::{self, Random, decimal, display_number};
use crate::check::Types;
use crate::parser::{
    Expr, Expression, Line, Name, Op, Passage, Place, Program, Statement, Type, TypeSet, Value,
};
use crate::{CallSite, Diagnostic, Host, MAX_NESTING, Position, Step, Subscript, Variable};

pub(crate) fn execute<'a>(
    program: &Program<'a>,
    types: &Types<'a>,
    input: &mut impl BufRead,
    output: &mut impl Write,
    host: &mut impl Host,
) -> Result<(), Diagnostic> {
    let mut random = Random::new(host.random_seed());
    seed::advance(program, &mut random);
    let routine_indices = program
        .routines
        .iter()
        .enumerate()
        .map(|(index, routine)| (routine.name.0, index))
        .collect();
    let line_events_enabled = host.line_events_enabled();
    let mut runtime = Runtime {
        program,
        routine_indices,
        return_types: &types.returns,
        input,
        output,
        host,
        random,
        line: String::new(),
        routine: program.main.name.0,
        call_depth: 0,
        nesting: 0,
        line_events_enabled,
    };
    runtime.block(&mut seed_frame(&types.main), &program.main.body)
}

type Frame<'a> = HashMap<&'a str, Address>;

struct Slot {
    types: TypeSet,
    integer: bool,
    declared: bool,
    scalar: Value,
    used: bool,
    array: Option<Array>,
}

impl Slot {
    fn ty(&self) -> Option<Type> {
        if self.integer {
            Some(Type::Integer)
        } else {
            self.types.known()
        }
    }

    fn constrain(&mut self, allowed: TypeSet, at: Position) -> Result<(), Diagnostic> {
        self.types = self
            .types
            .intersection(allowed)
            .ok_or_else(|| at.error("No coinciden los tipos."))?;
        Ok(())
    }
}

struct Array {
    dimensions: Rc<[i32]>,
    values: HashMap<ArrayIndex, Value>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum ArrayIndex {
    Integer(i32),
    Displayed(Rc<[String]>),
}

impl ArrayIndex {
    fn displayed(parts: Vec<String>) -> Self {
        if let [part] = parts.as_slice()
            && let Ok(number) = part.parse::<i32>()
            && number.to_string() == *part
        {
            return Self::Integer(number);
        }
        Self::Displayed(parts.into())
    }

    fn integers(parts: &[i32]) -> Self {
        match parts {
            [number] => Self::Integer(*number),
            _ => Self::Displayed(parts.iter().map(i32::to_string).collect()),
        }
    }
}

#[derive(Clone)]
struct Address {
    slot: Rc<RefCell<Slot>>,
    index: Option<ArrayIndex>,
}

impl Address {
    fn new(ty: Option<Type>, scalar: Value) -> Self {
        let slot = Rc::new(RefCell::new(Slot {
            types: ty.map_or_else(|| scalar.possible_types(), TypeSet::of),
            integer: ty == Some(Type::Integer),
            scalar,
            declared: false,
            used: false,
            array: None,
        }));
        Self { slot, index: None }
    }

    fn is_array(&self) -> bool {
        self.index.is_none() && self.slot.borrow().array.is_some()
    }

    fn ty(&self) -> Option<Type> {
        self.slot.borrow().ty()
    }

    fn get(&self, at: Position) -> Result<Value, Diagnostic> {
        let mut slot = self.slot.borrow_mut();
        slot.used = true;
        let value = match &self.index {
            Some(index) => slot
                .array
                .as_ref()
                .and_then(|array| array.values.get(index))
                .unwrap_or(&Value::Empty),
            None => &slot.scalar,
        };
        Ok(match value {
            Value::Empty => slot.ty().map_or(Value::Empty, Type::default_value),
            Value::Input(text, _) => match slot.ty() {
                Some(Type::Real | Type::Integer) => Value::Number(value.as_number(at)?),
                Some(Type::Logic) => Value::Logic(value.as_bool(at)?),
                Some(Type::Text) => Value::Text(text.clone()),
                None => Value::Input(text.clone(), slot.types),
            },
            value => value.clone(),
        })
    }

    fn copy(&self, at: Position) -> Result<Self, Diagnostic> {
        let value = self.get(at)?;
        let slot = self.slot.borrow();
        let copy = Self::new(slot.ty(), value);
        copy.slot.borrow_mut().types = slot.types;
        Ok(copy)
    }

    fn set(&self, value: Value, at: Position) -> Result<(), Diagnostic> {
        self.store(value, at, true)
    }

    fn store(&self, value: Value, at: Position, check_integer: bool) -> Result<(), Diagnostic> {
        let mut slot = self.slot.borrow_mut();
        if check_integer && slot.integer && !Type::Integer.accepts(&value) {
            if Type::Real.accepts(&value) {
                return Err(
                    at.error("No coinciden los tipos, el valor a asignar debe ser un entero.")
                );
            }
            return Err(at.error("No coinciden los tipos."));
        }
        slot.constrain(value.possible_types(), at)?;
        slot.used = true;
        if let Some(index) = &self.index {
            slot.array
                .as_mut()
                .expect("indexed slot has an array")
                .values
                .insert(index.clone(), value);
        } else {
            slot.scalar = value;
        }
        Ok(())
    }
}

fn seed_frame<'a>(types: &HashMap<&'a str, Type>) -> Frame<'a> {
    types
        .iter()
        .map(|(&name, &ty)| (name, Address::new(Some(ty), Value::Empty)))
        .collect()
}

struct Runtime<'a, 'run, R, W, H> {
    program: &'run Program<'a>,
    routine_indices: HashMap<&'a str, usize>,
    return_types: &'run HashMap<&'a str, TypeSet>,
    input: &'run mut R,
    output: &'run mut W,
    host: &'run mut H,
    random: Random,
    line: String,
    routine: &'a str,
    call_depth: usize,
    nesting: usize,
    line_events_enabled: bool,
}

mod addresses;
mod calls;
mod execution;
mod expressions;
mod io;
mod numbers;
mod operators;
mod seed;
mod types;
mod values;

use numbers::c_atof;
use operators::{addition_number, addition_type_error, addition_types, binary};

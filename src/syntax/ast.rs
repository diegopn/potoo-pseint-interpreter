use crate::{Diagnostic, MAX_NESTING, Position};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Integer,
    Real,
    Logic,
    Text,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeSet(u8);

impl TypeSet {
    pub const EMPTY: Self = Self(0);
    pub const NUMBER: Self = Self(1);
    pub const LOGIC: Self = Self(2);
    pub const TEXT: Self = Self(4);
    pub const ANY: Self = Self(7);
    pub const TEXT_OR_NUMBER: Self = Self(Self::TEXT.0 | Self::NUMBER.0);
    pub const TEXT_OR_LOGIC: Self = Self(Self::TEXT.0 | Self::LOGIC.0);

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub fn of(ty: Type) -> Self {
        match ty {
            Type::Integer | Type::Real => Self::NUMBER,
            Type::Logic => Self::LOGIC,
            Type::Text => Self::TEXT,
        }
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        let shared = self.0 & other.0;
        (shared != 0).then_some(Self(shared))
    }

    pub fn known(self) -> Option<Type> {
        match self {
            Self::NUMBER => Some(Type::Real),
            Self::LOGIC => Some(Type::Logic),
            Self::TEXT => Some(Type::Text),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub(crate) enum Value {
    Number(f64),
    Logic(bool),
    Text(String),
    Empty,
    Input(String, TypeSet),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Plus,
    Minus,
    Times,
    Divide,
    Power,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
}

#[derive(Clone, Copy)]
pub(crate) struct Name<'a>(pub &'a str, pub Position);

#[derive(Clone)]
pub(crate) struct Expr<'a>(pub Expression<'a>, pub Position, pub(crate) usize);

impl<'a> Expr<'a> {
    pub(super) fn new(kind: Expression<'a>, at: Position) -> Result<Self, Diagnostic> {
        let child_depth = match &kind {
            Expression::Literal(_) | Expression::Variable(Place(_, None)) => 0,
            Expression::Variable(Place(_, Some(args))) => {
                args.iter().map(|arg| arg.2).max().unwrap_or(0)
            }
            Expression::Unary(_, expr) | Expression::IsInteger(expr) => expr.2,
            Expression::Binary(_, left, right) => left.2.max(right.2),
        };
        if child_depth >= MAX_NESTING {
            return Err(at.error("La expresión supera el límite de anidamiento."));
        }
        Ok(Self(kind, at, child_depth + 1))
    }
}

#[derive(Clone)]
pub(crate) enum Expression<'a> {
    Literal(Value),
    Variable(Place<'a>),
    IsInteger(Box<Expr<'a>>),
    Unary(Op, Box<Expr<'a>>),
    Binary(Op, Box<Expr<'a>>, Box<Expr<'a>>),
}

#[derive(Clone)]
pub(crate) struct Place<'a>(pub Name<'a>, pub Option<Vec<Expr<'a>>>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Passage {
    Default,
    Value,
    Reference,
}

pub(crate) struct Routine<'a> {
    pub name: Name<'a>,
    pub result: Option<Name<'a>>,
    pub params: Vec<(Name<'a>, Passage)>,
    pub body: Vec<Line<'a>>,
}

pub(crate) struct Program<'a> {
    pub main: Routine<'a>,
    pub routines: Vec<Routine<'a>>,
}

pub(crate) struct Line<'a>(pub Statement<'a>, pub Position);

pub(crate) type Case<'a> = (Vec<Expr<'a>>, Vec<Line<'a>>);

pub(crate) enum Statement<'a> {
    Define(Vec<Name<'a>>, Type),
    Dimension(Vec<Place<'a>>),
    Assign(Place<'a>, Expr<'a>),
    Read(Vec<Place<'a>>),
    Write(Vec<Expr<'a>>, bool),
    Call(Place<'a>),
    If(Expr<'a>, Vec<Line<'a>>, Vec<Line<'a>>),
    While(Expr<'a>, Vec<Line<'a>>),
    Repeat(Vec<Line<'a>>, Expr<'a>, bool),
    For(
        Name<'a>,
        Expr<'a>,
        Expr<'a>,
        Option<Expr<'a>>,
        Vec<Line<'a>>,
    ),
    ForEach(Name<'a>, Name<'a>, Vec<Line<'a>>),
    Switch(Expr<'a>, Vec<Case<'a>>),
    Clear,
    WaitKey,
    Wait(Expr<'a>, u64),
}

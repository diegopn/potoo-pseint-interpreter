use super::keywords as kw;
use crate::lexer::{Kind, Token};
use crate::{Diagnostic, MAX_NESTING};

pub(crate) use super::ast::{
    Expr, Expression, Line, Name, Op, Passage, Place, Program, Routine, Statement, Type, TypeSet,
    Value,
};

const MAIN: &[&str] = &[kw::PROCESO, kw::ALGORITMO];
const SUBPROGRAM: &[&str] = &[kw::SUBPROCESO, kw::SUBALGORITMO, kw::FUNCION, kw::FUNCIÓN];

pub(crate) fn parse(tokens: &[Token]) -> Result<Program<'_>, Diagnostic> {
    parse_with_mode(tokens, false)
}

pub(crate) fn parse_for_editor(tokens: &[Token]) -> Result<Program<'_>, Diagnostic> {
    parse_with_mode(tokens, true)
}

fn parse_with_mode(tokens: &[Token], editor: bool) -> Result<Program<'_>, Diagnostic> {
    let mut p = Parser {
        tokens,
        index: 0,
        nesting: 0,
        editor,
    };
    let mut main = None;
    let mut routines = Vec::new();
    p.skip_ends();
    while p.current().kind != Kind::Eof {
        if p.any_word(MAIN) {
            if main.is_some() {
                return Err(p.error("only one Algoritmo or Proceso is allowed"));
            }
            let name = p.name()?;
            p.newline()?;
            let body = p.block(MAIN, Stop::End)?;
            p.closing(MAIN)?;
            p.newline()?;
            main = Some(Routine {
                is_function: false,
                name,
                result: None,
                params: Vec::new(),
                body,
            });
        } else if p.any_word(SUBPROGRAM) {
            let is_function = matches!(
                &p.tokens[p.index - 1].kind,
                Kind::Word(word) if matches!(word.as_str(), kw::FUNCION | kw::FUNCIÓN)
            );
            routines.push(p.routine(is_function)?);
        } else {
            return Err(p.error("expected Algoritmo, Proceso, or a subprogram"));
        }
    }
    let main = main.ok_or_else(|| p.error("expected Algoritmo or Proceso"))?;
    Ok(Program { main, routines })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    End,
    Else,
    Repeat,
    Case,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExprContext {
    Plain,
    CaseLabel,
    Output,
}

struct Parser<'a> {
    tokens: &'a [Token],
    index: usize,
    nesting: usize,
    editor: bool,
}

impl<'a> Parser<'a> {
    fn current(&self) -> &'a Token {
        &self.tokens[self.index]
    }

    fn error(&self, message: &str) -> Diagnostic {
        self.current().at.error(message)
    }

    fn take(&mut self, expected: Kind) -> bool {
        if self.current().kind == expected {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn word_at(&self, index: usize, expected: &str) -> bool {
        matches!(self.tokens.get(index).map(|t| &t.kind), Some(Kind::Word(word)) if word == expected)
    }

    fn word(&mut self, expected: &str) -> bool {
        if self.word_at(self.index, expected) {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn any_word(&mut self, words: &[&str]) -> bool {
        words.iter().any(|word| self.word(word))
    }

    fn expect(&mut self, kind: Kind, message: &str) -> Result<(), Diagnostic> {
        if self.take(kind) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn expect_word(&mut self, word: &str) -> Result<(), Diagnostic> {
        if self.word(word) {
            Ok(())
        } else {
            Err(self.error(&format!("expected {word}")))
        }
    }

    fn routine(&mut self, is_function: bool) -> Result<Routine<'a>, Diagnostic> {
        let first = self.name()?;
        let result = (self.take(Kind::Assign) || self.take(Kind::Eq)).then_some(first);
        let name = if result.is_some() {
            self.name()?
        } else {
            first
        };
        let mut params = Vec::new();
        if self.take(Kind::Open) && !self.take(Kind::Close) {
            loop {
                let param = self.name()?;
                let passage = if self.word(kw::POR) {
                    if self.any_word(&[kw::VALOR, kw::COPIA]) {
                        Passage::Value
                    } else {
                        self.expect_word(kw::REFERENCIA)?;
                        Passage::Reference
                    }
                } else {
                    Passage::Default
                };
                params.push((param, passage));
                if !self.take(Kind::Comma) {
                    break;
                }
            }
            self.expect(Kind::Close, "expected ')' after parameters")?;
        }
        self.newline()?;
        let body = self.block(SUBPROGRAM, Stop::End)?;
        self.closing(SUBPROGRAM)?;
        self.newline()?;
        Ok(Routine {
            is_function,
            name,
            result,
            params,
            body,
        })
    }

    fn skip_ends(&mut self) {
        while self.take(Kind::Newline) || self.take(Kind::Semicolon) {}
    }

    fn end(&mut self) -> Result<(), Diagnostic> {
        if self.editor && self.current().kind == Kind::Eof {
            return Ok(());
        }
        if !matches!(self.current().kind, Kind::Newline | Kind::Semicolon) {
            return Err(self.error("expected a line break or ';'"));
        }
        self.skip_ends();
        Ok(())
    }

    fn newline(&mut self) -> Result<(), Diagnostic> {
        if self.editor && self.current().kind == Kind::Eof {
            return Ok(());
        }
        if !self.take(Kind::Newline) {
            return Err(self.error("expected a line break"));
        }
        while self.take(Kind::Newline) {}
        Ok(())
    }

    fn is_closing(&self, ending: &str) -> bool {
        matches!(&self.current().kind, Kind::Word(s) if s.strip_prefix(kw::FIN) == Some(ending))
            || (self.word_at(self.index, kw::FIN) && self.word_at(self.index + 1, ending))
    }

    fn closing(&mut self, endings: &[&str]) -> Result<(), Diagnostic> {
        if self.editor && self.current().kind == Kind::Eof {
            return Ok(());
        }
        let Some(ending) = endings.iter().find(|end| self.is_closing(end)) else {
            return Err(self.error(&format!("expected Fin{}", endings[0].to_ascii_lowercase())));
        };
        self.index += if self.word_at(self.index, kw::FIN) && self.word_at(self.index + 1, ending) {
            2
        } else {
            1
        };
        Ok(())
    }

    fn name(&mut self) -> Result<Name<'a>, Diagnostic> {
        let token = self.current();
        let Kind::Word(name) = &token.kind else {
            return Err(self.error("expected an identifier"));
        };
        if matches!(
            name.as_str(),
            kw::ALGORITMO
                | kw::PROCESO
                | kw::FIN
                | kw::FINPROCESO
                | kw::FINALGORITMO
                | kw::DEFINIR
                | kw::COMO
                | kw::LEER
                | kw::ESCRIBIR
                | kw::IMPRIMIR
                | kw::MOSTRAR
                | kw::INFORMAR
                | kw::SI
                | kw::ENTONCES
                | kw::SINO
                | kw::FINSI
                | kw::MIENTRAS
                | kw::HACER
                | kw::FINMIENTRAS
                | kw::VERDADERO
                | kw::FALSO
                | kw::DIMENSION
                | kw::DIMENSIÓN
                | kw::SUBPROCESO
                | kw::SUBALGORITMO
                | kw::FINSUBALGORITMO
                | kw::FINSUBPROCESO
                | kw::FUNCION
                | kw::FUNCIÓN
                | kw::FINFUNCION
                | kw::FINFUNCIÓN
                | kw::PARA
                | kw::PARACADA
                | kw::FINPARA
                | kw::REPETIR
                | kw::HASTA
                | kw::SEGUN
                | kw::SEGÚN
                | kw::FINSEGUN
                | kw::FINSEGÚN
                | kw::ESPERAR
                | kw::ESPERARTECLA
                | kw::LIMPIAR
                | kw::BORRAR
                | kw::PANTALLA
                | kw::LIMPIARPANTALLA
                | kw::BORRARPANTALLA
                | kw::SIN
                | kw::BAJAR
                | kw::SINBAJAR
                | kw::SALTAR
                | kw::SINSALTAR
        ) {
            return Err(token.at.error(format!("unexpected keyword {name}")));
        }
        self.index += 1;
        Ok(Name(name, token.at))
    }

    fn sequence_at(&self, words: &[&str]) -> bool {
        words
            .iter()
            .enumerate()
            .all(|(i, word)| self.word_at(self.index + i, word))
    }

    fn nested<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, Diagnostic>,
    ) -> Result<T, Diagnostic> {
        if self.nesting >= MAX_NESTING {
            return Err(self.error("Se superó el límite de anidamiento del código."));
        }
        self.nesting += 1;
        let result = parse(self);
        self.nesting -= 1;
        result
    }

    fn block(&mut self, endings: &[&str], stop: Stop) -> Result<Vec<Line<'a>>, Diagnostic> {
        self.nested(|parser| parser.block_inner(endings, stop))
    }

    fn block_inner(&mut self, endings: &[&str], stop: Stop) -> Result<Vec<Line<'a>>, Diagnostic> {
        let mut body = Vec::new();
        while !endings.iter().any(|end| self.is_closing(end))
            && !match stop {
                Stop::Else => self.word_at(self.index, kw::SINO),
                Stop::Repeat => {
                    self.sequence_at(&[kw::HASTA, kw::QUE])
                        || self.sequence_at(&[kw::MIENTRAS, kw::QUE])
                }
                Stop::Case => self.case_start(),
                Stop::End => false,
            }
            && self.current().kind != Kind::Eof
        {
            body.push(self.statement()?);
        }
        Ok(body)
    }

    fn case_start(&self) -> bool {
        if self.sequence_at(&[kw::DE, kw::OTRO, kw::MODO]) {
            return true;
        }
        let mut depth = 0;
        for token in &self.tokens[self.index..] {
            match token.kind {
                Kind::Newline | Kind::Semicolon | Kind::Eof => break,
                Kind::Open => depth += 1,
                Kind::Close => depth -= 1,
                Kind::Colon if depth == 0 => return true,
                Kind::Assign if depth == 0 => break,
                _ => {}
            }
        }
        false
    }

    fn type_name(&mut self) -> Result<Type, Diagnostic> {
        let Kind::Word(word) = &self.current().kind else {
            return Err(self.error("expected a scalar type"));
        };
        let ty = match word.as_str() {
            kw::ENTERO | kw::ENTEROS | kw::ENTERA | kw::ENTERAS => Type::Integer,
            kw::REAL
            | kw::REALES
            | kw::NUMERO
            | kw::NÚMERO
            | kw::NUMEROS
            | kw::NÚMEROS
            | kw::NUMERICO
            | kw::NUMÉRICO
            | kw::NUMERICOS
            | kw::NUMÉRICOS
            | kw::NUMERICA
            | kw::NUMÉRICA
            | kw::NUMERICAS
            | kw::NUMÉRICAS => Type::Real,
            kw::LOGICO
            | kw::LÓGICO
            | kw::LOGICOS
            | kw::LÓGICOS
            | kw::LOGICA
            | kw::LÓGICA
            | kw::LOGICAS
            | kw::LÓGICAS => Type::Logic,
            kw::CARACTER
            | kw::CARÁCTER
            | kw::CARACTERES
            | kw::CADENA
            | kw::CADENAS
            | kw::TEXTO
            | kw::TEXTOS => Type::Text,
            _ => return Err(self.error("expected a scalar type")),
        };
        self.index += 1;
        Ok(ty)
    }

    fn names(&mut self, first: Name<'a>) -> Result<Vec<Name<'a>>, Diagnostic> {
        let mut names = vec![first];
        while self.take(Kind::Comma) {
            names.push(self.name()?);
        }
        Ok(names)
    }

    fn body_start(&mut self, hacer: bool) -> Result<(), Diagnostic> {
        if hacer {
            self.skip_ends();
            Ok(())
        } else {
            self.newline()
        }
    }

    fn for_header(&mut self, each: bool) -> Result<Statement<'a>, Diagnostic> {
        let name = self.name()?;
        if each {
            if !self.any_word(&[kw::DE, kw::EN]) {
                return Err(self.error("expected De or En"));
            }
            let array = self.name()?;
            let hacer = self.word(kw::HACER);
            self.body_start(hacer)?;
            let body = self.block(&[kw::PARA], Stop::End)?;
            self.closing(&[kw::PARA])?;
            return Ok(Statement::ForEach(name, array, body));
        }
        if !self.word(kw::DESDE) {
            self.expect(Kind::Assign, "expected '<-' or Desde")?;
        }
        let first = self.expr()?;
        let early_step = if self.word(kw::CON) {
            self.expect_word(kw::PASO)?;
            Some(self.expr()?)
        } else {
            None
        };
        self.expect_word(kw::HASTA)?;
        let last = self.expr()?;
        let mut hacer = self.word(kw::HACER);
        let step = if self.sequence_at(&[kw::CON, kw::PASO]) {
            self.index += 2;
            let step = self.expr()?;
            hacer |= self.word(kw::HACER);
            if early_step.is_some() {
                return Err(self.error("duplicate Con Paso"));
            }
            Some(step)
        } else {
            early_step
        };
        self.body_start(hacer)?;
        let body = self.block(&[kw::PARA], Stop::End)?;
        self.closing(&[kw::PARA])?;
        Ok(Statement::For(name, first, last, step, body))
    }

    fn switch(&mut self) -> Result<Statement<'a>, Diagnostic> {
        let selector = self.expr()?;
        let hacer = self.word(kw::HACER);
        self.body_start(hacer)?;
        let mut cases = Vec::new();
        while !self.is_closing(kw::SEGUN) && !self.is_closing(kw::SEGÚN) {
            let mut labels = Vec::new();
            if self.sequence_at(&[kw::DE, kw::OTRO, kw::MODO]) {
                self.index += 3;
                self.take(Kind::Colon);
            } else {
                if self.sequence_at(&[kw::SI, kw::ES]) {
                    self.index += 2;
                } else {
                    self.any_word(&[kw::CASO, kw::SIES, kw::OPCION, kw::OPCIÓN]);
                }
                labels.push(self.infix(0, ExprContext::CaseLabel)?);
                while self.take(Kind::Comma) || self.take(Kind::Or) {
                    labels.push(self.infix(0, ExprContext::CaseLabel)?);
                }
                self.expect(Kind::Colon, "expected ':' after case label")?;
            }
            self.skip_ends();
            let body = self.block(&[kw::SEGUN, kw::SEGÚN], Stop::Case)?;
            cases.push((labels, body));
        }
        self.closing(&[kw::SEGUN, kw::SEGÚN])?;
        Ok(Statement::Switch(selector, cases))
    }

    fn statement(&mut self) -> Result<Line<'a>, Diagnostic> {
        let at = self.current().at;
        let statement = if self.word(kw::DEFINIR) {
            let first = self.name()?;
            let names = self.names(first)?;
            self.expect_word(kw::COMO)?;
            Statement::Define(names, self.type_name()?)
        } else if self.any_word(&[kw::DIMENSION, kw::DIMENSIÓN]) {
            let mut arrays = Vec::new();
            loop {
                let name = self.name()?;
                let place = self.place(name)?;
                if place.1.as_ref().is_none_or(Vec::is_empty) {
                    return Err(name.1.error("expected array dimensions"));
                }
                arrays.push(place);
                if !self.take(Kind::Comma) {
                    break;
                }
            }
            Statement::Dimension(arrays)
        } else if self.word(kw::LEER) {
            let mut targets = Vec::new();
            while !(self.editor
                && matches!(
                    self.current().kind,
                    Kind::Newline | Kind::Eof | Kind::Semicolon
                ))
            {
                let name = self.name()?;
                targets.push(self.place(name)?);
                if self.editor
                    && self.current().kind == Kind::Comma
                    && self.tokens.get(self.index + 1).is_some_and(|t| {
                        matches!(t.kind, Kind::Newline | Kind::Eof | Kind::Semicolon)
                    })
                {
                    self.index += 1;
                    break;
                }
                if !(self.take(Kind::Comma)
                    || (self.current().spaced && matches!(self.current().kind, Kind::Word(_))))
                {
                    break;
                }
            }
            Statement::Read(targets)
        } else if self.any_word(&[kw::ESCRIBIR, kw::IMPRIMIR, kw::MOSTRAR, kw::INFORMAR]) {
            let mut newline = !self.no_newline();
            let mut values = if self.editor
                && matches!(
                    self.current().kind,
                    Kind::Newline | Kind::Eof | Kind::Semicolon
                ) {
                Vec::new()
            } else {
                vec![self.infix(0, ExprContext::Output)?]
            };
            loop {
                if self.no_newline() {
                    newline = false;
                }
                if !(self.take(Kind::Comma) || (self.current().spaced && self.starts_expr())) {
                    break;
                }
                if self.no_newline() {
                    newline = false;
                }
                if self.editor
                    && matches!(
                        self.current().kind,
                        Kind::Newline | Kind::Eof | Kind::Semicolon
                    )
                {
                    break;
                }
                values.push(self.infix(0, ExprContext::Output)?);
            }
            Statement::Write(values, newline)
        } else if self.word(kw::SI) {
            let condition = self.expr()?;
            if self.current().kind == Kind::Newline {
                self.newline()?;
            }
            self.word(kw::ENTONCES);
            self.skip_ends();
            let yes = self.block(&[kw::SI], Stop::Else)?;
            let no = if self.word(kw::SINO) {
                self.skip_ends();
                self.block(&[kw::SI], Stop::End)?
            } else {
                Vec::new()
            };
            self.closing(&[kw::SI])?;
            Statement::If(condition, yes, no)
        } else if self.word(kw::MIENTRAS) {
            let condition = self.expr()?;
            let hacer = self.word(kw::HACER);
            self.body_start(hacer)?;
            let body = self.block(&[kw::MIENTRAS], Stop::End)?;
            self.closing(&[kw::MIENTRAS])?;
            Statement::While(condition, body)
        } else if self.any_word(&[kw::REPETIR, kw::HACER]) {
            self.end()?;
            let body = self.block(&[], Stop::Repeat)?;
            let while_true = self.word(kw::MIENTRAS);
            if !while_true {
                self.expect_word(kw::HASTA)?;
            }
            self.expect_word(kw::QUE)?;
            Statement::Repeat(body, self.expr()?, while_true)
        } else if self.word(kw::PARACADA) {
            self.for_header(true)?
        } else if self.word(kw::PARA) {
            let each = self.word(kw::CADA);
            self.for_header(each)?
        } else if self.any_word(&[kw::SEGUN, kw::SEGÚN]) {
            self.switch()?
        } else if self.any_word(&[kw::BORRARPANTALLA, kw::LIMPIARPANTALLA]) {
            Statement::Clear
        } else if self.any_word(&[kw::BORRAR, kw::LIMPIAR]) {
            self.expect_word(kw::PANTALLA)?;
            Statement::Clear
        } else if self.word(kw::ESPERARTECLA) {
            Statement::WaitKey
        } else if self.word(kw::ESPERAR) {
            if self.word(kw::UNA) {
                self.expect_word(kw::TECLA)?;
                Statement::WaitKey
            } else if self.word(kw::TECLA) {
                Statement::WaitKey
            } else {
                let span = self.expr()?;
                let factor = if self.any_word(&[kw::SEGUNDO, kw::SEGUNDOS]) {
                    1000
                } else {
                    if !self.any_word(&[kw::MILISEGUNDO, kw::MILISEGUNDOS]) {
                        return Err(self.error("expected Segundos or Milisegundos"));
                    }
                    1
                };
                Statement::Wait(span, factor)
            }
        } else {
            let name = self.name()?;
            if self.current().kind == Kind::Comma
                || self.sequence_at(&[kw::ES])
                || self.sequence_at(&[kw::SON])
            {
                let names = self.names(name)?;
                if !self.any_word(&[kw::ES, kw::SON]) {
                    return Err(self.error("expected Es or Son"));
                }
                Statement::Define(names, self.type_name()?)
            } else {
                let place = self.place(name)?;
                if self.take(Kind::Assign) {
                    let value = if self.editor
                        && matches!(
                            self.current().kind,
                            Kind::Newline | Kind::Eof | Kind::Semicolon
                        ) {
                        Expr::new(Expression::Literal(Value::Empty), self.current().at)?
                    } else {
                        self.expr()?
                    };
                    Statement::Assign(place, value)
                } else {
                    Statement::Call(place)
                }
            }
        };
        self.end()?;
        Ok(Line(statement, at))
    }

    fn place(&mut self, name: Name<'a>) -> Result<Place<'a>, Diagnostic> {
        if !self.take(Kind::Open) {
            return Ok(Place(name, None));
        }
        let mut arguments = Vec::new();
        if !self.take(Kind::Close) {
            arguments.push(self.expr()?);
            while self.take(Kind::Comma) {
                arguments.push(self.expr()?);
            }
            self.expect(Kind::Close, "expected closing parenthesis or bracket")?;
        }
        Ok(Place(name, Some(arguments)))
    }

    fn no_newline(&mut self) -> bool {
        if self.word(kw::SINSALTAR) || self.word(kw::SINBAJAR) {
            return true;
        }
        if self.word_at(self.index, kw::SIN)
            && [kw::SALTAR, kw::BAJAR]
                .iter()
                .any(|w| self.word_at(self.index + 1, w))
        {
            self.index += 2;
            return true;
        }
        false
    }

    fn starts_expr(&self) -> bool {
        matches!(
            self.current().kind,
            Kind::Number(_) | Kind::Text(_) | Kind::Open | Kind::Word(_) | Kind::Not
        )
    }

    fn expr(&mut self) -> Result<Expr<'a>, Diagnostic> {
        self.infix(0, ExprContext::Plain)
    }

    fn infix(&mut self, min: u8, context: ExprContext) -> Result<Expr<'a>, Diagnostic> {
        self.nested(|parser| parser.infix_inner(min, context))
    }

    fn infix_inner(&mut self, min: u8, context: ExprContext) -> Result<Expr<'a>, Diagnostic> {
        let at = self.current().at;
        let expr = match &self.current().kind {
            Kind::Number(n) => {
                self.index += 1;
                Expression::Literal(Value::Number(*n))
            }
            Kind::Text(s) => {
                self.index += 1;
                Expression::Literal(Value::Text(s.clone()))
            }
            Kind::Word(w) if w == kw::VERDADERO || w == kw::FALSO => {
                self.index += 1;
                Expression::Literal(Value::Logic(w == kw::VERDADERO))
            }
            Kind::Plus | Kind::Minus | Kind::Not => {
                let (op, binding) = match self.current().kind {
                    Kind::Plus => (Op::Plus, 7),
                    Kind::Minus => (Op::Minus, 7),
                    _ => (Op::Not, 3),
                };
                self.index += 1;
                Expression::Unary(op, Box::new(self.infix(binding, context)?))
            }
            Kind::Open => {
                self.index += 1;
                let inner = self.expr()?;
                if !self.take(Kind::Close) {
                    return Err(self.error("expected ')'"));
                }
                inner.0
            }
            Kind::Word(_) => {
                let name = self.name()?;
                let place = if context == ExprContext::Output && self.current().spaced {
                    Place(name, None)
                } else {
                    self.place(name)?
                };
                Expression::Variable(place)
            }
            _ => return Err(self.error("expected an expression")),
        };
        let mut left = Expr::new(expr, at)?;
        loop {
            if min <= 3
                && (self.sequence_at(&[kw::ES])
                    || (self.current().kind == Kind::Not && self.word_at(self.index + 1, kw::ES)))
            {
                left = self.colloquial(left, context)?;
                continue;
            }
            let Some((op, precedence)) = self.operator() else {
                break;
            };
            if precedence < min
                || (context == ExprContext::CaseLabel && self.current().kind == Kind::Or)
            {
                break;
            }
            let at = self.current().at;
            self.index += 1;
            if matches!(self.current().kind, Kind::Plus | Kind::Minus) {
                return Err(self.error(
                    "use paréntesis para el operando con signo después de un operador binario, por ejemplo 3 + (-2)",
                ));
            }
            let right = self.infix(precedence + 1, context)?;
            left = Expr::new(Expression::Binary(op, Box::new(left), Box::new(right)), at)?;
        }
        Ok(left)
    }

    fn colloquial(&mut self, left: Expr<'a>, context: ExprContext) -> Result<Expr<'a>, Diagnostic> {
        let at = self.current().at;
        let negate = self.take(Kind::Not);
        self.expect_word(kw::ES)?;
        let number = |value| Expr(Expression::Literal(Value::Number(value)), at, 1);
        let binary = |op, left, right| {
            Expr::new(Expression::Binary(op, Box::new(left), Box::new(right)), at)
        };
        // The reference matches unary colloquial words only before a space.
        // A closing parenthesis immediately after the word leaves a generic ES.
        let unspaced_unary = matches!(
            &self.current().kind,
            Kind::Word(word) if matches!(
                word.as_str(),
                kw::ENTERO | kw::ENTERA | kw::PAR | kw::IMPAR | kw::POSITIVO | kw::POSITIVA
                    | kw::NEGATIVO | kw::NEGATIVA | kw::CERO
            )
        ) && self.tokens.get(self.index + 1).is_some_and(|next| {
            !next.spaced
                && !matches!(
                    next.kind,
                    Kind::Comma | Kind::Semicolon | Kind::Newline | Kind::Eof
                )
        });
        let condition = if unspaced_unary {
            let right = self.infix(3, context)?;
            binary(Op::Eq, left, right)
        } else if self.any_word(&[kw::ENTERO, kw::ENTERA]) {
            Expr::new(Expression::IsInteger(Box::new(left)), at)
        } else if self.word(kw::PAR) {
            binary(Op::Eq, binary(Op::Mod, left, number(2.0))?, number(0.0))
        } else if self.word(kw::IMPAR) {
            binary(Op::Eq, binary(Op::Mod, left, number(2.0))?, number(1.0))
        } else if self.any_word(&[kw::POSITIVO, kw::POSITIVA]) {
            binary(Op::Gt, left, number(0.0))
        } else if self.any_word(&[kw::NEGATIVO, kw::NEGATIVA]) {
            binary(Op::Lt, left, number(0.0))
        } else if self.word(kw::CERO) {
            binary(Op::Eq, left, number(0.0))
        } else if self.any_word(&[kw::DIVISIBLE, kw::MULTIPLO]) {
            if !self.any_word(&[kw::POR, kw::DE]) {
                return Err(self.error("expected Por or De"));
            }
            let right = self.infix(3, context)?;
            binary(Op::Eq, binary(Op::Mod, left, right)?, number(0.0))
        } else {
            let op = if self.any_word(&[kw::DISTINTO, kw::DISTINTA]) {
                if !self.any_word(&[kw::A, kw::DE]) {
                    return Err(self.error("expected A or De"));
                }
                Op::Ne
            } else if self.any_word(&[kw::IGUAL, kw::MAYOR, kw::MENOR]) {
                let first = &self.tokens[self.index - 1].kind;
                let or_equal = self.take(Kind::Or);
                let other = if or_equal && self.any_word(&[kw::IGUAL, kw::MAYOR, kw::MENOR]) {
                    Some(&self.tokens[self.index - 1].kind)
                } else {
                    None
                };
                if !self.any_word(&[kw::A, kw::QUE]) {
                    return Err(self.error("expected A or Que"));
                }
                let gt = Kind::Word(kw::MAYOR.into());
                let lt = Kind::Word(kw::MENOR.into());
                if first == &gt || other == Some(&gt) {
                    if or_equal { Op::Ge } else { Op::Gt }
                } else if first == &lt || other == Some(&lt) {
                    if or_equal { Op::Le } else { Op::Lt }
                } else {
                    Op::Eq
                }
            } else {
                Op::Eq
            };
            let right = self.infix(3, context)?;
            binary(op, left, right)
        }?;
        if negate {
            Expr::new(Expression::Unary(Op::Not, Box::new(condition)), at)
        } else {
            Ok(condition)
        }
    }

    fn operator(&self) -> Option<(Op, u8)> {
        Some(match self.current().kind {
            Kind::Or | Kind::DoubleOr => (Op::Or, 1),
            Kind::And => (Op::And, 2),
            Kind::Eq => (Op::Eq, 3),
            Kind::Ne => (Op::Ne, 4),
            Kind::Lt => (Op::Lt, 4),
            Kind::Le => (Op::Le, 4),
            Kind::Gt => (Op::Gt, 4),
            Kind::Ge => (Op::Ge, 4),
            Kind::Plus => (Op::Plus, 5),
            Kind::Minus => (Op::Minus, 5),
            Kind::Star => (Op::Times, 6),
            Kind::Slash => (Op::Divide, 6),
            Kind::Mod => (Op::Mod, 6),
            Kind::Power => (Op::Power, 7),
            _ => return None,
        })
    }
}

//! Analyse syntaxique (descente récursive).

#![allow(dead_code)] // consommé par l'évaluateur (tâche 6)

use super::error::CalcError;
use super::lexer::{Tok, lex};
use super::number::Num;
use crate::catalog;

/// Opérateur binaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}

/// Arbre syntaxique d'une expression.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    Num(Num),
    Var(String),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Fact(Box<Expr>),
    Percent(Box<Expr>),
    Call(String, Vec<Expr>),
}

/// Ligne analysée : expression ou affectation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Line {
    Expr(Expr),
    Assign(String, Expr),
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|(t, _)| t)
    }

    fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.toks.get(self.pos + k).map(|(t, _)| t)
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    /// Erreur pour le jeton courant : fin de texte ou caractère inattendu.
    fn unexpected(&self) -> CalcError {
        match self.toks.get(self.pos) {
            None => CalcError::Incomplete,
            Some((Tok::Eq, _)) => CalcError::UnexpectedChar('='),
            Some((_, p)) => CalcError::UnexpectedChar(self.chars.get(*p).copied().unwrap_or('?')),
        }
    }

    fn line(&mut self) -> Result<Line, CalcError> {
        let assign = match (self.peek(), self.peek_at(1)) {
            (Some(Tok::Ident(n)), Some(Tok::Eq)) if !catalog::is_function(n) => Some(n.clone()),
            _ => None,
        };
        let line = if let Some(name) = assign {
            self.pos += 2;
            Line::Assign(name, self.sum()?)
        } else {
            let e = self.sum()?;
            // `=` final seul : ignoré.
            if self.peek() == Some(&Tok::Eq) && self.pos + 1 == self.toks.len() {
                self.bump();
            }
            Line::Expr(e)
        };
        if self.pos < self.toks.len() {
            return Err(self.unexpected());
        }
        Ok(line)
    }

    fn sum(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.term()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => return Ok(left),
            };
            self.bump();
            let right = self.term()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
    }

    fn term(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.unary()?;
        loop {
            let prev_is_num = self.pos > 0 && matches!(self.toks[self.pos - 1].0, Tok::Num(_));
            let op = match self.peek() {
                Some(Tok::Star) => {
                    self.bump();
                    BinOp::Mul
                }
                Some(Tok::Slash) => {
                    self.bump();
                    BinOp::Div
                }
                Some(Tok::Ident(n)) if n == "mod" => {
                    self.bump();
                    BinOp::Mod
                }
                Some(Tok::Ident(_) | Tok::LParen | Tok::Sqrt) => BinOp::Mul,
                Some(Tok::Num(_)) if !prev_is_num => BinOp::Mul,
                _ => return Ok(left),
            };
            let right = self.unary()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
    }

    fn unary(&mut self) -> Result<Expr, CalcError> {
        if self.peek() == Some(&Tok::Minus) {
            self.bump();
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr, CalcError> {
        let base = self.postfix()?;
        if self.peek() == Some(&Tok::Caret) {
            self.bump();
            let exp = self.unary()?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn postfix(&mut self) -> Result<Expr, CalcError> {
        let mut e = self.primary()?;
        loop {
            match self.peek() {
                Some(Tok::Bang) => e = Expr::Fact(Box::new(e)),
                Some(Tok::Percent) => e = Expr::Percent(Box::new(e)),
                _ => return Ok(e),
            }
            self.bump();
        }
    }

    fn primary(&mut self) -> Result<Expr, CalcError> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.bump();
                Ok(Expr::Num(n))
            }
            Some(Tok::Ident(name)) => {
                self.bump();
                if let Some(info) = catalog::function(&name) {
                    if self.peek() != Some(&Tok::LParen) {
                        return Err(CalcError::NeedsParens {
                            name,
                            syntax: info.syntax.to_string(),
                        });
                    }
                    self.bump();
                    let mut args = vec![self.sum()?];
                    while self.peek() == Some(&Tok::Semi) {
                        self.bump();
                        args.push(self.sum()?);
                    }
                    self.expect_rparen()?;
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Tok::LParen) => {
                self.bump();
                let e = self.sum()?;
                self.expect_rparen()?;
                Ok(e)
            }
            Some(Tok::Sqrt) => {
                self.bump();
                let arg = self.primary()?;
                Ok(Expr::Call("sqrt".into(), vec![arg]))
            }
            _ => Err(self.unexpected()),
        }
    }

    fn expect_rparen(&mut self) -> Result<(), CalcError> {
        if self.peek() == Some(&Tok::RParen) {
            self.bump();
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }
}

/// Analyse une ligne : expression ou affectation `nom = expression`.
pub(crate) fn parse(src: &str) -> Result<Line, CalcError> {
    let toks = lex(src)?;
    let mut p = Parser {
        toks,
        chars: src.chars().collect(),
        pos: 0,
    };
    p.line()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.raw().to_string(),
            Expr::Var(v) => v.clone(),
            Expr::Neg(a) => format!("-({})", show(a)),
            Expr::Bin(op, a, b) => {
                let c = match op {
                    BinOp::Add => '+',
                    BinOp::Sub => '-',
                    BinOp::Mul => '*',
                    BinOp::Div => '/',
                    BinOp::Mod => '%',
                    BinOp::Pow => '^',
                };
                format!("({}{}{})", show(a), c, show(b))
            }
            Expr::Fact(a) => format!("fact({})", show(a)),
            Expr::Percent(a) => format!("pct({})", show(a)),
            Expr::Call(n, args) => {
                let v: Vec<String> = args.iter().map(show).collect();
                format!("{}[{}]", n, v.join(";"))
            }
        }
    }

    fn p(s: &str) -> String {
        match parse(s).unwrap() {
            Line::Expr(e) => show(&e),
            Line::Assign(n, e) => format!("{n}:={}", show(&e)),
        }
    }

    fn err(s: &str) -> CalcError {
        parse(s).unwrap_err()
    }

    #[test]
    fn priorites() {
        assert_eq!(p("2+3*4"), "(2+(3*4))");
        assert_eq!(p("2-3-4"), "((2-3)-4)");
        assert_eq!(p("2^3^2"), "(2^(3^2))");
        assert_eq!(p("-2^2"), "-((2^2))");
        assert_eq!(p("2^-1"), "(2^-(1))");
        assert_eq!(p("7 mod 3"), "(7%3)");
    }

    #[test]
    fn multiplication_implicite() {
        assert_eq!(p("2pi"), "(2*pi)");
        assert_eq!(p("3(4+1)"), "(3*(4+1))");
        assert_eq!(p("(1+2)(3+4)"), "((1+2)*(3+4))");
        assert_eq!(p("2sin(30)"), "(2*sin[30])");
        assert_eq!(p("2 √2"), "(2*sqrt[2])");
        assert_eq!(p("x y"), "(x*y)");
        assert_eq!(p("5!2"), "(fact(5)*2)");
    }

    #[test]
    fn postfixes_et_racine() {
        assert_eq!(p("5!%"), "pct(fact(5))");
        assert_eq!(p("√2"), "sqrt[2]");
        assert_eq!(p("√(1+3)"), "sqrt[(1+3)]");
    }

    #[test]
    fn lignes() {
        assert_eq!(p("tva = 0,2"), "tva:=0.2");
        assert_eq!(p("12*3="), "(12*3)");
        assert_eq!(p("round(3,14159; 2)"), "round[3.14159;2]");
        assert_eq!(p("pi"), "pi");
        assert_eq!(p("ans*2"), "(ans*2)");
    }

    #[test]
    fn erreurs() {
        assert_eq!(err("12 * ("), CalcError::Incomplete);
        assert_eq!(err("12 *"), CalcError::Incomplete);
        assert_eq!(err(""), CalcError::Incomplete);
        assert_eq!(err("(1+2"), CalcError::Incomplete);
        assert_eq!(err("tva ="), CalcError::Incomplete);
        assert_eq!(
            err("sin 30"),
            CalcError::NeedsParens {
                name: "sin".into(),
                syntax: "sin(x)".into()
            }
        );
        assert_eq!(err("1 = 2"), CalcError::UnexpectedChar('='));
        assert_eq!(err("a = b = 2"), CalcError::UnexpectedChar('='));
        assert_eq!(err("1+2)"), CalcError::UnexpectedChar(')'));
        assert_eq!(err("x²"), CalcError::UnexpectedChar('²'));
    }
}

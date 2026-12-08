//! Analyse syntaxique (descente récursive).

use super::error::CalcError;
use super::lexer::{Tok, lex};
use super::number::Num;
use crate::catalog;

/// Profondeur maximale d'imbrication, pour l'analyse comme pour l'arbre.
pub(crate) const MAX_DEPTH: usize = 200;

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
///
/// Sa profondeur ne dépasse jamais `MAX_DEPTH`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    Num(Num),
    Var(String),
    /// Identifiant qui n'est pas une fonction, suivi de `(` : multiplication
    /// implicite s'il est défini, « Fonction inconnue » sinon.
    VarParen(String),
    Neg(Box<Expr>),
    /// Puissance (seul opérateur binaire hors chaîne).
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// Suite d'opérations de même priorité (`+ -` ou `* / mod`), évaluée
    /// de gauche à droite : une longue chaîne n'approfondit pas l'arbre.
    Chain(Box<Expr>, Vec<(BinOp, Expr)>),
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

/// Expression accompagnée de sa profondeur (0 pour une feuille).
type Node = (Expr, usize);

/// Construit un nœud au-dessus d'enfants de profondeur maximale `child`.
fn node(e: Expr, child: usize) -> Result<Node, CalcError> {
    if child >= MAX_DEPTH {
        Err(CalcError::TooComplex)
    } else {
        Ok((e, child + 1))
    }
}

/// Regroupe `first op₁ e₁ op₂ e₂ …` en un seul nœud ; `child` est la
/// profondeur maximale des opérandes, quelle que soit la longueur.
fn chain(first: Expr, rest: Vec<(BinOp, Expr)>, child: usize) -> Result<Node, CalcError> {
    if rest.is_empty() {
        Ok((first, child))
    } else {
        node(Expr::Chain(Box::new(first), rest), child)
    }
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    chars: Vec<char>,
    pos: usize,
    /// Niveau de récursion courant de l'analyseur.
    nesting: usize,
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

    /// Exécute `f` un niveau de récursion plus bas ; `TooComplex` au-delà
    /// de `MAX_DEPTH`, pour ne jamais épuiser la pile.
    fn nested<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, CalcError>,
    ) -> Result<T, CalcError> {
        if self.nesting >= MAX_DEPTH {
            return Err(CalcError::TooComplex);
        }
        self.nesting += 1;
        let r = f(self);
        self.nesting -= 1;
        r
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
        // Tout identifiant suivi de `=` est une affectation ; les noms
        // réservés sont refusés à l'évaluation. `nom =` sans rien après
        // est une lecture (le `=` final est ignoré, comme pour `12*3=`).
        let assign = match (self.peek(), self.peek_at(1)) {
            (Some(Tok::Ident(n)), Some(Tok::Eq)) if self.toks.len() > 2 => Some(n.clone()),
            _ => None,
        };
        let line = if let Some(name) = assign {
            self.pos += 2;
            Line::Assign(name, self.sum()?.0)
        } else {
            let (e, _) = self.sum()?;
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

    fn sum(&mut self) -> Result<Node, CalcError> {
        let (first, mut d) = self.term()?;
        let mut rest = Vec::new();
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => return chain(first, rest, d),
            };
            self.bump();
            let (right, dr) = self.term()?;
            rest.push((op, right));
            d = d.max(dr);
        }
    }

    fn term(&mut self) -> Result<Node, CalcError> {
        let (first, mut d) = self.unary()?;
        let mut rest = Vec::new();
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
                _ => return chain(first, rest, d),
            };
            let (right, dr) = self.unary()?;
            rest.push((op, right));
            d = d.max(dr);
        }
    }

    fn unary(&mut self) -> Result<Node, CalcError> {
        if self.peek() == Some(&Tok::Minus) {
            self.bump();
            let (e, d) = self.nested(Self::unary)?;
            return node(Expr::Neg(Box::new(e)), d);
        }
        self.power()
    }

    fn power(&mut self) -> Result<Node, CalcError> {
        let (base, db) = self.postfix()?;
        if self.peek() == Some(&Tok::Caret) {
            self.bump();
            let (exp, de) = self.nested(Self::unary)?;
            return node(
                Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp)),
                db.max(de),
            );
        }
        Ok((base, db))
    }

    fn postfix(&mut self) -> Result<Node, CalcError> {
        let (mut e, mut d) = self.primary()?;
        loop {
            (e, d) = match self.peek() {
                Some(Tok::Bang) => node(Expr::Fact(Box::new(e)), d)?,
                Some(Tok::Percent) => node(Expr::Percent(Box::new(e)), d)?,
                _ => return Ok((e, d)),
            };
            self.bump();
        }
    }

    fn primary(&mut self) -> Result<Node, CalcError> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.bump();
                Ok((Expr::Num(n), 0))
            }
            Some(Tok::Ident(name)) => {
                self.bump();
                let paren = self.peek() == Some(&Tok::LParen);
                if let Some(info) = catalog::function(&name) {
                    if !paren {
                        return Err(CalcError::NeedsParens {
                            name,
                            syntax: info.syntax.to_string(),
                        });
                    }
                    self.bump();
                    // `f()` : appel sans argument, refusé à l'évaluation
                    // (« Nombre d'arguments incorrect »).
                    if self.peek() == Some(&Tok::RParen) {
                        self.bump();
                        return Ok((Expr::Call(name, Vec::new()), 1));
                    }
                    self.nested(|p| {
                        let (first, mut d) = p.sum()?;
                        let mut args = vec![first];
                        while p.peek() == Some(&Tok::Semi) {
                            p.bump();
                            let (a, da) = p.sum()?;
                            args.push(a);
                            d = d.max(da);
                        }
                        p.expect_rparen()?;
                        node(Expr::Call(name, args), d)
                    })
                } else if paren {
                    Ok((Expr::VarParen(name), 0))
                } else {
                    Ok((Expr::Var(name), 0))
                }
            }
            Some(Tok::LParen) => {
                self.bump();
                self.nested(|p| {
                    let e = p.sum()?;
                    p.expect_rparen()?;
                    Ok(e)
                })
            }
            Some(Tok::Sqrt) => {
                self.bump();
                let (arg, d) = self.nested(Self::primary)?;
                node(Expr::Call("sqrt".into(), vec![arg]), d)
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
        nesting: 0,
    };
    p.line()
}

/// Nom affecté par la ligne (`nom = …`), même si la suite est invalide.
pub(crate) fn assign_target(src: &str) -> Option<String> {
    let (head, _) = src.split_once('=')?;
    match lex(head).ok()?.as_slice() {
        [(Tok::Ident(n), _)] => Some(n.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op_char(op: BinOp) -> char {
        match op {
            BinOp::Add => '+',
            BinOp::Sub => '-',
            BinOp::Mul => '*',
            BinOp::Div => '/',
            BinOp::Mod => '%',
            BinOp::Pow => '^',
        }
    }

    fn show(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.raw().to_string(),
            Expr::Var(v) => v.clone(),
            Expr::VarParen(v) => format!("{v}?"),
            Expr::Neg(a) => format!("-({})", show(a)),
            Expr::Bin(op, a, b) => format!("({}{}{})", show(a), op_char(*op), show(b)),
            // Affichée comme le pli à gauche qu'elle représente.
            Expr::Chain(first, rest) => rest.iter().fold(show(first), |acc, (op, e)| {
                format!("({}{}{})", acc, op_char(*op), show(e))
            }),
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
        // `nom =` seul : lecture de la variable.
        assert_eq!(p("tva="), "tva");
        assert_eq!(p("tva = "), "tva");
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
        assert_eq!(err("tva = 1 +"), CalcError::Incomplete);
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

    #[test]
    fn chaines_et_appels_vides() {
        assert_eq!(p("1-2+3*4/5"), "((1-2)+((3*4)/5))");
        assert_eq!(p("sin()"), "sin[]");
        assert_eq!(p("round()"), "round[]");
    }

    #[test]
    fn identifiant_suivi_de_parenthese() {
        assert_eq!(p("sni(30)"), "(sni?*30)");
        assert_eq!(p("x(2)^2"), "(x?*(2^2))");
    }

    #[test]
    fn affectation_de_nom_reserve() {
        assert_eq!(p("sin = 3"), "sin:=3");
        assert_eq!(p("π = 3"), "pi:=3");
    }

    #[test]
    fn cible_d_affectation() {
        assert_eq!(assign_target("x = 2 +"), Some("x".into()));
        assert_eq!(assign_target(" tva= 0,2, 3"), Some("tva".into()));
        assert_eq!(assign_target("2 = x"), None);
        assert_eq!(assign_target("x + 1"), None);
        assert_eq!(assign_target("x y = 1"), None);
    }

    #[test]
    fn imbrication_limitee() {
        let ok = format!("{}1{}", "(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
        assert!(parse(&ok).is_ok());
        let ko = format!(
            "{}1{}",
            "(".repeat(MAX_DEPTH + 1),
            ")".repeat(MAX_DEPTH + 1)
        );
        assert_eq!(err(&ko), CalcError::TooComplex);
        assert_eq!(err(&"(".repeat(100_000)), CalcError::TooComplex);
        assert_eq!(err(&"-".repeat(100_000)), CalcError::TooComplex);
        assert_eq!(
            err(&format!("{}1", "-".repeat(100_000))),
            CalcError::TooComplex
        );
        // Les chaînes plates ne comptent pas comme de l'imbrication.
        assert!(parse(&format!("1{}", "+1".repeat(100_000))).is_ok());
        assert!(parse(&format!("1{}", "*2".repeat(100_000))).is_ok());
        assert!(parse(&format!("1{}", "(2)".repeat(100_000))).is_ok());
        assert_eq!(
            err(&format!("1{}", "!".repeat(100_000))),
            CalcError::TooComplex
        );
    }
}

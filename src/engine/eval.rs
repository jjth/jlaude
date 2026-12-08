//! Évaluation du bloc-notes : `ans`, variables et appels de fonctions.

use std::collections::HashMap;

use super::math;
use super::parser::{BinOp, Expr, Line, assign_target, parse};
use super::{AngleMode, CalcError, LineResult, Num, Outcome};
use crate::catalog::{self, Arity};

/// Valeur d'une ligne précédente : le nombre, ou l'indice de la ligne en erreur.
type Slot = Result<Num, usize>;

/// Applique un opérateur binaire.
fn apply(op: BinOp, a: &Num, b: &Num) -> Result<Num, CalcError> {
    match op {
        BinOp::Add => a.add(b),
        BinOp::Sub => a.sub(b),
        BinOp::Mul => a.mul(b),
        BinOp::Div => a.div(b),
        BinOp::Mod => math::modulo(a, b),
        BinOp::Pow => math::pow(a, b),
    }
}

/// État accumulé au fil des lignes.
struct Context {
    mode: AngleMode,
    ans: Option<Slot>,
    vars: HashMap<String, Slot>,
}

impl Context {
    /// Lit une valeur mémorisée ; une ligne en erreur se propage.
    fn read(slot: &Slot) -> Result<Num, CalcError> {
        slot.clone()
            .map_err(|k| CalcError::PreviousLineError(k + 1))
    }

    /// Valeur d'un identifiant, ou `None` s'il n'est pas défini.
    fn lookup(&self, name: &str) -> Option<Result<Num, CalcError>> {
        match name {
            "pi" => Some(Ok(math::pi())),
            "e" => Some(Ok(math::e())),
            "ans" => Some(match &self.ans {
                None => Err(CalcError::NoPreviousResult),
                Some(slot) => Self::read(slot),
            }),
            _ => self.vars.get(name).map(Self::read),
        }
    }

    fn eval(&self, e: &Expr) -> Result<Num, CalcError> {
        match e {
            Expr::Num(n) => n.clone().check_range(),
            Expr::Var(name) => self
                .lookup(name)
                .unwrap_or_else(|| Err(CalcError::UnknownVariable(name.clone()))),
            // Nom inconnu devant `(` : faute de frappe sur une fonction si
            // une fonction est assez proche, sinon variable non définie.
            Expr::VarParen(name) => self.lookup(name).unwrap_or_else(|| {
                Err(match catalog::did_you_mean_function(name) {
                    Some(s) => CalcError::UnknownFunction {
                        name: name.clone(),
                        suggestion: Some(s.to_string()),
                    },
                    None => CalcError::UnknownVariable(name.clone()),
                })
            }),
            Expr::Neg(a) => Ok(self.eval(a)?.neg()),
            Expr::Bin(op, a, b) => apply(*op, &self.eval(a)?, &self.eval(b)?),
            // Pli à gauche, une opération (et son annulation) par étape.
            Expr::Chain(first, rest) => rest.iter().try_fold(self.eval(first)?, |acc, (op, e)| {
                apply(*op, &acc, &self.eval(e)?)
            }),
            Expr::Fact(a) => math::factorial(&self.eval(a)?),
            Expr::Percent(a) => math::percent(&self.eval(a)?),
            Expr::Call(name, args) => self.call(name, args),
        }
    }

    fn call(&self, name: &str, args: &[Expr]) -> Result<Num, CalcError> {
        let info = catalog::function(name).ok_or_else(|| CalcError::UnknownFunction {
            name: name.to_string(),
            suggestion: catalog::did_you_mean(name).map(str::to_string),
        })?;
        let max = match info.arity {
            Arity::One => 1,
            Arity::OneOrTwo => 2,
        };
        if args.is_empty() || args.len() > max {
            return Err(CalcError::WrongArgCount {
                name: name.to_string(),
                syntax: info.syntax.to_string(),
            });
        }
        let x = self.eval(&args[0])?;
        let y = args.get(1).map(|a| self.eval(a)).transpose()?;
        let mode = self.mode;
        match (name, y) {
            ("log", Some(b)) => math::log_base(&x, &b),
            ("log", None) => math::log10(&x),
            ("round", Some(d)) => {
                let d = d
                    .to_i64()
                    .filter(|d| (-15..=40).contains(d))
                    .ok_or(CalcError::OutOfDomain)?;
                math::round(&x, d)
            }
            ("round", None) => math::round(&x, 0),
            ("sin", _) => math::sin(&x, mode),
            ("cos", _) => math::cos(&x, mode),
            ("tan", _) => math::tan(&x, mode),
            ("asin", _) => math::asin(&x, mode),
            ("acos", _) => math::acos(&x, mode),
            ("atan", _) => math::atan(&x, mode),
            ("sinh", _) => math::sinh(&x),
            ("cosh", _) => math::cosh(&x),
            ("tanh", _) => math::tanh(&x),
            ("asinh", _) => math::asinh(&x),
            ("acosh", _) => math::acosh(&x),
            ("atanh", _) => math::atanh(&x),
            ("sqrt", _) => math::sqrt(&x),
            ("cbrt", _) => math::cbrt(&x),
            ("exp", _) => math::exp(&x),
            ("ln", _) => math::ln(&x),
            ("log2", _) => math::log2(&x),
            ("abs", _) => math::abs(&x),
            ("floor", _) => math::floor(&x),
            ("ceil", _) => math::ceil(&x),
            _ => unreachable!("fonction du catalogue sans implémentation : {name}"),
        }
    }

    /// Évalue la ligne non vide d'indice `i` et met à jour `ans` et les variables.
    fn line(&mut self, i: usize, src: &str) -> LineResult {
        let (result, defines) = match parse(src) {
            Ok(Line::Expr(e)) => (self.eval(&e), None),
            Ok(Line::Assign(name, _)) if catalog::is_reserved(&name) => {
                (Err(CalcError::ReservedName(name)), None)
            }
            Ok(Line::Assign(name, e)) => (self.eval(&e), Some(name)),
            // Affectation illisible : la variable est en erreur, pour ne
            // jamais reprendre en silence une valeur plus ancienne.
            Err(err) => (
                Err(err),
                assign_target(src).filter(|n| !catalog::is_reserved(n)),
            ),
        };
        let slot: Slot = result.clone().map_err(|_| i);
        if let Some(name) = &defines {
            self.vars.insert(name.clone(), slot.clone());
        }
        self.ans = Some(slot);
        LineResult {
            outcome: match result {
                Ok(v) => Outcome::Value(v),
                Err(e) => Outcome::Error(e),
            },
            defines,
        }
    }
}

/// Évalue toutes les lignes dans l'ordre ; un résultat par ligne.
pub fn evaluate_notebook(lines: &[&str], mode: AngleMode) -> Vec<LineResult> {
    let mut ctx = Context {
        mode,
        ans: None,
        vars: HashMap::new(),
    };
    lines
        .iter()
        .enumerate()
        .map(|(i, src)| {
            if src.trim().is_empty() {
                LineResult {
                    outcome: Outcome::Empty,
                    defines: None,
                }
            } else {
                ctx.line(i, src)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{AngleMode, CalcError, LineResult, Num, Outcome, evaluate_notebook};
    use crate::catalog;

    fn n(s: &str) -> Num {
        Num::parse_decimal(s)
    }

    fn outcomes(lines: &[&str], mode: AngleMode) -> Vec<Outcome> {
        evaluate_notebook(lines, mode)
            .into_iter()
            .map(|r| r.outcome)
            .collect()
    }

    fn val(src: &str) -> Num {
        val_in(src, AngleMode::Deg)
    }

    fn val_in(src: &str, mode: AngleMode) -> Num {
        match outcomes(&[src], mode).remove(0) {
            Outcome::Value(v) => v,
            o => panic!("{src} : valeur attendue, obtenu {o:?}"),
        }
    }

    fn err(src: &str) -> CalcError {
        err_at(&[src], 0)
    }

    fn err_at(lines: &[&str], i: usize) -> CalcError {
        match outcomes(lines, AngleMode::Deg).remove(i) {
            Outcome::Error(e) => e,
            o => panic!("{lines:?}[{i}] : erreur attendue, obtenu {o:?}"),
        }
    }

    fn wrong_args(name: &str) -> CalcError {
        CalcError::WrongArgCount {
            name: name.into(),
            syntax: catalog::function(name).unwrap().syntax.into(),
        }
    }

    #[test]
    fn arithmetique() {
        assert_eq!(val("0,1 + 0,2"), n("0.3"));
        assert_eq!(val("2^3^2"), n("512"));
        assert_eq!(val("-2^2"), n("-4"));
        assert_eq!(val("2(3+4)"), n("14"));
        assert_eq!(val("50%"), n("0.5"));
        assert_eq!(val("-7 mod 3"), n("2"));
        assert_eq!(val("12*3="), n("36"));
        assert_eq!(val("5!"), n("120"));
        assert_eq!(val("10 / 4"), n("2.5"));
        assert_eq!(val("7 - 10"), n("-3"));
        assert!(val("1/3*3 - 1").is_zero());
        assert!(val("0,1*3 - 0,3").is_zero());
    }

    #[test]
    fn constantes_et_fonctions() {
        assert_eq!(val("pi"), crate::engine::math::pi());
        assert_eq!(val("π"), crate::engine::math::pi());
        assert_eq!(val("e"), crate::engine::math::e());
        assert_eq!(val("sin(30) + 1"), n("1.5"));
        assert!(val_in("sin(pi)", AngleMode::Rad).is_zero());
        assert_eq!(val("√16"), n("4"));
        assert_eq!(val("sqrt(16)"), n("4"));
        assert_eq!(val("log(1000)"), n("3"));
        assert_eq!(val("log(8; 2)"), n("3"));
        assert_eq!(val("round(3,14159; 2)"), n("3.14"));
        assert_eq!(val("round(2,5)"), n("3"));
        assert_eq!(val("round(1234; -2)"), n("1200"));
        assert_eq!(val("abs(-3)"), n("3"));
        assert_eq!(val("floor(2,7)"), n("2"));
    }

    #[test]
    fn mode_angulaire() {
        assert_eq!(val_in("asin(1)", AngleMode::Deg), n("90"));
        assert_eq!(val_in("cos(0)", AngleMode::Rad), n("1"));
    }

    #[test]
    fn ligne_vide() {
        let r = evaluate_notebook(&["", "   ", "\t"], AngleMode::Deg);
        assert_eq!(r.len(), 3);
        assert!(r.iter().all(|l| matches!(l.outcome, Outcome::Empty)));
        assert!(r.iter().all(|l| l.defines.is_none()));
    }

    #[test]
    fn ans_ligne_precedente_non_vide() {
        let o = outcomes(
            &["12*(3+4)", "tva = 0,2", "ans * (1 + tva)"],
            AngleMode::Deg,
        );
        assert!(matches!(&o[0], Outcome::Value(v) if *v == n("84")));
        assert!(matches!(&o[1], Outcome::Value(v) if *v == n("0.2")));
        assert!(matches!(&o[2], Outcome::Value(v) if *v == n("0.24")));

        let o = outcomes(&["5", "", "  ", "ans * 2"], AngleMode::Deg);
        assert!(matches!(&o[3], Outcome::Value(v) if *v == n("10")));
    }

    #[test]
    fn variables_redefinies() {
        let o = outcomes(&["x = 2", "", "x = 5", "x*2"], AngleMode::Deg);
        assert!(matches!(&o[0], Outcome::Value(v) if *v == n("2")));
        assert!(matches!(o[1], Outcome::Empty));
        assert!(matches!(&o[2], Outcome::Value(v) if *v == n("5")));
        assert!(matches!(&o[3], Outcome::Value(v) if *v == n("10")));
    }

    #[test]
    fn defines() {
        let r = evaluate_notebook(
            &["tva = 0,2", "tva * 2", "a = 1/0", "pi = 3"],
            AngleMode::Deg,
        );
        assert_eq!(r[0].defines.as_deref(), Some("tva"));
        assert_eq!(r[1].defines, None);
        assert_eq!(r[2].defines.as_deref(), Some("a"));
        assert_eq!(r[3].defines, None);
    }

    #[test]
    fn variable_multipliee_par_parenthese() {
        let o = outcomes(&["x = 3", "x(2)", "2x"], AngleMode::Deg);
        assert!(matches!(&o[1], Outcome::Value(v) if *v == n("6")));
        assert!(matches!(&o[2], Outcome::Value(v) if *v == n("6")));
        assert_eq!(val("pi(2)"), val("2pi"));
    }

    #[test]
    fn erreurs() {
        assert_eq!(err("1/0"), CalcError::DivisionByZero);
        assert_eq!(err("sqrt(-1)"), CalcError::OutOfDomain);
        assert_eq!(err("y + 1"), CalcError::UnknownVariable("y".into()));
        assert_eq!(
            err("sni(30)"),
            CalcError::UnknownFunction {
                name: "sni".into(),
                suggestion: Some("sin".into())
            }
        );
        assert_eq!(
            err("zzzzzz(3)"),
            CalcError::UnknownVariable("zzzzzz".into())
        );
        assert_eq!(err("ans + 1"), CalcError::NoPreviousResult);
        assert_eq!(err("12 * ("), CalcError::Incomplete);
        assert_eq!(err("round(3,14, 2)"), CalcError::CommaSeparator);
        assert_eq!(
            err("sin 30"),
            CalcError::NeedsParens {
                name: "sin".into(),
                syntax: "sin(x)".into()
            }
        );
    }

    #[test]
    fn noms_reserves() {
        for name in ["pi", "e", "mod", "ans", "sin", "π", "round"] {
            let expected = if name == "π" { "pi" } else { name };
            assert_eq!(
                err_at(&["1", &format!("{name} = 3")], 1),
                CalcError::ReservedName(expected.into()),
                "{name}"
            );
        }
        // Une affectation refusée ne touche pas la constante.
        let o = outcomes(&["pi = 3", "pi"], AngleMode::Deg);
        assert!(matches!(&o[1], Outcome::Value(v) if *v == crate::engine::math::pi()));
    }

    #[test]
    fn nombre_d_arguments() {
        assert_eq!(err("sin(1; 2)"), wrong_args("sin"));
        assert_eq!(err("sqrt(1; 2)"), wrong_args("sqrt"));
        assert_eq!(err("log(1; 2; 3)"), wrong_args("log"));
        assert_eq!(err("round(1; 2; 3)"), wrong_args("round"));
        assert_eq!(err("sin()"), wrong_args("sin"));
        assert_eq!(err("round()"), wrong_args("round"));
        assert_eq!(err("log()"), wrong_args("log"));
    }

    #[test]
    fn variable_inconnue_devant_parenthese() {
        for name in ["x", "a", "tva"] {
            assert_eq!(
                err(&format!("{name}(2)")),
                CalcError::UnknownVariable(name.into())
            );
        }
        assert_eq!(
            err("sni(30)"),
            CalcError::UnknownFunction {
                name: "sni".into(),
                suggestion: Some("sin".into())
            }
        );
        assert_eq!(
            err("sqr(4)"),
            CalcError::UnknownFunction {
                name: "sqr".into(),
                suggestion: Some("sqrt".into())
            }
        );
    }

    #[test]
    fn chaines_longues() {
        assert_eq!(val(&format!("1{}", "+1".repeat(100_000))), n("100001"));
        assert_eq!(val(&format!("1{}", "*1".repeat(100_000))), n("1"));
        assert_eq!(val(&format!("1{}", "(1)".repeat(100_000))), n("1"));
        // Pli à gauche, annulation à chaque étape.
        assert_eq!(val("10 - 2 - 3"), n("5"));
        assert_eq!(val("8 / 2 / 2"), n("2"));
        assert!(val("1/3*3 - 1").is_zero());
        assert!(val("0,1 + 0,2 - 0,3").is_zero());
    }

    #[test]
    fn round_decimales_bornees() {
        assert_eq!(err("round(1; 41)"), CalcError::OutOfDomain);
        assert_eq!(err("round(1; -16)"), CalcError::OutOfDomain);
        assert_eq!(err("round(1; 1,5)"), CalcError::OutOfDomain);
        assert_eq!(err("round(1; 1e30)"), CalcError::OutOfDomain);
        assert_eq!(val("round(1; 40)"), n("1"));
        assert_eq!(val("round(1; -15)"), n("0"));
    }

    #[test]
    fn erreurs_propagees() {
        let lines = ["1/0", "ans + 1", "a = 1/0", "a * 2"];
        assert_eq!(err_at(&lines, 0), CalcError::DivisionByZero);
        assert_eq!(err_at(&lines, 1), CalcError::PreviousLineError(1));
        assert_eq!(err_at(&lines, 2), CalcError::DivisionByZero);
        assert_eq!(err_at(&lines, 3), CalcError::PreviousLineError(3));
    }

    #[test]
    fn ans_apres_ligne_incomplete() {
        // Une ligne incomplète compte comme une erreur pour `ans`.
        assert_eq!(
            err_at(&["5", "2 +", "ans"], 2),
            CalcError::PreviousLineError(2)
        );
        // Une erreur ne remonte pas à un `ans` plus ancien.
        assert_eq!(
            err_at(&["5", "2 +", "", "ans * 2"], 3),
            CalcError::PreviousLineError(2)
        );
    }

    #[test]
    fn affectation_incomplete_invalide_la_variable() {
        // `x = 2 +` en cours de saisie : la suite ne reprend pas l'ancien x.
        let lines = ["x = 1", "x = 2 +", "x * 2"];
        assert_eq!(err_at(&lines, 1), CalcError::Incomplete);
        assert_eq!(err_at(&lines, 2), CalcError::PreviousLineError(2));
        let r = evaluate_notebook(&lines, AngleMode::Deg);
        assert_eq!(r[1].defines.as_deref(), Some("x"));
    }

    #[test]
    fn grands_nombres() {
        assert_eq!(err("9^9^9"), CalcError::TooLarge);
        assert_eq!(err("10000!"), CalcError::TooLarge);
        assert_eq!(err("1e99999"), CalcError::TooLarge);
    }

    #[test]
    fn nom_suivi_de_egal_lit_la_variable() {
        let lines = ["tva = 0,2", "tva=", "100 * tva"];
        let r = evaluate_notebook(&lines, AngleMode::Deg);
        assert_eq!(r[1].outcome, Outcome::Value(n("0.2")));
        assert_eq!(r[1].defines, None);
        assert_eq!(r[2].outcome, Outcome::Value(n("20")));
        assert_eq!(err("x="), CalcError::UnknownVariable("x".into()));
    }

    #[test]
    fn separateur_decimal_final_incomplet() {
        assert_eq!(err("1,"), CalcError::Incomplete);
        assert_eq!(err("2*1."), CalcError::Incomplete);
        assert_eq!(val("1,5"), n("1.5"));
        assert_eq!(val("round(3; 2)"), n("3"));
    }

    #[test]
    fn messages_de_la_liste_de_verification() {
        // docs/verification-manuelle.md, « Messages d'erreur utiles ».
        assert_eq!(
            err("sni(2)").to_string(),
            "Fonction inconnue : sni, vouliez-vous dire sin ?"
        );
        assert_eq!(
            err("round(3,1, 2)").to_string(),
            "Séparez les arguments par ;"
        );
        assert_eq!(err("round(3,1 2)").to_string(), "Caractère inattendu : 2");
    }

    #[test]
    fn nombres_minuscules_rapides() {
        use std::time::{Duration, Instant};
        let t = Instant::now();
        assert_eq!(val("sin(1e-9999*1e-9999)"), Num::zero());
        assert_eq!(val("(1e-9999*1e-9999) mod 3"), Num::zero());
        assert_eq!(val("1e-999999"), Num::zero());
        assert!(
            t.elapsed() < Duration::from_millis(100),
            "{:?}",
            t.elapsed()
        );
        // Bloc-notes en chaîne : chaque niveau reste immédiat.
        let t = Instant::now();
        let lines = [
            "x = 1e-999999",
            "y = x*x*x*x",
            "z = y*y*y*y",
            "w = z*z*z*z",
            "sin(w)",
            "w mod 3",
            "cos(z)",
        ];
        let o = outcomes(&lines, AngleMode::Deg);
        assert_eq!(o[4], Outcome::Value(Num::zero()));
        assert_eq!(o[5], Outcome::Value(Num::zero()));
        assert_eq!(o[6], Outcome::Value(Num::one()));
        assert!(
            t.elapsed() < Duration::from_millis(100),
            "{:?}",
            t.elapsed()
        );
    }

    #[test]
    fn imbrication_profonde() {
        let deep_parens = "(".repeat(100_000);
        let deep_neg = format!("{}1", "-".repeat(100_000));
        let deep_pow = format!("{}2", "2^".repeat(100_000));
        let deep_sqrt = format!("{}2", "√".repeat(100_000));
        let long_fact = format!("1{}", "!".repeat(100_000));
        let deep_call = format!("{}1{}", "abs(".repeat(100_000), ")".repeat(100_000));
        for src in [
            deep_parens,
            deep_neg,
            deep_pow,
            deep_sqrt,
            long_fact,
            deep_call,
        ] {
            assert_eq!(err(&src), CalcError::TooComplex, "{}", &src[..10]);
        }
        // 200 niveaux restent acceptés.
        let ok = format!("{}1{}", "(".repeat(200), ")".repeat(200));
        assert_eq!(val(&ok), n("1"));
        assert_eq!(val(&format!("{}1", "-".repeat(200))), n("1"));
    }

    #[test]
    fn exemples_du_catalogue() {
        for f in catalog::FUNCTIONS {
            let o = outcomes(&[f.example], AngleMode::Deg).remove(0);
            assert!(matches!(o, Outcome::Value(_)), "{} : {o:?}", f.example);
        }
    }

    #[test]
    fn line_result_clone_debug() {
        let r: Vec<LineResult> = evaluate_notebook(&["1"], AngleMode::Deg);
        let c = r[0].clone();
        assert!(format!("{c:?}").contains("Value"));
    }
}

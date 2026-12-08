//! Catalogue des fonctions et constantes.

/// Nombre d'arguments accepté par une fonction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    One,
    OneOrTwo,
}

/// Description d'une fonction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionInfo {
    pub name: &'static str,
    pub arity: Arity,
    pub syntax: &'static str,
    pub label: &'static str,
    pub example: &'static str,
}

const fn f1(
    name: &'static str,
    label: &'static str,
    syntax: &'static str,
    example: &'static str,
) -> FunctionInfo {
    FunctionInfo {
        name,
        arity: Arity::One,
        syntax,
        label,
        example,
    }
}

const fn f12(
    name: &'static str,
    label: &'static str,
    syntax: &'static str,
    example: &'static str,
) -> FunctionInfo {
    FunctionInfo {
        name,
        arity: Arity::OneOrTwo,
        syntax,
        label,
        example,
    }
}

pub static FUNCTIONS: &[FunctionInfo] = &[
    f1("sin", "sinus (degrés)", "sin(x)", "sin(30)"),
    f1("cos", "cosinus (degrés)", "cos(x)", "cos(60)"),
    f1("tan", "tangente (degrés)", "tan(x)", "tan(45)"),
    f1("asin", "arc sinus (degrés)", "asin(x)", "asin(0,5)"),
    f1("acos", "arc cosinus (degrés)", "acos(x)", "acos(0,5)"),
    f1("atan", "arc tangente (degrés)", "atan(x)", "atan(1)"),
    f1("sinh", "sinus hyperbolique", "sinh(x)", "sinh(1)"),
    f1("cosh", "cosinus hyperbolique", "cosh(x)", "cosh(1)"),
    f1("tanh", "tangente hyperbolique", "tanh(x)", "tanh(1)"),
    f1(
        "asinh",
        "argument sinus hyperbolique",
        "asinh(x)",
        "asinh(1)",
    ),
    f1(
        "acosh",
        "argument cosinus hyperbolique",
        "acosh(x)",
        "acosh(2)",
    ),
    f1(
        "atanh",
        "argument tangente hyperbolique",
        "atanh(x)",
        "atanh(0,5)",
    ),
    f1("sqrt", "racine carrée", "sqrt(x)", "sqrt(2)"),
    f1("cbrt", "racine cubique", "cbrt(x)", "cbrt(27)"),
    f1("exp", "exponentielle", "exp(x)", "exp(1)"),
    f1("ln", "logarithme népérien", "ln(x)", "ln(10)"),
    f12(
        "log",
        "logarithme décimal ou en base donnée",
        "log(x; base)",
        "log(8; 2)",
    ),
    f1("log2", "logarithme en base 2", "log2(x)", "log2(8)"),
    f1("abs", "valeur absolue", "abs(x)", "abs(-3)"),
    f12(
        "round",
        "arrondi",
        "round(x; décimales)",
        "round(3,14159; 2)",
    ),
    f1(
        "floor",
        "partie entière inférieure",
        "floor(x)",
        "floor(2,7)",
    ),
    f1("ceil", "partie entière supérieure", "ceil(x)", "ceil(2,1)"),
];

pub static CONSTANTS: &[(&str, &str)] = &[("pi", "π, 3,14159…"), ("e", "nombre d'Euler, 2,71828…")];

/// Vrai si `name` est une fonction connue.
pub fn is_function(name: &str) -> bool {
    function(name).is_some()
}

/// Retourne la description de la fonction `name`.
pub fn function(name: &str) -> Option<&'static FunctionInfo> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonctions() {
        assert!(is_function("sin"));
        assert!(!is_function("tva"));
        assert_eq!(function("round").unwrap().arity, Arity::OneOrTwo);
        assert_eq!(function("sqrt").unwrap().syntax, "sqrt(x)");
        assert_eq!(FUNCTIONS.len(), 22);
    }

    #[test]
    fn constantes() {
        assert_eq!(CONSTANTS[0].0, "pi");
    }
}

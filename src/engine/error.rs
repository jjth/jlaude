//! Erreurs de calcul.

use std::fmt;

/// Erreur produite par le moteur de calcul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// Division par zéro.
    DivisionByZero,
    /// Argument hors du domaine de la fonction.
    OutOfDomain,
    /// Variable non définie.
    UnknownVariable(String),
    /// Fonction non définie, avec suggestion éventuelle.
    UnknownFunction {
        name: String,
        suggestion: Option<String>,
    },
    /// Nom réservé (constante ou fonction).
    ReservedName(String),
    /// Aucun résultat précédent (`ans`).
    NoPreviousResult,
    /// La ligne (numérotée à partir de 1) référencée est en erreur.
    PreviousLineError(usize),
    /// Résultat hors des bornes supportées.
    TooLarge,
    /// Expression incomplète.
    Incomplete,
    /// Caractère inattendu.
    UnexpectedChar(char),
    /// Virgule utilisée comme séparateur d'arguments.
    CommaSeparator,
    /// Fonction utilisée sans parenthèses.
    NeedsParens { name: String, syntax: String },
    /// Mauvais nombre d'arguments.
    WrongArgCount { name: String, syntax: String },
    /// Imbrication trop profonde (parenthèses, opérateurs, appels).
    TooComplex,
}

impl CalcError {
    /// Vrai uniquement pour `Incomplete`.
    pub fn is_incomplete(&self) -> bool {
        matches!(self, CalcError::Incomplete)
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero => write!(f, "Division par zéro"),
            CalcError::OutOfDomain => write!(f, "Hors du domaine"),
            CalcError::UnknownVariable(n) => write!(f, "Variable inconnue : {n}"),
            CalcError::UnknownFunction {
                name,
                suggestion: Some(s),
            } => write!(f, "Fonction inconnue : {name}, vouliez-vous dire {s} ?"),
            CalcError::UnknownFunction {
                name,
                suggestion: None,
            } => write!(f, "Fonction inconnue : {name}"),
            CalcError::ReservedName(n) => write!(f, "Nom réservé : {n}"),
            CalcError::NoPreviousResult => write!(f, "Aucun résultat précédent"),
            CalcError::PreviousLineError(k) => write!(f, "La ligne {k} contient une erreur"),
            CalcError::TooLarge => write!(f, "Nombre trop grand"),
            CalcError::Incomplete => write!(f, "Expression incomplète"),
            CalcError::UnexpectedChar(c) => write!(f, "Caractère inattendu : {c}"),
            CalcError::CommaSeparator => write!(f, "Séparez les arguments par ;"),
            CalcError::NeedsParens { name, syntax } => {
                write!(f, "{name} s'utilise avec des parenthèses : {syntax}")
            }
            CalcError::WrongArgCount { syntax, .. } => {
                write!(f, "Nombre d'arguments incorrect : {syntax}")
            }
            CalcError::TooComplex => write!(f, "Expression trop complexe"),
        }
    }
}

impl std::error::Error for CalcError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_francais() {
        assert_eq!(CalcError::DivisionByZero.to_string(), "Division par zéro");
        assert_eq!(
            CalcError::PreviousLineError(3).to_string(),
            "La ligne 3 contient une erreur"
        );
        assert_eq!(
            CalcError::UnknownFunction {
                name: "sinn".into(),
                suggestion: Some("sin".into())
            }
            .to_string(),
            "Fonction inconnue : sinn, vouliez-vous dire sin ?"
        );
        assert_eq!(
            CalcError::NeedsParens {
                name: "sin".into(),
                syntax: "sin(x)".into()
            }
            .to_string(),
            "sin s'utilise avec des parenthèses : sin(x)"
        );
    }

    #[test]
    fn trop_complexe() {
        assert_eq!(
            CalcError::TooComplex.to_string(),
            "Expression trop complexe"
        );
    }

    #[test]
    fn incomplete_seulement() {
        assert!(CalcError::Incomplete.is_incomplete());
        assert!(!CalcError::TooLarge.is_incomplete());
    }
}

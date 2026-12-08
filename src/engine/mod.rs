//! Moteur de calcul décimal.

pub mod error;
mod eval;
pub(crate) mod lexer;
pub(crate) mod math;
pub mod number;
pub(crate) mod parser;

pub use error::CalcError;
pub use eval::evaluate_notebook;
pub use number::{MATH_PREC, Num, WORK_PREC};

/// Résultat d'une ligne du bloc-notes.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Ligne vide (uniquement des espaces).
    Empty,
    /// Valeur calculée.
    Value(Num),
    /// Erreur de saisie ou de calcul.
    Error(CalcError),
}

/// Résultat d'une ligne, avec la variable qu'elle définit éventuellement.
#[derive(Debug, Clone, PartialEq)]
pub struct LineResult {
    pub outcome: Outcome,
    /// Nom de la variable affectée par la ligne (`nom = …`).
    pub defines: Option<String>,
}

/// Unité des angles pour les fonctions trigonométriques.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum AngleMode {
    /// Degrés.
    Deg,
    /// Radians.
    Rad,
}

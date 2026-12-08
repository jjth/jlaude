//! Moteur de calcul décimal.

pub mod error;
pub(crate) mod lexer;
pub(crate) mod math;
pub mod number;
pub(crate) mod parser;

pub use error::CalcError;
pub use number::{MATH_PREC, Num, WORK_PREC};

/// Unité des angles pour les fonctions trigonométriques.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum AngleMode {
    /// Degrés.
    Deg,
    /// Radians.
    Rad,
}

//! Moteur de calcul décimal.

pub mod error;
pub mod number;

pub use error::CalcError;
pub use number::{MATH_PREC, Num, WORK_PREC};

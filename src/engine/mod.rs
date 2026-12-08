//! Moteur de calcul décimal.

pub mod error;
pub(crate) mod lexer;
pub mod number;
pub(crate) mod parser;

pub use error::CalcError;
pub use number::{MATH_PREC, Num, WORK_PREC};

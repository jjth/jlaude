//! Nombre décimal à précision de travail fixe.

use std::str::FromStr;

use dashu_float::{DBig, ops::Abs};

use super::error::CalcError;

/// Chiffres significatifs conservés pour les résultats.
pub const WORK_PREC: usize = 50;
/// Précision utilisée en interne pour les fonctions mathématiques.
pub const MATH_PREC: usize = 60;

/// Borne des exposants décimaux : 10^-10000 <= |x| < 10^10000 (ou x = 0).
const MAX_EXP10: isize = 10_000;

/// Nombre décimal (arrondi à `WORK_PREC` chiffres significatifs).
#[derive(Clone, PartialEq, PartialOrd, Debug)]
pub struct Num(DBig);

impl Num {
    /// Analyse un nombre déjà normalisé (chiffres, point, exposant `e`).
    pub fn parse_decimal(s: &str) -> Num {
        Num::from_raw(DBig::from_str(s).expect("nombre décimal normalisé"))
    }

    /// Convertit un entier.
    pub fn from_i64(n: i64) -> Num {
        Num::from_raw(DBig::from(n))
    }

    /// Zéro.
    pub fn zero() -> Num {
        Num::from_i64(0)
    }

    /// Un.
    pub fn one() -> Num {
        Num::from_i64(1)
    }

    /// Vrai si la valeur est nulle.
    pub fn is_zero(&self) -> bool {
        self.0 == DBig::ZERO
    }

    /// Vrai si la valeur est strictement négative.
    pub fn is_negative(&self) -> bool {
        self.0 < DBig::ZERO
    }

    /// Valeur absolue.
    pub fn abs(&self) -> Num {
        Num(self.0.clone().abs())
    }

    /// Opposé.
    pub fn neg(&self) -> Num {
        Num(-self.0.clone())
    }

    /// Vrai si la valeur est un entier.
    pub fn is_integer(&self) -> bool {
        self.0.fract() == DBig::ZERO
    }

    /// Valeur entière si elle tient dans un `i64`.
    pub fn to_i64(&self) -> Option<i64> {
        if !self.is_integer() {
            return None;
        }
        i64::try_from(self.0.to_int().value()).ok()
    }

    /// Addition (avec annulation des écarts négligeables).
    pub fn add(&self, other: &Num) -> Result<Num, CalcError> {
        Num::cancel(&self.0, &other.0, &self.0 + &other.0)
    }

    /// Soustraction (avec annulation des écarts négligeables).
    pub fn sub(&self, other: &Num) -> Result<Num, CalcError> {
        Num::cancel(&self.0, &other.0, &self.0 - &other.0)
    }

    /// Multiplication.
    pub fn mul(&self, other: &Num) -> Result<Num, CalcError> {
        Num::from_raw(&self.0 * &other.0).check_range()
    }

    /// Division ; `DivisionByZero` si le diviseur est nul.
    pub fn div(&self, other: &Num) -> Result<Num, CalcError> {
        if other.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        Num::from_raw(&self.0 / &other.0).check_range()
    }

    /// Accès à la valeur brute (utilisé par les fonctions mathématiques).
    pub(crate) fn raw(&self) -> &DBig {
        &self.0
    }

    /// Construit un `Num` en arrondissant à `WORK_PREC` chiffres ; une
    /// valeur de valeur absolue < 10^-10000 vaut 0 (même convention
    /// qu'`exp` et `pow` : les calculs restent bornés).
    pub(crate) fn from_raw(x: DBig) -> Num {
        let x = x.with_precision(WORK_PREC).value();
        if x != DBig::ZERO {
            let repr = x.repr();
            // Exposant décimal du premier chiffre significatif.
            let lead = repr.digits() as isize - 1 + repr.exponent();
            if lead < -MAX_EXP10 {
                return Num(DBig::ZERO);
            }
        }
        Num(x)
    }

    /// Refuse les valeurs de valeur absolue >= 10^10000.
    pub fn check_range(self) -> Result<Num, CalcError> {
        let limit = DBig::from_str("1e10000").expect("constante valide");
        if self.0.clone().abs() >= limit {
            Err(CalcError::TooLarge)
        } else {
            Ok(self)
        }
    }

    /// Règle d'annulation : un résultat négligeable devant les opérandes vaut 0.
    fn cancel(a: &DBig, b: &DBig, result: DBig) -> Result<Num, CalcError> {
        let (aa, bb) = (a.clone().abs(), b.clone().abs());
        let max = if aa >= bb { aa } else { bb };
        let eps = DBig::from_str("1e-45").expect("constante valide");
        if result.clone().abs() <= max * eps {
            return Ok(Num::zero());
        }
        Num::from_raw(result).check_range()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_is_decimal_exact() {
        let a = Num::parse_decimal("0.1");
        let b = Num::parse_decimal("0.2");
        assert_eq!(a.add(&b).unwrap(), Num::parse_decimal("0.3"));
    }

    #[test]
    fn cancellation_snaps_to_zero() {
        let third = Num::one().div(&Num::from_i64(3)).unwrap();
        let x = third.mul(&Num::from_i64(3)).unwrap();
        assert!(x.sub(&Num::one()).unwrap().is_zero());
    }

    #[test]
    fn division_by_zero() {
        assert_eq!(Num::one().div(&Num::zero()), Err(CalcError::DivisionByZero));
    }

    #[test]
    fn too_large() {
        let big = Num::parse_decimal("1e9999");
        assert_eq!(big.mul(&Num::from_i64(10)), Err(CalcError::TooLarge));
    }

    #[test]
    fn range_boundary() {
        assert!(Num::parse_decimal("1e9999").check_range().is_ok());
        assert!(Num::parse_decimal("1e10000").check_range().is_err());
    }

    #[test]
    fn tiny_values_flush_to_zero() {
        assert!(Num::parse_decimal("1e-10001").is_zero());
        assert!(!Num::parse_decimal("-1e-10000").is_zero());
        assert!(Num::parse_decimal("-9e-10001").is_zero());
        let t = Num::parse_decimal("1e-9999");
        assert!(t.mul(&t).unwrap().is_zero());
        assert!(t.div(&Num::parse_decimal("1e9999")).unwrap().is_zero());
    }

    #[test]
    fn integer_helpers() {
        assert_eq!(Num::from_i64(-42).to_i64(), Some(-42));
        assert_eq!(Num::parse_decimal("2.5").to_i64(), None);
        assert!(Num::from_i64(3).is_integer());
        assert!(!Num::parse_decimal("0.5").is_integer());
        assert!(Num::from_i64(-1).is_negative());
        assert_eq!(Num::from_i64(-1).abs(), Num::one());
        assert_eq!(Num::one().neg(), Num::from_i64(-1));
    }

    #[test]
    fn work_precision_is_enforced() {
        let third = Num::one().div(&Num::from_i64(3)).unwrap();
        assert_eq!(third.raw().precision(), WORK_PREC);
    }
}

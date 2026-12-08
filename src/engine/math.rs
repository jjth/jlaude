//! Fonctions mathématiques décimales.
//!
//! Tout se calcule à `MATH_PREC` chiffres significatifs, puis le résultat
//! s'arrondit à `WORK_PREC` (via `Num::from_raw`) et passe `check_range`.

use std::str::FromStr;
use std::sync::{Mutex, OnceLock};

use dashu_float::{DBig, ops::Abs};
use dashu_int::{IBig, UBig, ops::BitTest, ops::RemEuclid};

use super::{AngleMode, CalcError, MATH_PREC, Num};

/// Seuil des résidus trigonométriques : |x| < 1e-25 devient 0.
const TRIG_SNAP_EXP: isize = -25;
/// Nombre maximal de termes d'une série (garde-fou).
const MAX_TERMS: u32 = 2000;
/// Plus grand exposant décimal accepté (cf. `Num::check_range`).
const MAX_LOG10: i64 = 10_000;
/// Plus grand exposant entier calculé par exponentiation rapide.
const POWI_MAX_EXP: i64 = 1_000_000;

// ---------------------------------------------------------------------------
// Outils internes (valeurs brutes `DBig` à `MATH_PREC` chiffres)
// ---------------------------------------------------------------------------

/// Copie de `x` à la précision `MATH_PREC`.
fn m(x: &DBig) -> DBig {
    x.clone().with_precision(MATH_PREC).value()
}

/// Entier à la précision `MATH_PREC`.
fn int(n: i64) -> DBig {
    DBig::from(n).with_precision(MATH_PREC).value()
}

/// `10^e` exact.
fn pow10(e: isize) -> DBig {
    DBig::from_parts(IBig::ONE, e)
}

/// Arrondi final à `WORK_PREC` et contrôle des bornes.
fn done(x: DBig) -> Result<Num, CalcError> {
    Num::from_raw(x).check_range()
}

fn abs_raw(x: &DBig) -> DBig {
    x.clone().abs()
}

fn is_zero(x: &DBig) -> bool {
    *x == DBig::ZERO
}

fn is_neg(x: &DBig) -> bool {
    *x < DBig::ZERO
}

/// Somme d'une série : `term_0 = first`, `term_k = next(term_{k-1}, k)`.
/// S'arrête quand le terme devient négligeable devant la somme.
fn sum_series(first: DBig, mut next: impl FnMut(&DBig, i64) -> DBig) -> DBig {
    let eps = pow10(-(MATH_PREC as isize) - 8);
    let mut sum = first.clone();
    let mut term = first;
    for k in 1..=MAX_TERMS as i64 {
        term = next(&term, k);
        if is_zero(&term) || abs_raw(&term) <= abs_raw(&sum) * &eps {
            break;
        }
        sum += &term;
    }
    sum
}

/// Reste exact de `a / b`, du signe de `b` (calcul en entiers).
///
/// Si |a| < |b| et a est du signe de b (ou nul), le reste vaut a : aucun
/// calcul, même quand les exposants sont très éloignés. Sinon, les valeurs
/// bornées par `Num` (10^-10000 ≤ |x| < 10^10000) limitent la taille des
/// entiers à environ 20 000 chiffres.
fn exact_mod(a: &DBig, b: &DBig) -> DBig {
    if is_zero(a) || (abs_raw(a) < abs_raw(b) && is_neg(a) == is_neg(b)) {
        return a.clone();
    }
    let (ma, ea) = (a.repr().significand().clone(), a.repr().exponent());
    let (mb, eb) = (b.repr().significand().clone(), b.repr().exponent());
    let e = ea.min(eb);
    let ia = ma * IBig::from(10u8).pow((ea - e) as usize);
    let ib = mb * IBig::from(10u8).pow((eb - e) as usize);
    let mut r = IBig::from((&ia).rem_euclid(&ib));
    if is_neg_int(&ib) && r != IBig::ZERO {
        r += ib;
    }
    DBig::from_parts(r, e)
}

fn is_neg_int(i: &IBig) -> bool {
    *i < IBig::ZERO
}

/// log10(|x|) estimé à 20 chiffres (pour les contrôles de taille).
/// Tous les chiffres de `x` sont gardés (≤ 50) : pour x = 1 + 1e-49,
/// ln(x) ≠ 0, sinon la garde de `pow` serait contournée.
fn log10_estimate(x: &DBig) -> DBig {
    m(&abs_raw(x)).ln() / int(10).ln()
}

// ---------------------------------------------------------------------------
// Constantes
// ---------------------------------------------------------------------------

/// π à `MATH_PREC` chiffres (formule de Machin, calculée une seule fois).
fn pi_raw() -> &'static DBig {
    static PI: OnceLock<DBig> = OnceLock::new();
    PI.get_or_init(|| {
        // Quelques chiffres de garde, puis arrondi à MATH_PREC.
        let p = MATH_PREC + 10;
        let one = DBig::ONE.with_precision(p).value();
        let a = atan_series(&(one.clone() / DBig::from(5)));
        let b = atan_series(&(one / DBig::from(239)));
        m(&(a * DBig::from(16) - b * DBig::from(4)))
    })
}

/// Arc tangente de `1/n` à `p` chiffres (série directe, indépendante de
/// `MATH_PREC`).
fn atan_inv(n: i64, p: usize) -> DBig {
    let x = DBig::ONE.with_precision(p).value() / DBig::from(n);
    let x2 = &x * &x;
    let eps = pow10(-(p as isize) - 2);
    let mut power = x.clone();
    let mut sum = x;
    for k in 1i64.. {
        power = -(&power * &x2);
        let term = &power / DBig::from(2 * k + 1);
        if abs_raw(&term) <= eps {
            break;
        }
        sum += term;
    }
    sum
}

/// π à au moins `p` chiffres, pour réduire les très grands angles en
/// radians. La plus grande précision calculée reste en cache.
fn pi_at(p: usize) -> DBig {
    static CACHE: Mutex<Option<DBig>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = cache.as_ref().filter(|c| c.precision() >= p) {
        return c.clone().with_precision(p).value();
    }
    let q = p + 10;
    let v = (atan_inv(5, q) * DBig::from(16) - atan_inv(239, q) * DBig::from(4))
        .with_precision(p)
        .value();
    *cache = Some(v.clone());
    v
}

/// π (arrondi à `WORK_PREC`).
pub(crate) fn pi() -> Num {
    Num::from_raw(pi_raw().clone())
}

/// e (arrondi à `WORK_PREC`).
pub(crate) fn e() -> Num {
    Num::from_raw(int(1).exp())
}

// ---------------------------------------------------------------------------
// Trigonométrie
// ---------------------------------------------------------------------------

/// Série de l'arc tangente (converge vite pour |x| petit).
fn atan_series(x: &DBig) -> DBig {
    let x2 = x * x;
    // terme_k = (-1)^k x^(2k+1) / (2k+1) ; on suit la puissance à part.
    let mut power = x.clone();
    sum_series(x.clone(), |_, k| {
        power = -(&power * &x2);
        &power / DBig::from(2 * k + 1)
    })
}

/// Arc tangente en radians, à `MATH_PREC` chiffres.
fn atan_raw(x: &DBig) -> DBig {
    let mut x = m(x);
    let limit = DBig::from_str("0.1").expect("constante valide");
    let mut doublings = 0u32;
    // atan(x) = 2·atan(x / (1 + √(1+x²))) : chaque pas divise |x| par ≥ 2
    // dès que |x| ≤ 1, donc la boucle est courte même pour |x| = 1e9999.
    while abs_raw(&x) >= limit {
        let one = int(1);
        x = &x / (&one + (&one + &x * &x).sqrt());
        doublings += 1;
    }
    atan_series(&x) * int(1i64 << doublings)
}

/// Sinus par série de Taylor (argument déjà réduit).
fn sin_series(r: &DBig) -> DBig {
    let r2 = r * r;
    sum_series(r.clone(), |t, k| -(t * &r2) / int((2 * k) * (2 * k + 1)))
}

/// Cosinus par série de Taylor (argument déjà réduit).
fn cos_series(r: &DBig) -> DBig {
    let r2 = r * r;
    sum_series(int(1), |t, k| -(t * &r2) / int((2 * k - 1) * (2 * k)))
}

/// Plus grand exposant décimal d'un angle en radians : au-delà, la
/// réduction demanderait plus de 1000 chiffres de π.
const RAD_MAX_EXP10: isize = 1000;

/// Réduit l'angle et le convertit en radians, dans [-π, π] (environ).
/// `TooLarge` en radians pour |x| ≥ 1e1000.
fn reduce_angle(x: &Num, mode: AngleMode) -> Result<DBig, CalcError> {
    match mode {
        AngleMode::Deg => {
            // Réduction exacte modulo 360, puis vers ]-180, 180].
            let mut r = exact_mod(x.raw(), &DBig::from(360));
            if r > DBig::from(180) {
                r -= DBig::from(360);
            }
            Ok(m(&r) * pi_raw() / int(180))
        }
        AngleMode::Rad => {
            let x = x.raw();
            if abs_raw(x) <= *pi_raw() {
                return Ok(m(x));
            }
            // Nombre de chiffres de la partie entière de |x|.
            let int_digits = x.repr().digits() as isize + x.repr().exponent();
            if int_digits > RAD_MAX_EXP10 {
                return Err(CalcError::TooLarge);
            }
            // x - k·2π, avec π à MATH_PREC + int_digits chiffres : k·2π
            // garde MATH_PREC chiffres après la virgule (pas de boucle).
            let p = MATH_PREC + int_digits.max(0) as usize;
            let xp = x.clone().with_precision(p).value();
            let two_pi = pi_at(p) * DBig::from(2);
            let k = (&xp / &two_pi).round();
            Ok(m(&(xp - k * two_pi)))
        }
    }
}

/// Arrondit à 0 les résidus |x| < 1e-25 (sorties de sin, cos, tan).
fn snap(x: DBig) -> DBig {
    if abs_raw(&x) < pow10(TRIG_SNAP_EXP) {
        DBig::ZERO
    } else {
        x
    }
}

/// Sinus (argument en degrés ou radians selon `mode`).
pub(crate) fn sin(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    done(snap(sin_series(&reduce_angle(x, mode)?)))
}

/// Cosinus (argument en degrés ou radians selon `mode`).
pub(crate) fn cos(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    done(snap(cos_series(&reduce_angle(x, mode)?)))
}

/// Tangente ; `OutOfDomain` si le cosinus (après arrondi des résidus) est nul.
pub(crate) fn tan(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    let r = reduce_angle(x, mode)?;
    let c = snap(cos_series(&r));
    if is_zero(&c) {
        return Err(CalcError::OutOfDomain);
    }
    done(snap(sin_series(&r) / c))
}

/// Convertit un angle en radians vers l'unité demandée.
fn from_radians(a: DBig, mode: AngleMode) -> DBig {
    match mode {
        AngleMode::Rad => a,
        AngleMode::Deg => a * int(180) / pi_raw(),
    }
}

/// Arc sinus en radians ; `OutOfDomain` hors de [-1, 1].
fn asin_raw(x: &DBig) -> Result<DBig, CalcError> {
    let ax = abs_raw(x);
    let one = int(1);
    if ax > one {
        return Err(CalcError::OutOfDomain);
    }
    if ax == one {
        let half_pi = pi_raw() / int(2);
        return Ok(if is_neg(x) { -half_pi } else { half_pi });
    }
    let x = m(x);
    Ok(atan_raw(&(&x / (&one - &x * &x).sqrt())))
}

/// Arc sinus (résultat en degrés ou radians selon `mode`).
pub(crate) fn asin(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    done(from_radians(asin_raw(x.raw())?, mode))
}

/// Arc cosinus (résultat en degrés ou radians selon `mode`).
pub(crate) fn acos(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    let a = pi_raw() / int(2) - asin_raw(x.raw())?;
    done(from_radians(a, mode))
}

/// Arc tangente (résultat en degrés ou radians selon `mode`).
pub(crate) fn atan(x: &Num, mode: AngleMode) -> Result<Num, CalcError> {
    done(from_radians(atan_raw(x.raw()), mode))
}

// ---------------------------------------------------------------------------
// Exponentielle, logarithmes, racines
// ---------------------------------------------------------------------------

/// e^x à `MATH_PREC` chiffres. `TooLarge` si e^x ≥ 1e10000 ; un résultat
/// < 1e-10000 (x < -23026) vaut 0 (choix symétrique de la borne haute).
fn exp_raw(x: &DBig) -> Result<DBig, CalcError> {
    let bound = int(23026);
    if *x > bound {
        return Err(CalcError::TooLarge);
    }
    if *x < -bound {
        return Ok(DBig::ZERO);
    }
    Ok(m(x).exp())
}

/// Logarithme népérien ; `OutOfDomain` si x ≤ 0.
fn ln_raw(x: &DBig) -> Result<DBig, CalcError> {
    if *x <= DBig::ZERO {
        return Err(CalcError::OutOfDomain);
    }
    Ok(m(x).ln())
}

/// Exponentielle.
pub(crate) fn exp(x: &Num) -> Result<Num, CalcError> {
    done(exp_raw(x.raw())?)
}

/// Logarithme népérien.
pub(crate) fn ln(x: &Num) -> Result<Num, CalcError> {
    done(ln_raw(x.raw())?)
}

/// Logarithme décimal.
pub(crate) fn log10(x: &Num) -> Result<Num, CalcError> {
    done(ln_raw(x.raw())? / int(10).ln())
}

/// Logarithme binaire.
pub(crate) fn log2(x: &Num) -> Result<Num, CalcError> {
    done(ln_raw(x.raw())? / int(2).ln())
}

/// Logarithme en base `b` ; `OutOfDomain` si b ≤ 0 ou b = 1.
pub(crate) fn log_base(x: &Num, b: &Num) -> Result<Num, CalcError> {
    if *b == Num::one() {
        return Err(CalcError::OutOfDomain);
    }
    let lx = ln_raw(x.raw())?;
    done(lx / ln_raw(b.raw())?)
}

/// Racine carrée ; `OutOfDomain` si x < 0.
pub(crate) fn sqrt(x: &Num) -> Result<Num, CalcError> {
    if x.is_negative() {
        return Err(CalcError::OutOfDomain);
    }
    done(m(x.raw()).sqrt())
}

/// Racine cubique (impaire : cbrt(-x) = -cbrt(x)).
pub(crate) fn cbrt(x: &Num) -> Result<Num, CalcError> {
    if x.is_zero() {
        return Ok(Num::zero());
    }
    let r = (m(&abs_raw(x.raw())).ln() / int(3)).exp();
    done(if x.is_negative() { -r } else { r })
}

/// Puissance x^y.
pub(crate) fn pow(x: &Num, y: &Num) -> Result<Num, CalcError> {
    if x.is_zero() {
        return if y.is_zero() {
            Ok(Num::one())
        } else if y.is_negative() {
            Err(CalcError::DivisionByZero)
        } else {
            Ok(Num::zero())
        };
    }
    if y.is_zero() || *x == Num::one() {
        return Ok(Num::one());
    }
    let y_int = y.is_integer();
    if x.is_negative() && !y_int {
        return Err(CalcError::OutOfDomain);
    }
    if x.abs() == Num::one() {
        // x = -1 et y entier : ±1 selon la parité.
        let odd = exact_mod(y.raw(), &DBig::from(2)) != DBig::ZERO;
        return Ok(if odd { x.clone() } else { Num::one() });
    }
    // Estimation de la taille AVANT tout calcul : y·log10|x|.
    let size = y.raw().clone().with_precision(20).value() * log10_estimate(x.raw());
    if size > DBig::from(MAX_LOG10) {
        return Err(CalcError::TooLarge);
    }
    if size < DBig::from(-MAX_LOG10) {
        // Résultat < 1e-10000 : vaut 0 (même convention qu'`exp`).
        return Ok(Num::zero());
    }
    // Exponentiation rapide pour les petits exposants entiers. Au-delà,
    // l'erreur relative des élévations au carré croîtrait comme |y|·1e-60 :
    // on passe par exp(y·ln|x|), borné par les gardes d'`exp_raw`.
    if y_int && abs_raw(y.raw()) <= DBig::from(POWI_MAX_EXP) {
        return done(powi_raw(x.raw(), y.raw()));
    }
    if !y_int {
        return done(m(x.raw()).powf(&m(y.raw())));
    }
    let r = exp_raw(&(m(y.raw()) * m(&abs_raw(x.raw())).ln()))?;
    let odd = exact_mod(y.raw(), &DBig::from(2)) != DBig::ZERO;
    done(if x.is_negative() && odd { -r } else { r })
}

/// x^n pour n entier, par exponentiation rapide.
fn powi_raw(x: &DBig, n: &DBig) -> DBig {
    let n_int = n.to_int().value();
    let neg = is_neg_int(&n_int);
    let (_, e): (_, UBig) = n_int.into_parts();
    let mut result = int(1);
    let mut base = m(x);
    for i in 0..e.bit_len() {
        if e.bit(i) {
            result = &result * &base;
        }
        if i + 1 < e.bit_len() {
            base = &base * &base;
        }
    }
    if neg { int(1) / result } else { result }
}

/// Factorielle d'un entier positif ou nul ; `TooLarge` au-delà de 3000.
pub(crate) fn factorial(x: &Num) -> Result<Num, CalcError> {
    if !x.is_integer() || x.is_negative() {
        return Err(CalcError::OutOfDomain);
    }
    let n = match x.to_i64() {
        Some(n) if n <= 3000 => n,
        _ => return Err(CalcError::TooLarge),
    };
    let mut acc = UBig::ONE;
    for k in 2..=n as u64 {
        acc *= k;
    }
    done(DBig::from_parts(IBig::from(acc), 0))
}

// ---------------------------------------------------------------------------
// Hyperboliques
// ---------------------------------------------------------------------------

/// sinh par série (évite l'annulation pour |x| < 1).
fn sinh_series(x: &DBig) -> DBig {
    let x2 = x * x;
    sum_series(x.clone(), |t, k| t * &x2 / int((2 * k) * (2 * k + 1)))
}

/// atanh par série (|x| < 0,1).
fn atanh_series(x: &DBig) -> DBig {
    let x2 = x * x;
    let mut power = x.clone();
    sum_series(x.clone(), |_, k| {
        power = &power * &x2;
        &power / DBig::from(2 * k + 1)
    })
}

/// (e^|x|, e^-|x|).
fn exp_pair(x: &DBig) -> Result<(DBig, DBig), CalcError> {
    let ep = exp_raw(&abs_raw(x))?;
    let em = int(1) / &ep;
    Ok((ep, em))
}

/// Sinus hyperbolique.
pub(crate) fn sinh(x: &Num) -> Result<Num, CalcError> {
    let r = x.raw();
    if abs_raw(r) < int(1) {
        return done(sinh_series(&m(r)));
    }
    let (ep, em) = exp_pair(r)?;
    let s = (ep - em) / int(2);
    done(if is_neg(r) { -s } else { s })
}

/// Cosinus hyperbolique.
pub(crate) fn cosh(x: &Num) -> Result<Num, CalcError> {
    let (ep, em) = exp_pair(x.raw())?;
    done((ep + em) / int(2))
}

/// Tangente hyperbolique.
pub(crate) fn tanh(x: &Num) -> Result<Num, CalcError> {
    let r = m(x.raw());
    let ar = abs_raw(&r);
    let t = if ar > int(80) {
        // |tanh(x) - ±1| < 1e-69 : invisible à 60 chiffres.
        int(1)
    } else if ar < int(1) {
        let s = sinh_series(&ar);
        &s / (&s * &s + int(1)).sqrt()
    } else {
        let e2 = (int(2) * &ar).exp();
        (&e2 - int(1)) / (e2 + int(1))
    };
    done(if is_neg(&r) { -t } else { t })
}

/// Argument sinus hyperbolique.
pub(crate) fn asinh(x: &Num) -> Result<Num, CalcError> {
    let r = m(x.raw());
    let ar = abs_raw(&r);
    let a = if ar < DBig::from_str("0.1").expect("constante valide") {
        atanh_series(&(&ar / (&ar * &ar + int(1)).sqrt()))
    } else {
        (&ar + (&ar * &ar + int(1)).sqrt()).ln()
    };
    done(if is_neg(&r) { -a } else { a })
}

/// Argument cosinus hyperbolique ; `OutOfDomain` si x < 1.
pub(crate) fn acosh(x: &Num) -> Result<Num, CalcError> {
    let r = m(x.raw());
    if r < int(1) {
        return Err(CalcError::OutOfDomain);
    }
    done((&r + (&r * &r - int(1)).sqrt()).ln())
}

/// Argument tangente hyperbolique ; `OutOfDomain` si |x| ≥ 1.
pub(crate) fn atanh(x: &Num) -> Result<Num, CalcError> {
    let r = m(x.raw());
    if abs_raw(&r) >= int(1) {
        return Err(CalcError::OutOfDomain);
    }
    if abs_raw(&r) < DBig::from_str("0.1").expect("constante valide") {
        return done(atanh_series(&r));
    }
    done(((int(1) + &r) / (int(1) - &r)).ln() / int(2))
}

// ---------------------------------------------------------------------------
// Arrondis et divers
// ---------------------------------------------------------------------------

/// Valeur absolue.
pub(crate) fn abs(x: &Num) -> Result<Num, CalcError> {
    Ok(x.abs())
}

/// Partie entière inférieure.
pub(crate) fn floor(x: &Num) -> Result<Num, CalcError> {
    done(x.raw().floor())
}

/// Partie entière supérieure.
pub(crate) fn ceil(x: &Num) -> Result<Num, CalcError> {
    done(x.raw().ceil())
}

/// Arrondi à `digits` décimales (demis éloignés de zéro) ;
/// `OutOfDomain` si `digits` sort de [-15, 40].
pub(crate) fn round(x: &Num, digits: i64) -> Result<Num, CalcError> {
    if !(-15..=40).contains(&digits) {
        return Err(CalcError::OutOfDomain);
    }
    let d = digits as isize;
    let (sig, exp) = x.raw().clone().into_repr().into_parts();
    // Décalage exact de la virgule, arrondi à l'entier, décalage inverse.
    let shifted = DBig::from_parts(sig, exp + d).round();
    let (sig, exp) = shifted.into_repr().into_parts();
    done(DBig::from_parts(sig, exp - d))
}

/// Modulo, du signe du diviseur (`-7 mod 3 = 2`) ; `DivisionByZero` si b = 0.
pub(crate) fn modulo(a: &Num, b: &Num) -> Result<Num, CalcError> {
    if b.is_zero() {
        return Err(CalcError::DivisionByZero);
    }
    done(exact_mod(a.raw(), b.raw()))
}

/// Pourcentage : x / 100.
pub(crate) fn percent(x: &Num) -> Result<Num, CalcError> {
    x.div(&Num::from_i64(100))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn n(s: &str) -> Num {
        Num::parse_decimal(s)
    }

    /// Compare `a` à la valeur attendue (20 chiffres significatifs, tronqués
    /// ou arrondis) : écart relatif ≤ 1e-19.
    fn approx(a: &Num, expected: &str) {
        let want = DBig::from_str(expected).expect("valeur attendue valide");
        let diff = (a.raw() - &want).abs();
        let tol = want.clone().abs() * pow10(-19);
        assert!(diff <= tol, "obtenu {a:?}, attendu {expected}");
    }

    const DEG: AngleMode = AngleMode::Deg;
    const RAD: AngleMode = AngleMode::Rad;

    #[test]
    fn trig_deg_exact() {
        assert_eq!(sin(&n("30"), DEG).unwrap(), n("0.5"));
        assert_eq!(cos(&n("90"), DEG).unwrap(), Num::zero());
        assert_eq!(cos(&n("60"), DEG).unwrap(), n("0.5"));
        assert_eq!(tan(&n("45"), DEG).unwrap(), Num::one());
        assert_eq!(sin(&n("180"), DEG).unwrap(), Num::zero());
        assert_eq!(sin(&n("-30"), DEG).unwrap(), n("-0.5"));
        assert_eq!(sin(&n("390"), DEG).unwrap(), n("0.5"));
        assert_eq!(sin(&n("150"), DEG).unwrap(), n("0.5"));
        assert_eq!(sin(&n("270"), DEG).unwrap(), n("-1"));
        assert_eq!(cos(&n("120"), DEG).unwrap(), n("-0.5"));
        assert_eq!(cos(&n("240"), DEG).unwrap(), n("-0.5"));
        assert_eq!(cos(&n("-60"), DEG).unwrap(), n("0.5"));
        assert_eq!(cos(&n("360"), DEG).unwrap(), Num::one());
        assert_eq!(tan(&n("135"), DEG).unwrap(), n("-1"));
        assert_eq!(tan(&n("225"), DEG).unwrap(), Num::one());
        assert_eq!(tan(&n("180"), DEG).unwrap(), Num::zero());
    }

    #[test]
    fn asin_deg_exact() {
        assert_eq!(asin(&n("0.5"), DEG).unwrap(), n("30"));
        assert_eq!(acos(&n("0.5"), DEG).unwrap(), n("60"));
        assert_eq!(atan(&n("1"), DEG).unwrap(), n("45"));
        assert_eq!(acos(&n("1"), DEG).unwrap(), Num::zero());
        assert_eq!(asin(&n("-1"), DEG).unwrap(), n("-90"));
        assert_eq!(asin(&n("-0.5"), DEG).unwrap(), n("-30"));
        assert_eq!(acos(&n("-0.5"), DEG).unwrap(), n("120"));
        assert_eq!(acos(&n("0"), DEG).unwrap(), n("90"));
        assert_eq!(acos(&n("-1"), DEG).unwrap(), n("180"));
        assert_eq!(atan(&n("-1"), DEG).unwrap(), n("-45"));
    }

    #[test]
    fn trig_rad() {
        assert_eq!(sin(&pi(), RAD).unwrap(), Num::zero());
        let half_pi = pi().div(&Num::from_i64(2)).unwrap();
        assert_eq!(cos(&half_pi, RAD).unwrap(), Num::zero());
        approx(&sin(&n("1"), RAD).unwrap(), "0.84147098480789650665");
        approx(&cos(&n("1"), RAD).unwrap(), "0.54030230586813971740");
        approx(&atan(&n("1"), RAD).unwrap(), "0.78539816339744830962");
        approx(&atan(&n("1e40"), RAD).unwrap(), "1.5707963267948966192");
        // La règle des résidus s'applique aux sorties de sin, même ici.
        assert_eq!(sin(&n("1e-30"), RAD).unwrap(), Num::zero());
        approx(&sin(&n("1e-20"), RAD).unwrap(), "1e-20");
    }

    #[test]
    fn tan_90_deg_out_of_domain() {
        assert_eq!(tan(&n("90"), DEG), Err(CalcError::OutOfDomain));
        assert_eq!(tan(&n("-270"), DEG), Err(CalcError::OutOfDomain));
    }

    #[test]
    fn huge_rad_argument_is_fast() {
        let t = Instant::now();
        let s = sin(&n("1e30"), RAD).unwrap();
        assert!(s.abs() <= Num::one());
        assert!(sin(&n("1e999"), RAD).is_ok());
        assert_eq!(sin(&n("1e1000"), RAD), Err(CalcError::TooLarge));
        assert_eq!(cos(&n("-1e9999"), RAD), Err(CalcError::TooLarge));
        assert_eq!(tan(&n("1e9999"), RAD), Err(CalcError::TooLarge));
        assert!(cos(&n("1e9999"), DEG).is_ok());
        assert!(t.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn huge_rad_argument_is_accurate() {
        // Valeurs de référence : bc -l (scale=250) et décimal Python à 1300 chiffres.
        approx(&sin(&n("1e30"), RAD).unwrap(), "-0.090116901912138058030");
        approx(&sin(&n("1e100"), RAD).unwrap(), "-0.37237612366127668826");
        approx(&cos(&n("1e100"), RAD).unwrap(), "-0.92808190507465534346");
        approx(&sin(&n("1e999"), RAD).unwrap(), "0.37589337755222712555");
    }

    #[test]
    fn pi_and_e() {
        assert_eq!(
            pi(),
            n("3.14159265358979323846264338327950288419716939937510")
        );
        approx(&e(), "2.7182818284590452354");
    }

    #[test]
    fn logarithms() {
        approx(&ln(&n("2")).unwrap(), "0.69314718055994530941");
        assert_eq!(log10(&n("1000")).unwrap(), n("3"));
        assert_eq!(log2(&n("8")).unwrap(), n("3"));
        assert_eq!(log_base(&n("8"), &n("2")).unwrap(), n("3"));
        assert_eq!(ln(&Num::zero()), Err(CalcError::OutOfDomain));
        assert_eq!(log10(&n("-1")), Err(CalcError::OutOfDomain));
        assert_eq!(log_base(&n("8"), &n("1")), Err(CalcError::OutOfDomain));
        assert_eq!(log_base(&n("8"), &n("-2")), Err(CalcError::OutOfDomain));
    }

    #[test]
    fn roots() {
        assert_eq!(sqrt(&n("-1")), Err(CalcError::OutOfDomain));
        assert_eq!(sqrt(&n("16")).unwrap(), n("4"));
        assert_eq!(cbrt(&n("-8")).unwrap(), n("-2"));
        assert_eq!(cbrt(&n("27")).unwrap(), n("3"));
    }

    #[test]
    fn factorials() {
        assert_eq!(factorial(&n("5")).unwrap(), n("120"));
        assert_eq!(factorial(&Num::zero()).unwrap(), Num::one());
        approx(&factorial(&n("170")).unwrap(), "7.257415615307998967e306");
        assert_eq!(factorial(&n("2.5")), Err(CalcError::OutOfDomain));
        assert_eq!(factorial(&n("-1")), Err(CalcError::OutOfDomain));
        assert_eq!(factorial(&n("3001")), Err(CalcError::TooLarge));
        assert!(factorial(&n("3000")).is_ok());
    }

    #[test]
    fn powers() {
        let p = pow(&n("2"), &n("0.5")).unwrap();
        approx(&p, "1.4142135623730950488");
        approx(&p, &format!("{}", sqrt(&n("2")).unwrap().raw()));
        assert_eq!(pow(&n("2"), &n("10")).unwrap(), n("1024"));
        assert_eq!(pow(&n("-2"), &n("3")).unwrap(), n("-8"));
        assert_eq!(pow(&n("2"), &n("-2")).unwrap(), n("0.25"));
        assert_eq!(pow(&Num::zero(), &Num::zero()).unwrap(), Num::one());
        assert_eq!(pow(&Num::zero(), &n("-1")), Err(CalcError::DivisionByZero));
        assert_eq!(pow(&n("-2"), &n("0.5")), Err(CalcError::OutOfDomain));
        assert_eq!(pow(&n("10"), &n("10001")), Err(CalcError::TooLarge));
    }

    #[test]
    fn pow_base_near_one_never_panics() {
        // Régression : la garde TooLarge ignorait les bases à < 1e-20 de 1.
        let near = "1.000000000000000000001";
        assert_eq!(pow(&n(near), &n("1e45")), Err(CalcError::TooLarge));
        let nearer = "1.0000000000000000000000000000000000000000000000001";
        assert_eq!(pow(&n(nearer), &n("1e9999")), Err(CalcError::TooLarge));
        // Résultats dans les bornes : calculés (e^1000 et e^-1000).
        let big = pow(&n(nearer), &n("1e52")).unwrap();
        approx(&big, "1.9700711140170469938e434");
        let small = pow(&n(nearer), &n("-1e52")).unwrap();
        approx(&small, "5.0759588975494567653e-435");
        approx(
            &pow(&n(nearer), &n("1.5e52")).unwrap(),
            "2.7651764842509971138e651",
        );
        // Base négative, exposant entier pair énorme.
        let neg = "-1.0000000000000000000000000000000000000000000000001";
        approx(
            &pow(&n(neg), &n("2e52")).unwrap(),
            "3.8811801942843685765e868",
        );
        // Exposant non entier (chemin powf).
        let y = "1500000000000000000000000000000000000000000000000.5";
        approx(&pow(&n(nearer), &n(y)).unwrap(), "1.1618342427282831226");
        assert_eq!(pow(&n("1e-9000"), &n("0.5")).unwrap(), n("1e-4500"));
        assert_eq!(pow(&n("2"), &n("33219.5")), Err(CalcError::TooLarge));
        approx(
            &pow(&n("2"), &n("33218.5")).unwrap(),
            "5.8198389124113927804e9999",
        );
        // Sous-dépassement : vaut 0, sans panique.
        assert_eq!(pow(&n("0.5"), &n("1e60")).unwrap(), Num::zero());
        assert_eq!(pow(&n(nearer), &n("-1e9999")).unwrap(), Num::zero());
    }

    #[test]
    fn power_tower_is_too_large_quickly() {
        let t = Instant::now();
        let inner = pow(&n("9"), &n("9")).unwrap();
        assert_eq!(inner, n("387420489"));
        assert_eq!(pow(&n("9"), &inner), Err(CalcError::TooLarge));
        assert!(t.elapsed() < Duration::from_millis(100));
    }

    #[test]
    fn rounding() {
        assert_eq!(round(&n("3.14159"), 2).unwrap(), n("3.14"));
        assert_eq!(round(&n("2.5"), 0).unwrap(), n("3"));
        assert_eq!(round(&n("-2.5"), 0).unwrap(), n("-3"));
        assert_eq!(round(&n("1250"), -2).unwrap(), n("1300"));
        assert_eq!(round(&n("1"), 41), Err(CalcError::OutOfDomain));
        assert_eq!(round(&n("1"), -16), Err(CalcError::OutOfDomain));
        assert_eq!(floor(&n("-2.5")).unwrap(), n("-3"));
        assert_eq!(ceil(&n("-2.5")).unwrap(), n("-2"));
        assert_eq!(abs(&n("-2.5")).unwrap(), n("2.5"));
    }

    #[test]
    fn modulo_sign_of_divisor() {
        assert_eq!(modulo(&n("-7"), &n("3")).unwrap(), n("2"));
        assert_eq!(modulo(&n("7"), &n("-3")).unwrap(), n("-2"));
        assert_eq!(modulo(&n("5.5"), &n("2")).unwrap(), n("1.5"));
        assert_eq!(modulo(&n("1e30"), &n("7")).unwrap(), n("1"));
        assert_eq!(
            modulo(&n("1"), &Num::zero()),
            Err(CalcError::DivisionByZero)
        );
        assert_eq!(percent(&n("50")).unwrap(), n("0.5"));
        // Exposants extrêmes : immédiat.
        let t = Instant::now();
        assert_eq!(modulo(&n("1e-10000"), &n("3")).unwrap(), n("1e-10000"));
        assert_eq!(modulo(&n("-1e-10000"), &n("3")).unwrap(), n("3"));
        assert_eq!(modulo(&n("9e9999"), &n("1e-10000")).unwrap(), Num::zero());
        assert!(t.elapsed() < Duration::from_millis(100));
    }

    #[test]
    fn hyperbolic() {
        approx(&sinh(&n("1")).unwrap(), "1.1752011936438014569");
        approx(&cosh(&n("1")).unwrap(), "1.5430806348152437785");
        approx(&tanh(&n("1")).unwrap(), "0.76159415595576488812");
        approx(&asinh(&n("1")).unwrap(), "0.88137358701954302523");
        approx(&acosh(&n("2")).unwrap(), "1.3169578969248167086");
        approx(&atanh(&n("0.5")).unwrap(), "0.54930614433405484570");
        approx(&sinh(&n("1e-30")).unwrap(), "1e-30");
        approx(&asinh(&n("-1e-30")).unwrap(), "-1e-30");
        approx(&atanh(&n("1e-30")).unwrap(), "1e-30");
        assert_eq!(tanh(&n("1e6")).unwrap(), Num::one());
        assert_eq!(acosh(&n("0.5")), Err(CalcError::OutOfDomain));
        assert_eq!(atanh(&n("1")), Err(CalcError::OutOfDomain));
        assert_eq!(exp(&n("100000")), Err(CalcError::TooLarge));
        assert_eq!(cosh(&n("100000")), Err(CalcError::TooLarge));
    }

    #[test]
    fn inverse_trig_domain() {
        assert_eq!(asin(&n("1.5"), DEG), Err(CalcError::OutOfDomain));
        assert_eq!(acos(&n("-1.5"), RAD), Err(CalcError::OutOfDomain));
    }
}

//! Analyse lexicale des expressions.

use super::error::CalcError;
use super::number::Num;

/// Jeton de l'expression.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Num(Num),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Semi,
    Bang,
    Percent,
    Eq,
    Sqrt,
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\t')
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴' => '4',
        '⁵' => '5',
        '⁶' => '6',
        '⁷' => '7',
        '⁸' => '8',
        '⁹' => '9',
        _ => return None,
    })
}

/// Saute les espaces à partir de `i`.
fn skip_spaces(cs: &[char], mut i: usize) -> usize {
    while i < cs.len() && is_space(cs[i]) {
        i += 1;
    }
    i
}

/// Lit `× 10` suivi d'exposants typographiques à partir de `i`.
/// Retourne l'exposant normalisé et la position suivante.
fn superscript_exponent(cs: &[char], i: usize) -> Option<(String, usize)> {
    let mut j = skip_spaces(cs, i);
    if cs.get(j) != Some(&'×') {
        return None;
    }
    j = skip_spaces(cs, j + 1);
    if cs.get(j) != Some(&'1') || cs.get(j + 1) != Some(&'0') {
        return None;
    }
    j += 2;
    let mut exp = String::new();
    if cs.get(j) == Some(&'⁻') {
        exp.push('-');
        j += 1;
    }
    let start = j;
    while let Some(d) = cs.get(j).and_then(|&c| superscript(c)) {
        exp.push(d);
        j += 1;
    }
    if j == start { None } else { Some((exp, j)) }
}

/// Lit un nombre à partir de `i` (un chiffre ou `.` suivi d'un chiffre).
fn lex_number(cs: &[char], mut i: usize) -> Result<(Num, usize), CalcError> {
    let mut mant = String::new();
    // Partie entière : les groupes de chiffres séparés par des espaces se recollent.
    loop {
        while i < cs.len() && cs[i].is_ascii_digit() {
            mant.push(cs[i]);
            i += 1;
        }
        let j = skip_spaces(cs, i);
        if j > i && !mant.is_empty() && cs.get(j).is_some_and(|c| c.is_ascii_digit()) {
            i = j;
        } else {
            break;
        }
    }
    if mant.is_empty() {
        mant.push('0');
    }
    if matches!(cs.get(i), Some(',' | '.')) && cs.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        mant.push('.');
        i += 1;
        while i < cs.len() && cs[i].is_ascii_digit() {
            mant.push(cs[i]);
            i += 1;
        }
    }
    // Exposant `e` ou exposant typographique.
    let mut exp: Option<String> = None;
    if matches!(cs.get(i), Some('e' | 'E')) {
        let mut j = i + 1;
        let mut e = String::new();
        if let Some(&s @ ('+' | '-')) = cs.get(j) {
            if s == '-' {
                e.push('-');
            }
            j += 1;
        }
        if cs.get(j).is_some_and(|c| c.is_ascii_digit()) {
            while j < cs.len() && cs[j].is_ascii_digit() {
                e.push(cs[j]);
                j += 1;
            }
            exp = Some(e);
            i = j;
        }
    } else if let Some((e, j)) = superscript_exponent(cs, i) {
        exp = Some(e);
        i = j;
    }
    if let Some(e) = exp {
        let neg = e.starts_with('-');
        let digits = e.trim_start_matches('-').trim_start_matches('0');
        if digits.len() > 6 {
            // Exposant démesuré : négligeable (0) ou trop grand.
            let mant_zero = mant.chars().all(|c| c == '0' || c == '.');
            if neg || mant_zero {
                return Ok((Num::zero(), i));
            }
            return Err(CalcError::TooLarge);
        }
        mant.push('e');
        mant.push_str(&e);
    }
    Ok((Num::parse_decimal(&mant).check_range()?, i))
}

/// Découpe `src` en jetons accompagnés de leur position (en caractères).
pub(crate) fn lex(src: &str) -> Result<Vec<(Tok, usize)>, CalcError> {
    let cs: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if is_space(c) {
            i += 1;
            continue;
        }
        let start = i;
        let simple = match c {
            '+' => Some(Tok::Plus),
            '-' | '−' => Some(Tok::Minus),
            '*' | '×' => Some(Tok::Star),
            '/' | '÷' => Some(Tok::Slash),
            '^' => Some(Tok::Caret),
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            ';' => Some(Tok::Semi),
            '!' => Some(Tok::Bang),
            '%' => Some(Tok::Percent),
            '=' => Some(Tok::Eq),
            '√' => Some(Tok::Sqrt),
            'π' => Some(Tok::Ident("pi".into())),
            _ => None,
        };
        if let Some(t) = simple {
            out.push((t, start));
            i += 1;
        } else if c.is_ascii_digit()
            || (c == '.' && cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let (n, next) = lex_number(&cs, i)?;
            out.push((Tok::Num(n), start));
            i = next;
        } else if c.is_alphabetic() {
            let mut s = String::new();
            while i < cs.len()
                && (cs[i].is_alphabetic() || cs[i].is_ascii_digit() || cs[i] == '_')
                && cs[i] != 'π'
            {
                s.push(cs[i]);
                i += 1;
            }
            out.push((Tok::Ident(s), start));
        } else if matches!(c, ',' | '.')
            && i > 0
            && cs[i - 1].is_ascii_digit()
            && skip_spaces(&cs, i + 1) == cs.len()
        {
            // `1,` ou `1.` en fin de ligne : la partie décimale reste à taper.
            return Err(CalcError::Incomplete);
        } else if c == ',' {
            return Err(CalcError::CommaSeparator);
        } else {
            return Err(CalcError::UnexpectedChar(c));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        lex(s).unwrap().into_iter().map(|(t, _)| t).collect()
    }

    fn n(s: &str) -> Tok {
        Tok::Num(Num::parse_decimal(s))
    }

    fn id(s: &str) -> Tok {
        Tok::Ident(s.into())
    }

    #[test]
    fn virgule_et_point() {
        assert_eq!(toks("1,5 + 1.5"), vec![n("1.5"), Tok::Plus, n("1.5")]);
    }

    #[test]
    fn espaces_dans_nombre() {
        assert_eq!(toks("1 234,5"), vec![n("1234.5")]);
        assert_eq!(toks("1\u{202f}234"), vec![n("1234")]);
    }

    #[test]
    fn exposants() {
        assert_eq!(toks("2e3"), vec![n("2000")]);
        assert_eq!(toks("2e"), vec![n("2"), id("e")]);
        assert_eq!(toks("1,5e-3"), vec![n("0.0015")]);
    }

    #[test]
    fn equivalences() {
        assert_eq!(
            toks("3 × 2 ÷ 1 − 4"),
            vec![
                n("3"),
                Tok::Star,
                n("2"),
                Tok::Slash,
                n("1"),
                Tok::Minus,
                n("4")
            ]
        );
        assert_eq!(toks("√π"), vec![Tok::Sqrt, id("pi")]);
        assert_eq!(toks("7 mod 3"), vec![n("7"), id("mod"), n("3")]);
    }

    #[test]
    fn exposant_typographique() {
        assert_eq!(toks("1,2 × 10¹⁸"), vec![n("1.2e18")]);
        assert_eq!(toks("−4,5 × 10⁻³"), vec![Tok::Minus, n("0.0045")]);
        assert_eq!(toks("3 × 10"), vec![n("3"), Tok::Star, n("10")]);
        assert_eq!(toks("3 × 10 + 1")[1], Tok::Star);
    }

    #[test]
    fn erreurs() {
        assert_eq!(lex("round(3,14, 2)"), Err(CalcError::CommaSeparator));
        assert_eq!(lex("2 # 3"), Err(CalcError::UnexpectedChar('#')));
        assert_eq!(lex("x²"), Err(CalcError::UnexpectedChar('²')));
        assert_eq!(lex("1e99999"), Err(CalcError::TooLarge));
        assert_eq!(lex("1e99999999999"), Err(CalcError::TooLarge));
    }

    #[test]
    fn separateur_decimal_en_cours_de_saisie() {
        assert_eq!(lex("1,"), Err(CalcError::Incomplete));
        assert_eq!(lex("1."), Err(CalcError::Incomplete));
        assert_eq!(lex("2*1,"), Err(CalcError::Incomplete));
        assert_eq!(lex("1 234, "), Err(CalcError::Incomplete));
        assert_eq!(toks("1,5"), vec![n("1.5")]);
        assert_eq!(lex("1, 2"), Err(CalcError::CommaSeparator));
        assert_eq!(lex("1. 2"), Err(CalcError::UnexpectedChar('.')));
        assert_eq!(lex("round(3,1, 2)"), Err(CalcError::CommaSeparator));
        assert_eq!(lex("3,1,"), Err(CalcError::Incomplete));
        assert_eq!(lex("x,"), Err(CalcError::CommaSeparator));
    }

    #[test]
    fn positions() {
        let v = lex("1 + sin(2)").unwrap();
        assert_eq!(v[1].1, 2);
        assert_eq!(v[2], (id("sin"), 4));
    }
}

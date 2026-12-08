//! Mise en forme des nombres pour l'affichage et pour le texte réinséré.

use crate::engine::Num;

const SIGNIFICANT: usize = 15;

/// Nombre arrondi : signe, chiffres significatifs (sans zéros finaux, non vide)
/// et exposant décimal du premier chiffre.
struct Rounded {
    negative: bool,
    digits: Vec<u8>,
    exp10: isize,
}

/// Arrondit à 15 chiffres significatifs, les demis s'éloignant de zéro.
/// Renvoie `None` pour zéro.
fn round(n: &Num) -> Option<Rounded> {
    let raw = n.raw();
    let repr = raw.repr();
    let sig = repr.significand();
    let text = sig.to_string();
    let negative = text.starts_with('-');
    let mut digits: Vec<u8> = text
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    if digits.iter().all(|&d| d == 0) {
        return None;
    }
    let mut exp10 = digits.len() as isize - 1 + repr.exponent();
    if digits.len() > SIGNIFICANT {
        let round_up = digits[SIGNIFICANT] >= 5;
        digits.truncate(SIGNIFICANT);
        if round_up {
            let mut i = SIGNIFICANT;
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    digits.truncate(SIGNIFICANT);
                    exp10 += 1;
                    break;
                }
                i -= 1;
                if digits[i] == 9 {
                    digits[i] = 0;
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
    }
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    // Zéros de tête éventuels (significande avec zéros initiaux : impossible, par sécurité).
    Some(Rounded {
        negative,
        digits,
        exp10,
    })
}

fn digit_string(d: &[u8]) -> String {
    d.iter().map(|&x| (b'0' + x) as char).collect()
}

fn is_scientific(exp10: isize) -> bool {
    !(-9..SIGNIFICANT as isize).contains(&exp10)
}

/// Mantisse `d,ddd` (sans zéros finaux).
fn mantissa(digits: &[u8]) -> String {
    let s = digit_string(digits);
    if s.len() == 1 {
        s
    } else {
        format!("{},{}", &s[..1], &s[1..])
    }
}

/// Partie entière et fractionnaire en notation fixe.
fn fixed_parts(r: &Rounded) -> (String, String) {
    let s = digit_string(&r.digits);
    if r.exp10 >= 0 {
        let int_len = r.exp10 as usize + 1;
        if s.len() <= int_len {
            (
                format!("{s}{}", "0".repeat(int_len - s.len())),
                String::new(),
            )
        } else {
            (s[..int_len].to_string(), s[int_len..].to_string())
        }
    } else {
        (
            "0".to_string(),
            format!("{}{s}", "0".repeat((-r.exp10 - 1) as usize)),
        )
    }
}

fn group_thousands(int: &str) -> String {
    let len = int.len();
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

fn superscript(exp: isize) -> String {
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let mut s = String::new();
    if exp < 0 {
        s.push('⁻');
    }
    for c in exp.unsigned_abs().to_string().chars() {
        s.push(SUP[c as usize - '0' as usize]);
    }
    s
}

/// Texte affiché dans le bloc-notes.
pub fn format_display(n: &Num) -> String {
    let Some(r) = round(n) else {
        return "0".to_string();
    };
    let sign = if r.negative { "−" } else { "" };
    if is_scientific(r.exp10) {
        return format!("{sign}{} × 10{}", mantissa(&r.digits), superscript(r.exp10));
    }
    let (int, frac) = fixed_parts(&r);
    let int = group_thousands(&int);
    if frac.is_empty() {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int},{frac}")
    }
}

/// Texte inséré au clic et copié : mêmes chiffres, sans séparateur de milliers,
/// `-` ASCII, exposant écrit `e`.
pub fn format_plain(n: &Num) -> String {
    let Some(r) = round(n) else {
        return "0".to_string();
    };
    let sign = if r.negative { "-" } else { "" };
    if is_scientific(r.exp10) {
        return format!("{sign}{}e{}", mantissa(&r.digits), r.exp10);
    }
    let (int, frac) = fixed_parts(&r);
    if frac.is_empty() {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int},{frac}")
    }
}

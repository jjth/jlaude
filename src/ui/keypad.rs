//! Pavé de touches scientifique et touche « 2nde ».

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Column, Row, button, column, container, text, tooltip};
use iced::{Border, Element, Length, Theme};

use std::borrow::Cow;

use super::style::{self, UI_FONT, colors_of};
use super::{App, Message};
use crate::catalog;

/// Ce que fait une touche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Insère un texte à la position du curseur.
    Insert(&'static str),
    /// Valide la ligne : nouvelle ligne sous le curseur (touche `=`).
    NewLine,
    /// Bascule les fonctions secondaires.
    Second,
    /// Efface le caractère avant le curseur.
    Backspace,
}

/// Définition d'une touche.
#[derive(Clone, Copy, Debug)]
pub struct KeyDef {
    /// Libellé affiché.
    pub label: &'static str,
    /// Action primaire.
    pub action: KeyAction,
    /// Description courte (début de l'infobulle).
    pub tip: &'static str,
    /// Fonction secondaire : libellé, action, description.
    pub second: Option<(&'static str, KeyAction, &'static str)>,
}

const fn k(label: &'static str, ins: &'static str, tip: &'static str) -> KeyDef {
    KeyDef {
        label,
        action: KeyAction::Insert(ins),
        tip,
        second: None,
    }
}

const fn k2(
    label: &'static str,
    ins: &'static str,
    tip: &'static str,
    label2: &'static str,
    ins2: &'static str,
    tip2: &'static str,
) -> KeyDef {
    KeyDef {
        label,
        action: KeyAction::Insert(ins),
        tip,
        second: Some((label2, KeyAction::Insert(ins2), tip2)),
    }
}

const fn special(label: &'static str, action: KeyAction, tip: &'static str) -> KeyDef {
    KeyDef {
        label,
        action,
        tip,
        second: None,
    }
}

/// Les 8 rangées de 4 touches du pavé.
pub static KEYS: [[KeyDef; 4]; 8] = [
    [
        special(
            "2nde",
            KeyAction::Second,
            "Fonctions secondaires (touches du haut)",
        ),
        k2("^", "^", "puissance", "%", "%", "pourcentage"),
        k2(
            ";",
            ";",
            "séparateur d'arguments",
            "mod",
            " mod ",
            "reste de la division",
        ),
        special(
            "⌫",
            KeyAction::Backspace,
            "Effacer le caractère avant le curseur",
        ),
    ],
    [
        k2("sin", "sin(", "sinus", "asin", "asin(", "arc sinus"),
        k2("cos", "cos(", "cosinus", "acos", "acos(", "arc cosinus"),
        k2("tan", "tan(", "tangente", "atan", "atan(", "arc tangente"),
        k2("π", "π", "constante pi", "e", "e", "nombre d'Euler"),
    ],
    [
        k2(
            "√",
            "sqrt(",
            "racine carrée",
            "³√",
            "cbrt(",
            "racine cubique",
        ),
        k2("x²", "^2", "carré", "x³", "^3", "cube"),
        k2(
            "ln",
            "ln(",
            "logarithme népérien",
            "eˣ",
            "exp(",
            "exponentielle",
        ),
        k2(
            "log",
            "log(",
            "logarithme décimal",
            "log₂",
            "log2(",
            "logarithme en base 2",
        ),
    ],
    [
        k2(
            "(",
            "(",
            "parenthèse ouvrante",
            "abs",
            "abs(",
            "valeur absolue",
        ),
        k2(
            ")",
            ")",
            "parenthèse fermante",
            "round",
            "round(",
            "arrondi",
        ),
        k2(
            "!",
            "!",
            "factorielle",
            "floor",
            "floor(",
            "partie entière inférieure",
        ),
        k2(
            "÷",
            "/",
            "division",
            "ceil",
            "ceil(",
            "partie entière supérieure",
        ),
    ],
    [
        k2("7", "7", "chiffre 7", "sinh", "sinh(", "sinus hyperbolique"),
        k2(
            "8",
            "8",
            "chiffre 8",
            "cosh",
            "cosh(",
            "cosinus hyperbolique",
        ),
        k2(
            "9",
            "9",
            "chiffre 9",
            "tanh",
            "tanh(",
            "tangente hyperbolique",
        ),
        k("×", "*", "multiplication"),
    ],
    [
        k2(
            "4",
            "4",
            "chiffre 4",
            "asinh",
            "asinh(",
            "argument sinus hyperbolique",
        ),
        k2(
            "5",
            "5",
            "chiffre 5",
            "acosh",
            "acosh(",
            "argument cosinus hyperbolique",
        ),
        k2(
            "6",
            "6",
            "chiffre 6",
            "atanh",
            "atanh(",
            "argument tangente hyperbolique",
        ),
        k("−", "-", "soustraction"),
    ],
    [
        k("1", "1", "chiffre 1"),
        k("2", "2", "chiffre 2"),
        k("3", "3", "chiffre 3"),
        k("+", "+", "addition"),
    ],
    [
        k("0", "0", "chiffre 0"),
        k(",", ",", "virgule décimale"),
        k("ans", "ans", "résultat de la ligne précédente"),
        special(
            "=",
            KeyAction::NewLine,
            "Valider la ligne et passer à la suivante",
        ),
    ],
];

/// Action effectuée par la touche (`row`, `col`) quand l'état de « 2nde »
/// est `second`, et nouvel état de « 2nde ». Sans fonction secondaire, une
/// touche garde son rôle primaire et ne change pas l'état.
pub fn press(row: usize, col: usize, second: bool) -> (KeyAction, bool) {
    let key = &KEYS[row][col];
    match (key.action, second, key.second) {
        (KeyAction::Second, _, _) => (KeyAction::Second, !second),
        (_, true, Some((_, action, _))) => (action, false),
        (action, _, _) => (action, second),
    }
}

/// Texte réellement inséré par une touche, `before` étant le texte de la
/// ligne avant le curseur : un nom (`sin(`, `e`, `ans`…) qui suivrait un
/// autre nom s'y collerait (`xsin(` serait un seul nom inconnu), il est
/// donc précédé d'une espace, que le moteur lit comme une multiplication.
pub fn insertion(before: &str, insert: &'static str) -> Cow<'static, str> {
    let starts_name = insert.starts_with(|c: char| c.is_ascii_alphabetic());
    let after_name = !catalog::word_before(before, before.chars().count()).is_empty();
    if starts_name && after_name {
        Cow::Owned(format!(" {insert}"))
    } else {
        Cow::Borrowed(insert)
    }
}

/// Texte tapé au clavier qui produit la même insertion.
fn typed(insert: &str) -> &str {
    insert.trim().trim_end_matches('(')
}

/// Texte de l'infobulle : `{tip} — insère {texte} — ou tapez {texte}`.
pub fn tooltip_text(action: KeyAction, tip: &str) -> String {
    match action {
        KeyAction::Insert(s) => {
            format!("{tip} — insère {} — ou tapez {}", s.trim(), typed(s))
        }
        _ => tip.to_string(),
    }
}

/// Libellés d'une touche : (petit libellé au-dessus, grand libellé). Avec
/// « 2nde » actif, la fonction secondaire passe en grand.
pub fn labels(key: &KeyDef, second_active: bool) -> (&'static str, &'static str) {
    match key.second {
        Some((label2, _, _)) if second_active => (key.label, label2),
        Some((label2, _, _)) => (label2, key.label),
        None => ("", key.label),
    }
}

/// Action et description visibles pour une touche selon l'état de « 2nde ».
fn current(key: &KeyDef, second_active: bool) -> (KeyAction, &'static str) {
    match key.second {
        Some((_, action, tip)) if second_active => (action, tip),
        _ => (key.action, key.tip),
    }
}

/// Hauteur d'une touche en disposition large.
pub const KEY_HEIGHT_WIDE: f32 = 44.0;
/// Hauteur maximale d'une touche en disposition étroite.
const KEY_HEIGHT_NARROW: f32 = 34.0;
/// Hauteur minimale d'une touche en disposition étroite.
pub const KEY_HEIGHT_MIN: f32 = 26.0;
/// Part maximale de la hauteur de fenêtre prise par le pavé en disposition
/// étroite (tant que les touches restent au-dessus du minimum).
const NARROW_MAX_SHARE: f32 = 0.45;
/// Largeur du pavé en disposition large.
pub const WIDTH: f32 = 292.0;
const SPACING: f32 = 6.0;
/// Hauteur du bouton de repli.
const TOGGLE_HEIGHT: f32 = 28.0;

/// Hauteur des touches en disposition étroite pour une fenêtre de
/// `window_height` pixels : le pavé prend au plus 45 % de la hauteur, sans
/// descendre sous `KEY_HEIGHT_MIN` ni dépasser `KEY_HEIGHT_NARROW`.
pub fn narrow_key_height(window_height: f32) -> f32 {
    let rows = KEYS.len() as f32;
    let fit = (NARROW_MAX_SHARE * window_height - TOGGLE_HEIGHT) / rows - SPACING;
    fit.clamp(KEY_HEIGHT_MIN, KEY_HEIGHT_NARROW)
}

/// Hauteur du pavé (bouton de repli compris) pour des touches de `key`
/// pixels, ou replié.
pub fn height_for(key: f32, collapsed: bool) -> f32 {
    if collapsed {
        TOGGLE_HEIGHT
    } else {
        TOGGLE_HEIGHT + KEYS.len() as f32 * (key + SPACING)
    }
}

/// Pavé complet : bouton de repli et, sauf repli, la grille de touches de
/// `key_height` pixels.
pub fn view(app: &App, narrow: bool, key_height: f32) -> Element<'_, Message> {
    let toggle_label = if app.keypad_collapsed {
        "Afficher le pavé"
    } else {
        "Masquer le pavé"
    };
    let toggle = button(text(toggle_label).font(UI_FONT).size(13.0))
        .on_press(Message::ToggleKeypad)
        .padding([4, 10])
        .style(toggle_style);

    let mut pad = Column::new().spacing(SPACING).push(toggle);
    if !app.keypad_collapsed {
        for (r, keys) in KEYS.iter().enumerate() {
            let cells = keys
                .iter()
                .enumerate()
                .map(|(c, key)| key_view(key, r, c, app.second, key_height));
            pad = pad.push(Row::with_children(cells).spacing(SPACING));
        }
    }
    let pad = container(pad);
    if narrow {
        pad.width(Length::Fill).into()
    } else {
        pad.width(Length::Fixed(WIDTH)).into()
    }
}

fn key_view(
    key: &KeyDef,
    row: usize,
    col: usize,
    second_active: bool,
    height: f32,
) -> Element<'static, Message> {
    let (small, big) = labels(key, second_active);
    let kind = kind_of(key, second_active);
    let content = column![
        text(small)
            .font(UI_FONT)
            .size(10.0)
            .style(|theme: &Theme| text::Style {
                color: Some(colors_of(theme).muted),
            }),
        text(big).font(UI_FONT).size(16.0),
    ]
    .align_x(Horizontal::Center);
    let face = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
    let btn = button(face)
        .on_press(Message::Key(row, col))
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .padding(0)
        .style(move |theme: &Theme, status| key_style(theme, status, kind));
    let (action, tip) = current(key, second_active);
    tooltip(
        btn,
        container(text(tooltip_text(action, tip)).font(UI_FONT).size(13.0))
            .padding(8)
            .style(style::tooltip_box),
        tooltip::Position::Top,
    )
    .into()
}

/// Apparence d'une touche.
#[derive(Clone, Copy, Debug)]
enum KeyKind {
    Plain,
    /// `÷ × − + =` : fond d'accent plein.
    Operator,
    /// « 2nde » ; `true` quand les fonctions secondaires sont actives
    /// (la touche reste visiblement enfoncée).
    Toggle(bool),
}

/// Apparence d'une touche selon son libellé principal et l'état de « 2nde ».
fn kind_of(key: &KeyDef, second_active: bool) -> KeyKind {
    match key.action {
        KeyAction::Second => KeyKind::Toggle(second_active),
        _ if matches!(key.label, "÷" | "×" | "−" | "+" | "=") => KeyKind::Operator,
        _ => KeyKind::Plain,
    }
}

/// Fond d'accent plein : opérateurs, `=` et « 2nde » enfoncée.
fn is_filled(kind: KeyKind) -> bool {
    matches!(kind, KeyKind::Operator | KeyKind::Toggle(true))
}

fn key_style(theme: &Theme, status: button::Status, kind: KeyKind) -> button::Style {
    let c = colors_of(theme);
    let filled = is_filled(kind);
    let (background, text_color) = if filled {
        let mut a = c.accent;
        if matches!(status, button::Status::Hovered) {
            a.a = 0.85;
        }
        (a, iced::Color::WHITE)
    } else {
        let bg = match status {
            button::Status::Hovered => c.active_line,
            button::Status::Pressed => c.selection,
            _ => c.surface,
        };
        (bg, c.text)
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: Border {
            color: if filled { c.accent } else { c.border },
            width: 1.0,
            radius: 8.0.into(),
        },
        ..button::Style::default()
    }
}

fn toggle_style(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors_of(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => c.active_line,
        _ => c.surface,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: c.accent,
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::engine::{AngleMode, CalcError, Outcome, evaluate_notebook};

    fn all_inserts() -> Vec<&'static str> {
        let mut v = Vec::new();
        for key in KEYS.iter().flatten() {
            if let KeyAction::Insert(s) = key.action {
                v.push(s);
            }
            if let Some((_, KeyAction::Insert(s), _)) = key.second {
                v.push(s);
            }
        }
        v
    }

    /// Expression complète construite autour de l'insertion `s`.
    fn wrap(s: &str) -> String {
        let t = s.trim();
        if s.ends_with('(') {
            format!("{s}1)")
        } else if t == ";" {
            "log(8;2)".to_string()
        } else if t == "mod" {
            "7 mod 2".to_string()
        } else if t == ")" {
            "(1)".to_string()
        } else if t == "!" || t == "%" {
            format!("3{s}")
        } else if t.chars().all(|c| c.is_ascii_alphabetic()) {
            format!("1 * {t}")
        } else {
            format!("1{s}2")
        }
    }

    #[test]
    fn every_insert_is_understood_by_the_engine() {
        let inserts = all_inserts();
        assert!(inserts.len() > 40);
        for s in inserts {
            let expr = wrap(s);
            let lines = ["1", expr.as_str()];
            let results = evaluate_notebook(&lines, AngleMode::Deg);
            if let Outcome::Error(e) = &results[1].outcome {
                assert!(
                    !matches!(
                        e,
                        CalcError::UnknownFunction { .. } | CalcError::UnexpectedChar(_)
                    ),
                    "{s:?} -> {expr:?} : {e}"
                );
            }
        }
    }

    #[test]
    fn function_tips_match_the_catalog() {
        for key in KEYS.iter().flatten() {
            let secondary = key.second.map(|(_, a, t)| (a, t));
            for (action, tip) in std::iter::once((key.action, key.tip)).chain(secondary) {
                if let KeyAction::Insert(s) = action
                    && let Some(name) = s.strip_suffix('(').filter(|n| !n.is_empty())
                {
                    let info = catalog::function(name)
                        .unwrap_or_else(|| panic!("{name} absent du catalogue"));
                    assert!(info.label.starts_with(tip), "{tip} / {}", info.label);
                }
            }
        }
    }

    #[test]
    fn layout_is_eight_rows_of_four() {
        assert_eq!(KEYS.len(), 8);
        assert_eq!(KEYS[0][0].action, KeyAction::Second);
        assert_eq!(KEYS[0][3].action, KeyAction::Backspace);
        assert_eq!(KEYS[7][3].action, KeyAction::NewLine);
    }

    #[test]
    fn press_primary_keeps_second_state() {
        assert_eq!(press(1, 0, false), (KeyAction::Insert("sin("), false));
        assert_eq!(press(2, 1, false), (KeyAction::Insert("^2"), false));
    }

    #[test]
    fn press_second_key_toggles() {
        assert_eq!(press(0, 0, false), (KeyAction::Second, true));
        assert_eq!(press(0, 0, true), (KeyAction::Second, false));
    }

    #[test]
    fn press_with_second_inserts_secondary_and_resets() {
        assert_eq!(press(1, 0, true), (KeyAction::Insert("asin("), false));
        assert_eq!(press(2, 1, true), (KeyAction::Insert("^3"), false));
    }

    #[test]
    fn press_without_secondary_keeps_primary_and_state() {
        assert_eq!(press(6, 0, true), (KeyAction::Insert("1"), true));
        assert_eq!(press(7, 3, true), (KeyAction::NewLine, true));
        assert_eq!(press(0, 3, true), (KeyAction::Backspace, true));
    }

    #[test]
    fn tooltip_text_format() {
        assert_eq!(
            tooltip_text(KeyAction::Insert("sin("), "sinus"),
            "sinus — insère sin( — ou tapez sin"
        );
        assert_eq!(
            tooltip_text(KeyAction::Insert("/"), "division"),
            "division — insère / — ou tapez /"
        );
        assert_eq!(
            tooltip_text(KeyAction::Insert(" mod "), "reste"),
            "reste — insère mod — ou tapez mod"
        );
        assert_eq!(tooltip_text(KeyAction::Backspace, "Effacer"), "Effacer");
    }

    #[test]
    fn labels_use_only_characters_covered_by_inter() {
        // Hors ASCII, seuls ces caractères figurent dans Inter-Regular et
        // Inter-SemiBold (vérifié avec `fc-query`) ; ∛ et ∜ n'y sont pas.
        const ALLOWED: &str = "⌫²³₂ˣ√π÷×−";
        let mut labels = Vec::new();
        for key in KEYS.iter().flatten() {
            labels.push(key.label);
            if let Some((l, _, _)) = key.second {
                labels.push(l);
            }
        }
        for label in labels {
            assert!(!label.contains(['∛', '∜']), "{label}");
            for c in label.chars() {
                assert!(
                    c.is_ascii_graphic() || ALLOWED.contains(c),
                    "{c:?} dans {label:?} absent de la police"
                );
            }
        }
    }

    #[test]
    fn pi_key_inserts_the_symbol() {
        assert_eq!(press(1, 3, false), (KeyAction::Insert("π"), false));
        // `xπ` se lit x × π, contrairement à `xpi`.
        let r = evaluate_notebook(&["x = 2", "xπ"], AngleMode::Deg);
        assert!(matches!(r[1].outcome, Outcome::Value(_)));
    }

    #[test]
    fn name_keys_are_separated_from_a_preceding_name() {
        assert_eq!(insertion("x", "sin("), " sin(");
        assert_eq!(insertion("2*x2", "e"), " e");
        assert_eq!(insertion("prix", "ans"), " ans");
        assert_eq!(insertion("2", "sin("), "sin(");
        assert_eq!(insertion("", "sin("), "sin(");
        assert_eq!(insertion("x ", "sin("), "sin(");
        assert_eq!(insertion("x", "π"), "π");
        assert_eq!(insertion("x", "7"), "7");
        assert_eq!(insertion("x", " mod "), " mod ");
        assert_eq!(insertion("é", "cos("), " cos(");
        // Le résultat se calcule.
        let line = format!("x{}30)", insertion("x", "sin("));
        let r = evaluate_notebook(&["x = 2", &line], AngleMode::Deg);
        assert!(matches!(r[1].outcome, Outcome::Value(_)), "{line}");
    }

    #[test]
    fn operator_keys_are_accent_filled() {
        for key in KEYS.iter().flatten() {
            let filled = is_filled(kind_of(key, false));
            let expected = matches!(key.label, "÷" | "×" | "−" | "+" | "=");
            assert_eq!(filled, expected, "{}", key.label);
        }
        assert!(is_filled(kind_of(&KEYS[0][0], true)));
        // Les opérateurs restent pleins avec « 2nde » (÷ porte ceil).
        assert!(is_filled(kind_of(&KEYS[3][3], true)));
    }

    #[test]
    fn narrow_keys_shrink_with_window_height() {
        // Grande fenêtre : hauteur normale (348 px, sous 45 %).
        assert_eq!(narrow_key_height(900.0), KEY_HEIGHT_NARROW);
        assert!(height_for(narrow_key_height(900.0), false) <= 0.45 * 900.0);
        // Hauteur moyenne : le pavé tient dans 45 %.
        let k = narrow_key_height(700.0);
        assert!(k < KEY_HEIGHT_NARROW && k > KEY_HEIGHT_MIN);
        assert!(height_for(k, false) <= 0.45 * 700.0 + 0.01);
        // Petite fenêtre : minimum.
        assert_eq!(narrow_key_height(480.0), KEY_HEIGHT_MIN);
        assert_eq!(height_for(KEY_HEIGHT_MIN, true), TOGGLE_HEIGHT);
    }

    #[test]
    fn labels_swap_with_second() {
        let sin = &KEYS[1][0];
        assert_eq!(labels(sin, false), ("asin", "sin"));
        assert_eq!(labels(sin, true), ("sin", "asin"));
        assert_eq!(labels(&KEYS[6][0], true), ("", "1"));
    }
}

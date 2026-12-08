//! Catalogue des fonctions et constantes.

/// Nombre d'arguments accepté par une fonction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    One,
    OneOrTwo,
}

/// Description d'une fonction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionInfo {
    pub name: &'static str,
    pub arity: Arity,
    pub syntax: &'static str,
    pub label: &'static str,
    pub example: &'static str,
}

const fn f1(
    name: &'static str,
    label: &'static str,
    syntax: &'static str,
    example: &'static str,
) -> FunctionInfo {
    FunctionInfo {
        name,
        arity: Arity::One,
        syntax,
        label,
        example,
    }
}

const fn f12(
    name: &'static str,
    label: &'static str,
    syntax: &'static str,
    example: &'static str,
) -> FunctionInfo {
    FunctionInfo {
        name,
        arity: Arity::OneOrTwo,
        syntax,
        label,
        example,
    }
}

pub static FUNCTIONS: &[FunctionInfo] = &[
    f1("sin", "sinus (DEG/RAD)", "sin(x)", "sin(30)"),
    f1("cos", "cosinus (DEG/RAD)", "cos(x)", "cos(60)"),
    f1("tan", "tangente (DEG/RAD)", "tan(x)", "tan(45)"),
    f1("asin", "arc sinus (DEG/RAD)", "asin(x)", "asin(0,5)"),
    f1("acos", "arc cosinus (DEG/RAD)", "acos(x)", "acos(0,5)"),
    f1("atan", "arc tangente (DEG/RAD)", "atan(x)", "atan(1)"),
    f1("sinh", "sinus hyperbolique", "sinh(x)", "sinh(1)"),
    f1("cosh", "cosinus hyperbolique", "cosh(x)", "cosh(1)"),
    f1("tanh", "tangente hyperbolique", "tanh(x)", "tanh(1)"),
    f1(
        "asinh",
        "argument sinus hyperbolique",
        "asinh(x)",
        "asinh(1)",
    ),
    f1(
        "acosh",
        "argument cosinus hyperbolique",
        "acosh(x)",
        "acosh(2)",
    ),
    f1(
        "atanh",
        "argument tangente hyperbolique",
        "atanh(x)",
        "atanh(0,5)",
    ),
    f1("sqrt", "racine carrée", "sqrt(x)", "sqrt(2)"),
    f1("cbrt", "racine cubique", "cbrt(x)", "cbrt(27)"),
    f1("exp", "exponentielle", "exp(x)", "exp(1)"),
    f1("ln", "logarithme népérien", "ln(x)", "ln(10)"),
    f12(
        "log",
        "logarithme décimal ou en base donnée",
        "log(x; base)",
        "log(8; 2)",
    ),
    f1("log2", "logarithme en base 2", "log2(x)", "log2(8)"),
    f1("abs", "valeur absolue", "abs(x)", "abs(-3)"),
    f12(
        "round",
        "arrondi",
        "round(x; décimales)",
        "round(3,14159; 2)",
    ),
    f1(
        "floor",
        "partie entière inférieure",
        "floor(x)",
        "floor(2,7)",
    ),
    f1("ceil", "partie entière supérieure", "ceil(x)", "ceil(2,1)"),
];

pub static CONSTANTS: &[(&str, &str)] = &[("pi", "π, 3,14159…"), ("e", "nombre d'Euler, 2,71828…")];

/// Vrai si `name` est une fonction connue.
pub fn is_function(name: &str) -> bool {
    function(name).is_some()
}

/// Retourne la description de la fonction `name`.
pub fn function(name: &str) -> Option<&'static FunctionInfo> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

/// Vrai si `name` ne peut pas être un nom de variable.
pub fn is_reserved(name: &str) -> bool {
    is_function(name) || CONSTANTS.iter().any(|(n, _)| *n == name) || name == "ans" || name == "mod"
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur.push((prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Fonction ou constante la plus proche (distance d'édition <= 2).
pub fn did_you_mean(name: &str) -> Option<&'static str> {
    FUNCTIONS
        .iter()
        .map(|f| f.name)
        .chain(CONSTANTS.iter().map(|(n, _)| *n))
        .map(|n| (edit_distance(name, n), n))
        .filter(|(d, _)| *d <= 2)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n)
}

/// Distance d'édition où l'échange de deux lettres voisines compte pour 1.
fn transposition_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

/// Fonction la plus proche de `name`, uniquement si elle est assez proche
/// pour sa longueur (distance ≤ 1 jusqu'à 3 lettres, ≤ 2 au-delà ; un
/// échange de lettres voisines compte pour 1). Les constantes sont exclues.
pub fn did_you_mean_function(name: &str) -> Option<&'static str> {
    let max = if name.chars().count() <= 3 { 1 } else { 2 };
    FUNCTIONS
        .iter()
        .map(|f| (transposition_distance(name, f.name), f.name))
        .filter(|(d, _)| *d <= max)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n)
}

/// Une proposition de complétion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub label: String,
    pub insert: String,
    pub detail: String,
}

const MAX_SUGGESTIONS: usize = 6;

/// Vrai si `word` est déjà un nom complet sans parenthèse (constante ou
/// variable connue) : accepter une suggestion n'y changerait rien.
pub fn is_complete_name(word: &str, variables: &[String]) -> bool {
    CONSTANTS.iter().any(|(n, _)| *n == word) || variables.iter().any(|v| v == word)
}

/// Suggestions pour `prefix`, au plus `MAX_SUGGESTIONS` : d'abord le nom
/// exact s'il existe, puis les variables, les fonctions et les constantes.
pub fn suggestions(prefix: &str, variables: &[String]) -> Vec<Suggestion> {
    if prefix.is_empty() {
        return Vec::new();
    }
    let vars = variables
        .iter()
        .filter(|v| v.starts_with(prefix))
        .map(|v| Suggestion {
            label: v.clone(),
            insert: v.clone(),
            detail: "variable".to_string(),
        });
    let functions = FUNCTIONS
        .iter()
        .filter(|f| f.name.starts_with(prefix))
        .map(|f| Suggestion {
            label: f.syntax.to_string(),
            insert: format!("{}(", f.name),
            detail: f.label.to_string(),
        });
    let constants = CONSTANTS
        .iter()
        .filter(|(n, _)| n.starts_with(prefix))
        .map(|(n, d)| Suggestion {
            label: (*n).to_string(),
            insert: (*n).to_string(),
            detail: (*d).to_string(),
        });
    let mut all: Vec<Suggestion> = vars.chain(functions).chain(constants).collect();
    // Tri stable : le nom exact (sans la parenthèse des fonctions) en tête.
    all.sort_by_key(|s| s.insert.trim_end_matches('(') != prefix);
    all.truncate(MAX_SUGGESTIONS);
    all
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Octet correspondant à la position `col` (en caractères), bornée.
fn byte_index(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}

/// Identifiant qui se termine à `col` (en caractères).
pub fn word_before(line: &str, col: usize) -> &str {
    let end = byte_index(line, col);
    let head = &line[..end];
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_ident_char(*c))
        .last()
        .map_or(end, |(i, _)| i);
    // Un identifiant ne commence pas par un chiffre.
    head[start..].trim_start_matches(|c: char| c.is_ascii_digit())
}

/// Fonction dont la parenthèse ouvrante non fermée précède `col`.
pub fn enclosing_function(line: &str, col: usize) -> Option<&'static FunctionInfo> {
    let end = byte_index(line, col);
    let head = &line[..end];
    let mut open: Vec<usize> = Vec::new();
    for (i, c) in head.char_indices() {
        match c {
            '(' => open.push(i),
            ')' => {
                open.pop();
            }
            _ => {}
        }
    }
    open.iter().rev().find_map(|&i| {
        let name = word_before(line, line[..i].chars().count());
        function(name)
    })
}

/// Commande déclenchée par un raccourci clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Undo,
    Redo,
    ToggleAngle,
    CopyResult,
    ClearNotebook,
    ToggleHelp,
    AcceptSuggestion,
    Dismiss,
}

/// Touche d'un raccourci.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    F1,
    Tab,
    Escape,
    Backspace,
}

/// Combinaison de touches ; `command` signifie Ctrl, ou ⌘ sur macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChord {
    pub key: Key,
    pub command: bool,
    pub shift: bool,
}

/// Raccourci associé à une commande.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub command: Command,
    pub chord: KeyChord,
    pub label: &'static str,
}

const fn sc(command: Command, key: Key, cmd: bool, shift: bool, label: &'static str) -> Shortcut {
    Shortcut {
        command,
        chord: KeyChord {
            key,
            command: cmd,
            shift,
        },
        label,
    }
}

pub static SHORTCUTS: &[Shortcut] = &[
    sc(Command::Undo, Key::Char('z'), true, false, "Annuler"),
    sc(Command::Redo, Key::Char('z'), true, true, "Rétablir"),
    sc(Command::Redo, Key::Char('y'), true, false, "Rétablir"),
    sc(
        Command::ToggleAngle,
        Key::Char('d'),
        true,
        false,
        "Basculer DEG/RAD",
    ),
    sc(
        Command::CopyResult,
        Key::Char('c'),
        true,
        true,
        "Copier le résultat",
    ),
    sc(
        Command::ClearNotebook,
        Key::Backspace,
        true,
        true,
        "Effacer le bloc-notes",
    ),
    sc(
        Command::ToggleHelp,
        Key::F1,
        false,
        false,
        "Afficher l'aide",
    ),
    sc(
        Command::ToggleHelp,
        Key::Char('?'),
        false,
        false,
        "Afficher l'aide",
    ),
    sc(
        Command::AcceptSuggestion,
        Key::Tab,
        false,
        false,
        "Accepter la suggestion",
    ),
    sc(Command::Dismiss, Key::Escape, false, false, "Fermer"),
];

fn same_key(a: Key, b: Key) -> bool {
    match (a, b) {
        (Key::Char(x), Key::Char(y)) => x.to_lowercase().eq(y.to_lowercase()),
        _ => a == b,
    }
}

/// Commande associée à `chord`, si elle existe.
pub fn command_for(chord: &KeyChord) -> Option<Command> {
    // Un caractère non alphabétique sans Ctrl/⌘ (ex. `?`, qui demande Maj sur
    // AZERTY) ne dépend pas de l'état de Maj.
    let ignore_shift = !chord.command && matches!(chord.key, Key::Char(c) if !c.is_alphabetic());
    SHORTCUTS
        .iter()
        .find(|s| {
            s.chord.command == chord.command
                && (ignore_shift || s.chord.shift == chord.shift)
                && same_key(s.chord.key, chord.key)
        })
        .map(|s| s.command)
}

/// Texte d'un raccourci : `Ctrl+Maj+C`, ou `⌘⇧C` sur macOS.
pub fn chord_text(chord: &KeyChord, mac: bool) -> String {
    let key = match chord.key {
        Key::Char(c) => c.to_uppercase().collect(),
        Key::F1 => "F1".to_string(),
        Key::Tab => if mac { "⇥" } else { "Tab" }.to_string(),
        Key::Escape => if mac { "⎋" } else { "Échap" }.to_string(),
        Key::Backspace => if mac { "⌫" } else { "Retour arrière" }.to_string(),
    };
    if mac {
        let mut s = String::new();
        if chord.command {
            s.push('⌘');
        }
        if chord.shift {
            s.push('⇧');
        }
        s + &key
    } else {
        let mut parts: Vec<&str> = Vec::new();
        if chord.command {
            parts.push("Ctrl");
        }
        if chord.shift {
            parts.push("Maj");
        }
        parts.push(&key);
        parts.join("+")
    }
}

/// Texte du premier raccourci de `cmd`.
pub fn shortcut_text(cmd: Command, mac: bool) -> String {
    SHORTCUTS
        .iter()
        .find(|s| s.command == cmd)
        .map(|s| chord_text(&s.chord, mac))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonctions() {
        assert!(is_function("sin"));
        assert!(!is_function("tva"));
        assert_eq!(function("round").unwrap().arity, Arity::OneOrTwo);
        assert_eq!(function("sqrt").unwrap().syntax, "sqrt(x)");
        assert_eq!(FUNCTIONS.len(), 22);
    }

    #[test]
    fn libelles_trigo_neutres() {
        // Les libellés valent dans les deux modes d'angle.
        for f in FUNCTIONS {
            assert!(!f.label.contains("degrés"), "{}", f.name);
        }
        for name in ["sin", "cos", "tan", "asin", "acos", "atan"] {
            assert!(function(name).unwrap().label.ends_with("(DEG/RAD)"));
        }
    }

    #[test]
    fn constantes() {
        assert_eq!(CONSTANTS[0].0, "pi");
    }

    #[test]
    fn reserve_et_proximite() {
        assert!(is_reserved("ans"));
        assert!(is_reserved("mod"));
        assert!(is_reserved("pi"));
        assert!(is_reserved("sin"));
        assert!(!is_reserved("tva"));
        assert_eq!(did_you_mean("sni"), Some("sin"));
        assert_eq!(did_you_mean("zzzz"), None);
    }

    #[test]
    fn suggestion_de_fonction() {
        assert_eq!(did_you_mean_function("sni"), Some("sin"));
        assert_eq!(did_you_mean_function("sqr"), Some("sqrt"));
        assert_eq!(did_you_mean_function("roudn"), Some("round"));
        assert_eq!(did_you_mean_function("cosine"), None);
        // Noms courts : pas de suggestion lointaine, jamais une constante.
        assert_eq!(did_you_mean_function("x"), None);
        assert_eq!(did_you_mean_function("a"), None);
        assert_eq!(did_you_mean_function("tva"), None);
        assert_eq!(did_you_mean_function("pu"), None);
    }

    #[test]
    fn suggestions_fonctions() {
        let s = suggestions("si", &[]);
        let labels: Vec<&str> = s.iter().map(|x| x.label.as_str()).collect();
        assert_eq!(labels, vec!["sin(x)", "sinh(x)"]);
        assert_eq!(s[0].insert, "sin(");
    }

    #[test]
    fn suggestions_variables_et_limite() {
        let s = suggestions("t", &["tva".into()]);
        let labels: Vec<&str> = s.iter().map(|x| x.label.as_str()).collect();
        assert!(labels.contains(&"tan(x)"));
        assert!(labels.contains(&"tanh(x)"));
        // Les variables passent avant les fonctions.
        assert_eq!(labels[0], "tva");
        assert!(suggestions("", &[]).is_empty());
        let many: Vec<String> = (0..10).map(|i| format!("a{i}")).collect();
        assert_eq!(suggestions("a", &many).len(), 6);
    }

    #[test]
    fn suggestions_nom_exact_d_abord() {
        // Six fonctions commencent par `a` : la variable `a` reste en tête.
        let s = suggestions("a", &["a".into()]);
        assert_eq!(s[0].label, "a");
        assert_eq!(s.len(), MAX_SUGGESTIONS);
        // La constante `e` passe devant `exp(x)`.
        assert_eq!(suggestions("e", &[])[0].label, "e");
        assert_eq!(suggestions("log", &[])[0].label, "log(x; base)");
        assert!(is_complete_name("a", &["a".into()]));
        assert!(is_complete_name("pi", &[]));
        assert!(!is_complete_name("a", &[]));
        assert!(!is_complete_name("sin", &[]));
    }

    #[test]
    fn mot_et_fonction_courante() {
        assert_eq!(word_before("2*sq", 4), "sq");
        assert_eq!(word_before("2*sq", 99), "sq");
        assert_eq!(word_before("é*sq", 4), "sq");
        assert_eq!(word_before("2*", 2), "");
        assert_eq!(enclosing_function("round(3,1; ", 11).unwrap().name, "round");
        assert!(enclosing_function("round(3)+", 9).is_none());
        assert_eq!(enclosing_function("sin((3+", 6).unwrap().name, "sin");
    }

    #[test]
    fn raccourcis() {
        let redo = KeyChord {
            key: Key::Char('z'),
            command: true,
            shift: true,
        };
        assert_eq!(command_for(&redo), Some(Command::Redo));
        let redo_maj = KeyChord {
            key: Key::Char('Z'),
            ..redo
        };
        assert_eq!(command_for(&redo_maj), Some(Command::Redo));
        let y = KeyChord {
            key: Key::Char('y'),
            command: true,
            shift: false,
        };
        assert_eq!(command_for(&y), Some(Command::Redo));
        let undo = KeyChord {
            key: Key::Char('z'),
            command: true,
            shift: false,
        };
        assert_eq!(command_for(&undo), Some(Command::Undo));
        let none = KeyChord {
            key: Key::Char('q'),
            command: true,
            shift: false,
        };
        assert_eq!(command_for(&none), None);
        assert_eq!(shortcut_text(Command::ToggleAngle, false), "Ctrl+D");
        assert_eq!(shortcut_text(Command::ToggleAngle, true), "⌘D");
        assert_eq!(shortcut_text(Command::CopyResult, false), "Ctrl+Maj+C");
        assert_eq!(shortcut_text(Command::CopyResult, true), "⌘⇧C");
        assert_eq!(
            shortcut_text(Command::ClearNotebook, false),
            "Ctrl+Maj+Retour arrière"
        );
        assert_eq!(shortcut_text(Command::ClearNotebook, true), "⌘⇧⌫");
        assert_eq!(shortcut_text(Command::ToggleHelp, false), "F1");
        assert_eq!(shortcut_text(Command::ToggleHelp, true), "F1");
        assert_eq!(shortcut_text(Command::AcceptSuggestion, false), "Tab");
        assert_eq!(shortcut_text(Command::AcceptSuggestion, true), "⇥");
        assert_eq!(shortcut_text(Command::Dismiss, false), "Échap");
        assert_eq!(shortcut_text(Command::Dismiss, true), "⎋");
        let help2 = KeyChord {
            key: Key::Char('?'),
            command: false,
            shift: false,
        };
        assert_eq!(command_for(&help2), Some(Command::ToggleHelp));
        assert_eq!(chord_text(&help2, false), "?");
        let help_shift = KeyChord {
            shift: true,
            ..help2
        };
        assert_eq!(command_for(&help_shift), Some(Command::ToggleHelp));
    }

    #[test]
    fn chaque_commande_a_un_raccourci() {
        for c in [
            Command::Undo,
            Command::Redo,
            Command::ToggleAngle,
            Command::CopyResult,
            Command::ClearNotebook,
            Command::ToggleHelp,
            Command::AcceptSuggestion,
            Command::Dismiss,
        ] {
            assert!(SHORTCUTS.iter().any(|s| s.command == c), "{c:?}");
        }
    }

    #[test]
    fn toutes_les_fonctions_du_spec() {
        for n in [
            "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh",
            "atanh", "sqrt", "cbrt", "exp", "ln", "log", "log2", "abs", "round", "floor", "ceil",
        ] {
            assert!(is_function(n), "{n}");
        }
    }
}

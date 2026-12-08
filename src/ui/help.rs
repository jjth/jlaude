//! Panneau d'aide, entièrement généré depuis le catalogue.

use iced::widget::{Column, button, column, container, row, scrollable, text};
use iced::{Border, Element, Length, Theme};

use crate::catalog::{self, CONSTANTS, Command, FUNCTIONS, Key, KeyChord, SHORTCUTS};
use crate::persist::SavedState;

use super::keypad;
use super::style::{self, MONO, UI_FONT, colors_of};
use super::{App, Message};

/// Hauteur du panneau quand il s'affiche sous le bloc-notes (mode étroit).
pub const NARROW_HEIGHT: f32 = 260.0;

/// Texte de l'invite de première utilisation, sous le bloc-notes.
pub const HINT: &str = "Appuyez sur F1 ou ? pour voir toutes les fonctions et raccourcis";

/// L'invite est visible tant que l'aide n'a pas été ouverte et pendant les
/// premiers lancements.
pub fn hint_visible(saved: &SavedState) -> bool {
    !saved.help_opened && saved.launch_count <= 5
}

/// Une ligne de l'aide.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Syntaxe, opérateur ou raccourci.
    pub head: String,
    /// Explication.
    pub detail: String,
    /// Exemple cliquable : texte inséré dans la ligne active.
    pub insert: Option<String>,
}

/// Une section de l'aide.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub title: &'static str,
    pub entries: Vec<Entry>,
}

fn entry(head: &str, detail: &str, insert: Option<&str>) -> Entry {
    Entry {
        head: head.to_string(),
        detail: detail.to_string(),
        insert: insert.map(str::to_string),
    }
}

/// Contenu de l'aide ; `mac` choisit l'écriture des raccourcis.
pub fn sections(mac: bool) -> Vec<Section> {
    let functions = FUNCTIONS
        .iter()
        .map(|f| entry(f.syntax, f.label, Some(f.example)))
        .chain(
            CONSTANTS
                .iter()
                .map(|(name, detail)| entry(name, detail, Some(name))),
        )
        .collect();

    // Ordre du moins au plus prioritaire (spécification, §8.2).
    let operators = vec![
        entry("=", "définit une variable (en tête de ligne)", None),
        entry("+  -", "addition, soustraction", None),
        entry("*  /  ×  ÷  mod", "multiplication, division, modulo", None),
        entry("- (unaire)", "opposé", None),
        entry("^", "puissance, de droite à gauche : 2^3^2 = 512", None),
        entry("!  %", "factorielle, pourcentage (x% = x / 100)", None),
    ];

    let syntax = vec![
        entry(
            "1,5  ou  1.5",
            "la virgule est le séparateur décimal (le point est accepté)",
            Some("1,5"),
        ),
        entry(
            "round(3,14159; 2)",
            "le point-virgule sépare les arguments",
            Some("round(3,14159; 2)"),
        ),
        entry("ans", "résultat de la ligne précédente", Some("ans")),
        entry(
            "nom = valeur",
            "définit une variable pour les lignes suivantes",
            Some("tva = 0,2"),
        ),
        entry("20%", "pourcentage : 20% vaut 0,2", Some("20%")),
        entry("5!", "factorielle (entiers positifs ou nuls)", Some("5!")),
        entry("1,5e3", "notation scientifique", Some("1,5e3")),
        entry("2pi  3(4+1)", "multiplication implicite", Some("2pi")),
    ];

    let mut shortcuts: Vec<Entry> = SHORTCUTS
        .iter()
        .map(|s| entry(&catalog::chord_text(&s.chord, mac), s.label, None))
        .collect();
    for (key, label) in [
        ('c', "Copier la sélection"),
        ('x', "Couper la sélection"),
        ('v', "Coller"),
        ('a', "Tout sélectionner"),
    ] {
        let chord = KeyChord {
            key: Key::Char(key),
            command: true,
            shift: false,
        };
        shortcuts.push(entry(&catalog::chord_text(&chord, mac), label, None));
    }
    shortcuts.push(entry(
        "Entrée",
        "Nouvelle ligne (ou accepter la suggestion)",
        None,
    ));
    shortcuts.push(entry("↑  ↓", "Ligne précédente, suivante", None));

    vec![
        Section {
            title: "Fonctions et constantes",
            entries: functions,
        },
        Section {
            title: "Opérateurs",
            entries: operators,
        },
        Section {
            title: "Syntaxe",
            entries: syntax,
        },
        Section {
            title: "Raccourcis clavier",
            entries: shortcuts,
        },
    ]
}

/// Panneau d'aide : remplace le pavé (ou s'affiche sous le bloc-notes).
pub fn view(app: &App, narrow: bool) -> Element<'_, Message> {
    let close = button(text("Fermer").font(UI_FONT).size(13.0))
        .on_press(Message::Command(Command::ToggleHelp))
        .padding([4, 10])
        .style(link_style);
    let header = row![
        text("Aide").font(UI_FONT).size(18.0).width(Length::Fill),
        close
    ]
    .align_y(iced::Center);

    let mut body = Column::new()
        .spacing(14)
        .padding(iced::Padding::ZERO.right(12));
    for section in sections(app.mac) {
        let mut col =
            Column::new()
                .spacing(6)
                .push(
                    text(section.title)
                        .font(UI_FONT)
                        .size(15.0)
                        .style(|theme: &Theme| text::Style {
                            color: Some(colors_of(theme).accent),
                        }),
                );
        for e in section.entries {
            col = col.push(entry_view(e));
        }
        body = body.push(col);
    }

    let (width, height) = if narrow {
        (Length::Fill, Length::Fixed(NARROW_HEIGHT))
    } else {
        (Length::Fixed(keypad::WIDTH), Length::Fill)
    };
    container(column![header, scrollable(body).height(Length::Fill)].spacing(8))
        .padding(12)
        .width(width)
        .height(height)
        .style(style::notebook_surface)
        .into()
}

fn entry_view(e: Entry) -> Element<'static, Message> {
    let muted = |theme: &Theme| text::Style {
        color: Some(colors_of(theme).muted),
    };
    let mut col = column![
        text(e.head).font(MONO).size(13.0),
        text(e.detail).font(UI_FONT).size(12.0).style(muted)
    ]
    .spacing(1);
    if let Some(example) = e.insert {
        col = col.push(
            button(text(example.clone()).font(MONO).size(12.0))
                .on_press(Message::HelpInsert(example))
                .padding([1, 6])
                .style(link_style),
        );
    }
    col.into()
}

fn link_style(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors_of(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => Some(c.active_line.into()),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: c.accent,
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CONSTANTS, FUNCTIONS, SHORTCUTS, chord_text};

    fn all_text(mac: bool) -> String {
        sections(mac)
            .iter()
            .flat_map(|s| s.entries.iter())
            .map(|e| format!("{} {}", e.head, e.detail))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn help_lists_every_function_constant_and_shortcut() {
        for mac in [false, true] {
            let text = all_text(mac);
            for f in FUNCTIONS {
                assert!(text.contains(f.syntax), "{}", f.name);
            }
            for s in SHORTCUTS {
                assert!(text.contains(&chord_text(&s.chord, mac)));
            }
            for (name, _) in CONSTANTS {
                assert!(text.contains(name));
            }
        }
    }

    #[test]
    fn help_has_four_titled_sections_in_order() {
        let titles: Vec<_> = sections(false).iter().map(|s| s.title).collect();
        assert_eq!(
            titles,
            [
                "Fonctions et constantes",
                "Opérateurs",
                "Syntaxe",
                "Raccourcis clavier"
            ]
        );
    }

    #[test]
    fn hint_rule() {
        let mut s = SavedState::default();
        assert!(hint_visible(&s));
        s.launch_count = 5;
        assert!(hint_visible(&s));
        s.launch_count = 6;
        assert!(!hint_visible(&s));
        s.launch_count = 1;
        s.help_opened = true;
        assert!(!hint_visible(&s));
    }

    #[test]
    fn help_text_avoids_glyphs_missing_from_fonts() {
        let text = all_text(false);
        for c in ['ˣ', 'ʸ', '∛', '∜'] {
            assert!(!text.contains(c));
        }
    }
}

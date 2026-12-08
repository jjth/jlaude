//! En-tête et barre d'actions (annuler, rétablir, copier, DEG/RAD, effacer, aide).

use std::time::Duration;

use iced::alignment::Vertical;
use iced::widget::{Row, button, column, container, row, space, svg, text, tooltip};
use iced::{Border, Element, Length, Theme};

use crate::catalog::{Command, shortcut_text};
use crate::engine::AngleMode;

use super::style::{self, MONO_SEMIBOLD, UI_FONT, colors_of};
use super::{App, Message};

/// Largeur à partir de laquelle chaque bouton affiche icône, libellé et
/// raccourci. Mesure (Inter, raccourcis Linux/Windows, le plus long étant
/// « Ctrl+Maj+Retour arrière ») : 624 px ; marge comprise.
pub const FULL_FROM: f32 = 680.0;
/// Largeur sous laquelle les boutons n'affichent plus que l'icône. Entre
/// les deux, icône et libellé (la rangée passe sur deux lignes au besoin ;
/// une seule ligne dès 536 px, mesuré).
pub const ICONS_BELOW: f32 = 420.0;
/// Délai d'apparition des infobulles (moins de 500 ms, §6.5).
const TOOLTIP_DELAY: Duration = Duration::from_millis(250);
/// Côté des icônes.
const ICON_SIZE: f32 = 16.0;
/// Marge horizontale intérieure d'un bouton.
const BUTTON_PAD_X: f32 = 8.0;
/// Écart entre l'icône et le libellé.
const BUTTON_GAP: f32 = 8.0;
/// Écart entre deux boutons.
const BAR_SPACING: f32 = 6.0;

const UNDO: &[u8] = include_bytes!("../../assets/icons/undo.svg");
const REDO: &[u8] = include_bytes!("../../assets/icons/redo.svg");
const COPY: &[u8] = include_bytes!("../../assets/icons/copy.svg");
const ANGLE: &[u8] = include_bytes!("../../assets/icons/angle.svg");
const TRASH: &[u8] = include_bytes!("../../assets/icons/trash.svg");
const HELP: &[u8] = include_bytes!("../../assets/icons/help.svg");

/// Boutons de la barre, dans l'ordre d'affichage.
const BUTTONS: [Command; 6] = [
    Command::Undo,
    Command::Redo,
    Command::CopyResult,
    Command::ToggleAngle,
    Command::ClearNotebook,
    Command::ToggleHelp,
];

/// Présentation des boutons de la barre selon la place disponible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Icône, libellé et raccourci.
    Full,
    /// Icône et libellé ; le raccourci est dans l'infobulle.
    Middle,
    /// Icône seule ; libellé et raccourci dans l'infobulle.
    IconOnly,
}

/// Présentation de la barre pour un bloc-notes de `width` pixels.
pub fn tier(width: f32) -> Tier {
    if width >= FULL_FROM {
        Tier::Full
    } else if width >= ICONS_BELOW {
        Tier::Middle
    } else {
        Tier::IconOnly
    }
}

/// Libellé court affiché sur le bouton.
pub fn short_label(cmd: Command) -> &'static str {
    match cmd {
        Command::CopyResult => "Copier",
        _ => label(cmd),
    }
}

/// Libellé complet d'une commande (infobulle).
pub fn label(cmd: Command) -> &'static str {
    match cmd {
        Command::Undo => "Annuler",
        Command::Redo => "Rétablir",
        Command::CopyResult => "Copier le résultat",
        Command::ToggleAngle => "DEG/RAD",
        Command::ClearNotebook => "Effacer",
        Command::ToggleHelp => "Aide",
        Command::AcceptSuggestion => "Accepter la suggestion",
        Command::Dismiss => "Fermer",
    }
}

fn icon_bytes(cmd: Command) -> &'static [u8] {
    match cmd {
        Command::Undo => UNDO,
        Command::Redo => REDO,
        Command::CopyResult => COPY,
        Command::ToggleAngle => ANGLE,
        Command::ClearNotebook => TRASH,
        _ => HELP,
    }
}

/// Texte de l'unité d'angle courante.
pub fn angle_text(angle: AngleMode) -> &'static str {
    match angle {
        AngleMode::Deg => "DEG",
        AngleMode::Rad => "RAD",
    }
}

/// Le bouton de `cmd` est-il utilisable ?
pub fn enabled(app: &App, cmd: Command) -> bool {
    match cmd {
        Command::Undo => app.history.can_undo(),
        Command::Redo => app.history.can_redo(),
        Command::CopyResult => app.result_text(app.cursor_line()).is_some(),
        Command::ClearNotebook => !app.content.text().trim().is_empty(),
        _ => true,
    }
}

fn icon(cmd: Command, enabled: bool) -> Element<'static, Message> {
    svg(svg::Handle::from_memory(icon_bytes(cmd)))
        .width(ICON_SIZE)
        .height(ICON_SIZE)
        .style(move |theme: &Theme, _| {
            let c = colors_of(theme);
            svg::Style {
                color: Some(if enabled { c.text } else { c.muted }),
            }
        })
        .into()
}

fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(colors_of(theme).muted),
    }
}

/// Libellé du bouton d'angle : l'unité courante en évidence.
fn angle_label(current: AngleMode) -> Element<'static, Message> {
    let part = |mode: AngleMode| {
        let active = mode == current;
        text(angle_text(mode))
            .font(if active { MONO_SEMIBOLD } else { UI_FONT })
            .size(13.0)
            .style(move |theme: &Theme| {
                let c = colors_of(theme);
                text::Style {
                    color: Some(if active { c.accent } else { c.muted }),
                }
            })
    };
    row![
        part(AngleMode::Deg),
        text("/").font(UI_FONT).size(13.0).style(muted),
        part(AngleMode::Rad)
    ]
    .spacing(2)
    .into()
}

fn action_button(app: &App, cmd: Command, tier: Tier) -> Element<'_, Message> {
    let on = enabled(app, cmd);
    let shortcut = shortcut_text(cmd, app.mac);
    let name: Element<'_, Message> = if cmd == Command::ToggleAngle {
        angle_label(app.angle)
    } else {
        text(short_label(cmd)).font(UI_FONT).size(13.0).into()
    };
    let face: Element<'_, Message> = match tier {
        Tier::IconOnly => icon(cmd, on),
        Tier::Middle => row![icon(cmd, on), name]
            .spacing(BUTTON_GAP)
            .align_y(Vertical::Center)
            .into(),
        Tier::Full => row![
            icon(cmd, on),
            column![
                name,
                text(shortcut.clone()).font(UI_FONT).size(10.0).style(muted)
            ]
        ]
        .spacing(BUTTON_GAP)
        .align_y(Vertical::Center)
        .into(),
    };
    let mut btn = button(face)
        .padding([4.0, BUTTON_PAD_X])
        .style(move |theme: &Theme, status| action_style(theme, status, on));
    if on {
        btn = btn.on_press(Message::Command(cmd));
    }
    let tip = if cmd == Command::ToggleAngle {
        format!(
            "Basculer DEG/RAD (actuel : {}) — {shortcut}",
            angle_text(app.angle)
        )
    } else {
        format!("{} — {shortcut}", label(cmd))
    };
    tip_over(btn, tip)
}

fn tip_over<'a>(content: impl Into<Element<'a, Message>>, tip: String) -> Element<'a, Message> {
    tooltip(
        content,
        container(text(tip).font(UI_FONT).size(13.0))
            .padding(8)
            .style(style::tooltip_box),
        tooltip::Position::Bottom,
    )
    .delay(TOOLTIP_DELAY)
    .into()
}

/// Barre d'actions, pour un bloc-notes de `width` pixels de large.
pub fn bar(app: &App, width: f32) -> Element<'_, Message> {
    let tier = tier(width);
    let buttons = Row::with_children(BUTTONS.iter().map(|&cmd| action_button(app, cmd, tier)))
        .spacing(BAR_SPACING)
        .align_y(Vertical::Center);
    if tier == Tier::Middle {
        // Entre 420 et 536 px, la rangée passe sur deux lignes.
        buttons.wrap().vertical_spacing(BAR_SPACING).into()
    } else {
        buttons.into()
    }
}

/// En-tête : nom de l'application et indicateur DEG/RAD cliquable.
pub fn header(app: &App) -> Element<'_, Message> {
    let angle = button(text(angle_text(app.angle)).font(MONO_SEMIBOLD).size(13.0))
        .on_press(Message::Command(Command::ToggleAngle))
        .padding([2, 10])
        .style(|theme: &Theme, status| {
            let mut s = action_style(theme, status, true);
            s.text_color = colors_of(theme).accent;
            s
        });
    row![
        text("Jlaude").font(MONO_SEMIBOLD).size(18.0),
        space().width(Length::Fill),
        tip_over(
            angle,
            format!(
                "Basculer DEG/RAD — {}",
                shortcut_text(Command::ToggleAngle, app.mac)
            )
        )
    ]
    .align_y(Vertical::Center)
    .into()
}

fn action_style(theme: &Theme, status: button::Status, enabled: bool) -> button::Style {
    let c = colors_of(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => c.active_line,
        _ => c.surface,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: if enabled { c.text } else { c.muted },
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

    /// Largeurs mesurées dans Inter-Regular (avances de la table `hmtx`),
    /// en pixels : libellé à 13 px, raccourci Linux/Windows à 10 px. Pour
    /// DEG/RAD : DEG en JetBrains Mono SemiBold, « / » et RAD en Inter, et
    /// deux écarts de 2 px.
    const MEASURED: [(Command, f32, f32); 6] = [
        (Command::Undo, 47.6, 29.7),
        (Command::Redo, 46.6, 53.4),
        (Command::CopyResult, 40.9, 54.4),
        (Command::ToggleAngle, 59.0, 30.6),
        (Command::ClearNotebook, 44.6, 112.1),
        (Command::ToggleHelp, 27.7, 10.0),
    ];

    /// Largeur de la barre (sur une ligne) pour une présentation.
    fn bar_width(tier: Tier) -> f32 {
        let chrome = 2.0 * BUTTON_PAD_X + ICON_SIZE;
        let buttons: f32 = MEASURED
            .iter()
            .map(|&(_, name, shortcut)| match tier {
                Tier::IconOnly => chrome,
                Tier::Middle => chrome + BUTTON_GAP + name,
                Tier::Full => chrome + BUTTON_GAP + name.max(shortcut),
            })
            .sum();
        buttons + BAR_SPACING * (BUTTONS.len() - 1) as f32
    }

    /// Largeur du bloc-notes pour une fenêtre large de `window` pixels.
    fn notebook_width(window: f32) -> f32 {
        window - 2.0 * 16.0 - super::super::keypad::WIDTH - 12.0
    }

    #[test]
    fn measured_labels_match_short_labels() {
        for (cmd, _, _) in MEASURED {
            assert!(BUTTONS.contains(&cmd));
        }
        assert_eq!(short_label(Command::CopyResult), "Copier");
        assert_eq!(label(Command::CopyResult), "Copier le résultat");
    }

    #[test]
    fn tiers_by_width() {
        assert_eq!(tier(FULL_FROM), Tier::Full);
        assert_eq!(tier(FULL_FROM - 1.0), Tier::Middle);
        assert_eq!(tier(ICONS_BELOW), Tier::Middle);
        assert_eq!(tier(ICONS_BELOW - 1.0), Tier::IconOnly);
        // Fenêtre par défaut (900 px) : libellés visibles, sur une ligne.
        let default = notebook_width(900.0);
        assert_eq!(default, 564.0);
        assert_ne!(tier(default), Tier::IconOnly);
        assert!(
            bar_width(Tier::Middle) <= default,
            "{}",
            bar_width(Tier::Middle)
        );
        // Chaque seuil laisse la place mesurée.
        assert!(
            bar_width(Tier::Full) <= FULL_FROM,
            "{}",
            bar_width(Tier::Full)
        );
        assert!(bar_width(Tier::IconOnly) <= 360.0 - 32.0);
    }

    #[test]
    fn every_button_has_label_and_shortcut() {
        for cmd in BUTTONS {
            assert!(!label(cmd).is_empty());
            assert!(!shortcut_text(cmd, false).is_empty(), "{cmd:?}");
        }
    }

    #[test]
    fn angle_text_is_deg_or_rad() {
        assert_eq!(angle_text(AngleMode::Deg), "DEG");
        assert_eq!(angle_text(AngleMode::Rad), "RAD");
    }
}

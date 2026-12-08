//! En-tête et barre d'actions (annuler, rétablir, copier, DEG/RAD, effacer, aide).

use std::time::Duration;

use iced::alignment::Vertical;
use iced::widget::{Row, button, column, container, row, space, svg, text, tooltip};
use iced::{Border, Element, Length, Theme};

use crate::catalog::{Command, shortcut_text};
use crate::engine::AngleMode;

use super::style::{self, MONO_SEMIBOLD, UI_FONT, colors_of};
use super::{App, Message};

/// Largeur de la barre sous laquelle les boutons n'affichent plus que
/// l'icône (libellé et raccourci passent en infobulle).
pub const COMPACT_BELOW: f32 = 760.0;
/// Délai d'apparition des infobulles (moins de 500 ms, §6.5).
const TOOLTIP_DELAY: Duration = Duration::from_millis(250);
/// Côté des icônes.
const ICON_SIZE: f32 = 16.0;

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

/// Libellé court d'une commande.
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

/// Vrai si la barre est trop étroite pour libellé et raccourci.
pub fn is_compact(width: f32) -> bool {
    width < COMPACT_BELOW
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

fn action_button(app: &App, cmd: Command, compact: bool) -> Element<'_, Message> {
    let on = enabled(app, cmd);
    let shortcut = shortcut_text(cmd, app.mac);
    let name: Element<'_, Message> = if cmd == Command::ToggleAngle {
        angle_label(app.angle)
    } else {
        text(label(cmd)).font(UI_FONT).size(13.0).into()
    };
    let face: Element<'_, Message> = if compact {
        icon(cmd, on)
    } else {
        row![
            icon(cmd, on),
            column![
                name,
                text(shortcut.clone()).font(UI_FONT).size(10.0).style(muted)
            ]
        ]
        .spacing(8)
        .align_y(Vertical::Center)
        .into()
    };
    let mut btn = button(face)
        .padding([4, 10])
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
    let compact = is_compact(width);
    Row::with_children(BUTTONS.iter().map(|&cmd| action_button(app, cmd, compact)))
        .spacing(6)
        .align_y(Vertical::Center)
        .into()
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

    #[test]
    fn compact_below_threshold() {
        assert!(is_compact(COMPACT_BELOW - 1.0));
        assert!(!is_compact(COMPACT_BELOW));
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

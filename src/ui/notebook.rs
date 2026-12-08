//! Bloc-notes : éditeur multiligne et colonne de résultats alignés.

use iced::advanced::widget::operation::{Operation, Scrollable};
use iced::advanced::widget::{Id, operate};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::operation::AbsoluteOffset;
use iced::widget::text::{LineHeight, Wrapping};
use iced::widget::{
    Column, button, container, mouse_area, row, scrollable, space, stack, text, text_editor,
    tooltip,
};
use iced::{Border, Element, Length, Padding, Rectangle, Task, Theme, Vector, mouse};

use crate::engine::{LineResult, Outcome};
use crate::format::format_display;

use super::session::{EXAMPLE_LINES, EXAMPLES};
use super::style::{self, FONT_SIZE, LINE_HEIGHT, MONO, MONO_SEMIBOLD, UI_FONT, colors_of};
use super::{App, Message, key_binding};

/// Identifiant de l'éditeur (focus).
pub const EDITOR: Id = Id::new("notebook-editor");
/// Identifiant du `scrollable` du bloc-notes.
pub const NOTEBOOK_SCROLL: Id = Id::new("notebook-scroll");

/// Marge verticale intérieure de l'éditeur (haut et bas).
pub const PAD_Y: f32 = 8.0;
/// Marge horizontale intérieure de l'éditeur et de la colonne des résultats.
pub const PAD_X: f32 = 16.0;
/// Longueur maximale du message d'erreur court, avant `…`.
pub const SHORT_ERROR_LEN: usize = 24;
/// Largeur réservée, à gauche de chaque valeur, au bouton « Copier » du survol.
pub const COPY_SLOT: f32 = 58.0;
/// Texte d'invite de la dernière ligne vide.
pub const PROMPT: &str = "Tapez un calcul…";

/// Ce qu'affiche la cellule de résultat d'une ligne.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    /// Rien.
    Blank,
    /// Valeur formatée pour l'affichage.
    Value(String),
    /// Erreur : texte court et message complet (infobulle).
    Error { short: String, full: String },
    /// Invite « Tapez un calcul… ».
    Prompt,
    /// Résultat d'un exemple du premier lancement, en gris, non interactif.
    Ghost(String),
}

/// Nombre de lignes dont PageUp/PageDown déplacent le curseur, pour une zone
/// visible de `viewport_height` pixels (au moins une).
pub fn page_lines(viewport_height: f32) -> usize {
    ((viewport_height / LINE_HEIGHT).floor() as usize)
        .saturating_sub(1)
        .max(1)
}

/// Construit les cellules de résultat, une par ligne.
pub fn cells(results: &[LineResult], cursor_line: usize) -> Vec<Cell> {
    let last = results.len().saturating_sub(1);
    results
        .iter()
        .enumerate()
        .map(|(i, r)| match &r.outcome {
            Outcome::Empty if i == last => Cell::Prompt,
            Outcome::Empty => Cell::Blank,
            Outcome::Value(n) => Cell::Value(format_display(n)),
            Outcome::Error(e) if i == cursor_line && e.is_incomplete() => Cell::Blank,
            Outcome::Error(e) => {
                let full = e.to_string();
                Cell::Error {
                    short: shorten(&full),
                    full,
                }
            }
        })
        .collect()
}

/// Raccourcit un message d'erreur à `SHORT_ERROR_LEN` caractères, suivis de `…`.
pub fn shorten(message: &str) -> String {
    match message.char_indices().nth(SHORT_ERROR_LEN) {
        Some((cut, _)) => format!("{}…", &message[..cut]),
        None => message.to_string(),
    }
}

/// Hauteur fixe de l'éditeur pour `line_count` lignes.
pub fn editor_height(line_count: usize) -> f32 {
    line_count.max(1) as f32 * LINE_HEIGHT + 2.0 * PAD_Y
}

/// Défilement vertical à appliquer pour que la ligne `line` soit visible,
/// sachant le décalage actuel et la hauteur visible ; `None` si elle l'est déjà.
pub fn scroll_target(line: usize, offset_y: f32, viewport_height: f32) -> Option<f32> {
    if viewport_height <= 0.0 {
        return None;
    }
    let top = line as f32 * LINE_HEIGHT;
    let bottom = top + LINE_HEIGHT + 2.0 * PAD_Y;
    if top < offset_y {
        Some(top)
    } else if bottom > offset_y + viewport_height {
        Some(bottom - viewport_height)
    } else {
        None
    }
}

/// Carte du bloc-notes : un `scrollable` contenant l'éditeur, de hauteur fixe,
/// et la colonne des résultats, une cellule de `LINE_HEIGHT` par ligne.
/// L'éditeur ne défilant jamais lui-même, les résultats restent alignés.
pub fn pane(app: &App) -> Element<'_, Message> {
    let first = app.first_launch;
    // Au premier lancement, l'éditeur est assez haut pour les exemples.
    let line_count = app
        .content
        .line_count()
        .max(if first { EXAMPLE_LINES } else { 1 });
    let cursor_line = app.content.cursor().position.line;
    let mut cells = if first {
        app.example_values().into_iter().map(Cell::Ghost).collect()
    } else {
        cells(&app.results, cursor_line)
    };
    cells.resize(line_count, Cell::Blank);

    let mut editor = text_editor(&app.content)
        .id(EDITOR)
        .on_action(Message::Edit)
        .key_binding(key_binding(app))
        .font(MONO)
        .size(FONT_SIZE)
        .line_height(LineHeight::Absolute(LINE_HEIGHT.into()))
        .wrapping(Wrapping::None)
        .height(Length::Fixed(editor_height(line_count)))
        .padding(Padding {
            top: PAD_Y,
            bottom: PAD_Y,
            left: PAD_X,
            right: PAD_X,
        })
        .style(style::editor);
    if first {
        // Le `placeholder` d'iced 0.14 dessine le texte multiligne tel quel
        // (même ligne de base que le contenu) tant que l'éditeur est vide.
        editor = editor.placeholder(EXAMPLES);
    }

    // Couche du dessous : surlignage de la ligne active et invite de la
    // dernière ligne vide, sous l'éditeur transparent.
    let backdrop = Column::with_children(cells.iter().enumerate().map(|(i, cell)| {
        let prompt: Element<'static, Message> = if *cell == Cell::Prompt {
            text(PROMPT)
                .font(MONO)
                .size(FONT_SIZE)
                .style(|theme: &Theme| text::Style {
                    color: Some(colors_of(theme).muted),
                })
                .into()
        } else {
            space().into()
        };
        let line = container(prompt)
            .width(Length::Fill)
            .height(Length::Fixed(LINE_HEIGHT))
            .padding(Padding::ZERO.left(PAD_X))
            .align_y(Vertical::Center);
        if i == cursor_line {
            line.style(style::active_line).into()
        } else {
            line.into()
        }
    }))
    .push(
        space().height(Length::Fixed(super::suggest::base_extra_height(
            super::suggest::overlay_rows(app),
        ))),
    )
    .padding(Padding::ZERO.top(PAD_Y).bottom(PAD_Y))
    .width(Length::Fill);

    let hovered = app.hovered;
    let results = Column::with_children(
        cells
            .into_iter()
            .enumerate()
            .map(|(i, cell)| result_cell(cell, i, hovered == Some(i))),
    )
    .padding(Padding {
        top: PAD_Y,
        bottom: PAD_Y,
        left: 0.0,
        right: PAD_X,
    })
    .width(Length::Shrink)
    .align_x(Horizontal::Right);

    // Surcouche de suggestions / rappel de syntaxe : dans le contenu défilant,
    // elle suit donc le défilement.
    let mut lines = stack![backdrop, row![editor, results].width(Length::Fill)].width(Length::Fill);
    if let Some(overlay) = super::suggest::overlay(app) {
        lines = lines.push(overlay);
    }

    let card = container(
        scrollable(lines)
            .id(NOTEBOOK_SCROLL)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding(Padding::ZERO.top(4.0).bottom(4.0))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(style::notebook_surface);

    // Couche du dessous : un clic que ni l'éditeur ni les résultats n'ont
    // traité (sous la dernière ligne) place le curseur en fin de document.
    // Le `stack` ne transmet l'événement à la couche du dessous que s'il n'est
    // pas capturé et que le curseur n'est pas au-dessus d'un widget interactif.
    stack![
        mouse_area(space().width(Length::Fill).height(Length::Fill)).on_press(Message::FocusEnd),
        card
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Message d'un clic sur la cellule de la ligne `line` : une valeur
/// s'insère au curseur ; une cellule vide, une erreur ou un exemple placent
/// le curseur en fin de cette ligne (sans défilement ni modification).
pub fn click_message(cell: &Cell, line: usize) -> Message {
    match cell {
        Cell::Value(_) => Message::ResultClicked(line),
        _ => Message::LineClicked(line),
    }
}

/// Cellule de résultat de la ligne `line`, de hauteur `LINE_HEIGHT`. Une valeur
/// est cliquable (insertion) ; survolée, elle montre un bouton « Copier » dans
/// l'espace qui lui est toujours réservé (la colonne ne change pas de largeur).
fn result_cell(cell: Cell, line: usize, hovered: bool) -> Element<'static, Message> {
    let on_click = click_message(&cell, line);
    let is_value = matches!(cell, Cell::Value(_));
    let content: Element<'static, Message> = match cell {
        Cell::Blank | Cell::Prompt => space().into(),
        Cell::Ghost(value) => text(value)
            .font(MONO)
            .size(FONT_SIZE)
            .wrapping(Wrapping::None)
            .style(|theme: &Theme| text::Style {
                color: Some(colors_of(theme).muted),
            })
            .into(),
        Cell::Value(value) => {
            let copy: Element<'static, Message> = if hovered {
                button(text("Copier").font(UI_FONT).size(11.0))
                    .on_press(Message::CopyLine(line))
                    .padding([1, 6])
                    .style(copy_style)
                    .into()
            } else {
                space().into()
            };
            let value = text(value)
                .font(MONO_SEMIBOLD)
                .size(FONT_SIZE)
                .wrapping(Wrapping::None)
                .style(|theme: &Theme| text::Style {
                    color: Some(colors_of(theme).accent),
                });
            let cell = row![container(copy).width(Length::Fixed(COPY_SLOT)), value]
                .align_y(Vertical::Center);
            tooltip(
                mouse_area(cell)
                    .on_press(on_click.clone())
                    .on_enter(Message::HoverResult(Some(line)))
                    .on_exit(Message::HoverResult(None))
                    .interaction(mouse::Interaction::Pointer),
                container(text("Cliquer pour insérer").font(UI_FONT).size(13.0))
                    .padding(8)
                    .style(style::tooltip_box),
                tooltip::Position::Top,
            )
            .into()
        }
        Cell::Error { short, full } => tooltip(
            text(short)
                .font(UI_FONT)
                .size(FONT_SIZE - 2.0)
                .wrapping(Wrapping::None)
                .style(|theme: &Theme| text::Style {
                    color: Some(colors_of(theme).error),
                }),
            container(text(full).font(UI_FONT).size(13.0))
                .padding(8)
                .style(style::tooltip_box),
            tooltip::Position::Top,
        )
        .into(),
    };
    let cell = container(content)
        .height(Length::Fixed(LINE_HEIGHT))
        .align_y(Vertical::Center);
    if is_value {
        cell.into()
    } else {
        // Toute la largeur de la colonne : le clic ne tombe pas sur la
        // couche du dessous (qui placerait le curseur en fin de document).
        mouse_area(cell.width(Length::Fill))
            .on_press(on_click)
            .into()
    }
}

/// Petit bouton « Copier » du survol d'un résultat.
fn copy_style(theme: &Theme, status: button::Status) -> button::Style {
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
            radius: 4.0.into(),
        },
        ..button::Style::default()
    }
}

/// Fait défiler le bloc-notes pour que la ligne `line` soit visible.
pub fn reveal_line(line: usize) -> Task<Message> {
    operate(Reveal { line })
}

/// Opération qui lit la position et la hauteur visibles du `scrollable` du
/// bloc-notes, puis le fait défiler juste assez (voir `scroll_target`).
struct Reveal {
    line: usize,
}

impl<T> Operation<T> for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if id != Some(&NOTEBOOK_SCROLL) {
            return;
        }
        if let Some(y) = scroll_target(self.line, translation.y, bounds.height) {
            state.scroll_to(AbsoluteOffset {
                x: None,
                y: Some(y),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{AngleMode, evaluate_notebook};

    fn cells_for(lines: &[&str], cursor_line: usize) -> Vec<Cell> {
        cells(&evaluate_notebook(lines, AngleMode::Deg), cursor_line)
    }

    #[test]
    fn value_is_formatted_for_display() {
        let c = cells_for(&["1000 * 2,5", "x"], 1);
        assert_eq!(c[0], Cell::Value("2\u{202f}500".to_string()));
    }

    #[test]
    fn empty_line_shows_nothing_unless_last() {
        let c = cells_for(&["", "1 + 1"], 1);
        assert_eq!(c[0], Cell::Blank);
        assert_eq!(c[1], Cell::Value("2".to_string()));
    }

    #[test]
    fn last_empty_line_shows_prompt() {
        assert_eq!(cells_for(&["1 + 1", ""], 0)[1], Cell::Prompt);
        assert_eq!(cells_for(&["1 + 1", "  "], 1)[1], Cell::Prompt);
        assert_eq!(cells_for(&[""], 0), vec![Cell::Prompt]);
    }

    #[test]
    fn incomplete_on_cursor_line_is_blank() {
        let c = cells_for(&["12 * (", ""], 0);
        assert_eq!(c[0], Cell::Blank);
    }

    #[test]
    fn incomplete_elsewhere_is_an_error() {
        let c = cells_for(&["12 * (", ""], 1);
        assert_eq!(
            c[0],
            Cell::Error {
                short: "Expression incomplète".to_string(),
                full: "Expression incomplète".to_string(),
            }
        );
    }

    #[test]
    fn other_errors_show_even_on_cursor_line() {
        let c = cells_for(&["1 / 0"], 0);
        assert_eq!(
            c[0],
            Cell::Error {
                short: "Division par zéro".to_string(),
                full: "Division par zéro".to_string(),
            }
        );
    }

    #[test]
    fn long_error_is_shortened_with_full_message_kept() {
        let c = cells_for(&["sinn(1)", ""], 1);
        let Cell::Error { short, full } = &c[0] else {
            panic!("erreur attendue, obtenu {:?}", c[0]);
        };
        assert!(full.chars().count() > SHORT_ERROR_LEN, "{full}");
        assert_eq!(short.chars().count(), SHORT_ERROR_LEN + 1);
        assert!(short.ends_with('…'));
        assert!(full.starts_with(short.trim_end_matches('…')));
    }

    #[test]
    fn shorten_keeps_short_messages_and_counts_chars() {
        assert_eq!(shorten("Hors du domaine"), "Hors du domaine");
        let exact = "é".repeat(SHORT_ERROR_LEN);
        assert_eq!(shorten(&exact), exact);
        let long = "é".repeat(SHORT_ERROR_LEN + 1);
        assert_eq!(shorten(&long), format!("{}…", "é".repeat(SHORT_ERROR_LEN)));
    }

    #[test]
    fn one_cell_per_line() {
        assert_eq!(cells_for(&["1", "2", "3", ""], 0).len(), 4);
    }

    #[test]
    fn editor_height_covers_all_lines_and_padding() {
        assert_eq!(editor_height(1), LINE_HEIGHT + 2.0 * PAD_Y);
        assert_eq!(editor_height(40), 40.0 * LINE_HEIGHT + 2.0 * PAD_Y);
        assert_eq!(editor_height(0), LINE_HEIGHT + 2.0 * PAD_Y);
    }

    #[test]
    fn page_lines_fits_viewport_minus_one() {
        assert_eq!(page_lines(10.0 * LINE_HEIGHT + 5.0), 9);
        assert_eq!(page_lines(0.0), 1);
        assert_eq!(page_lines(LINE_HEIGHT), 1);
    }

    #[test]
    fn scroll_target_none_when_visible() {
        assert_eq!(scroll_target(0, 0.0, 300.0), None);
        assert_eq!(scroll_target(5, 0.0, 300.0), None);
    }

    #[test]
    fn scroll_target_down_when_below() {
        // Ligne 20 : de 8 + 560 = 568 à 596 ; on la cale en bas (596 + marge).
        let y = scroll_target(20, 0.0, 300.0).unwrap();
        assert_eq!(y, PAD_Y + 21.0 * LINE_HEIGHT + PAD_Y - 300.0);
    }

    #[test]
    fn scroll_target_up_when_above() {
        let y = scroll_target(2, 400.0, 300.0).unwrap();
        assert_eq!(y, 2.0 * LINE_HEIGHT);
        assert_eq!(scroll_target(0, 50.0, 300.0), Some(0.0));
    }

    #[test]
    fn scroll_target_ignores_unknown_viewport() {
        assert_eq!(scroll_target(20, 0.0, 0.0), None);
    }
}

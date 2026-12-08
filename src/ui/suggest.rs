//! Suggestions d'autocomplétion et rappel de syntaxe d'une fonction.

use std::sync::Arc;

use iced::widget::text_editor::{Action, Edit, Motion};
use iced::widget::{Column, button, column, container, row, space, text};
use iced::{Border, Element, Length, Padding, Theme};

use crate::catalog::{self, Suggestion};
use crate::engine::LineResult;

use super::style::{self, CHAR_WIDTH, LINE_HEIGHT, MONO, UI_FONT, colors_of};
use super::{App, Message, notebook};

/// Liste de suggestions ouverte, et entrée sélectionnée.
#[derive(Default)]
pub struct State {
    pub items: Vec<Suggestion>,
    pub selected: usize,
}

impl State {
    pub fn is_open(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.selected = 0;
    }

    pub fn set(&mut self, items: Vec<Suggestion>) {
        self.items = items;
        self.selected = 0;
    }

    /// Déplace la sélection de `delta`, en bouclant.
    pub fn step(&mut self, delta: i32) {
        let len = self.items.len() as i32;
        if len > 0 {
            self.selected = (self.selected as i32 + delta).rem_euclid(len) as usize;
        }
    }
}

/// Colonne en caractères pour une colonne en octets (celle de l'éditeur).
pub fn char_col(line: &str, byte_col: usize) -> usize {
    let mut end = byte_col.min(line.len());
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    line[..end].chars().count()
}

/// Noms des variables définies avant la ligne `line`.
pub fn variables_before(results: &[LineResult], line: usize) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in results.iter().take(line).filter_map(|r| r.defines.clone()) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Suggestions pour le mot qui précède la colonne `byte_col` de `text`.
pub fn compute(text: &str, byte_col: usize, variables: &[String]) -> Vec<Suggestion> {
    let col = char_col(text, byte_col);
    catalog::suggestions(catalog::word_before(text, col), variables)
}

/// Syntaxe de la fonction dont le curseur est à l'intérieur des parenthèses.
pub fn hint(text: &str, byte_col: usize) -> Option<&'static str> {
    let col = char_col(text, byte_col);
    catalog::enclosing_function(text, col).map(|f| f.syntax)
}

/// Une action d'éditeur met-elle à jour la liste (frappe d'un caractère de
/// nom, ou retour arrière dans une liste ouverte) ? Sinon la liste se ferme.
pub fn refreshes(action: &Action, open: bool) -> bool {
    match action {
        Action::Edit(Edit::Insert(c)) => c.is_alphanumeric() || *c == '_',
        Action::Edit(Edit::Backspace) => open,
        _ => false,
    }
}

impl App {
    /// Recalcule la liste pour le mot qui précède le curseur.
    pub(super) fn refresh_suggestions(&mut self) {
        let position = self.content.cursor().position;
        let items = match self.content.line(position.line) {
            Some(line) => {
                let variables = variables_before(&self.results, position.line);
                compute(&line.text, position.column, &variables)
            }
            None => Vec::new(),
        };
        self.suggest.set(items);
    }

    /// Remplace le mot partiel avant le curseur par la suggestion choisie.
    pub(super) fn accept_suggestion(&mut self) {
        let Some(chosen) = self.suggest.items.get(self.suggest.selected).cloned() else {
            return;
        };
        self.suggest.clear();
        let position = self.content.cursor().position;
        let Some(line) = self.content.line(position.line) else {
            return;
        };
        let col = char_col(&line.text, position.column);
        let partial = catalog::word_before(&line.text, col).chars().count();
        for _ in 0..partial {
            self.apply_edit(Action::Select(Motion::Left));
        }
        self.apply_edit(Action::Edit(Edit::Paste(Arc::new(chosen.insert))));
    }

    /// Syntaxe de la fonction autour du curseur, si le curseur est dans ses
    /// parenthèses.
    pub fn syntax_hint(&self) -> Option<&'static str> {
        let position = self.content.cursor().position;
        let line = self.content.line(position.line)?;
        hint(&line.text, position.column)
    }
}

/// Surcouche (liste ou rappel de syntaxe) sous la ligne du curseur, dans le
/// repère du contenu défilant : elle suit donc le défilement sans le suivre
/// elle-même. `None` s'il n'y a rien à montrer.
pub fn overlay(app: &App) -> Option<Element<'_, Message>> {
    let position = app.content.cursor().position;
    let line_text = app.content.line(position.line)?.text.into_owned();
    let col = char_col(&line_text, position.column);
    let body: Element<'_, Message> = if app.suggest.is_open() {
        list(app)
    } else {
        let syntax = hint(&line_text, position.column)?;
        container(
            text(syntax)
                .font(MONO)
                .size(13.0)
                .style(|theme: &Theme| text::Style {
                    color: Some(colors_of(theme).muted),
                }),
        )
        .padding([2, 8])
        .style(style::tooltip_box)
        .into()
    };
    let x = notebook::PAD_X + col as f32 * CHAR_WIDTH;
    let y = notebook::PAD_Y + (position.line + 1) as f32 * LINE_HEIGHT;
    Some(
        column![
            space().height(Length::Fixed(y)),
            row![space().width(x), body]
        ]
        .width(Length::Shrink)
        .into(),
    )
}

/// Nombre de lignes de texte que la surcouche ajoute sous la ligne du curseur.
pub fn overlay_rows(app: &App) -> usize {
    if app.suggest.is_open() {
        app.suggest.items.len()
    } else {
        1
    }
}

fn list(app: &App) -> Element<'_, Message> {
    let entries = app.suggest.items.iter().enumerate().map(|(i, s)| {
        let selected = i == app.suggest.selected;
        let label = text(s.label.as_str()).font(MONO).size(14.0);
        let detail = text(s.detail.as_str())
            .font(UI_FONT)
            .size(12.0)
            .style(|theme: &Theme| text::Style {
                color: Some(colors_of(theme).muted),
            });
        button(row![label, detail].spacing(12).align_y(iced::Center))
            .on_press(Message::PickSuggestion(i))
            .padding([2, 8])
            .width(Length::Fill)
            .style(move |theme: &Theme, status| entry_style(theme, status, selected))
            .into()
    });
    container(Column::with_children(entries).width(Length::Shrink))
        .padding(Padding::from(2.0))
        .style(style::tooltip_box)
        .into()
}

fn entry_style(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors_of(theme);
    let highlighted = selected || matches!(status, button::Status::Hovered);
    button::Style {
        background: highlighted.then(|| c.selection.into()),
        text_color: c.text,
        border: Border {
            radius: 4.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_col_converts_bytes_to_chars() {
        assert_eq!(char_col("2×si", 5), 4);
        assert_eq!(char_col("2×si", 3), 2);
        assert_eq!(char_col("abc", 99), 3);
        assert_eq!(char_col("×", 1), 0);
    }

    #[test]
    fn state_step_wraps() {
        let mut s = State::default();
        s.step(1);
        assert_eq!(s.selected, 0);
        s.set(compute("si", 2, &[]));
        s.step(-1);
        assert_eq!(s.selected, s.items.len() - 1);
        s.step(1);
        assert_eq!(s.selected, 0);
    }

    #[test]
    fn hint_and_compute_handle_multibyte_text() {
        assert_eq!(compute("2×si", 5, &[])[0].label, "sin(x)");
        assert_eq!(hint("2×round(1; ", 12), Some("round(x; décimales)"));
    }
}

//! Interface iced : fenêtre, thème et bloc-notes.

pub mod history;
pub mod keypad;
pub mod notebook;
pub mod style;

use std::sync::Arc;
use std::time::Instant;

use iced::theme::Mode;
use iced::widget::operation::{self, AbsoluteOffset};
use iced::widget::text_editor::{self, Action, Edit, Motion, Position};
use iced::widget::{column, container, responsive, row};
use iced::{Element, Length, Size, Subscription, Task, Theme, system, window};

use crate::engine::{AngleMode, LineResult, evaluate_notebook};
use crate::persist::{self, Loaded, SavedState};
use history::{EditKind, History, Snapshot};
use keypad::KeyAction;
use style::{FONT_FILES, MIN_SIZE, NARROW_BREAKPOINT, UI_FONT};

/// Défilement, en pixels, pour une « ligne » de molette rapportée par l'éditeur
/// (une cran de molette vaut 4 lignes : 60 px, comme le `scrollable`).
const WHEEL_LINE_PX: f32 = 15.0;

/// État de l'application.
///
/// Les champs propres aux tâches suivantes (aide, touche 2nde, suggestions,
/// résultat survolé, chemin de sauvegarde, premier lancement, macOS) seront
/// ajoutés par ces tâches.
pub struct App {
    content: text_editor::Content,
    results: Vec<LineResult>,
    angle: AngleMode,
    /// Touche « 2nde » enfoncée : le pavé insère les fonctions secondaires.
    second: bool,
    /// Pavé replié (valeur lue de `SavedState` ; sa sauvegarde est faite
    /// par la tâche 14).
    keypad_collapsed: bool,
    history: History,
    theme_mode: Mode,
    /// Instant de la dernière modification non sauvegardée (lu par la
    /// sauvegarde automatique, tâche 14).
    dirty_since: Option<Instant>,
}

/// Messages de l'interface ; chaque tâche UI y ajoute ses variantes.
#[derive(Debug, Clone)]
pub enum Message {
    /// Action de l'éditeur (frappe, déplacement, sélection, molette…).
    Edit(text_editor::Action),
    /// Insère un texte à la position du curseur (pavé, suggestions).
    InsertText(String),
    /// Touche (rangée, colonne) du pavé.
    Key(usize, usize),
    /// Replie ou affiche le pavé.
    ToggleKeypad,
    /// Le thème clair/sombre du système a changé.
    ThemeChanged(Mode),
    /// Battement périodique (sauvegarde automatique, tâche 14).
    Tick,
}

/// Lance l'application.
pub fn run() -> iced::Result {
    let saved = match persist::default_path().map(|p| persist::load(&p)) {
        Some(Loaded::FirstLaunch(s) | Loaded::Restored(s) | Loaded::Recovered(s)) => s,
        None => SavedState::default(),
    };
    let window = window::Settings {
        size: Size::new(
            saved.window_width.max(MIN_SIZE.0),
            saved.window_height.max(MIN_SIZE.1),
        ),
        min_size: Some(Size::new(MIN_SIZE.0, MIN_SIZE.1)),
        ..window::Settings::default()
    };

    let mut app = iced::application(move || App::boot(&saved), App::update, App::view)
        .title("Jlaude")
        .default_font(UI_FONT)
        .window(window)
        .subscription(App::subscription)
        .theme(App::theme);
    for font in FONT_FILES {
        app = app.font(font);
    }
    app.run()
}

/// Type d'étape d'annulation pour une action, `None` si elle ne modifie rien.
fn edit_kind(action: &Action) -> Option<EditKind> {
    match action {
        Action::Edit(Edit::Insert(_)) => Some(EditKind::Typing),
        Action::Edit(_) => Some(EditKind::Other),
        _ => None,
    }
}

impl App {
    fn new(saved: &SavedState) -> Self {
        let mut content = text_editor::Content::with_text(&saved.lines.join("\n"));
        content.perform(Action::Move(Motion::DocumentEnd));
        let mut app = App {
            content,
            results: Vec::new(),
            angle: saved.angle,
            second: false,
            keypad_collapsed: saved.keypad_collapsed,
            history: History::new(),
            theme_mode: Mode::Light,
            dirty_since: None,
        };
        app.reevaluate();
        app
    }

    fn boot(saved: &SavedState) -> (Self, Task<Message>) {
        let tasks = Task::batch([
            system::theme().map(Message::ThemeChanged),
            operation::focus(notebook::EDITOR),
            operation::snap_to_end(notebook::NOTEBOOK_SCROLL),
        ]);
        (App::new(saved), tasks)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Edit(Action::Scroll { lines }) => {
                // L'éditeur ne défile jamais lui-même : la molette fait défiler
                // le bloc-notes entier, ce qui garde les résultats alignés.
                operation::scroll_by(
                    notebook::NOTEBOOK_SCROLL,
                    AbsoluteOffset {
                        x: 0.0,
                        y: lines as f32 * WHEEL_LINE_PX,
                    },
                )
            }
            Message::Edit(action) => {
                self.apply_edit(action);
                notebook::reveal_line(self.cursor_line())
            }
            Message::InsertText(text) => {
                self.apply_edit(Action::Edit(Edit::Paste(Arc::new(text))));
                Task::batch([
                    operation::focus(notebook::EDITOR),
                    notebook::reveal_line(self.cursor_line()),
                ])
            }
            Message::Key(row, col) => self.press_key(row, col),
            Message::ToggleKeypad => {
                self.keypad_collapsed = !self.keypad_collapsed;
                operation::focus(notebook::EDITOR)
            }
            Message::ThemeChanged(mode) => {
                self.theme_mode = mode;
                Task::none()
            }
            Message::Tick => Task::none(),
        }
    }

    /// Touche du pavé : toute modification passe par `apply_edit`.
    fn press_key(&mut self, row: usize, col: usize) -> Task<Message> {
        let (action, second) = keypad::press(row, col, self.second);
        self.second = second;
        match action {
            KeyAction::Insert(text) => return self.update(Message::InsertText(text.to_string())),
            KeyAction::NewLine => {
                // Une seule étape d'annulation : le déplacement n'en crée pas.
                self.apply_edit(Action::Move(Motion::End));
                self.apply_edit(Action::Edit(Edit::Enter));
            }
            KeyAction::Backspace => self.apply_edit(Action::Edit(Edit::Backspace)),
            KeyAction::Second => {}
        }
        Task::batch([
            operation::focus(notebook::EDITOR),
            notebook::reveal_line(self.cursor_line()),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        responsive(move |size| {
            let narrow = size.width < NARROW_BREAKPOINT;
            let pad = keypad::view(self, narrow);
            let body: Element<'_, Message> = if narrow {
                column![notebook::pane(self), pad].spacing(12).into()
            } else {
                row![notebook::pane(self), pad].spacing(12).into()
            };
            container(body)
                .padding(16)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(style::window_background)
                .into()
        })
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        system::theme_changes().map(Message::ThemeChanged)
    }

    fn theme(&self) -> Theme {
        style::theme(self.theme_mode)
    }

    /// Instantané du document pour l'historique.
    fn snapshot(&self) -> Snapshot {
        let position = self.content.cursor().position;
        Snapshot {
            text: self.content.text(),
            line: position.line,
            column: position.column,
        }
    }

    /// Applique une action de l'éditeur ; les modifications sont enregistrées
    /// dans l'historique, puis le bloc-notes est réévalué.
    fn apply_edit(&mut self, action: Action) {
        let kind = edit_kind(&action);
        let before = kind.map(|_| self.snapshot());
        self.content.perform(action);
        if let (Some(kind), Some(before)) = (kind, before) {
            let now = Instant::now();
            self.history.record(before, kind, now);
            // Un simple déplacement ne change pas les valeurs : seule la
            // cellule de la ligne du curseur change, ce que la vue recalcule.
            self.reevaluate();
            self.dirty_since = Some(now);
        }
    }

    /// Réévalue tout le bloc-notes (point unique, à optimiser plus tard).
    fn reevaluate(&mut self) {
        let lines: Vec<String> = self.content.lines().map(|l| l.text.into_owned()).collect();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        self.results = evaluate_notebook(&refs, self.angle);
    }

    fn cursor_line(&self) -> usize {
        let Position { line, .. } = self.content.cursor().position;
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(lines: &[&str]) -> App {
        let saved = SavedState {
            lines: lines.iter().map(|s| s.to_string()).collect(),
            ..SavedState::default()
        };
        App::new(&saved)
    }

    #[test]
    fn edit_kind_classifies_actions() {
        assert_eq!(
            edit_kind(&Action::Edit(Edit::Insert('1'))),
            Some(EditKind::Typing)
        );
        assert_eq!(edit_kind(&Action::Edit(Edit::Enter)), Some(EditKind::Other));
        assert_eq!(
            edit_kind(&Action::Edit(Edit::Backspace)),
            Some(EditKind::Other)
        );
        assert_eq!(edit_kind(&Action::Move(Motion::Up)), None);
        assert_eq!(edit_kind(&Action::SelectAll), None);
    }

    #[test]
    fn new_app_evaluates_lines_and_puts_cursor_at_end() {
        let app = app_with(&["1 + 1", "ans * 3", ""]);
        assert_eq!(app.results.len(), 3);
        assert_eq!(app.cursor_line(), 2);
    }

    #[test]
    fn typing_reevaluates_and_records_history() {
        let mut app = app_with(&[""]);
        for c in "2*3".chars() {
            app.apply_edit(Action::Edit(Edit::Insert(c)));
        }
        let cells = notebook::cells(&app.results, app.cursor_line());
        assert_eq!(cells, vec![notebook::Cell::Value("6".to_string())]);
        assert!(app.history.can_undo());
        assert!(app.dirty_since.is_some());
    }

    #[test]
    fn enter_splits_line_and_adds_result() {
        let mut app = app_with(&["12+3"]);
        app.apply_edit(Action::Move(Motion::DocumentStart));
        app.apply_edit(Action::Move(Motion::Right));
        app.apply_edit(Action::Move(Motion::Right));
        app.apply_edit(Action::Edit(Edit::Enter));
        assert_eq!(app.content.text(), "12\n+3");
        assert_eq!(app.results.len(), 2);
        // Retour arrière en début de ligne recolle.
        app.apply_edit(Action::Edit(Edit::Backspace));
        assert_eq!(app.content.text(), "12+3");
        assert_eq!(app.results.len(), 1);
    }

    #[test]
    fn pasting_three_lines_gives_three_results() {
        let mut app = app_with(&[""]);
        app.apply_edit(Action::Edit(Edit::Paste(Arc::new("1\n2\n3".to_string()))));
        assert_eq!(app.results.len(), 3);
        assert_eq!(app.cursor_line(), 2);
    }

    #[test]
    fn moves_are_not_recorded() {
        let mut app = app_with(&["1", "2"]);
        app.apply_edit(Action::Move(Motion::Up));
        assert!(!app.history.can_undo());
        assert!(app.dirty_since.is_none());
    }

    #[test]
    fn keypad_sin_30_then_second_asin() {
        let mut app = app_with(&[""]);
        let _ = app.update(Message::Key(1, 0));
        for (r, c) in [(6, 2), (7, 0)] {
            let _ = app.update(Message::Key(r, c));
        }
        let _ = app.update(Message::Key(1, 1));
        assert_eq!(app.content.text(), "sin(30cos(");
        let _ = app.update(Message::Key(0, 0));
        assert!(app.second);
        let _ = app.update(Message::Key(1, 2));
        assert!(!app.second);
        assert!(app.content.text().ends_with("atan("));
    }

    #[test]
    fn keypad_equals_adds_line_in_one_undo_step() {
        let mut app = app_with(&["1+1", "2"]);
        app.apply_edit(Action::Move(Motion::DocumentStart));
        let _ = app.update(Message::Key(7, 3));
        assert_eq!(
            app.content.text(),
            "1+1

2"
        );
        assert_eq!(app.cursor_line(), 1);
        let _ = app.update(Message::Key(0, 3));
        assert_eq!(
            app.content.text(),
            "1+1
2"
        );
    }

    #[test]
    fn toggle_keypad_flips_flag() {
        let mut app = app_with(&[""]);
        let _ = app.update(Message::ToggleKeypad);
        assert!(app.keypad_collapsed);
    }

    #[test]
    fn insert_text_inserts_at_cursor() {
        let mut app = app_with(&["sin"]);
        let _ = app.update(Message::InsertText("(30)".to_string()));
        assert_eq!(app.content.text(), "sin(30)");
        assert_eq!(app.results.len(), 1);
    }
}

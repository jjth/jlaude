//! Interface iced : fenêtre, thème et bloc-notes.

pub mod actions;
pub mod help;
pub mod history;
pub mod keypad;
pub mod notebook;
pub mod session;
pub mod style;
pub mod suggest;

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Modifiers};
use iced::theme::Mode;
use iced::widget::operation::{self, AbsoluteOffset};
use iced::widget::text_editor::{self, Action, Binding, Cursor, Edit, KeyPress, Motion, Position};
use iced::widget::{column, container, responsive, row, text};
use iced::{Element, Length, Size, Subscription, Task, Theme, system, window};

use crate::catalog::{self, Command, Key, KeyChord};
use crate::engine::{AngleMode, LineResult, Outcome, evaluate_notebook};
use crate::format::format_plain;
use crate::persist::{self, SavedState};
use history::{EditKind, History, Snapshot};
use keypad::KeyAction;
use style::{FONT_FILES, MIN_SIZE, NARROW_BREAKPOINT, UI_FONT};

/// Défilement, en pixels, pour une « ligne » de molette rapportée par l'éditeur
/// (une cran de molette vaut 4 lignes : 60 px, comme le `scrollable`).
const WHEEL_LINE_PX: f32 = 15.0;

/// Marge autour du contenu de la fenêtre.
const WINDOW_PADDING: f32 = 16.0;
/// Hauteur estimée (marges, en-tête, barre d'actions) à retirer de la fenêtre
/// pour obtenir la zone visible du bloc-notes ; sert à la taille d'une page.
const NOTEBOOK_CHROME_HEIGHT: f32 = 150.0;
/// Hauteur de l'invite d'aide, sous le bloc-notes.
const HINT_HEIGHT: f32 = 20.0;
/// Écart entre le bloc-notes et le pavé.
const PANE_GAP: f32 = 12.0;
/// Lignes visibles minimales du bloc-notes quand le pavé est dessous.
const MIN_NOTEBOOK_LINES: usize = 3;

/// Lignes entières visibles dans un bloc-notes de `notebook_height` pixels,
/// avec `footer` lignes d'invite ou d'avis dessous.
fn visible_lines(notebook_height: f32, footer: f32) -> usize {
    let viewport = notebook_height - NOTEBOOK_CHROME_HEIGHT - footer * HINT_HEIGHT;
    (viewport / style::LINE_HEIGHT).floor().max(0.0) as usize
}

/// Le pavé ouvert laisse-t-il au moins `MIN_NOTEBOOK_LINES` lignes au
/// bloc-notes (une ligne d'invite comprise) ? Toujours vrai en disposition
/// large, où le pavé est à côté.
fn keypad_fits(width: f32, height: f32) -> bool {
    if width >= NARROW_BREAKPOINT {
        return true;
    }
    let pad = keypad::height_for(keypad::narrow_key_height(height), false);
    visible_lines(height - pad - PANE_GAP, 1.0) >= MIN_NOTEBOOK_LINES
}

/// État de l'application.
///
/// La session (premier lancement, sauvegarde, fermeture) est dans `session`.
pub struct App {
    content: text_editor::Content,
    results: Vec<LineResult>,
    angle: AngleMode,
    /// Touche « 2nde » enfoncée : le pavé insère les fonctions secondaires.
    second: bool,
    /// Pavé replié.
    keypad_collapsed: bool,
    history: History,
    theme_mode: Mode,
    /// Instant de la dernière modification non sauvegardée (voir `session`).
    dirty_since: Option<Instant>,
    /// Plateforme macOS : raccourcis affichés avec ⌘.
    mac: bool,
    /// Ligne dont le résultat est survolé.
    hovered: Option<usize>,
    /// Suggestions d'autocomplétion en cours.
    suggest: suggest::State,
    /// Panneau d'aide ouvert (il remplace le pavé).
    help_open: bool,
    /// État persistant (aide ouverte, nombre de lancements, taille de fenêtre).
    saved: SavedState,
    /// Fichier de sauvegarde ; `None` : rien n'est écrit.
    save_path: Option<PathBuf>,
    /// Le pavé ouvert tenait-il à la dernière taille de fenêtre connue ?
    /// Quand il cesse de tenir, il se replie (une seule fois : le bouton
    /// de repli permet de le rouvrir).
    keypad_fit: bool,
    /// Premier lancement : exemples gris tant qu'il n'y a pas eu d'édition.
    first_launch: bool,
    /// Message discret d'une ligne, avec l'instant de son apparition.
    notice: Option<(String, Instant)>,
    /// Hauteur estimée de la zone visible du bloc-notes, mise à jour par la
    /// vue (pour le défilement par page et la zone cliquable sous la dernière
    /// ligne).
    viewport_height: Cell<f32>,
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
    /// Commande d'un bouton de la barre d'actions ou d'un raccourci.
    Command(Command),
    /// Clic sur le résultat de la ligne : insère sa valeur au curseur.
    ResultClicked(usize),
    /// Copie le résultat de la ligne dans le presse-papiers.
    CopyLine(usize),
    /// Survol du résultat d'une ligne.
    HoverResult(Option<usize>),
    /// Clic sous la dernière ligne : focus et curseur en fin de document.
    FocusEnd,
    /// Clic sur une cellule vide ou en erreur : curseur en fin de cette ligne.
    LineClicked(usize),
    /// Déplace la sélection de la liste de suggestions.
    SuggestionMove(i32),
    /// Choisit une suggestion (clic).
    PickSuggestion(usize),
    /// Clic sur un exemple de l'aide : insère le texte au curseur.
    HelpInsert(String),
    /// Battement périodique (sauvegarde automatique, fin des messages).
    Tick,
    /// Nouvelle taille de la fenêtre.
    Resized(Size),
    /// Demande de fermeture : sauvegarde, puis fermeture.
    CloseRequested(window::Id),
}

/// Lance l'application.
pub fn run() -> iced::Result {
    let path = persist::default_path();
    let (saved, origin) = match path.as_deref().map(persist::load) {
        Some(loaded) => session::split_loaded(loaded),
        None => (SavedState::default(), session::Origin::Restored),
    };
    let (width, height) = session::clamp_window_size(saved.window_width, saved.window_height);
    let window = window::Settings {
        size: Size::new(width, height),
        min_size: Some(Size::new(MIN_SIZE.0, MIN_SIZE.1)),
        ..window::Settings::default()
    };

    let mut app = iced::application(
        move || App::boot(saved.clone(), origin, path.clone()),
        App::update,
        App::view,
    )
    .exit_on_close_request(false)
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

/// Combinaison de touches correspondant à un appui, pour interroger le
/// catalogue des raccourcis.
fn chord(
    key: &keyboard::Key,
    physical: keyboard::key::Physical,
    modifiers: Modifiers,
    text: Option<&str>,
) -> Option<KeyChord> {
    let key = match key {
        keyboard::Key::Named(keyboard::key::Named::F1) => Key::F1,
        keyboard::Key::Named(keyboard::key::Named::Tab) => Key::Tab,
        keyboard::Key::Named(keyboard::key::Named::Escape) => Key::Escape,
        keyboard::Key::Named(keyboard::key::Named::Backspace) => Key::Backspace,
        _ if text == Some("?") => Key::Char('?'),
        other => Key::Char(other.to_latin(physical)?.to_lowercase().next()?),
    };
    Some(KeyChord {
        key,
        command: modifiers.command(),
        shift: modifiers.shift(),
    })
}

/// Raccourci d'un événement clavier que l'éditeur n'a pas traité (il n'a pas
/// le focus : clic ailleurs…). Quand l'éditeur a le focus, il capture
/// l'appui et publie lui-même la commande : pas de double déclenchement.
fn shortcut_message(event: &iced::Event, status: iced::event::Status) -> Option<Message> {
    if status == iced::event::Status::Captured {
        return None;
    }
    let iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        text,
        ..
    }) = event
    else {
        return None;
    };
    let chord = chord(key, *physical_key, *modifiers, text.as_deref())?;
    catalog::command_for(&chord).map(Message::Command)
}

/// Traduit un appui de touche : les raccourcis du catalogue passent avant le
/// comportement par défaut de l'éditeur (Ctrl+Maj+C copie le résultat, non la
/// sélection). Tab et Échap ne valent que s'il y a des suggestions.
fn key_binding(app: &App) -> impl Fn(KeyPress) -> Option<Binding<Message>> + use<> {
    let has_suggestions = app.suggest.is_open();
    let enter_accepts = app.suggest.enter_accepts();
    let page = notebook::page_lines(app.viewport_height.get());
    move |press: KeyPress| {
        if !matches!(press.status, text_editor::Status::Focused { .. }) {
            return None;
        }
        let found = chord(
            &press.key,
            press.physical_key,
            press.modifiers,
            press.text.as_deref(),
        )
        .and_then(|c| catalog::command_for(&c));
        if let Some(cmd) = found
            && (has_suggestions || !matches!(cmd, Command::AcceptSuggestion | Command::Dismiss))
        {
            return Some(Binding::Custom(Message::Command(cmd)));
        }
        // Liste ouverte : Entrée accepte, ↑ et ↓ changent la sélection. Fermée,
        // ces touches gardent le comportement de l'éditeur.
        // Les touches nommées se lisent sur `modified_key`, comme le fait
        // iced : `key` ignore Verr Num, et le 9 du pavé numérique y devient
        // PageUp (3 → PageDown, 8 → ↑, 2 → ↓).
        if has_suggestions && press.modifiers.is_empty() {
            use keyboard::key::Named;
            match press.modified_key {
                keyboard::Key::Named(Named::Enter) if enter_accepts => {
                    return Some(Binding::Custom(Message::Command(Command::AcceptSuggestion)));
                }
                keyboard::Key::Named(Named::ArrowUp) => {
                    return Some(Binding::Custom(Message::SuggestionMove(-1)));
                }
                keyboard::Key::Named(Named::ArrowDown) => {
                    return Some(Binding::Custom(Message::SuggestionMove(1)));
                }
                _ => {}
            }
        }
        // Échap ne fait pas perdre le focus à l'éditeur ; sans suggestion il
        // ne fait rien.
        if matches!(
            press.key,
            keyboard::Key::Named(keyboard::key::Named::Escape)
        ) {
            return None;
        }
        // Page précédente/suivante : l'éditeur occupe toute la hauteur du
        // document, son propre « page » irait au début ou à la fin.
        if !press.modifiers.command() && !press.modifiers.alt() {
            let direction = match press.modified_key {
                keyboard::Key::Named(keyboard::key::Named::PageUp) => Some(Motion::Up),
                keyboard::Key::Named(keyboard::key::Named::PageDown) => Some(Motion::Down),
                _ => None,
            };
            if let Some(motion) = direction {
                let step = if press.modifiers.shift() {
                    Binding::Select(motion)
                } else {
                    Binding::Move(motion)
                };
                return Some(Binding::Sequence(vec![step; page]));
            }
        }
        Binding::from_key_press(press)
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
            mac: cfg!(target_os = "macos"),
            hovered: None,
            suggest: suggest::State::default(),
            help_open: false,
            saved: saved.clone(),
            save_path: None,
            first_launch: false,
            notice: None,
            viewport_height: Cell::new(0.0),
            keypad_fit: true,
        };
        app.fit_keypad(saved.window_width, saved.window_height);
        app.reevaluate();
        app
    }

    /// Replie le pavé quand la fenêtre devient trop basse pour lui laisser
    /// la place en disposition étroite (au démarrage ou au redimensionnement).
    fn fit_keypad(&mut self, width: f32, height: f32) {
        let fits = keypad_fits(width, height);
        if self.keypad_fit && !fits {
            self.keypad_collapsed = true;
        }
        self.keypad_fit = fits;
    }

    fn boot(
        saved: SavedState,
        origin: session::Origin,
        path: Option<PathBuf>,
    ) -> (Self, Task<Message>) {
        let tasks = Task::batch([
            system::theme().map(Message::ThemeChanged),
            operation::focus(notebook::EDITOR),
            operation::snap_to_end(notebook::NOTEBOOK_SCROLL),
        ]);
        (App::start(saved, origin, path, Instant::now()), tasks)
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
                let refresh = suggest::refreshes(&action, self.suggest.is_open());
                self.apply_edit(action);
                if refresh {
                    self.refresh_suggestions();
                } else {
                    self.suggest.clear();
                }
                notebook::reveal_line(
                    self.cursor_line() + suggest::overlay_lines(suggest::overlay_rows(self)),
                )
            }
            Message::InsertText(text) => {
                self.suggest.clear();
                self.apply_edit(Action::Edit(Edit::Paste(Arc::new(text))));
                Task::batch([
                    operation::focus(notebook::EDITOR),
                    notebook::reveal_line(self.cursor_line()),
                ])
            }
            Message::Key(row, col) => self.press_key(row, col),
            Message::ToggleKeypad => {
                self.keypad_collapsed = !self.keypad_collapsed;
                self.mark_dirty(Instant::now());
                operation::focus(notebook::EDITOR)
            }
            Message::ThemeChanged(mode) => {
                self.theme_mode = mode;
                Task::none()
            }
            Message::Command(cmd) => self.run_command(cmd),
            Message::ResultClicked(line) => match self.result_text(line) {
                Some(value) => self.update(Message::InsertText(value)),
                None => Task::none(),
            },
            Message::CopyLine(line) => match self.result_text(line) {
                Some(value) => Task::batch([
                    iced::clipboard::write(value),
                    operation::focus(notebook::EDITOR),
                ]),
                None => Task::none(),
            },
            Message::HoverResult(line) => {
                self.hovered = line;
                Task::none()
            }
            Message::LineClicked(line) => {
                if let Some(len) = self.content.line(line).map(|l| l.text.len()) {
                    self.content.move_to(Cursor {
                        position: Position { line, column: len },
                        selection: None,
                    });
                    self.suggest.clear();
                }
                operation::focus(notebook::EDITOR)
            }
            Message::FocusEnd => {
                self.apply_edit(Action::Move(Motion::DocumentEnd));
                Task::batch([
                    operation::focus(notebook::EDITOR),
                    notebook::reveal_line(self.cursor_line()),
                ])
            }
            Message::SuggestionMove(delta) => {
                self.suggest.step(delta);
                Task::none()
            }
            Message::PickSuggestion(index) => {
                self.suggest.selected = index;
                self.run_command(Command::AcceptSuggestion)
            }
            Message::HelpInsert(text) => self.update(Message::InsertText(text)),
            Message::Tick => {
                self.tick(Instant::now());
                Task::none()
            }
            Message::Resized(size) => {
                self.fit_keypad(size.width, size.height);
                self.resized(size, Instant::now());
                Task::none()
            }
            Message::CloseRequested(id) => {
                self.save_on_close(Instant::now());
                window::close(id)
            }
        }
    }

    /// Exécute une commande (bouton ou raccourci), puis rend le focus à l'éditeur.
    fn run_command(&mut self, cmd: Command) -> Task<Message> {
        let mut tasks = vec![operation::focus(notebook::EDITOR)];
        match cmd {
            Command::AcceptSuggestion => self.accept_suggestion(),
            Command::Dismiss => {
                // Échap ferme d'abord la liste, puis l'aide.
                if self.suggest.is_open() {
                    self.suggest.clear();
                } else {
                    self.help_open = false;
                }
            }
            Command::ToggleHelp => {
                self.help_open = !self.help_open;
                self.saved.help_opened = true;
                self.mark_dirty(Instant::now());
            }
            _ => self.suggest.clear(),
        }
        match cmd {
            Command::Undo => {
                let current = self.snapshot();
                if let Some(previous) = self.history.undo(current) {
                    self.restore(previous);
                }
            }
            Command::Redo => {
                let current = self.snapshot();
                if let Some(next) = self.history.redo(current) {
                    self.restore(next);
                }
            }
            Command::ToggleAngle => {
                self.angle = match self.angle {
                    AngleMode::Deg => AngleMode::Rad,
                    AngleMode::Rad => AngleMode::Deg,
                };
                self.reevaluate();
                self.mark_dirty(Instant::now());
            }
            Command::CopyResult => {
                if let Some(value) = self.result_text(self.cursor_line()) {
                    tasks.push(iced::clipboard::write(value));
                }
            }
            Command::ClearNotebook => {
                // Passe par `apply_edit` : l'effacement s'annule d'un coup.
                self.apply_edit(Action::SelectAll);
                self.apply_edit(Action::Edit(Edit::Backspace));
            }
            Command::ToggleHelp | Command::AcceptSuggestion | Command::Dismiss => {}
        }
        tasks.push(notebook::reveal_line(self.cursor_line()));
        Task::batch(tasks)
    }

    /// Remplace le document par un instantané de l'historique.
    fn restore(&mut self, snapshot: Snapshot) {
        self.content = text_editor::Content::with_text(&snapshot.text);
        self.content.move_to(Cursor {
            position: Position {
                line: snapshot.line,
                column: snapshot.column,
            },
            selection: None,
        });
        self.reevaluate();
        self.mark_dirty(Instant::now());
    }

    /// Texte brut (`format_plain`) du résultat de la ligne, s'il y en a un.
    fn result_text(&self, line: usize) -> Option<String> {
        match &self.results.get(line)?.outcome {
            Outcome::Value(n) => Some(format_plain(n)),
            _ => None,
        }
    }

    /// Touche du pavé : toute modification passe par `apply_edit`.
    fn press_key(&mut self, row: usize, col: usize) -> Task<Message> {
        let (action, second) = keypad::press(row, col, self.second);
        self.second = second;
        match action {
            KeyAction::Insert(text) => {
                let position = self.content.cursor().position;
                let before = self.content.line(position.line).map_or(String::new(), |l| {
                    let end = position.column.min(l.text.len());
                    l.text.get(..end).unwrap_or_default().to_string()
                });
                let text = keypad::insertion(&before, text).into_owned();
                return self.update(Message::InsertText(text));
            }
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
            let key_height = if narrow {
                keypad::narrow_key_height(size.height)
            } else {
                keypad::KEY_HEIGHT_WIDE
            };
            let pad = if self.help_open {
                help::view(self, narrow)
            } else {
                keypad::view(self, narrow, key_height)
            };
            let pad_height = if self.help_open {
                help::NARROW_HEIGHT
            } else {
                keypad::height_for(key_height, self.keypad_collapsed)
            };
            let inner = size.width - 2.0 * WINDOW_PADDING;
            let (notebook_width, notebook_height) = if narrow {
                (inner, size.height - pad_height - PANE_GAP)
            } else {
                (inner - keypad::WIDTH - PANE_GAP, size.height)
            };
            let hint = help::hint_visible(&self.saved);
            let footer = f32::from(hint) + f32::from(self.notice.is_some());
            self.viewport_height
                .set(notebook_height - NOTEBOOK_CHROME_HEIGHT - footer * HINT_HEIGHT);
            let mut left = column![
                actions::header(self),
                actions::bar(self, notebook_width),
                notebook::pane(self)
            ]
            .spacing(8)
            .width(Length::Fill);
            if hint {
                left = left.push(text(help::HINT).font(UI_FONT).size(12.0).style(
                    |theme: &Theme| text::Style {
                        color: Some(style::colors_of(theme).muted),
                    },
                ));
            }
            if let Some(notice) = self.notice_text() {
                left = left.push(
                    text(notice)
                        .font(UI_FONT)
                        .size(12.0)
                        .style(|theme: &Theme| text::Style {
                            color: Some(style::colors_of(theme).muted),
                        }),
                );
            }
            let body: Element<'_, Message> = if narrow {
                column![left, pad].spacing(PANE_GAP).into()
            } else {
                row![left, pad].spacing(PANE_GAP).into()
            };
            container(body)
                .padding(WINDOW_PADDING)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(style::window_background)
                .into()
        })
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            system::theme_changes().map(Message::ThemeChanged),
            iced::event::listen_with(|event, status, _window| shortcut_message(&event, status)),
            iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick),
            window::resize_events().map(|(_, size)| Message::Resized(size)),
            window::close_requests().map(Message::CloseRequested),
        ])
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
            // Retour arrière en début de document, Suppr en fin, collage
            // vide… : texte inchangé, donc ni étape d'annulation, ni calcul.
            if self.content.text() == before.text {
                return;
            }
            let now = Instant::now();
            self.history.record(before, kind, now);
            // Un simple déplacement ne change pas les valeurs : seule la
            // cellule de la ligne du curseur change, ce que la vue recalcule.
            self.reevaluate();
            self.first_launch = false;
            self.mark_dirty(now);
        }
    }

    /// Réévalue tout le bloc-notes (point unique, à optimiser plus tard).
    fn reevaluate(&mut self) {
        let lines: Vec<String> = self.content.lines().map(|l| l.text.into_owned()).collect();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        self.results = evaluate_notebook(&refs, self.angle);
        // La sortie du survol n'est pas signalée si la cellule disparaît.
        if self
            .hovered
            .is_some_and(|line| self.result_text(line).is_none())
        {
            self.hovered = None;
        }
    }

    fn cursor_line(&self) -> usize {
        let Position { line, .. } = self.content.cursor().position;
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::{Code, Named, Physical};

    fn character(c: &str) -> keyboard::Key {
        keyboard::Key::Character(c.into())
    }

    /// Sur macOS, les raccourcis passent par ⌘ : Ctrl seul ne compte pas
    /// comme la touche de commande. Ailleurs, c'est Ctrl.
    #[test]
    fn command_modifier_follows_the_platform() {
        let ctrl = chord(
            &character("z"),
            Physical::Code(Code::KeyZ),
            Modifiers::CTRL,
            None,
        );
        assert_eq!(ctrl.map(|c| c.command), Some(!cfg!(target_os = "macos")));
        let logo = chord(
            &character("z"),
            Physical::Code(Code::KeyZ),
            Modifiers::LOGO,
            None,
        );
        assert_eq!(logo.map(|c| c.command), Some(cfg!(target_os = "macos")));
    }

    #[test]
    fn chord_from_keypress() {
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        assert_eq!(
            chord(&character("z"), Physical::Code(Code::KeyZ), cmd_shift, None),
            Some(KeyChord {
                key: Key::Char('z'),
                command: true,
                shift: true
            })
        );
        assert_eq!(
            chord(
                &keyboard::Key::Named(Named::F1),
                Physical::Code(Code::F1),
                Modifiers::empty(),
                None
            ),
            Some(KeyChord {
                key: Key::F1,
                command: false,
                shift: false
            })
        );
        assert_eq!(
            chord(
                &character("?"),
                Physical::Code(Code::Comma),
                Modifiers::SHIFT,
                Some("?")
            )
            .map(|c| c.key),
            Some(Key::Char('?'))
        );
        // Disposition non latine : la touche physique donne la lettre.
        assert_eq!(
            chord(
                &character("я"),
                Physical::Code(Code::KeyZ),
                Modifiers::COMMAND,
                None
            )
            .map(|c| c.key),
            Some(Key::Char('z'))
        );
        assert_eq!(
            chord(
                &keyboard::Key::Named(Named::ArrowUp),
                Physical::Code(Code::ArrowUp),
                Modifiers::empty(),
                None
            ),
            None
        );
    }

    fn app_with(lines: &[&str]) -> App {
        let saved = SavedState {
            lines: lines.iter().map(|s| s.to_string()).collect(),
            ..SavedState::default()
        };
        App::new(&saved)
    }

    /// Lignes visibles du bloc-notes, pavé dessous, pour une fenêtre étroite.
    fn narrow_lines(width: f32, height: f32, collapsed: bool) -> usize {
        assert!(width < NARROW_BREAKPOINT);
        let pad = keypad::height_for(keypad::narrow_key_height(height), collapsed);
        visible_lines(height - pad - PANE_GAP, 1.0)
    }

    #[test]
    fn narrow_layout_keeps_three_notebook_lines() {
        // 360 × 480 : même à 26 px par touche, le pavé ne tient pas ; il
        // démarre replié et le bloc-notes a la place.
        assert!(!keypad_fits(360.0, 480.0));
        assert!(narrow_lines(360.0, 480.0, true) >= MIN_NOTEBOOK_LINES);
        // 639 × 560 : pavé ouvert, touches réduites, au moins 3 lignes.
        assert!(keypad_fits(639.0, 560.0));
        assert!(narrow_lines(639.0, 560.0, false) >= MIN_NOTEBOOK_LINES);
        // 640 × 560 : disposition large, pavé à côté.
        assert!(keypad_fits(640.0, 560.0));
        assert!(visible_lines(560.0, 1.0) >= MIN_NOTEBOOK_LINES);
        // Grande fenêtre étroite : touches normales.
        assert!(keypad_fits(500.0, 900.0));
    }

    #[test]
    fn small_narrow_window_starts_with_keypad_collapsed() {
        let saved = SavedState {
            window_width: 360.0,
            window_height: 480.0,
            ..SavedState::default()
        };
        let mut app = App::new(&saved);
        assert!(app.keypad_collapsed);
        // Le bouton de repli le rouvre, et un redimensionnement sans
        // changement de régime ne le referme pas.
        let _ = app.update(Message::ToggleKeypad);
        assert!(!app.keypad_collapsed);
        let _ = app.update(Message::Resized(Size::new(370.0, 490.0)));
        assert!(!app.keypad_collapsed);
        // Fenêtre agrandie puis de nouveau trop basse : replié.
        let _ = app.update(Message::Resized(Size::new(500.0, 900.0)));
        let _ = app.update(Message::Resized(Size::new(500.0, 480.0)));
        assert!(app.keypad_collapsed);
        // Fenêtre par défaut : le pavé reste ouvert.
        assert!(!App::new(&SavedState::default()).keypad_collapsed);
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
    fn keypad_sin_30_then_second_sin_gives_asin() {
        let mut app = app_with(&[""]);
        // sin, 3, 0, )
        for (r, c) in [(1, 0), (6, 2), (7, 0), (3, 1)] {
            let _ = app.update(Message::Key(r, c));
        }
        assert_eq!(app.content.text(), "sin(30)");
        // 2nde puis sin
        let _ = app.update(Message::Key(0, 0));
        assert!(app.second);
        let _ = app.update(Message::Key(1, 0));
        assert!(!app.second);
        assert_eq!(app.content.text(), "sin(30)asin(");
    }

    #[test]
    fn keypad_name_after_variable_gets_a_space_and_pi_is_a_symbol() {
        let mut app = app_with(&["x = 2", "x"]);
        // π, puis sin, 3, 0, )
        for (r, c) in [(1, 3), (1, 0), (6, 2), (7, 0), (3, 1)] {
            let _ = app.update(Message::Key(r, c));
        }
        assert_eq!(app.content.text(), "x = 2\nxπ sin(30)");
        assert!(matches!(app.results[1].outcome, Outcome::Value(_)));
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

    fn type_text(app: &mut App, text: &str) {
        for c in text.chars() {
            app.apply_edit(Action::Edit(Edit::Insert(c)));
        }
    }

    #[test]
    fn undo_restores_text_and_cursor_then_redo() {
        let mut app = app_with(&["1+1", ""]);
        type_text(&mut app, "2*3");
        assert_eq!(app.content.text(), "1+1\n2*3");
        let _ = app.update(Message::Command(Command::Undo));
        assert_eq!(app.content.text(), "1+1\n");
        let cursor = app.content.cursor();
        assert_eq!((cursor.position.line, cursor.position.column), (1, 0));
        assert_eq!(app.results.len(), 2);
        assert!(app.history.can_redo());
        let _ = app.update(Message::Command(Command::Redo));
        assert_eq!(app.content.text(), "1+1\n2*3");
        let cursor = app.content.cursor();
        assert_eq!((cursor.position.line, cursor.position.column), (1, 3));
        assert!(!app.history.can_redo());
    }

    #[test]
    fn typing_burst_is_one_undo_step() {
        let mut app = app_with(&[""]);
        type_text(&mut app, "12345");
        let _ = app.update(Message::Command(Command::Undo));
        assert_eq!(app.content.text(), "");
        assert!(!app.history.can_undo());
    }

    #[test]
    fn clear_notebook_then_undo_restores() {
        let mut app = app_with(&["1+1", "2*3", "ans"]);
        let _ = app.update(Message::Command(Command::ClearNotebook));
        assert_eq!(app.content.text(), "");
        assert_eq!(app.results.len(), 1);
        let _ = app.update(Message::Command(Command::Undo));
        assert_eq!(app.content.text(), "1+1\n2*3\nans");
        assert_eq!(app.results.len(), 3);
    }

    #[test]
    fn result_click_inserts_plain_value_at_cursor() {
        let mut app = app_with(&["1234567,89 * 1", "x"]);
        app.apply_edit(Action::Move(Motion::Down));
        app.apply_edit(Action::Move(Motion::End));
        let _ = app.update(Message::ResultClicked(0));
        assert_eq!(app.content.text(), "1234567,89 * 1\nx1234567,89");
        let _ = app.update(Message::ResultClicked(5));
        assert_eq!(app.content.text(), "1234567,89 * 1\nx1234567,89");
    }

    #[test]
    fn blank_or_error_cell_click_moves_cursor_to_that_line_only() {
        use notebook::{Cell, click_message};
        assert!(matches!(
            click_message(&Cell::Value("1".into()), 2),
            Message::ResultClicked(2)
        ));
        for cell in [
            Cell::Blank,
            Cell::Prompt,
            Cell::Ghost("1".into()),
            Cell::Error {
                short: "e".into(),
                full: "e".into(),
            },
        ] {
            assert!(matches!(click_message(&cell, 1), Message::LineClicked(1)));
        }
        let mut app = app_with(&["1/0", "", "2", "x"]);
        let text = app.content.text();
        let _ = app.update(Message::LineClicked(0));
        assert_eq!(
            app.content.cursor().position,
            Position { line: 0, column: 3 }
        );
        let _ = app.update(Message::LineClicked(1));
        assert_eq!(
            app.content.cursor().position,
            Position { line: 1, column: 0 }
        );
        // Ligne inexistante : rien ne bouge ; le texte n'a jamais changé.
        let _ = app.update(Message::LineClicked(9));
        assert_eq!(app.content.cursor().position.line, 1);
        assert_eq!(app.content.text(), text);
        assert!(!app.history.can_undo());
    }

    #[test]
    fn result_text_is_plain_for_values_only() {
        let app = app_with(&["12 * (3 + 4)", "1/0", ""]);
        assert_eq!(app.result_text(0), Some("84".to_string()));
        assert_eq!(app.result_text(1), None);
        assert_eq!(app.result_text(2), None);
    }

    #[test]
    fn noop_edits_record_nothing() {
        let mut app = app_with(&["12"]);
        app.apply_edit(Action::Move(Motion::DocumentStart));
        app.apply_edit(Action::Edit(Edit::Backspace));
        app.apply_edit(Action::Move(Motion::DocumentEnd));
        app.apply_edit(Action::Edit(Edit::Delete));
        app.apply_edit(Action::Edit(Edit::Paste(Arc::new(String::new()))));
        assert!(!app.history.can_undo());
        assert!(app.dirty_since.is_none());
        assert_eq!(app.content.text(), "12");
    }

    #[test]
    fn toggle_angle_changes_results() {
        let mut app = app_with(&["sin(90)"]);
        let before = app.result_text(0);
        let _ = app.update(Message::Command(Command::ToggleAngle));
        assert_eq!(app.angle, AngleMode::Rad);
        assert_ne!(app.result_text(0), before);
        let _ = app.update(Message::Command(Command::ToggleAngle));
        assert_eq!(app.angle, AngleMode::Deg);
        assert_eq!(app.result_text(0), before);
    }

    #[test]
    fn button_enabled_states_follow_state() {
        let mut app = app_with(&["1+1"]);
        assert!(!actions::enabled(&app, Command::Undo));
        assert!(actions::enabled(&app, Command::CopyResult));
        assert!(actions::enabled(&app, Command::ClearNotebook));
        type_text(&mut app, "5");
        assert!(actions::enabled(&app, Command::Undo));
        assert!(!actions::enabled(&app, Command::Redo));
        let _ = app.update(Message::Command(Command::ClearNotebook));
        assert!(!actions::enabled(&app, Command::ClearNotebook));
        assert!(!actions::enabled(&app, Command::CopyResult));
    }

    #[test]
    fn focus_end_moves_cursor_to_end() {
        let mut app = app_with(&["1", "2", "3"]);
        app.apply_edit(Action::Move(Motion::DocumentStart));
        let _ = app.update(Message::FocusEnd);
        assert_eq!(app.cursor_line(), 2);
        assert!(!app.history.can_undo());
    }

    #[test]
    fn hover_tracks_line() {
        let mut app = app_with(&["1"]);
        let _ = app.update(Message::HoverResult(Some(0)));
        assert_eq!(app.hovered, Some(0));
        let _ = app.update(Message::HoverResult(None));
        assert_eq!(app.hovered, None);
    }

    fn press(
        key: keyboard::Key,
        physical: Physical,
        modifiers: Modifiers,
        text: Option<&str>,
    ) -> KeyPress {
        KeyPress {
            modified_key: key.clone(),
            key,
            physical_key: physical,
            modifiers,
            text: text.map(Into::into),
            status: text_editor::Status::Focused { is_hovered: false },
        }
    }

    #[test]
    fn key_binding_maps_cmd_shift_c_to_copy_result() {
        let app = app_with(&["1+1"]);
        let binding = key_binding(&app)(press(
            character("c"),
            Physical::Code(Code::KeyC),
            Modifiers::COMMAND | Modifiers::SHIFT,
            None,
        ));
        assert!(matches!(
            binding,
            Some(Binding::Custom(Message::Command(Command::CopyResult)))
        ));
    }

    /// Pavé numérique, Verr Num actif : winit donne la touche « sans
    /// modificateurs » (PageUp pour 9, PageDown pour 3, ↑ pour 8…) dans `key`
    /// et le chiffre dans `modified_key`.
    fn numpad_press(unmodified: Named, digit: &str, code: Code) -> KeyPress {
        KeyPress {
            key: keyboard::Key::Named(unmodified),
            modified_key: character(digit),
            physical_key: Physical::Code(code),
            modifiers: Modifiers::empty(),
            text: Some(digit.into()),
            status: text_editor::Status::Focused { is_hovered: false },
        }
    }

    #[test]
    fn numpad_digits_with_numlock_are_inserted() {
        let app = app_with(&["1+1"]);
        for (named, digit, code) in [
            (Named::PageUp, "9", Code::Numpad9),
            (Named::PageDown, "3", Code::Numpad3),
            (Named::ArrowUp, "8", Code::Numpad8),
            (Named::ArrowDown, "2", Code::Numpad2),
        ] {
            let binding = key_binding(&app)(numpad_press(named, digit, code));
            assert!(
                matches!(binding, Some(Binding::Insert(c)) if c.to_string() == digit),
                "pavé numérique {digit}"
            );
        }
    }

    #[test]
    fn numpad_digits_with_numlock_are_inserted_while_suggestions_open() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "s");
        assert!(app.suggest.is_open());
        for (named, digit, code) in [
            (Named::ArrowUp, "8", Code::Numpad8),
            (Named::ArrowDown, "2", Code::Numpad2),
        ] {
            let binding = key_binding(&app)(numpad_press(named, digit, code));
            assert!(
                matches!(binding, Some(Binding::Insert(c)) if c.to_string() == digit),
                "pavé numérique {digit}"
            );
        }
    }

    #[test]
    fn real_page_keys_still_move_by_page() {
        let app = app_with(&["1+1"]);
        let binding = key_binding(&app)(KeyPress {
            key: keyboard::Key::Named(Named::PageDown),
            modified_key: keyboard::Key::Named(Named::PageDown),
            physical_key: Physical::Code(Code::PageDown),
            modifiers: Modifiers::empty(),
            text: None,
            status: text_editor::Status::Focused { is_hovered: false },
        });
        assert!(matches!(binding, Some(Binding::Sequence(_))));
    }

    #[test]
    fn key_binding_escape_does_not_unfocus_without_suggestions() {
        let app = app_with(&["1+1"]);
        let binding = key_binding(&app)(press(
            keyboard::Key::Named(Named::Escape),
            Physical::Code(Code::Escape),
            Modifiers::empty(),
            None,
        ));
        assert!(binding.is_none());
    }

    #[test]
    fn shortcut_message_handles_uncaptured_key_presses_only() {
        use iced::event::Status;
        let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: character("z"),
            modified_key: character("z"),
            physical_key: Physical::Code(Code::KeyZ),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::COMMAND,
            text: None,
            repeat: false,
        });
        assert!(matches!(
            shortcut_message(&event, Status::Ignored),
            Some(Message::Command(Command::Undo))
        ));
        assert!(shortcut_message(&event, Status::Captured).is_none());
        let other = iced::Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::CTRL));
        assert!(shortcut_message(&other, Status::Ignored).is_none());
    }

    #[test]
    fn stale_hover_is_cleared_when_value_disappears() {
        let mut app = app_with(&["1+1", "2*3"]);
        let _ = app.update(Message::HoverResult(Some(1)));
        app.apply_edit(Action::SelectAll);
        app.apply_edit(Action::Edit(Edit::Backspace));
        assert_eq!(app.hovered, None);
        // Après annulation, la valeur revient mais pas le survol.
        let _ = app.update(Message::Command(Command::Undo));
        assert_eq!(app.hovered, None);
        // Survol conservé tant que la ligne a une valeur.
        let _ = app.update(Message::HoverResult(Some(0)));
        type_text(&mut app, "1");
        assert_eq!(app.hovered, Some(0));
    }

    fn type_str(app: &mut App, text: &str) {
        for c in text.chars() {
            let _ = app.update(Message::Edit(Action::Edit(Edit::Insert(c))));
        }
    }

    fn labels(app: &App) -> Vec<String> {
        app.suggest.items.iter().map(|s| s.label.clone()).collect()
    }

    #[test]
    fn typing_letters_opens_suggestions_with_sin_first() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "s");
        assert!(!app.suggest.items.is_empty());
        type_str(&mut app, "i");
        let l = labels(&app);
        assert_eq!(l[0], "sin(x)");
        assert!(l.contains(&"sinh(x)".to_string()));
    }

    #[test]
    fn tab_replaces_partial_word() {
        let mut app = app_with(&["1+"]);
        type_str(&mut app, "si");
        let _ = app.update(Message::Command(Command::AcceptSuggestion));
        assert_eq!(app.content.text(), "1+sin(");
        assert!(app.suggest.items.is_empty());
        // Un seul pas d'annulation pour l'acceptation.
        let _ = app.update(Message::Command(Command::Undo));
        assert_eq!(app.content.text(), "1+si");
    }

    #[test]
    fn selection_moves_and_pick_chooses() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "si");
        let _ = app.update(Message::SuggestionMove(1));
        assert_eq!(app.suggest.selected, 1);
        let _ = app.update(Message::SuggestionMove(-1));
        let _ = app.update(Message::SuggestionMove(-1));
        assert_eq!(app.suggest.selected, app.suggest.items.len() - 1);
        let _ = app.update(Message::PickSuggestion(1));
        assert_eq!(app.content.text(), "sinh(");
    }

    #[test]
    fn escape_closes_suggestions_but_not_text() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "si");
        let _ = app.update(Message::Command(Command::Dismiss));
        assert!(app.suggest.items.is_empty());
        assert_eq!(app.content.text(), "si");
    }

    #[test]
    fn cursor_move_or_non_letter_closes_suggestions() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "si");
        let _ = app.update(Message::Edit(Action::Move(Motion::Left)));
        assert!(app.suggest.items.is_empty());
        type_str(&mut app, " s");
        assert!(!app.suggest.items.is_empty());
        type_str(&mut app, "+");
        assert!(app.suggest.items.is_empty());
    }

    #[test]
    fn accept_and_dismiss_without_suggestions_are_noops() {
        let mut app = app_with(&["1+1"]);
        let _ = app.update(Message::Command(Command::AcceptSuggestion));
        let _ = app.update(Message::Command(Command::Dismiss));
        assert_eq!(app.content.text(), "1+1");
        assert!(!app.history.can_undo());
    }

    #[test]
    fn variables_are_suggested() {
        let mut app = app_with(&["tva = 0,2", ""]);
        app.apply_edit(Action::Move(Motion::DocumentEnd));
        type_str(&mut app, "tv");
        assert_eq!(labels(&app), vec!["tva".to_string()]);
    }

    #[test]
    fn help_toggles_and_sets_opened_flag() {
        let mut app = app_with(&[""]);
        assert!(!app.help_open);
        assert!(help::hint_visible(&app.saved));
        let _ = app.update(Message::Command(Command::ToggleHelp));
        assert!(app.help_open);
        assert!(app.saved.help_opened);
        assert!(!help::hint_visible(&app.saved));
        let _ = app.update(Message::Command(Command::ToggleHelp));
        assert!(!app.help_open);
        assert!(app.saved.help_opened);
    }

    #[test]
    fn escape_closes_help() {
        let mut app = app_with(&[""]);
        let _ = app.update(Message::Command(Command::ToggleHelp));
        let _ = app.update(Message::Command(Command::Dismiss));
        assert!(!app.help_open);
    }

    #[test]
    fn help_insert_inserts_at_cursor() {
        let mut app = app_with(&["1+"]);
        let _ = app.update(Message::HelpInsert("sin(30)".to_string()));
        assert_eq!(app.content.text(), "1+sin(30)");
    }

    #[test]
    fn enter_with_closed_list_still_splits_line() {
        let mut app = app_with(&["12+3"]);
        app.apply_edit(Action::Move(Motion::DocumentStart));
        app.apply_edit(Action::Move(Motion::Right));
        let _ = app.update(Message::Edit(Action::Edit(Edit::Enter)));
        assert_eq!(app.content.text(), "1\n2+3");
    }

    #[test]
    fn key_binding_routes_keys_only_while_list_is_open() {
        let mut app = app_with(&[""]);
        let enter = || {
            press(
                keyboard::Key::Named(Named::Enter),
                Physical::Code(Code::Enter),
                Modifiers::empty(),
                None,
            )
        };
        let down = || {
            press(
                keyboard::Key::Named(Named::ArrowDown),
                Physical::Code(Code::ArrowDown),
                Modifiers::empty(),
                None,
            )
        };
        assert!(!matches!(
            key_binding(&app)(enter()),
            Some(Binding::Custom(_))
        ));
        assert!(!matches!(
            key_binding(&app)(down()),
            Some(Binding::Custom(_))
        ));
        type_str(&mut app, "si");
        assert!(matches!(
            key_binding(&app)(enter()),
            Some(Binding::Custom(Message::Command(Command::AcceptSuggestion)))
        ));
        assert!(matches!(
            key_binding(&app)(down()),
            Some(Binding::Custom(Message::SuggestionMove(1)))
        ));
    }

    #[test]
    fn enter_after_complete_name_splits_line() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "2*pi");
        assert!(app.suggest.is_open());
        let enter = press(
            keyboard::Key::Named(Named::Enter),
            Physical::Code(Code::Enter),
            Modifiers::empty(),
            None,
        );
        assert!(!matches!(
            key_binding(&app)(enter),
            Some(Binding::Custom(_))
        ));
        let _ = app.update(Message::Edit(Action::Edit(Edit::Enter)));
        assert_eq!(app.content.text(), "2*pi\n");
        assert!(app.suggest.items.is_empty());
    }

    #[test]
    fn enter_after_one_letter_variable_splits_line() {
        let mut app = app_with(&["a = 2", ""]);
        type_str(&mut app, "prix * a");
        assert!(app.suggest.is_open());
        assert_eq!(labels(&app)[0], "a");
        let enter = press(
            keyboard::Key::Named(Named::Enter),
            Physical::Code(Code::Enter),
            Modifiers::empty(),
            None,
        );
        assert!(!matches!(
            key_binding(&app)(enter),
            Some(Binding::Custom(_))
        ));
        let _ = app.update(Message::Edit(Action::Edit(Edit::Enter)));
        assert_eq!(app.content.text(), "a = 2\nprix * a\n");
    }

    #[test]
    fn overlay_rows_counts_list_hint_or_nothing() {
        let mut app = app_with(&[""]);
        assert_eq!(suggest::overlay_rows(&app), 0);
        type_str(&mut app, "si");
        assert_eq!(suggest::overlay_rows(&app), app.suggest.items.len());
        type_str(&mut app, "n(");
        assert!(!app.suggest.is_open());
        assert_eq!(suggest::overlay_rows(&app), 1);
    }

    #[test]
    fn syntax_hint_inside_function_call() {
        let mut app = app_with(&[""]);
        type_str(&mut app, "round(3,1; ");
        assert_eq!(app.syntax_hint(), Some("round(x; décimales)"));
        type_str(&mut app, "2)");
        assert_eq!(app.syntax_hint(), None);
    }
}

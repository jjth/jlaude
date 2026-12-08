//! Session : premier lancement, sauvegarde automatique et fermeture.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::Size;

use super::App;
use super::style::MIN_SIZE;
use crate::engine::{Outcome, evaluate_notebook};
use crate::format::format_display;
use crate::persist::{self, Loaded, SavedState};

/// Texte d'exemple (placeholder de l'éditeur) du premier lancement.
pub const EXAMPLES: &str = "12 * (3 + 4)\ntva = 0,2\n100 * (1 + tva)";
/// Nombre de lignes des exemples.
pub const EXAMPLE_LINES: usize = 3;
/// Délai sans modification avant l'écriture du fichier.
const SAVE_DELAY: Duration = Duration::from_millis(300);
/// Durée d'affichage du message discret.
const NOTICE_DURATION: Duration = Duration::from_secs(5);
/// Taille de fenêtre par défaut (valeur de repli).
const DEFAULT_SIZE: (f32, f32) = (900.0, 560.0);
/// Taille maximale restaurée pour chaque dimension.
pub const MAX_SIZE: f32 = 10_000.0;

/// Message affiché quand le fichier précédent était illisible.
const RECOVERED_NOTICE: &str =
    "Le bloc-notes précédent était illisible ; une copie a été gardée (notebook.toml.bak)";

/// Origine de l'état au démarrage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    First,
    Restored,
    Recovered,
}

/// Sépare un résultat de chargement en état et origine.
pub fn split_loaded(loaded: Loaded) -> (SavedState, Origin) {
    match loaded {
        Loaded::FirstLaunch(s) => (s, Origin::First),
        Loaded::Restored(s) => (s, Origin::Restored),
        Loaded::Recovered(s) => (s, Origin::Recovered),
    }
}

/// Ramène une taille de fenêtre lue du fichier à une valeur utilisable :
/// non finie → taille par défaut ; sinon entre `MIN_SIZE` et `MAX_SIZE`.
pub fn clamp_window_size(width: f32, height: f32) -> (f32, f32) {
    let fix = |v: f32, default: f32, min: f32| {
        if v.is_finite() {
            v.clamp(min, MAX_SIZE)
        } else {
            default
        }
    };
    (
        fix(width, DEFAULT_SIZE.0, MIN_SIZE.0),
        fix(height, DEFAULT_SIZE.1, MIN_SIZE.1),
    )
}

impl App {
    /// Crée l'application au démarrage : compte le lancement et applique
    /// l'origine de l'état.
    pub fn start(
        mut saved: SavedState,
        origin: Origin,
        save_path: Option<PathBuf>,
        now: Instant,
    ) -> App {
        saved.launch_count = saved.launch_count.saturating_add(1);
        let mut app = App::new(&saved);
        app.save_path = save_path;
        match origin {
            Origin::First => app.first_launch = true,
            Origin::Restored => {}
            Origin::Recovered => app.notice = Some((RECOVERED_NOTICE.to_string(), now)),
        }
        app
    }

    /// Note une modification à sauvegarder.
    pub fn mark_dirty(&mut self, now: Instant) {
        self.dirty_since = Some(now);
    }

    /// Valeurs (grises) des trois lignes d'exemple, jamais sauvegardées.
    pub fn example_values(&self) -> Vec<String> {
        let lines: Vec<&str> = EXAMPLES.lines().collect();
        evaluate_notebook(&lines, self.angle)
            .iter()
            .map(|r| match &r.outcome {
                Outcome::Value(n) => format_display(n),
                _ => String::new(),
            })
            .collect()
    }

    /// Message discret courant, s'il y en a un.
    pub fn notice_text(&self) -> Option<&str> {
        self.notice.as_ref().map(|(text, _)| text.as_str())
    }

    /// État à écrire : les exemples n'en font jamais partie (ils ne sont pas
    /// dans l'éditeur).
    fn state_to_save(&self) -> SavedState {
        SavedState {
            lines: self.content.lines().map(|l| l.text.into_owned()).collect(),
            angle: self.angle,
            keypad_collapsed: self.keypad_collapsed,
            ..self.saved.clone()
        }
    }

    /// Écrit le fichier. Une erreur s'affiche sur une ligne discrète et
    /// n'interrompt rien ; l'état « à sauvegarder » est levé dans tous les
    /// cas (réessai à la prochaine modification, pas en boucle).
    pub fn save_now(&mut self, now: Instant) {
        // Tant que le premier lancement n'est pas entamé, rien n'est écrit :
        // les exemples doivent survivre à un simple redimensionnement ou
        // changement de mode. Le réglage reste « à sauvegarder » et sera
        // inclus dans la première sauvegarde après une vraie modification.
        if self.first_launch {
            return;
        }
        self.dirty_since = None;
        let Some(path) = &self.save_path else {
            return;
        };
        if let Err(e) = persist::save(path, &self.state_to_save()) {
            self.notice = Some((format!("Enregistrement impossible : {e}"), now));
        }
    }

    /// Battement : sauvegarde après 300 ms sans modification, et fin du
    /// message discret après 5 s.
    pub fn tick(&mut self, now: Instant) {
        if let Some(since) = self.dirty_since
            && now.saturating_duration_since(since) >= SAVE_DELAY
        {
            self.save_now(now);
        }
        if let Some((_, since)) = &self.notice
            && now.saturating_duration_since(*since) >= NOTICE_DURATION
        {
            self.notice = None;
        }
    }

    /// Nouvelle taille de fenêtre : seule une vraie différence est une
    /// modification (la fenêtre signale sa taille à l'ouverture).
    pub fn resized(&mut self, size: Size, now: Instant) {
        let (w, h) = clamp_window_size(size.width, size.height);
        if (w - self.saved.window_width).abs() > 0.5 || (h - self.saved.window_height).abs() > 0.5 {
            self.saved.window_width = w;
            self.saved.window_height = h;
            self.mark_dirty(now);
        }
    }

    /// Fermeture : sauvegarde immédiate (sans effet tant que le premier
    /// lancement n'est pas entamé, voir `save_now`).
    pub fn save_on_close(&mut self, now: Instant) {
        self.save_now(now);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Message;
    use super::*;
    use crate::catalog::Command;
    use crate::engine::AngleMode;
    use iced::widget::text_editor::{Action, Edit};
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering};

    static N: AtomicU32 = AtomicU32::new(0);

    /// Dossier temporaire unique, supprimé à la fin du test.
    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Self {
            let d = std::env::temp_dir().join(format!(
                "jlaude-session-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            std::fs::create_dir_all(&d).unwrap();
            Tmp(d)
        }
        fn file(&self) -> PathBuf {
            self.0.join("notebook.toml")
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn first_launch(path: Option<PathBuf>) -> App {
        App::start(SavedState::default(), Origin::First, path, Instant::now())
    }

    fn type_char(app: &mut App, c: char) {
        let _ = app.update(Message::Edit(Action::Edit(Edit::Insert(c))));
    }

    fn read(path: &Path) -> SavedState {
        match persist::load(path) {
            Loaded::Restored(s) => s,
            _ => panic!("attendu Restored"),
        }
    }

    #[test]
    fn clamp_window_size_handles_bad_values() {
        assert_eq!(clamp_window_size(f32::NAN, f32::INFINITY), (900.0, 560.0));
        assert_eq!(
            clamp_window_size(f32::NEG_INFINITY, f32::NAN),
            (900.0, 560.0)
        );
        assert_eq!(clamp_window_size(10.0, -5.0), MIN_SIZE);
        assert_eq!(clamp_window_size(1e9, 20000.0), (MAX_SIZE, MAX_SIZE));
        assert_eq!(clamp_window_size(1000.0, 700.0), (1000.0, 700.0));
    }

    #[test]
    fn launch_count_increments_at_start() {
        let app = first_launch(None);
        assert_eq!(app.saved.launch_count, 1);
    }

    #[test]
    fn first_launch_shows_examples_until_first_edit() {
        let mut app = first_launch(None);
        assert!(app.first_launch);
        assert_eq!(
            app.example_values(),
            vec!["84".to_string(), "0,2".to_string(), "120".to_string()]
        );
        // Une sélection n'est pas une édition.
        let _ = app.update(Message::Edit(Action::SelectAll));
        assert!(app.first_launch);
        type_char(&mut app, '1');
        assert!(!app.first_launch);
    }

    #[test]
    fn keypad_and_help_insert_clear_first_launch() {
        let mut app = first_launch(None);
        let _ = app.update(Message::Key(6, 2));
        assert!(!app.first_launch);
        let mut app = first_launch(None);
        let _ = app.update(Message::HelpInsert("1+1".into()));
        assert!(!app.first_launch);
    }

    #[test]
    fn examples_are_never_saved() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        app.angle = AngleMode::Rad;
        app.mark_dirty(Instant::now());
        app.save_now(Instant::now());
        assert!(!t.file().exists());
        // Une fois entamé, la sauvegarde ne contient que le texte saisi.
        type_char(&mut app, '1');
        app.save_now(Instant::now());
        let s = read(&t.file());
        assert_eq!(s.lines, vec!["1".to_string()]);
        assert_eq!(s.launch_count, 1);
        assert_eq!(s.angle, AngleMode::Rad);
    }

    #[test]
    fn untouched_first_launch_resize_tick_close_writes_nothing() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        let _ = app.update(Message::Resized(Size::new(1000.0, 700.0)));
        let t0 = app.dirty_since.unwrap();
        app.tick(t0 + Duration::from_millis(400));
        let _ = app.update(Message::CloseRequested(iced::window::Id::unique()));
        assert!(!t.file().exists());
    }

    #[test]
    fn first_launch_changes_are_saved_with_first_real_edit() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        let _ = app.update(Message::Command(Command::ToggleAngle));
        let _ = app.update(Message::ToggleKeypad);
        let _ = app.update(Message::Key(6, 2));
        let t0 = app.dirty_since.unwrap();
        app.tick(t0 + Duration::from_millis(400));
        let s = read(&t.file());
        assert_eq!(s.angle, AngleMode::Rad);
        assert!(s.keypad_collapsed);
        assert_eq!(s.lines, vec![app.content.text()]);
        assert!(!s.lines[0].is_empty());
    }

    #[test]
    fn tick_saves_after_300ms_and_clears_dirty() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        type_char(&mut app, '7');
        let t0 = app.dirty_since.unwrap();
        app.tick(t0 + Duration::from_millis(400));
        assert!(app.dirty_since.is_none());
        let s = read(&t.file());
        assert_eq!(s.lines, vec!["7".to_string()]);
    }

    #[test]
    fn tick_before_300ms_does_not_save() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        type_char(&mut app, '7');
        let t0 = app.dirty_since.unwrap();
        app.tick(t0 + Duration::from_millis(100));
        assert!(app.dirty_since.is_some());
        assert!(!t.file().exists());
    }

    #[test]
    fn tick_without_changes_writes_nothing() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        app.tick(Instant::now() + Duration::from_secs(10));
        assert!(!t.file().exists());
    }

    #[test]
    fn state_changes_set_dirty() {
        let mut app = first_launch(None);
        let _ = app.update(Message::ToggleKeypad);
        assert!(app.dirty_since.is_some());
        app.dirty_since = None;
        let _ = app.update(Message::Command(Command::ToggleHelp));
        assert!(app.dirty_since.is_some() && app.saved.help_opened);
        app.dirty_since = None;
        let _ = app.update(Message::Command(Command::ToggleAngle));
        assert!(app.dirty_since.is_some());
        app.dirty_since = None;
        let _ = app.update(Message::Resized(Size::new(1000.0, 700.0)));
        assert!(app.dirty_since.is_some());
    }

    #[test]
    fn resize_to_same_size_is_not_a_change() {
        let mut app = first_launch(None);
        let _ = app.update(Message::Resized(Size::new(900.0, 560.0)));
        assert!(app.dirty_since.is_none());
    }

    #[test]
    fn saved_state_has_everything() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        type_char(&mut app, '2');
        let _ = app.update(Message::ToggleKeypad);
        let _ = app.update(Message::Command(Command::ToggleHelp));
        let _ = app.update(Message::Command(Command::ToggleAngle));
        let _ = app.update(Message::Resized(Size::new(1000.0, 700.0)));
        app.save_now(Instant::now());
        let s = read(&t.file());
        assert_eq!(s.lines, vec!["2".to_string()]);
        assert!(s.keypad_collapsed && s.help_opened);
        assert_eq!(s.angle, AngleMode::Rad);
        assert_eq!((s.window_width, s.window_height), (1000.0, 700.0));
        assert_eq!(s.launch_count, 1);
    }

    #[test]
    fn restored_state_is_applied() {
        let saved = SavedState {
            lines: vec!["1+1".into(), "ans*2".into()],
            angle: AngleMode::Rad,
            keypad_collapsed: true,
            launch_count: 3,
            ..SavedState::default()
        };
        let app = App::start(saved, Origin::Restored, None, Instant::now());
        assert!(!app.first_launch);
        assert_eq!(app.content.text(), "1+1\nans*2");
        assert_eq!(app.angle, AngleMode::Rad);
        assert!(app.keypad_collapsed);
        assert_eq!(app.saved.launch_count, 4);
        assert!(app.notice_text().is_none());
    }

    #[test]
    fn recovered_sets_notice_that_expires_after_5s() {
        let t0 = Instant::now();
        let mut app = App::start(SavedState::default(), Origin::Recovered, None, t0);
        assert!(!app.first_launch);
        assert!(app.notice_text().unwrap().contains("notebook.toml.bak"));
        app.tick(t0 + Duration::from_millis(4900));
        assert!(app.notice_text().is_some());
        app.tick(t0 + Duration::from_millis(5100));
        assert!(app.notice_text().is_none());
    }

    #[test]
    fn save_error_sets_notice_without_panicking() {
        let t = Tmp::new();
        // Le « dossier parent » est un fichier : la création échoue.
        let blocker = t.0.join("fichier");
        std::fs::write(&blocker, "x").unwrap();
        let mut app = first_launch(Some(blocker.join("notebook.toml")));
        type_char(&mut app, '1');
        let t0 = app.dirty_since.unwrap();
        app.tick(t0 + Duration::from_millis(400));
        assert!(
            app.notice_text()
                .unwrap()
                .starts_with("Enregistrement impossible")
        );
        assert!(app.dirty_since.is_none());
        // Et l'application continue de fonctionner.
        type_char(&mut app, '2');
        assert_eq!(app.content.text(), "12");
    }

    #[test]
    fn close_request_saves_immediately() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        type_char(&mut app, '9');
        let _ = app.update(Message::CloseRequested(iced::window::Id::unique()));
        assert_eq!(read(&t.file()).lines, vec!["9".to_string()]);
    }

    #[test]
    fn close_on_untouched_first_launch_writes_nothing() {
        let t = Tmp::new();
        let mut app = first_launch(Some(t.file()));
        let _ = app.update(Message::CloseRequested(iced::window::Id::unique()));
        assert!(!t.file().exists());
    }

    #[test]
    fn close_on_restored_session_saves_launch_count() {
        let t = Tmp::new();
        let mut app = App::start(
            SavedState::default(),
            Origin::Restored,
            Some(t.file()),
            Instant::now(),
        );
        let _ = app.update(Message::CloseRequested(iced::window::Id::unique()));
        assert_eq!(read(&t.file()).launch_count, 1);
    }
}

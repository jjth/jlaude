//! Historique annuler/rétablir du document (indépendant de l'interface).

use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MAX_STEPS: usize = 500;
const GROUP_WINDOW: Duration = Duration::from_secs(1);

#[derive(Clone, PartialEq, Debug)]
pub struct Snapshot {
    pub text: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EditKind {
    Typing,
    Other,
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
    /// Dernier enregistrement `Typing` : (ligne, instant).
    last_typing: Option<(usize, Instant)>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, before: Snapshot, kind: EditKind, now: Instant) {
        self.redo.clear();
        let line = before.line;
        let grouped = kind == EditKind::Typing
            && matches!(self.last_typing, Some((l, t))
                if l == line && now.saturating_duration_since(t) < GROUP_WINDOW);
        self.last_typing = (kind == EditKind::Typing).then_some((line, now));
        if grouped {
            return;
        }
        self.undo.push_back(before);
        if self.undo.len() > MAX_STEPS {
            self.undo.pop_front();
        }
    }

    pub fn undo(&mut self, current: Snapshot) -> Option<Snapshot> {
        let previous = self.undo.pop_back()?;
        self.redo.push(current);
        self.last_typing = None;
        Some(previous)
    }

    pub fn redo(&mut self, current: Snapshot) -> Option<Snapshot> {
        let next = self.redo.pop()?;
        self.undo.push_back(current);
        self.last_typing = None;
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(text: &str, line: usize) -> Snapshot {
        Snapshot {
            text: text.to_string(),
            line,
            column: text.len(),
        }
    }

    fn ms(base: Instant, n: u64) -> Instant {
        base + Duration::from_millis(n)
    }

    #[test]
    fn typing_continu_regroupe_en_une_etape() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("", 0), EditKind::Typing, ms(base, 0));
        h.record(snap("1", 0), EditKind::Typing, ms(base, 200));
        h.record(snap("12", 0), EditKind::Typing, ms(base, 400));
        assert_eq!(h.undo(snap("123", 0)), Some(snap("", 0)));
        assert!(!h.can_undo());
    }

    #[test]
    fn typing_apres_deux_secondes_nouvelle_etape() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("", 0), EditKind::Typing, ms(base, 0));
        h.record(snap("1", 0), EditKind::Typing, ms(base, 2000));
        assert_eq!(h.undo(snap("12", 0)), Some(snap("1", 0)));
        assert_eq!(h.undo(snap("1", 0)), Some(snap("", 0)));
    }

    #[test]
    fn typing_continu_long_reste_une_etape() {
        let base = Instant::now();
        let mut h = History::new();
        for i in 0..10u64 {
            h.record(snap("x", 0), EditKind::Typing, ms(base, i * 800));
        }
        assert!(h.undo(snap("y", 0)).is_some());
        assert!(!h.can_undo());
    }

    #[test]
    fn typing_autre_ligne_nouvelle_etape() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("a", 0), EditKind::Typing, ms(base, 0));
        h.record(snap("b", 1), EditKind::Typing, ms(base, 100));
        assert_eq!(h.undo(snap("c", 1)), Some(snap("b", 1)));
        assert!(h.can_undo());
    }

    #[test]
    fn other_cree_toujours_une_etape() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("a", 0), EditKind::Other, ms(base, 0));
        h.record(snap("b", 0), EditKind::Other, ms(base, 10));
        h.record(snap("c", 0), EditKind::Typing, ms(base, 20));
        assert_eq!(h.undo(snap("d", 0)), Some(snap("c", 0)));
        assert_eq!(h.undo(snap("c", 0)), Some(snap("b", 0)));
        assert_eq!(h.undo(snap("b", 0)), Some(snap("a", 0)));
        assert_eq!(h.undo(snap("a", 0)), None);
    }

    #[test]
    fn redo_rend_l_etat_courant() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("a", 0), EditKind::Other, base);
        assert_eq!(h.undo(snap("b", 0)), Some(snap("a", 0)));
        assert!(h.can_redo());
        assert_eq!(h.redo(snap("a", 0)), Some(snap("b", 0)));
        assert!(h.can_undo());
        assert!(!h.can_redo());
    }

    #[test]
    fn record_apres_undo_vide_redo() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("a", 0), EditKind::Other, base);
        h.undo(snap("b", 0));
        assert!(h.can_redo());
        h.record(snap("a", 0), EditKind::Other, ms(base, 10));
        assert!(!h.can_redo());
    }

    #[test]
    fn undo_interrompt_le_regroupement() {
        let base = Instant::now();
        let mut h = History::new();
        h.record(snap("a", 0), EditKind::Typing, ms(base, 0));
        h.undo(snap("ab", 0));
        h.record(snap("a", 0), EditKind::Typing, ms(base, 100));
        assert!(h.can_undo());
    }

    #[test]
    fn plafond_de_500_etapes() {
        let base = Instant::now();
        let mut h = History::new();
        for i in 0..501 {
            h.record(snap(&i.to_string(), 0), EditKind::Other, base);
        }
        let mut n = 0;
        let mut last = None;
        while let Some(s) = h.undo(snap("fin", 0)) {
            n += 1;
            last = Some(s);
        }
        assert_eq!(n, 500);
        assert_eq!(last, Some(snap("1", 0)));
    }
}

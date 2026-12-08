//! Sauvegarde et chargement du bloc-notes entre deux lancements.

use crate::engine::AngleMode;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Version courante du format de fichier.
const FORMAT_VERSION: u32 = 1;

/// État persistant de l'application.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SavedState {
    pub format_version: u32,
    pub lines: Vec<String>,
    pub angle: AngleMode,
    pub keypad_collapsed: bool,
    pub window_width: f32,
    pub window_height: f32,
    pub launch_count: u32,
    pub help_opened: bool,
}

impl Default for SavedState {
    fn default() -> Self {
        SavedState {
            format_version: FORMAT_VERSION,
            lines: vec![String::new()],
            angle: AngleMode::Deg,
            keypad_collapsed: false,
            window_width: 900.0,
            window_height: 560.0,
            launch_count: 0,
            help_opened: false,
        }
    }
}

/// Seul champ obligatoire du fichier : sans lui (fichier vide ou tronqué),
/// le fichier est considéré comme corrompu. Les autres champs manquants
/// prennent leur valeur par défaut.
#[derive(Deserialize)]
struct Version {
    format_version: u32,
}

/// Analyse le contenu d'un fichier de sauvegarde ; `None` s'il est invalide,
/// sans version, ou d'une version future.
fn parse(text: &str) -> Option<SavedState> {
    let version = toml::from_str::<Version>(text).ok()?.format_version;
    if version > FORMAT_VERSION {
        return None;
    }
    toml::from_str::<SavedState>(text).ok()
}

/// Résultat du chargement.
pub enum Loaded {
    FirstLaunch(SavedState),
    Restored(SavedState),
    /// Fichier corrompu, renommé en `.bak`.
    Recovered(SavedState),
}

/// Emplacement par défaut du fichier de sauvegarde.
pub fn default_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("", "", "jlaude")?;
    Some(dirs.data_dir().join("notebook.toml"))
}

/// Charge l'état ; n'échoue jamais. Un fichier illisible, invalide ou d'une
/// version future est renommé en `.bak` et remplacé par l'état par défaut.
pub fn load(path: &Path) -> Loaded {
    if !path.exists() {
        return Loaded::FirstLaunch(SavedState::default());
    }
    let parsed = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse(&text));
    match parsed {
        Some(s) => Loaded::Restored(s),
        None => {
            let mut bak = path.as_os_str().to_owned();
            bak.push(".bak");
            // Si le renommage échoue, l'utilisateur n'est pas bloqué pour autant.
            let _ = std::fs::rename(path, PathBuf::from(bak));
            Loaded::Recovered(SavedState::default())
        }
    }
}

/// Enregistre l'état de façon atomique : écriture complète et synchronisée
/// sur le disque d'un fichier `.tmp`, puis renommage.
pub fn save(path: &Path, s: &SavedState) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = toml::to_string_pretty(s).map_err(std::io::Error::other)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static N: AtomicU32 = AtomicU32::new(0);

    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Self {
            let d = std::env::temp_dir().join(format!(
                "jlaude-persist-{}-{}",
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

    #[test]
    fn default_values() {
        let d = SavedState::default();
        assert_eq!(d.format_version, 1);
        assert_eq!(d.lines, vec![String::new()]);
        assert_eq!(d.angle, AngleMode::Deg);
        assert!(!d.keypad_collapsed && !d.help_opened);
        assert_eq!((d.window_width, d.window_height), (900.0, 560.0));
        assert_eq!(d.launch_count, 0);
    }

    #[test]
    fn roundtrip() {
        let t = Tmp::new();
        let s = SavedState {
            lines: vec!["1+2".into(), "ans*3".into()],
            angle: AngleMode::Rad,
            keypad_collapsed: true,
            launch_count: 4,
            help_opened: true,
            ..SavedState::default()
        };
        save(&t.file(), &s).unwrap();
        assert!(!t.0.join("notebook.toml.tmp").exists());
        match load(&t.file()) {
            Loaded::Restored(r) => assert_eq!(r, s),
            _ => panic!("attendu Restored"),
        }
    }

    #[test]
    fn missing_fields_take_defaults() {
        let t = Tmp::new();
        std::fs::write(t.file(), "format_version = 1\nlines = [\"1+1\"]\n").unwrap();
        match load(&t.file()) {
            Loaded::Restored(s) => assert_eq!(
                s,
                SavedState {
                    lines: vec!["1+1".into()],
                    ..SavedState::default()
                }
            ),
            _ => panic!("attendu Restored"),
        }
    }

    #[test]
    fn empty_or_truncated_file_is_recovered_with_bak() {
        for text in ["", "lines = [\"1+1\"]\n", "angle = \"Rad\"\n"] {
            let t = Tmp::new();
            std::fs::write(t.file(), text).unwrap();
            assert!(
                matches!(load(&t.file()), Loaded::Recovered(_)),
                "{text:?}"
            );
            assert!(t.0.join("notebook.toml.bak").exists(), "{text:?}");
        }
    }

    #[test]
    fn version_alone_is_restored_with_defaults() {
        let t = Tmp::new();
        std::fs::write(t.file(), "format_version = 1\n").unwrap();
        match load(&t.file()) {
            Loaded::Restored(s) => assert_eq!(s, SavedState::default()),
            _ => panic!("attendu Restored"),
        }
        assert!(!t.0.join("notebook.toml.bak").exists());
    }

    #[test]
    fn roundtrip_special_characters() {
        let t = Tmp::new();
        let s = SavedState {
            lines: vec![
                "a\"b".into(),
                "c\\d".into(),
                "é".into(),
                "1\u{202F}000".into(),
            ],
            ..SavedState::default()
        };
        save(&t.file(), &s).unwrap();
        match load(&t.file()) {
            Loaded::Restored(r) => assert_eq!(r, s),
            _ => panic!("attendu Restored"),
        }
    }

    #[test]
    fn save_creates_parent_dir() {
        let t = Tmp::new();
        let p = t.0.join("a").join("b").join("notebook.toml");
        save(&p, &SavedState::default()).unwrap();
        assert!(p.exists());
    }

    #[test]
    fn missing_file_is_first_launch() {
        let t = Tmp::new();
        match load(&t.file()) {
            Loaded::FirstLaunch(s) => assert_eq!(s, SavedState::default()),
            _ => panic!("attendu FirstLaunch"),
        }
    }

    #[test]
    fn invalid_toml_is_recovered_with_bak() {
        let t = Tmp::new();
        std::fs::write(t.file(), "pas du toml {{").unwrap();
        match load(&t.file()) {
            Loaded::Recovered(s) => assert_eq!(s, SavedState::default()),
            _ => panic!("attendu Recovered"),
        }
        assert!(t.0.join("notebook.toml.bak").exists());
        assert!(!t.file().exists());
    }

    #[test]
    fn existing_bak_is_overwritten() {
        let t = Tmp::new();
        std::fs::write(t.0.join("notebook.toml.bak"), "ancien").unwrap();
        std::fs::write(t.file(), "{{").unwrap();
        assert!(matches!(load(&t.file()), Loaded::Recovered(_)));
        let bak = std::fs::read_to_string(t.0.join("notebook.toml.bak")).unwrap();
        assert_eq!(bak, "{{");
    }

    #[test]
    fn future_version_is_recovered() {
        let t = Tmp::new();
        let s = SavedState {
            format_version: 99,
            ..SavedState::default()
        };
        save(&t.file(), &s).unwrap();
        assert!(matches!(load(&t.file()), Loaded::Recovered(_)));
        assert!(t.0.join("notebook.toml.bak").exists());
    }
}

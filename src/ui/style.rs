//! Thème, couleurs, polices et dimensions de l'interface.

use iced::font::{Family, Weight};
use iced::theme::{Mode, Palette};
use iced::widget::{container, text_editor};
use iced::{Background, Border, Color, Font, Theme};

/// Hauteur d'une ligne du bloc-notes (éditeur et colonne des résultats).
pub const LINE_HEIGHT: f32 = 28.0;
/// Taille du texte du bloc-notes.
pub const FONT_SIZE: f32 = 16.0;
/// Avance d'un caractère de JetBrains Mono (0,6 em) à `FONT_SIZE`.
pub const CHAR_WIDTH: f32 = 9.6;
/// Largeur sous laquelle le pavé passe sous le bloc-notes.
pub const NARROW_BREAKPOINT: f32 = 640.0;
/// Taille minimale de la fenêtre.
pub const MIN_SIZE: (f32, f32) = (360.0, 480.0);
/// Couleur d'accent (`#3457D5`).
pub const ACCENT: Color = Color::from_rgb8(0x34, 0x57, 0xD5);

/// Police à chasse fixe des expressions et des résultats.
pub const MONO: Font = Font::with_name("JetBrains Mono");
/// Police semi-grasse des résultats.
pub const MONO_SEMIBOLD: Font = Font {
    family: Family::Name("JetBrains Mono"),
    weight: Weight::Semibold,
    ..Font::DEFAULT
};
/// Police de l'interface.
pub const UI_FONT: Font = Font::with_name("Inter");

/// Fichiers de polices embarqués.
pub const FONT_FILES: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-SemiBold.ttf"),
];

/// Couleurs propres à Jlaude, selon le mode clair ou sombre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    /// Fond de la fenêtre.
    pub background: Color,
    /// Fond du bloc-notes.
    pub surface: Color,
    /// Texte principal.
    pub text: Color,
    /// Texte secondaire (invite, indications).
    pub muted: Color,
    /// Couleur des résultats.
    pub accent: Color,
    /// Erreurs, en couleur atténuée.
    pub error: Color,
    /// Surlignage de la ligne active.
    pub active_line: Color,
    /// Sélection de texte.
    pub selection: Color,
    /// Bordure discrète.
    pub border: Color,
}

const LIGHT: Colors = Colors {
    background: Color::from_rgb8(0xF4, 0xF6, 0xFB),
    surface: Color::from_rgb8(0xFF, 0xFF, 0xFF),
    text: Color::from_rgb8(0x1D, 0x24, 0x33),
    muted: Color::from_rgb8(0x8A, 0x92, 0xA3),
    accent: ACCENT,
    error: Color::from_rgb8(0xC0, 0x5A, 0x5A),
    active_line: Color::from_rgb8(0xEE, 0xF2, 0xFD),
    selection: Color::from_rgba8(0x34, 0x57, 0xD5, 0.22),
    border: Color::from_rgb8(0xE1, 0xE5, 0xEE),
};

/// Variante sombre : l'accent est éclairci pour rester lisible sur fond foncé.
const DARK: Colors = Colors {
    background: Color::from_rgb8(0x12, 0x16, 0x1F),
    surface: Color::from_rgb8(0x1B, 0x21, 0x2D),
    text: Color::from_rgb8(0xE4, 0xE8, 0xF1),
    muted: Color::from_rgb8(0x7A, 0x84, 0x96),
    accent: Color::from_rgb8(0x7D, 0x9A, 0xFF),
    error: Color::from_rgb8(0xE0, 0x86, 0x86),
    active_line: Color::from_rgb8(0x24, 0x2C, 0x3B),
    selection: Color::from_rgba8(0x7D, 0x9A, 0xFF, 0.30),
    border: Color::from_rgb8(0x2A, 0x32, 0x42),
};

/// Couleurs pour un mode donné ; `Mode::None` est traité comme clair.
pub fn colors(mode: Mode) -> Colors {
    match mode {
        Mode::Dark => DARK,
        Mode::Light | Mode::None => LIGHT,
    }
}

/// Couleurs correspondant à un thème déjà construit.
pub fn colors_of(theme: &Theme) -> Colors {
    if theme.extended_palette().is_dark {
        DARK
    } else {
        LIGHT
    }
}

/// Thème iced : palette claire inspirée de la maquette C, ou sa variante sombre.
pub fn theme(mode: Mode) -> Theme {
    let c = colors(mode);
    let palette = Palette {
        background: c.background,
        text: c.text,
        primary: c.accent,
        success: Color::from_rgb8(0x2E, 0x9E, 0x6A),
        warning: Color::from_rgb8(0xD9, 0x8E, 0x1F),
        danger: c.error,
    };
    let name = if mode == Mode::Dark {
        "Jlaude sombre"
    } else {
        "Jlaude clair"
    };
    Theme::custom(name, palette)
}

/// Fond de la fenêtre.
pub fn window_background(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(colors_of(theme).background)),
        text_color: Some(colors_of(theme).text),
        ..container::Style::default()
    }
}

/// Carte blanche du bloc-notes.
pub fn notebook_surface(theme: &Theme) -> container::Style {
    let c = colors_of(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

/// Surlignage de la ligne qui porte le curseur.
pub fn active_line(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(colors_of(theme).active_line)),
        ..container::Style::default()
    }
}

/// Infobulle (message d'erreur complet).
pub fn tooltip_box(theme: &Theme) -> container::Style {
    let c = colors_of(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

/// Éditeur transparent : le surlignage de ligne est dessiné dessous.
pub fn editor(theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    let c = colors_of(theme);
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: c.muted,
        value: c.text,
        selection: c.selection,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_dark_themes_differ() {
        assert!(!theme(Mode::Light).extended_palette().is_dark);
        assert!(theme(Mode::Dark).extended_palette().is_dark);
        assert!(!theme(Mode::None).extended_palette().is_dark);
    }

    #[test]
    fn colors_of_matches_mode() {
        assert_eq!(colors_of(&theme(Mode::Light)), colors(Mode::Light));
        assert_eq!(colors_of(&theme(Mode::Dark)), colors(Mode::Dark));
        assert_eq!(colors(Mode::Light).accent, ACCENT);
    }
}

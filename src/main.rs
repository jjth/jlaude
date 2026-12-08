// Sous Windows, une application graphique ne doit pas ouvrir de console.
// Les versions de débogage la gardent pour voir les messages.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> iced::Result {
    jlaude::ui::run()
}

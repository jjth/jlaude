//! Mise en forme des nombres pour l'affichage.

use crate::engine::Num;

/// Placeholder until task 7 : renvoie la représentation `Debug` du nombre.
/// Les tests qui dépendent du format réel restent `#[ignore]` d'ici là.
pub fn format_display(n: &Num) -> String {
    format!("{n:?}")
}

//! Tests d'acceptation du moteur, via `evaluate_notebook` et `format_display`.

use jlaude::engine::{AngleMode, Outcome, evaluate_notebook};
use jlaude::format::format_display;

fn run(lines: &[&str], mode: AngleMode) -> Vec<String> {
    evaluate_notebook(lines, mode)
        .into_iter()
        .map(|r| match r.outcome {
            Outcome::Empty => String::new(),
            Outcome::Value(n) => format_display(&n),
            Outcome::Error(e) => format!("ERR {e}"),
        })
        .collect()
}
fn show(src: &str) -> String {
    run(&[src], AngleMode::Deg).remove(0)
}
fn show_rad(src: &str) -> String {
    run(&[src], AngleMode::Rad).remove(0)
}

#[test]
#[ignore = "needs format_display (task 7)"]
fn precision() {
    assert_eq!(show("0,1 + 0,2"), "0,3");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn priorities() {
    assert_eq!(show("2^3^2"), "512");
    assert_eq!(show("-2^2"), "−4");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn implicit() {
    assert_eq!(show("2(3+4)"), "14");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn percent_and_mod() {
    assert_eq!(show("50%"), "0,5");
    assert_eq!(show("-7 mod 3"), "2");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn trailing_equals() {
    assert_eq!(show("12*3="), "36");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn cancellation() {
    assert_eq!(show("1/3*3 - 1"), "0");
    assert_eq!(show("0,1*3 - 0,3"), "0");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn deg_rad() {
    assert_eq!(show("sin(30) + 1"), "1,5");
    assert_eq!(show_rad("sin(pi)"), "0");
}
#[test]
#[ignore = "needs format_display (task 7)"]
fn ans_and_vars() {
    assert_eq!(
        run(
            &["12*(3+4)", "tva = 0,2", "ans * (1 + tva)"],
            AngleMode::Deg
        ),
        vec!["84", "0,2", "0,24"]
    ); // ans = ligne précédente non vide = 0,2
    assert_eq!(
        run(&["x = 2", "", "x = 5", "x*2"], AngleMode::Deg),
        vec!["2", "", "5", "10"]
    );
}
#[test]
fn errors() {
    assert_eq!(show("1/0"), "ERR Division par zéro");
    assert_eq!(show("sqrt(-1)"), "ERR Hors du domaine");
    assert_eq!(show("y + 1"), "ERR Variable inconnue : y");
    assert_eq!(
        show("sni(30)"),
        "ERR Fonction inconnue : sni, vouliez-vous dire sin ?"
    );
    assert_eq!(show("pi = 3"), "ERR Nom réservé : pi");
    assert_eq!(show("ans + 1"), "ERR Aucun résultat précédent");
    assert_eq!(show("12 * ("), "ERR Expression incomplète");
    assert_eq!(show("round(3,14, 2)"), "ERR Séparez les arguments par ;");
    assert_eq!(
        show("sin 30"),
        "ERR sin s'utilise avec des parenthèses : sin(x)"
    );
}
#[test]
fn error_propagates() {
    assert_eq!(
        run(&["1/0", "ans + 1", "a = 1/0", "a * 2"], AngleMode::Deg),
        vec![
            "ERR Division par zéro",
            "ERR La ligne 1 contient une erreur",
            "ERR Division par zéro",
            "ERR La ligne 3 contient une erreur"
        ]
    );
}
#[test]
fn huge_inputs_fast() {
    let t = std::time::Instant::now();
    for s in ["9^9^9", "10000!", "1e99999"] {
        assert_eq!(show(s), "ERR Nombre trop grand");
    }
    assert!(t.elapsed().as_millis() < 100 * 3 * 10); // marge debug ×10
}
#[test]
fn long_chain_and_unknown_names() {
    assert_eq!(show("x(2)"), "ERR Variable inconnue : x");
    assert_eq!(show("sin()"), "ERR Nombre d'arguments incorrect : sin(x)");
    assert_eq!(
        show("round()"),
        "ERR Nombre d'arguments incorrect : round(x; décimales)"
    );
    let r = evaluate_notebook(&[&format!("1{}", "+1".repeat(100_000))], AngleMode::Deg);
    assert!(matches!(r[0].outcome, Outcome::Value(_)));
}
#[test]
fn too_complex() {
    assert_eq!(show(&"(".repeat(100_000)), "ERR Expression trop complexe");
    assert_eq!(
        show(&format!("{}1", "-".repeat(100_000))),
        "ERR Expression trop complexe"
    );
}

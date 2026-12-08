# Jlaude — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Construire Jlaude, une calculatrice de bureau en Rust. Elle prend la forme d'un bloc-notes de calcul éditable sur plusieurs lignes, avec un pavé scientifique, et fonctionne sous Windows, macOS et Linux.

**Architecture:** Le projet est un seul paquet `jlaude`, qui contient deux cibles :
- une **bibliothèque** (`src/lib.rs`), elle-même en deux parties :
  - **sans interface :** le moteur de calcul (`engine`), le formatage des nombres (`format`), le catalogue des fonctions et raccourcis (`catalog`), la sauvegarde (`persist`) et l'historique d'annulation (`ui/history.rs`, logique pure) ;
  - **l'interface iced** (`ui`) ;
- un **binaire** (`src/main.rs`), qui se contente d'appeler `jlaude::ui::run()`.

À chaque modification, l'interface réévalue tout le bloc-notes. Toutes les règles de calcul se testent par `cargo test`, sans ouvrir de fenêtre.

**Tech Stack:**
- Rust stable 1.100, edition 2024 ;
- `iced` 0.14 (fonctionnalités `advanced`, `svg`, `tokio`) ;
- `dashu-float` 0.6 (`DBig`, décimal en précision arbitraire) ;
- `directories` 6, `serde` 1 (derive) et `toml` 1 ;
- polices Inter et JetBrains Mono (OFL), embarquées.

**Spec:** `docs/superpowers/specs/2026-12-08-jlaude-calculatrice-design.md`. Lisez-la avant toute tâche : ce plan s'y réfère par numéro de section (§).

## Global Constraints

- Chaque commit passe `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` et `cargo test`.
- Plateformes : Windows 10+, macOS 12+, Linux de bureau (X11 et Wayland). Aucun code spécifique à une plateforme, hormis l'affichage `Ctrl` / `⌘`.
- Pas de Node.js ni d'outil web. Seule la chaîne cargo est utilisée.
- Toute l'interface est en français. Les messages d'erreur sont exactement ceux du §8.5 et de la tâche 6.
- **Arithmétique décimale :** `DBig` à 50 chiffres significatifs de travail ; fonctions transcendantes calculées à 60 chiffres, puis arrondies à 50.
- **Affichage :**
  - au plus 15 chiffres significatifs ;
  - virgule décimale ;
  - séparateur de milliers U+202F (espace fine insécable) ;
  - signe moins U+2212 `−` ;
  - notation scientifique si |x| ≥ 10¹⁵ ou 0 < |x| < 10⁻⁹, sous la forme `1,234 × 10¹⁸`.
- **Nombre trop grand :** toute valeur intermédiaire telle que |x| ≥ 10¹⁰⁰⁰⁰ ; factorielle de n > 3000.
- **Rien à deviner (§6.5) :** toute action a un bouton visible avec son raccourci ; aucune action n'est disponible uniquement au clavier, au clic droit ou à l'appui long.
- **Source unique des raccourcis :** la table `catalog::SHORTCUTS`. L'aide, les infobulles et la gestion du clavier la lisent toutes.

## Review Focus

1. **Le `=` tapé par habitude en fin de ligne** (`12*3=`) doit afficher `36`, et non une erreur. → test dans la tâche 3.
2. **Recoller un résultat copié ou cliqué**, y compris un affichage avec espaces fines, `−` ou `×`, doit redonner la même valeur. → test d'aller-retour dans la tâche 7.
3. **Les annulations entre nombres proches** ne doivent jamais afficher de résidu : `1/3*3 - 1` et `0,1*3 - 0,3` affichent `0`. → test dans la tâche 6.
4. **Un arrondi qui ajoute un chiffre** doit basculer l'affichage proprement : `999999999999999,5` s'affiche `1 × 10¹⁵`, et `0,99999999999999999` s'affiche `1`. → test dans la tâche 7.
5. **Les entrées démesurées** (`9^9^9`, `10000!`, `1e99999`) doivent répondre « Nombre trop grand » en moins de 100 ms, sans figer l'interface. → test dans la tâche 6.

---

## Structure des fichiers

| Fichier | Responsabilité |
|---|---|
| `Cargo.toml` | dépendances |
| `src/main.rs` | `fn main() -> iced::Result { jlaude::ui::run() }` |
| `src/lib.rs` | `pub mod engine; pub mod format; pub mod catalog; pub mod persist; pub mod ui;` |
| `src/engine/mod.rs` | API publique du moteur : `AngleMode`, `LineResult`, `Outcome`, `evaluate_notebook` |
| `src/engine/number.rs` | type `Num` (enveloppe de `DBig`), précision, garde-fous |
| `src/engine/error.rs` | `CalcError` et ses messages français |
| `src/engine/lexer.rs` | texte → jetons |
| `src/engine/parser.rs` | jetons → `Line` (AST) |
| `src/engine/math.rs` | fonctions mathématiques sur `Num` |
| `src/engine/eval.rs` | évaluation d'un AST dans un contexte |
| `src/format.rs` | `Num` → texte affiché ou texte à réinsérer |
| `src/catalog.rs` | fonctions, constantes, raccourcis, suggestions, « vouliez-vous dire » |
| `src/persist.rs` | chargement et sauvegarde TOML |
| `src/ui/mod.rs` | `run()`, `App`, `Message`, `update`, `view`, abonnements |
| `src/ui/history.rs` | annuler/rétablir (logique pure, testée) |
| `src/ui/notebook.rs` | vue éditeur + colonne de résultats + surcouches (suggestions, syntaxe) |
| `src/ui/keypad.rs` | table des touches et vue du pavé |
| `src/ui/actions.rs` | barre d'actions |
| `src/ui/help.rs` | panneau d'aide |
| `src/ui/style.rs` | thèmes clair/sombre, polices, constantes de mise en page |
| `assets/fonts/*` | `Inter-Regular.ttf`, `Inter-SemiBold.ttf`, `JetBrainsMono-Regular.ttf`, `OFL-Inter.txt`, `OFL-JetBrainsMono.txt` |
| `assets/icons/*.svg` | icônes de la barre d'actions (Lucide, licence ISC, fichier `LICENSE-lucide.txt`) |
| `tests/engine.rs` | tests d'intégration du moteur via `evaluate_notebook` et `format` |
| `docs/verification-manuelle.md` | liste de contrôle de l'interface (tâche 15) |

**Helper de test**, défini dans `tests/engine.rs` et réutilisé par toutes les tâches du moteur :

```rust
use jlaude::engine::{evaluate_notebook, AngleMode, Outcome};
use jlaude::format::format_display;

fn run(lines: &[&str], mode: AngleMode) -> Vec<String> {
    evaluate_notebook(lines, mode).into_iter().map(|r| match r.outcome {
        Outcome::Empty => String::new(),
        Outcome::Value(n) => format_display(&n),
        Outcome::Error(e) => format!("ERR {e}"),
    }).collect()
}
fn show(src: &str) -> String { run(&[src], AngleMode::Deg).remove(0) }
fn show_rad(src: &str) -> String { run(&[src], AngleMode::Rad).remove(0) }
```

Les tâches 2 à 6 écrivent d'abord leurs tests comme tests unitaires du module concerné. Les tests listés en `tests/engine.rs` ne peuvent passer qu'une fois les tâches 6 et 7 réalisées. Ils servent de critères d'acceptation : on les ajoute dans la tâche indiquée, marqués `#[ignore]` si les tâches 6 et 7 ne sont pas encore faites. Les tâches 6 et 7 retirent ensuite les `#[ignore]`.

---

### Task 1 : Dépendances, squelette, `Num` et `CalcError`

**Files:**
- Modify: `Cargo.toml`, `src/main.rs`
- Create: `src/lib.rs`, `src/engine/mod.rs`, `src/engine/number.rs`, `src/engine/error.rs`, plus des fichiers vides pour `src/format.rs`, `src/catalog.rs`, `src/persist.rs`, `src/ui/mod.rs`

**Interfaces:**
- Produces:
  - `pub struct Num(DBig)`, avec :
    - `Clone`, `PartialEq`, `PartialOrd`, `Debug` ;
    - `Num::parse_decimal(s: &str) -> Num` : `s` est déjà normalisé (chiffres, point, exposant `e`) ;
    - `Num::from_i64(i64) -> Num` ;
    - `zero()`, `one()`, `is_zero()`, `is_negative()`, `abs()`, `neg()`, `is_integer()` ;
    - `to_i64(&self) -> Option<i64>` ;
    - `add`, `sub`, `mul`, `div` : `fn(&self, &Num) -> Result<Num, CalcError>` ;
    - `pub(crate) fn raw(&self) -> &DBig` ;
    - `pub(crate) fn from_raw(DBig) -> Num`, qui arrondit à `WORK_PREC` ;
    - `pub fn check_range(self) -> Result<Num, CalcError>`.
  - Constantes `pub const WORK_PREC: usize = 50;` et `pub const MATH_PREC: usize = 60;`.
  - `pub enum CalcError`, avec les variantes de la tâche 6, `Display` en français et `pub fn is_incomplete(&self) -> bool`.

- [ ] **Step 1 :** Ajoutez les dépendances :
  ```
  cargo add dashu-float@0.6 dashu-int@0.6 directories@6 toml@1
  cargo add serde@1 --features derive
  cargo add iced@0.14 --features advanced,svg,tokio
  ```
  Puis vérifiez que `cargo build` réussit.
- [ ] **Step 2 :** Écrivez les tests unitaires de `number.rs` :

```rust
#[test] fn add_is_decimal_exact() {
    let a = Num::parse_decimal("0.1"); let b = Num::parse_decimal("0.2");
    assert_eq!(a.add(&b).unwrap(), Num::parse_decimal("0.3"));
}
#[test] fn cancellation_snaps_to_zero() {
    let third = Num::one().div(&Num::from_i64(3)).unwrap();
    let x = third.mul(&Num::from_i64(3)).unwrap();
    assert!(x.sub(&Num::one()).unwrap().is_zero());
}
#[test] fn division_by_zero() {
    assert_eq!(Num::one().div(&Num::zero()), Err(CalcError::DivisionByZero));
}
#[test] fn too_large() {
    let big = Num::parse_decimal("1e9999");
    assert_eq!(big.mul(&Num::from_i64(10)), Err(CalcError::TooLarge));
}
```

- [ ] **Step 3 :** Lancez `cargo test --lib engine::number` : la compilation échoue (types absents).
- [ ] **Step 4 :** Implémentez `Num` et `CalcError`.
  - Règle d'annulation pour `add` et `sub` : si |résultat| ≤ max(|a|, |b|) × 10⁻⁴⁵, le résultat est `0`.
  - Chaque opération appelle `check_range` : |x| ≥ 10¹⁰⁰⁰⁰ donne `TooLarge`.
- [ ] **Step 5 :** Lancez `cargo test --lib` : PASS. Puis lancez `cargo clippy --all-targets -- -D warnings` : il ne signale rien.
- [ ] **Step 6 :** Commitez avec le message `feat(engine): Num décimal et erreurs de calcul`.

### Task 2 : Lexer

**Files:** Create `src/engine/lexer.rs` (tests dans le même fichier)

**Interfaces:**
- Produces :
  - `pub(crate) enum Tok { Num(Num), Ident(String), Plus, Minus, Star, Slash, Caret, LParen, RParen, Semi, Bang, Percent, Eq, Sqrt }`. `π` produit `Ident("pi")`, et le mot `mod` produit `Ident("mod")`.
  - `pub(crate) fn lex(src: &str) -> Result<Vec<(Tok, usize)>, CalcError>`. Le `usize` est la position en caractères du jeton.

**Règles** (§8.1 et §8.2) :
- Espaces ignorées : U+0020, U+00A0, U+202F et tabulation.
- Une suite de chiffres séparés par des espaces forme un seul nombre (`1 234` = 1234).
- Séparateur décimal : `,` ou `.`, une seule fois par nombre.
- Exposant `e`/`E` uniquement s'il est suivi d'un chiffre, ou d'un `+`/`-` puis d'un chiffre (`2e3` = 2000, `2e` = 2 puis `e`).
- Équivalences : `×` = `*`, `÷` = `/`, `−` = `-`, `√` = `Sqrt`.
- Exposants en exposant typographique (`× 10¹⁸`) : `×` puis `10` puis une suite de caractères `⁰¹²³⁴⁵⁶⁷⁸⁹⁻` forment un exposant. Cela permet de recoller un affichage.
- Identifiant : une lettre, puis des lettres, chiffres ou `_`.
- Une virgule qui n'appartient pas à un nombre (`round(3,14, 2)` → la seconde virgule) donne `CalcError::CommaSeparator`.
- Tout autre caractère donne `UnexpectedChar(c)`.
- Un nombre littéral hors limites (|x| ≥ 10¹⁰⁰⁰⁰, par exemple `1e99999`) donne `TooLarge` : appelez `check_range` sur chaque nombre lu.

- [ ] **Step 1 :** Écrivez les tests.
  - `lex("1,5 + 1.5")` → `[Num 1.5, Plus, Num 1.5]`.
  - `lex("1 234,5")` → `[Num 1234.5]`.
  - `lex("2e3")` → `[Num 2000]`.
  - `lex("2e")` → `[Num 2, Ident "e"]`.
  - `lex("1,5e-3")` → `[Num 0.0015]`.
  - `lex("3 × 2 ÷ 1 − 4")` → `[3, Star, 2, Slash, 1, Minus, 4]`.
  - `lex("√π")` → `[Sqrt, Ident "pi"]`.
  - `lex("7 mod 3")` → `[7, Ident "mod", 3]`.
  - `lex("1,2 × 10¹⁸")` → `[Num 1.2e18]`.
  - `lex("−4,5 × 10⁻³")` → `[Minus, Num 0.0045]`.
  - `lex("round(3,14, 2)")` → `Err(CommaSeparator)`.
  - `lex("2 # 3")` → `Err(UnexpectedChar('#'))`.
  - `lex("1e99999")` → `Err(TooLarge)`.
- [ ] **Step 2 :** Lancez `cargo test --lib engine::lexer` : FAIL.
- [ ] **Step 3 :** Implémentez `lex`.
- [ ] **Step 4 :** Lancez les tests : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat(engine): analyse lexicale`.

### Task 3 : Parser

**Files:** Create `src/engine/parser.rs`

**Interfaces:**
- Consumes : `lex`, `Tok`.
- Produces :
  - `pub(crate) enum Expr { Num(Num), Var(String), Neg(Box<Expr>), Bin(BinOp, Box<Expr>, Box<Expr>), Fact(Box<Expr>), Percent(Box<Expr>), Call(String, Vec<Expr>) }` ;
  - `pub(crate) enum BinOp { Add, Sub, Mul, Div, Mod, Pow }` ;
  - `pub(crate) enum Line { Expr(Expr), Assign(String, Expr) }` ;
  - `pub(crate) fn parse(src: &str) -> Result<Line, CalcError>`.

**Grammaire** (précédence croissante, voir §8.2) :

```
line    := IDENT '=' sum | sum ['=']        // '=' final seul : ignoré (Review Focus 1)
sum     := term (('+'|'-') term)*
term    := unary (('*'|'/'|'mod'|<implicite>) unary)*
unary   := '-' unary | power
power   := postfix ['^' unary]              // droite ; -2^2 = -(2^2) ; 2^-1 autorisé
postfix := primary ('!' | '%')*
primary := NUM | IDENT '(' args ')' | IDENT | '(' sum ')' | Sqrt primary_or_paren
args    := sum (';' sum)*
```

- **Multiplication implicite :** elle s'insère quand un jeton qui termine une opérande (`Num`, `Ident` qui n'est pas une fonction, `)`, `!`, `%`) est suivi d'un jeton qui commence une opérande (`Ident`, `(`, `Sqrt`, ou `Num` si le jeton précédent n'est pas un `Num`).
- **Fonctions :** le parser distingue fonctions et variables par `catalog::is_function(name)`. Comme la tâche 5 vient plus tard, définissez `is_function` dans `catalog.rs` dès maintenant, avec la liste des noms du §8.3 ; la tâche 5 l'enrichit.
- **Fonction sans parenthèses** (`sin 30`) : `CalcError::NeedsParens(name)`.
- **Fin de texte là où une opérande ou `)` est attendue :** `Incomplete`.
- **`=` ailleurs que dans les deux formes prévues :** `UnexpectedChar('=')`.

- [ ] **Step 1 :** Écrivez des tests qui comparent `parse(...)` à un AST attendu, ou à sa forme parenthésée via un `Display` de test :
  - `2+3*4` → `2+(3*4)` ;
  - `2^3^2` → `2^(3^2)` ;
  - `-2^2` → `-(2^2)` ;
  - `2^-1` → `2^(-1)` ;
  - `2pi` → `2*pi` ;
  - `3(4+1)` → `3*(4+1)` ;
  - `(1+2)(3+4)` → `(1+2)*(3+4)` ;
  - `2sin(30)` → `2*sin(30)` ;
  - `5!%` → `Percent(Fact(5))` ;
  - `7 mod 3` → `Bin(Mod)` ;
  - `tva = 0,2` → `Assign` ;
  - `12*3=` → `Expr(12*3)` ;
  - `round(3,14159; 2)` → `Call` avec 2 arguments.
  
  Erreurs :
  - `12 * (` → `Incomplete` ;
  - `12 *` → `Incomplete` ;
  - `sin 30` → `NeedsParens("sin")` ;
  - `1 = 2` → `UnexpectedChar('=')`.
- [ ] **Step 2 :** Lancez `cargo test --lib engine::parser` : FAIL.
- [ ] **Step 3 :** Implémentez `parse`, par descente récursive.
- [ ] **Step 4 :** Lancez les tests : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat(engine): analyse syntaxique`.

### Task 4 : Fonctions mathématiques

**Files:** Create `src/engine/math.rs`

**Interfaces:**
- Consumes : `Num` (méthodes de la tâche 1, plus `raw` et `from_raw`).
- Produces : des fonctions `pub(crate) fn` de signature `(&Num) -> Result<Num, CalcError>`, sauf mention contraire :
  - `pi() -> Num`, `e() -> Num` ;
  - `sin`, `cos`, `tan`, `asin`, `acos`, `atan` : prennent un paramètre `mode: AngleMode` supplémentaire ;
  - `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh` ;
  - `sqrt`, `cbrt`, `exp`, `ln`, `log10`, `log2`, `log_base(x, b)` ;
  - `pow(x, y)`, `factorial`, `abs`, `floor`, `ceil`, `round(x, digits: i64)`, `modulo(a, b)`, `percent`.
- `AngleMode` est défini dans `engine/mod.rs` : `#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)] pub enum AngleMode { Deg, Rad }`.

**Calcul :**
- Tout se calcule à `MATH_PREC` (60 chiffres), puis s'arrondit à `WORK_PREC`.
- `ln`, `exp` et `powf` viennent de `dashu-float`.
- π se calcule une fois, à 60 chiffres, par la formule de Machin avec `atan` en série, et se met en cache dans un `OnceLock`.
- `sin` et `cos` :
  - réduction de l'argument modulo 2π ;
  - en DEG, réduction **exacte** modulo 360 avant conversion en radians ;
  - puis série de Taylor.
- `atan` : réduction par `atan(x) = 2·atan(x / (1 + √(1+x²)))` jusqu'à |x| < 0,1, puis série.
- `asin` et `acos` se déduisent d'`atan`.
- Les fonctions hyperboliques se déduisent d'`exp` et `ln`.

**Règles à respecter :**
- **Résidus trigonométriques :** un résultat de `sin`, `cos` ou `tan` de valeur absolue < 10⁻²⁵ devient `0`, en DEG comme en RAD.
- **`tan` :** si `cos` vaut 0 après cet arrondi → `OutOfDomain`.
- **Hors du domaine** (`OutOfDomain`) :
  - `sqrt(x<0)`, `ln(x≤0)`, `log*(x≤0)` ;
  - `log_base` avec b ≤ 0 ou b = 1 ;
  - `asin` et `acos` hors de [-1, 1], `acosh(x<1)`, `atanh(|x|≥1)` ;
  - factorielle d'un nombre non entier ou négatif ;
  - `x^y` avec x < 0 et y non entier ;
  - `round` avec un nombre de décimales non entier, ou hors de [-15, 40].
- **`cbrt`** d'un nombre négatif vaut `-cbrt(|x|)`.
- **Puissances :**
  - `0^0 = 1` ; `0^(y<0)` → `DivisionByZero` ;
  - exposant entier : multiplication répétée (exponentiation rapide) ;
  - **avant** de calculer, si |y|·log10(|x|) > 10000 → `TooLarge`.
- **Factorielle :** n > 3000 → `TooLarge`.
- **Modulo :** le résultat prend le signe du diviseur (`-7 mod 3 = 2`) ; `b = 0` → `DivisionByZero`.
- **`round` :** arrondi au plus proche, avec les demis arrondis en s'éloignant de zéro.

- [ ] **Step 1 :** Écrivez les tests unitaires. Comparez à 20 chiffres via un helper `approx(a, "...")`, ou exactement quand c'est indiqué :
  - **DEG**, résultats exacts : `sin(30) = 0.5`, `cos(90) = 0`, `cos(60) = 0.5`, `tan(45) = 1`, `sin(180) = 0`, `sin(-30) = -0.5` ;
  - **DEG**, `asin(0.5) = 30` (exact après arrondi à 50 chiffres) ;
  - **RAD**, résultats exacts : `sin(pi) = 0`, `cos(pi/2) = 0` ;
  - **RAD**, à 20 chiffres : `sin(1) ≈ 0.84147098480789650665` ;
  - `tan(90)` en DEG → `OutOfDomain` ;
  - π ≈ `3.14159265358979323846264338327950288419716939937510` ;
  - `ln(2) ≈ 0.69314718055994530941` ;
  - `sqrt(-1)` → `OutOfDomain` ;
  - `cbrt(-8) = -2` ;
  - `factorial(5) = 120` ; `factorial(170)` commence par `7.257415615307998967` ; `factorial(2.5)` → `OutOfDomain` ; `factorial(3001)` → `TooLarge` ;
  - `pow(2, 0.5) ≈ sqrt(2)` ; `pow(9, pow(9, 9))` → `TooLarge` en moins de 100 ms ;
  - `round(3.14159, 2) = 3.14` ; `round(2.5, 0) = 3` ; `round(-2.5, 0) = -3` ;
  - `modulo(-7, 3) = 2` ;
  - `log_base(8, 2) = 3`.
- [ ] **Step 2 :** Lancez `cargo test --lib engine::math` : FAIL.
- [ ] **Step 3 :** Implémentez les fonctions.
- [ ] **Step 4 :** Lancez les tests : PASS. La suite doit prendre moins de 2 s en mode debug.
- [ ] **Step 5 :** Commitez avec le message `feat(engine): fonctions scientifiques décimales`.

### Task 5 : Catalogue (fonctions, constantes, raccourcis, suggestions)

**Files:** Modify `src/catalog.rs` (tests dans le même fichier)

**Interfaces:**
- Produces :
  - `pub struct FunctionInfo { pub name: &'static str, pub arity: Arity, pub syntax: &'static str, pub label: &'static str, pub example: &'static str }`, où `label` est le nom français (« sinus »).
  - `pub enum Arity { One, OneOrTwo }`.
  - `pub static FUNCTIONS: &[FunctionInfo]` : toutes les fonctions du §8.3, dans l'ordre du §8.3. `log` et `round` ont l'arité `OneOrTwo`. La syntaxe s'écrit avec `;`, par exemple `round(x; décimales)`.
  - `pub static CONSTANTS: &[(&str, &str)]` : `[("pi", "π, 3,14159…"), ("e", "nombre d'Euler, 2,71828…")]`.
  - `pub fn is_function(name: &str) -> bool`.
  - `pub fn function(name: &str) -> Option<&'static FunctionInfo>`.
  - `pub fn is_reserved(name: &str) -> bool` : fonctions, constantes, `ans`, `mod`.
  - `pub fn did_you_mean(name: &str) -> Option<&'static str>` : fonction ou constante la plus proche, à une distance d'édition ≤ 2.
  - `pub struct Suggestion { pub label: String, pub insert: String, pub detail: String }`.
  - `pub fn suggestions(prefix: &str, variables: &[String]) -> Vec<Suggestion>` :
    - au plus 6 suggestions, pour un préfixe ≥ 1 lettre ;
    - d'abord les correspondances exactes de préfixe ;
    - ordre : fonctions, puis constantes, puis variables ;
    - une suggestion de fonction insère `nom(`.
  - `pub fn word_before(line: &str, col: usize) -> &str` : l'identifiant qui se termine à `col` (en caractères).
  - `pub fn enclosing_function(line: &str, col: usize) -> Option<&'static FunctionInfo>` : la fonction dont la parenthèse ouvrante non fermée la plus proche précède `col`.
  - `pub enum Command { Undo, Redo, ToggleAngle, CopyResult, ClearNotebook, ToggleHelp, AcceptSuggestion, Dismiss }`.
  - `pub struct KeyChord { pub key: Key, pub command: bool, pub shift: bool }`, où `command` signifie Ctrl, ou ⌘ sur macOS.
  - `pub enum Key { Char(char), F1, Tab, Escape, Backspace }`.
  - `pub struct Shortcut { pub command: Command, pub chord: KeyChord, pub label: &'static str }`.
  - `pub static SHORTCUTS: &[Shortcut]` : exactement la table du §7.3, avec Ctrl+Y en second raccourci de Rétablir.
  - `pub fn command_for(chord: &KeyChord) -> Option<Command>`.
  - `pub fn chord_text(chord: &KeyChord, mac: bool) -> String` : `"Ctrl+Maj+C"` ailleurs que sur macOS, `"⌘⇧C"` sur macOS.
  - `pub fn shortcut_text(cmd: Command, mac: bool) -> String` : le premier raccourci de la commande.

- [ ] **Step 1 :** Écrivez les tests :
  - `is_function("sin")` et `!is_function("tva")` ;
  - `is_reserved("ans")` ;
  - `did_you_mean("sni") == Some("sin")` et `did_you_mean("zzzz") == None` ;
  - `suggestions("si", &[])` donne, dans cet ordre, les labels `sin(x)` puis `sinh(x)` ;
  - `suggestions("t", &["tva".into()])` contient `tan(x)`, `tanh(x)` et `tva` ;
  - `word_before("2*sq", 4) == "sq"` ;
  - `enclosing_function("round(3,1; ", 11).unwrap().name == "round"` ;
  - `enclosing_function("round(3)+", 9).is_none()` ;
  - `command_for(&KeyChord { key: Key::Char('z'), command: true, shift: true }) == Some(Command::Redo)` ;
  - `shortcut_text(Command::ToggleAngle, false) == "Ctrl+D"` et `shortcut_text(Command::ToggleAngle, true) == "⌘D"` ;
  - chaque `Command` a au moins une entrée dans `SHORTCUTS` ;
  - chaque nom du §8.3 est dans `FUNCTIONS` ;
  - chaque `FunctionInfo.example` s'évalue sans erreur. Ce dernier test va dans `tests/engine.rs`, marqué `#[ignore]` jusqu'à la tâche 6.
- [ ] **Step 2 :** Lancez `cargo test --lib catalog` : FAIL.
- [ ] **Step 3 :** Implémentez le catalogue.
- [ ] **Step 4 :** Lancez les tests : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat: catalogue des fonctions et raccourcis`.

### Task 6 : Évaluation du bloc-notes

**Files:** Create `src/engine/eval.rs` ; Modify `src/engine/mod.rs` ; Create `tests/engine.rs`

**Interfaces:**
- Consumes : `parse`, les fonctions de `math`, `catalog::{function, is_reserved, did_you_mean}`.
- Produces, dans `engine/mod.rs` :
  - `pub enum Outcome { Empty, Value(Num), Error(CalcError) }` ;
  - `pub struct LineResult { pub outcome: Outcome, pub defines: Option<String> }` ;
  - `pub fn evaluate_notebook(lines: &[&str], mode: AngleMode) -> Vec<LineResult>`, qui renvoie un résultat par ligne, dans l'ordre.

**Variantes de `CalcError`** et leur `Display` exact :

| Variante | Message |
|---|---|
| `DivisionByZero` | `Division par zéro` |
| `OutOfDomain` | `Hors du domaine` |
| `UnknownVariable(n)` | `Variable inconnue : {n}` |
| `UnknownFunction { name, suggestion: Some(s) }` | `Fonction inconnue : {name}, vouliez-vous dire {s} ?` |
| `UnknownFunction { name, suggestion: None }` | `Fonction inconnue : {name}` |
| `ReservedName(n)` | `Nom réservé : {n}` |
| `NoPreviousResult` | `Aucun résultat précédent` |
| `PreviousLineError(k)` | `La ligne {k} contient une erreur` (k numéroté à partir de 1) |
| `TooLarge` | `Nombre trop grand` |
| `Incomplete` | `Expression incomplète` |
| `UnexpectedChar(c)` | `Caractère inattendu : {c}` |
| `CommaSeparator` | `Séparez les arguments par ;` |
| `NeedsParens(f)` | `{f} s'utilise avec des parenthèses : {syntax}` |
| `WrongArgCount(f)` | `Nombre d'arguments incorrect : {syntax}` |

**Règles :**
- **Ligne vide** (uniquement des espaces) : `Empty`. Elle ne modifie ni `ans` ni les variables.
- **Contexte :**
  - `ans: Option<Result<Num, usize>>` ;
  - `vars: HashMap<String, Result<Num, usize>>`.
  
  Le `usize` est l'indice de la ligne en erreur.
- **Après chaque ligne non vide :** `ans` reçoit `Ok(valeur)` ou `Err(indice)`.
- **Affectation :**
  - si le nom est réservé → `ReservedName` ;
  - sinon, `vars[nom]` reçoit la valeur ou `Err(indice)` ;
  - `defines = Some(nom)`.
- **Lire `ans` :**
  - `None` → `NoPreviousResult` ;
  - `Err(k)` → `PreviousLineError(k+1)`.
- **Lire une variable :**
  - absente → `UnknownVariable` ;
  - `Err(k)` → `PreviousLineError(k+1)`.
- **Identifiant inconnu suivi de `(`** → `UnknownFunction`, avec `did_you_mean`.
- **Arité incorrecte** → `WrongArgCount`.

- [ ] **Step 1 :** Écrivez `tests/engine.rs`, avec le helper de la section « Structure ». Les valeurs attendues sont celles de `format_display` (U+202F et U+2212 compris). Tant que la tâche 7 n'est pas faite, marquez-les `#[ignore]`.
  
  Pour la tâche 6, ajoutez aussi des tests unitaires dans `eval.rs`, qui comparent des `Num` : ce sont eux qui valident cette tâche.

```rust
#[test] fn precision()          { assert_eq!(show("0,1 + 0,2"), "0,3"); }
#[test] fn priorities()         { assert_eq!(show("2^3^2"), "512"); assert_eq!(show("-2^2"), "−4"); }
#[test] fn implicit()           { assert_eq!(show("2(3+4)"), "14"); }
#[test] fn percent_and_mod()    { assert_eq!(show("50%"), "0,5"); assert_eq!(show("-7 mod 3"), "2"); }
#[test] fn trailing_equals()    { assert_eq!(show("12*3="), "36"); }
#[test] fn cancellation()       { assert_eq!(show("1/3*3 - 1"), "0"); assert_eq!(show("0,1*3 - 0,3"), "0"); }
#[test] fn deg_rad()            { assert_eq!(show("sin(30) + 1"), "1,5"); assert_eq!(show_rad("sin(pi)"), "0"); }
#[test] fn ans_and_vars() {
    assert_eq!(run(&["12*(3+4)", "tva = 0,2", "ans * (1 + tva)"], AngleMode::Deg),
               vec!["84", "0,2", "0,24"]);   // ans = ligne précédente non vide = 0,2
    assert_eq!(run(&["x = 2", "", "x = 5", "x*2"], AngleMode::Deg), vec!["2", "", "5", "10"]);
}
#[test] fn errors() {
    assert_eq!(show("1/0"), "ERR Division par zéro");
    assert_eq!(show("sqrt(-1)"), "ERR Hors du domaine");
    assert_eq!(show("y + 1"), "ERR Variable inconnue : y");
    assert_eq!(show("sni(30)"), "ERR Fonction inconnue : sni, vouliez-vous dire sin ?");
    assert_eq!(show("pi = 3"), "ERR Nom réservé : pi");
    assert_eq!(show("ans + 1"), "ERR Aucun résultat précédent");
    assert_eq!(show("12 * ("), "ERR Expression incomplète");
    assert_eq!(show("round(3,14, 2)"), "ERR Séparez les arguments par ;");
    assert_eq!(show("sin 30"), "ERR sin s'utilise avec des parenthèses : sin(x)");
}
#[test] fn error_propagates() {
    assert_eq!(run(&["1/0", "ans + 1", "a = 1/0", "a * 2"], AngleMode::Deg),
               vec!["ERR Division par zéro", "ERR La ligne 1 contient une erreur",
                    "ERR Division par zéro", "ERR La ligne 3 contient une erreur"]);
}
#[test] fn huge_inputs_fast() {
    let t = std::time::Instant::now();
    for s in ["9^9^9", "10000!", "1e99999"] { assert_eq!(show(s), "ERR Nombre trop grand"); }
    assert!(t.elapsed().as_millis() < 100 * 3 * 10); // marge debug ×10
}
```

- [ ] **Step 2 :** Lancez `cargo test --lib engine::eval` : FAIL.
- [ ] **Step 3 :** Implémentez `eval.rs` et `evaluate_notebook`.
- [ ] **Step 4 :** Lancez `cargo test --lib` : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat(engine): évaluation du bloc-notes, ans et variables`.

### Task 7 : Formatage des nombres

**Files:** Modify `src/format.rs`

**Interfaces:**
- Consumes : `Num::raw()`.
- Produces :
  - `pub fn format_display(n: &Num) -> String` : la règle d'affichage des Global Constraints ;
  - `pub fn format_plain(n: &Num) -> String` : mêmes chiffres, sans séparateur de milliers, `-` ASCII, exposant écrit `e` (par exemple `1,5e-10`). C'est le texte inséré au clic et copié dans le presse-papiers.

**Algorithme :**
1. Obtenir les chiffres décimaux et l'exposant base 10 de `DBig`.
2. Arrondir à 15 chiffres significatifs, les demis s'éloignant de zéro.
3. Supprimer les zéros finaux.
4. **Seulement ensuite**, choisir entre notation fixe et scientifique, à partir de la valeur arrondie.
5. `0` et `-0` s'affichent `0`.

- [ ] **Step 1 :** Ajoutez dans `tests/engine.rs` :

```rust
#[test] fn display_rules() {
    assert_eq!(show("1234567,89"), "1\u{202f}234\u{202f}567,89");
    assert_eq!(show("1/3"), "0,333333333333333");
    assert_eq!(show("2/3"), "0,666666666666667");
    assert_eq!(show("1e15"), "1 × 10¹⁵");
    assert_eq!(show("123456789012345678"), "1,23456789012346 × 10¹⁷");
    assert_eq!(show("1e-9"), "0,000000001");
    assert_eq!(show("1,5e-10"), "1,5 × 10⁻¹⁰");
    assert_eq!(show("-42,5"), "−42,5");
    assert_eq!(show("999999999999999,5"), "1 × 10¹⁵");
    assert_eq!(show("0,99999999999999999"), "1");
    assert_eq!(show("0 * -1"), "0");
}
#[test] fn reinsert_roundtrip() {
    for src in ["1234567,89", "1/3", "-42,5", "1,5e-10", "123456789012345678", "2^70"] {
        let n = match &evaluate_notebook(&[src], AngleMode::Deg)[0].outcome {
            Outcome::Value(n) => n.clone(), o => panic!("{o:?}") };
        assert_eq!(show(&jlaude::format::format_plain(&n)), format_display(&n));
        assert_eq!(show(&format_display(&n)), format_display(&n)); // recoller l'affichage
    }
}
```

  Retirez aussi tous les `#[ignore]` de `tests/engine.rs`.
- [ ] **Step 2 :** Lancez `cargo test --test engine` : FAIL.
- [ ] **Step 3 :** Implémentez `format.rs`.
- [ ] **Step 4 :** Lancez `cargo test` : toute la suite PASS.
- [ ] **Step 5 :** Commitez avec le message `feat: formatage français des nombres`.

### Task 8 : Sauvegarde

**Files:** Modify `src/persist.rs`

**Interfaces:**
- Produces :
  - `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] pub struct SavedState { pub format_version: u32 /* = 1 */, pub lines: Vec<String>, pub angle: AngleMode, pub keypad_collapsed: bool, pub window_width: f32, pub window_height: f32, pub launch_count: u32, pub help_opened: bool }` ;
  - `impl Default for SavedState` : 1 ligne vide, `Deg`, fenêtre 900 × 560 ;
  - `pub enum Loaded { FirstLaunch(SavedState), Restored(SavedState), Recovered(SavedState) }`. `Recovered` signifie que le fichier était corrompu et a été renommé en `.bak` ;
  - `pub fn default_path() -> Option<PathBuf>` : `ProjectDirs::from("", "", "jlaude")`, puis `data_dir()/notebook.toml` ;
  - `pub fn load(path: &Path) -> Loaded` ;
  - `pub fn save(path: &Path, s: &SavedState) -> std::io::Result<()>` : écrit dans `notebook.toml.tmp`, puis renomme (écriture atomique) et crée le dossier si besoin.

**Règle :** une version de format supérieure à 1 compte comme un fichier corrompu. L'utilisateur n'est jamais bloqué.

- [ ] **Step 1 :** Écrivez les tests, dans un dossier temporaire sous `std::env::temp_dir()` avec un nom unique :
  - sauvegarder puis recharger redonne le même état → `Restored(égal)` ;
  - fichier absent → `FirstLaunch(default)` ;
  - le contenu `"pas du toml {{"` donne `Recovered(default)`, et un `notebook.toml.bak` existe ensuite ;
  - `format_version = 99` donne `Recovered`.
- [ ] **Step 2 :** Lancez `cargo test --lib persist` : FAIL.
- [ ] **Step 3 :** Implémentez la sauvegarde.
- [ ] **Step 4 :** Lancez les tests : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat: sauvegarde du bloc-notes`.

### Task 9 : Historique annuler/rétablir

**Files:** Create `src/ui/history.rs` ; Modify `src/ui/mod.rs` (`pub mod history;`)

**Interfaces:**
- Produces :
  - `#[derive(Clone, PartialEq, Debug)] pub struct Snapshot { pub text: String, pub line: usize, pub column: usize }` ;
  - `#[derive(Clone, Copy, PartialEq, Debug)] pub enum EditKind { Typing, Other }` ;
  - `pub struct History`, avec :
    - `new()` ;
    - `record(&mut self, before: Snapshot, kind: EditKind, now: Instant)` ;
    - `undo(&mut self, current: Snapshot) -> Option<Snapshot>` ;
    - `redo(&mut self, current: Snapshot) -> Option<Snapshot>` ;
    - `can_undo()`, `can_redo()`.

**Règles :**
- `record` vide la pile de rétablissement.
- Un `Typing` survenant moins d'une seconde après un `Typing` précédent, **sur la même ligne**, est regroupé avec lui : rien n'est empilé.
- Au plus 500 étapes, les plus anciennes étant supprimées.

- [ ] **Step 1 :** Écrivez les tests, avec des `Instant` construits par `base + Duration` :
  - trois `Typing` espacés de 200 ms sur la même ligne, puis `undo`, ramènent au premier `before` ;
  - un `Typing` arrivant 2 s plus tard crée une nouvelle étape ;
  - un `Typing` sur une autre ligne crée une nouvelle étape ;
  - `Other` crée toujours une étape ;
  - après `undo`, `redo` rend l'état courant ;
  - `record` après `undo` rend `can_redo()` faux ;
  - à la 501ᵉ étape, la plus ancienne est supprimée.
- [ ] **Step 2 :** Lancez `cargo test --lib ui::history` : FAIL.
- [ ] **Step 3 :** Implémentez l'historique.
- [ ] **Step 4 :** Lancez les tests : PASS.
- [ ] **Step 5 :** Commitez avec le message `feat(ui): historique d'annulation`.

### Task 10 : Fenêtre, thème et bloc-notes éditable avec résultats alignés

C'est le point le plus risqué de la spec (§12). Faites cette tâche avant le reste de l'interface.

**Files:** Create `src/ui/style.rs`, `src/ui/notebook.rs`, `assets/fonts/*` ; Modify `src/ui/mod.rs`, `src/main.rs`

**Interfaces:**
- Consumes : `evaluate_notebook`, `format_display`, `format_plain`, `History`, `Snapshot`, `EditKind`, `persist::*`.
- Produces :
  - **dans `ui/mod.rs`** :
    - `pub fn run() -> iced::Result` ;
    - `struct App { content: text_editor::Content, results: Vec<LineResult>, angle: AngleMode, history: History, theme_mode: iced::theme::Mode, saved: SavedState, save_path: Option<PathBuf>, dirty_since: Option<Instant>, first_launch: bool, help_open: bool, second: bool, suggestions: Vec<Suggestion>, selected_suggestion: usize, hovered_result: Option<usize>, mac: bool }` ;
    - `enum Message`, que chaque tâche UI étend. Variantes de base : `Edit(text_editor::Action)`, `InsertText(String)`, `ThemeChanged(Mode)`, `Tick` ;
    - helpers `fn snapshot(&self) -> Snapshot` et `fn apply_edit(&mut self, action: text_editor::Action)`. `apply_edit` :
      1. prend un instantané avant ;
      2. appelle `perform` ;
      3. appelle `history.record` si `action.is_edit()`, avec `Typing` pour `Edit::Insert` et `Other` sinon ;
      4. réévalue ;
      5. marque l'état modifié (`dirty`).
  - **dans `ui/style.rs`** :
    - `pub const LINE_HEIGHT: f32 = 28.0`, `pub const FONT_SIZE: f32 = 16.0`, `pub const CHAR_WIDTH: f32 = 9.6` (avance de JetBrains Mono = 0,6 em), `pub const NARROW_BREAKPOINT: f32 = 640.0`, `pub const MIN_SIZE: (f32, f32) = (360.0, 480.0)`, `pub const ACCENT: Color` (`#3457D5`) ;
    - `pub fn theme(mode: Mode) -> Theme` : palette claire inspirée de la maquette C (fond `#F4F6FB`, bloc-notes `#FFFFFF`, texte `#1D2433`), et sa variante sombre ;
    - `pub const MONO: Font` (JetBrains Mono) et `pub const UI_FONT: Font` (Inter).
  - **dans `ui/notebook.rs`** : `pub fn view(app: &App) -> Element<'_, Message>`.

**Approche de la vue** (vérifiée sur iced 0.14.2) :
- Un `scrollable` (id `NOTEBOOK_SCROLL`) contient un `row!` avec :
  - un `text_editor`, de hauteur fixe `line_count × LINE_HEIGHT + 2 × padding`, `Wrapping::None`, police `MONO`, `line_height(LineHeight::Absolute(LINE_HEIGHT))`, id `EDITOR` ;
  - une colonne de résultats, avec une cellule de hauteur `LINE_HEIGHT` par ligne.
  
  Comme l'éditeur ne défile jamais lui-même, l'alignement est garanti.
- Après chaque action qui déplace le curseur, faites défiler le `scrollable` (`scroll_to`) pour garder la ligne du curseur visible.
- **Cellule de résultat** :
  - `Value` : `format_display`, police `MONO` semi-grasse, couleur `ACCENT`, alignée à droite ;
  - `Error` : texte court (24 caractères au plus, suivis de `…`), couleur danger atténuée, message complet en infobulle ;
  - si la ligne est celle du curseur et que `is_incomplete()` est vrai : cellule vide ;
  - dernière ligne vide : texte d'invite gris « Tapez un calcul… » ;
  - `Empty` : rien.
- **`run()`** :
  - charge l'état depuis `persist::default_path()` ;
  - charge les polices (`.font(include_bytes!(...))`) et règle `default_font(UI_FONT)` ;
  - règle la taille de fenêtre sauvegardée et `min_size` ;
  - prend le thème de `system::theme()`, puis s'abonne à `system::theme_changes()` ;
  - place le focus sur l'éditeur au démarrage (`widget::operation::focus(EDITOR)`, ou l'équivalent 0.14).
- **Polices :** téléchargez Inter (rsms/inter, releases GitHub) et JetBrains Mono (JetBrains/JetBrainsMono, releases GitHub), au format TTF statique, avec leurs fichiers de licence OFL.

- [ ] **Step 1 :** Lancez `cargo build` : PASS.
- [ ] **Step 2 :** Lancez `cargo run`, tapez les 4 lignes du §6.1 et vérifiez :
  - chaque résultat est sur la même ligne que son expression ;
  - le résultat se met à jour à chaque frappe ;
  - une erreur incomplète reste vide tant que le curseur est sur la ligne, et apparaît quand on change de ligne ;
  - Entrée au milieu d'une ligne la coupe ; Retour arrière en début de ligne la recolle ;
  - sélectionner sur 3 lignes, puis couper et coller, fonctionne ; coller 3 lignes crée 3 résultats ;
  - avec 40 lignes, le bloc-notes défile, les résultats restent alignés et le curseur reste visible ;
  - le thème suit le mode clair ou sombre du système.
- [ ] **Step 3 :** Lancez `cargo clippy --all-targets -- -D warnings` et `cargo test` : PASS.
- [ ] **Step 4 :** Commitez avec le message `feat(ui): bloc-notes éditable avec résultats alignés`.

### Task 11 : Pavé de touches et touche « 2nde »

**Files:** Create `src/ui/keypad.rs` ; Modify `src/ui/mod.rs`

**Interfaces:**
- Consumes : `catalog::function` (infobulles), `Message::InsertText`.
- Produces :
  - `pub enum KeyAction { Insert(&'static str), NewLine, Second, Backspace }` ;
  - `pub struct KeyDef { pub label: &'static str, pub action: KeyAction, pub tip: &'static str, pub second: Option<(&'static str, KeyAction, &'static str)> }` ;
  - `pub static KEYS: [[KeyDef; 4]; 8]` ;
  - `pub fn view(app: &App) -> Element<'_, Message>` ;
  - nouvelles variantes de `Message` : `Key(usize, usize)` et `ToggleKeypad`.

**Disposition** : la grille 7 × 4 du §6.1, plus une 1ʳᵉ rangée `2nde  ^  ;  ⌫`. Pour chaque touche, la fonction secondaire est écrite en petit au-dessus d'elle (*[choix du plan]*) :

| Rangée | Touches primaires | Secondaires |
|---|---|---|
| 0 | `2nde` `^` `;` `⌫` | — `%` `mod` — |
| 1 | `sin` `cos` `tan` `π` | `asin` `acos` `atan` `e` |
| 2 | `√` `x²` `ln` `log` | `∛` (`cbrt(`) `x³` (`^3`) `eˣ` (`exp(`) `log₂` (`log2(`) |
| 3 | `(` `)` `!` `÷` | `abs(` `round(` `floor(` `ceil(` |
| 4 | `7` `8` `9` `×` | `sinh` `cosh` `tanh` — |
| 5 | `4` `5` `6` `−` | `asinh` `acosh` `atanh` — |
| 6 | `1` `2` `3` `+` | — |
| 7 | `0` `,` `ans` `=` | — |

**Comportement :**
- Une touche de fonction insère `nom(`.
- `x²` insère `^2`, `÷` insère `/`, `×` insère `*`, `−` insère `-`, `√` insère `sqrt(`.
- **`=` :**
  1. `Move(End)` ;
  2. `Edit(Enter)` (une seule étape d'annulation) ;
  3. puis focus sur l'éditeur.
- **`⌫` :** `Edit(Backspace)`.
- **`2nde` :**
  - bascule `app.second`, et la touche reste visiblement enfoncée (style actif) ;
  - les touches affichent alors leur fonction secondaire en grand ;
  - après une insertion secondaire, `second` repasse à `false`.
- **Infobulle de chaque touche** (immédiate, ou < 500 ms) : `« {tip} — insère {texte} — ou tapez {texte} »`, par exemple « sinus — insère sin( — ou tapez sin ».
- **Après chaque clic**, le focus revient à l'éditeur.
- **Fenêtre étroite :** sous `NARROW_BREAKPOINT` (via `responsive`), le pavé passe sous le bloc-notes. Un bouton « Masquer le pavé » / « Afficher le pavé » bascule `saved.keypad_collapsed`.
- **Annulation :** les insertions passent par `apply_edit` (une étape `Other`).

- [ ] **Step 1 :** Ajoutez dans `keypad.rs` un test unitaire qui vérifie que, pour chaque `Insert(s)` de `KEYS` (primaire ou secondaire), l'expression `s` complétée par `1)` (ou suivie de `2` pour les opérateurs) passe `evaluate_notebook` sans `UnknownFunction` ni `UnexpectedChar`. Lancez `cargo test --lib ui::keypad` : FAIL, puis implémentez la table jusqu'au PASS.
- [ ] **Step 2 :** Implémentez la vue.
- [ ] **Step 3 :** Lancez `cargo run` et vérifiez :
  - `sin`, puis `3`, `0`, `)` donne `sin(30)` = 0,5 ;
  - `2nde` puis `sin` insère `asin(` ;
  - `=` crée une ligne vide sous la ligne active ;
  - les infobulles s'affichent ;
  - en rétrécissant la fenêtre sous 640 px, le pavé passe dessous.
- [ ] **Step 4 :** Lancez clippy et les tests : PASS. Puis commitez avec le message `feat(ui): pavé scientifique et touche 2nde`.

### Task 12 : Barre d'actions, raccourcis, annulation, presse-papiers, résultats cliquables

**Files:** Create `src/ui/actions.rs`, `assets/icons/{undo,redo,copy,angle,trash,help}.svg` ; Modify `src/ui/mod.rs`, `src/ui/notebook.rs`

**Interfaces:**
- Consumes :
  - `catalog::{Command, KeyChord, Key, command_for, shortcut_text}` ;
  - `History` ;
  - `format_plain`.
- Produces :
  - `Message::Command(catalog::Command)` ;
  - `Message::ResultClicked(usize)` ;
  - `Message::CopyLine(usize)` ;
  - `Message::HoverResult(Option<usize>)` ;
  - `fn key_binding(&App) -> impl Fn(KeyPress) -> Option<text_editor::Binding<Message>>`, défini dans `ui/mod.rs`.

**Comportement :**
- **`key_binding`** traduit l'appui de touche en `KeyChord` :
  - `key.to_latin(physical_key)` pour les combinaisons ;
  - `F1`, `Tab`, `Escape` à partir des touches nommées ;
  - `?` à partir de `text`.
  
  Il interroge ensuite `command_for`, **avant** `Binding::from_key_press`. Ainsi, Ctrl+Maj+C donne `CopyResult` et non une copie de sélection. `AcceptSuggestion` et `Dismiss` ne valent que si `app.suggestions` n'est pas vide (pour Entrée aussi, voir la tâche 13). Sinon, le comportement par défaut s'applique.
- **Commandes** :
  - `Undo` / `Redo` : `History`, puis `Content::with_text` et `move_to(Cursor { position, selection: None })`, puis réévaluation ;
  - `ToggleAngle` : bascule le mode d'angle et réévalue ;
  - `CopyResult` : `iced::clipboard::write(format_plain(..))` du résultat de la ligne du curseur, s'il y en a un ;
  - `ClearNotebook` : `SelectAll` puis `Backspace` via `apply_edit`, donc annulable.
- **Barre d'actions** (`actions.rs`) : chaque bouton montre l'icône, le libellé et `shortcut_text(cmd, app.mac)` en petit gris.
  - Boutons : « Annuler », « Rétablir », « Copier le résultat », « DEG/RAD » (affiche le mode courant), « Effacer », « Aide ».
  - Si la largeur ne suffit pas : icône seule, avec libellé et raccourci en infobulle.
  - Boutons désactivés si l'action est impossible (`can_undo`…).
  - `app.mac = cfg!(target_os = "macos")`.
  - Le bouton `DEG`/`RAD` de l'en-tête (§6.1) envoie lui aussi `ToggleAngle`.
- **Cellule de résultat** (`notebook.rs`) :
  - `mouse_area` avec `on_enter` / `on_exit` (`HoverResult`) et `interaction(Pointer)` ;
  - un clic envoie `ResultClicked(i)`, qui insère `format_plain` à la position du curseur via `apply_edit`, puis rend le focus à l'éditeur ;
  - infobulle : « Cliquer pour insérer » ;
  - au survol, un petit bouton « Copier » apparaît (`CopyLine(i)`).

- [ ] **Step 1 :** Ajoutez dans `ui/mod.rs` le test unitaire `chord_from_keypress`, sur une fonction pure `fn chord(key: &keyboard::Key, physical: keyboard::key::Physical, modifiers: Modifiers, text: Option<&str>) -> Option<KeyChord>` :
  - Ctrl+Maj+z → `Char('z')` avec `command` et `shift` ;
  - F1 → `Key::F1` ;
  - `?` tapé → `Char('?')`.
  
  Lancez-le : FAIL. Implémentez jusqu'au PASS.
- [ ] **Step 2 :** Implémentez le reste de la tâche.
- [ ] **Step 3 :** Lancez `cargo run` et vérifiez chaque ligne du §7.3 :
  - le raccourci et le bouton font la même chose ;
  - Ctrl+Z annule une rafale de frappe en une seule fois ;
  - « Effacer » puis Ctrl+Z restaure le bloc-notes ;
  - cliquer sur `84` insère `84` au curseur ;
  - « Copier » puis coller dans un autre programme donne `84` ;
  - le résultat `1 234 567,89` est copié sous la forme `1234567,89`.
- [ ] **Step 4 :** Lancez clippy et les tests : PASS. Puis commitez avec le message `feat(ui): actions, raccourcis et annulation`.

### Task 13 : Suggestions, rappel de syntaxe, aide

**Files:** Create `src/ui/help.rs` ; Modify `src/ui/notebook.rs`, `src/ui/mod.rs`

**Interfaces:**
- Consumes :
  - `catalog::{suggestions, word_before, enclosing_function, FUNCTIONS, CONSTANTS, SHORTCUTS, chord_text}` ;
  - les `LineResult.defines`, qui fournissent la liste des variables ;
  - `Message::InsertText`.
- Produces :
  - `Message::SuggestionMove(i32)`, `Message::PickSuggestion(usize)`, `Message::HelpInsert(String)` ;
  - `pub fn help::view(app: &App) -> Element<'_, Message>`.

**Comportement :**
- **Suggestions :**
  - Après un `Edit::Insert(c)` où `c` est une lettre, on calcule `suggestions(word_before(ligne, col), variables)`. Tout autre caractère, un déplacement du curseur ou Échap vident la liste.
  - La liste s'affiche dans une surcouche (`stack!`), sous la ligne du curseur, à `x = col × CHAR_WIDTH` et `y = (ligne + 1) × LINE_HEIGHT`, moins le défilement. Chaque entrée montre le libellé et le détail en gris. L'entrée sélectionnée est surlignée.
  - Tab ou Entrée (via `key_binding`, quand la liste est ouverte) remplacent le mot partiel par `insert`. La technique : `Select(WordLeft)`, puis `Paste`.
  - ↑ et ↓ changent la sélection, et le clic choisit l'entrée.
- **Rappel de syntaxe :** quand la liste est fermée et que `enclosing_function` renvoie une fonction, une ligne discrète affiche `syntax`, à la même position que la liste.
- **Aide (`help.rs`)** :
  - Elle remplace la zone du pavé (ou s'affiche sous le bloc-notes en mode étroit), dans un `scrollable`.
  - Elle s'ouvre par `ToggleHelp` (bouton « Aide », F1, `?`). Elle se ferme par Échap, par le bouton ou par le bouton « Fermer » en haut du panneau.
  - Elle est entièrement générée depuis le catalogue, en 4 sections, avec ces titres :
    1. « Fonctions et constantes » : syntaxe, libellé, exemple cliquable ;
    2. « Opérateurs », dans l'ordre des priorités du §8.2 ;
    3. « Syntaxe » : virgule décimale, `;` entre les arguments, `ans`, `nom = valeur`, `%` ;
    4. « Raccourcis clavier » : toute la table `SHORTCUTS`, plus les raccourcis d'édition standard (Ctrl+C/X/V/A).
  - Un clic sur un exemple envoie `HelpInsert(exemple)`.
  - La première ouverture règle `saved.help_opened = true`.
- **Rappel en bas du bloc-notes :** la ligne « Appuyez sur F1 ou ? pour voir toutes les fonctions et raccourcis » s'affiche tant que `!saved.help_opened && saved.launch_count <= 5`.

- [ ] **Step 1 :** Lancez `cargo run` et vérifiez :
  - taper `si` propose `sin(x)` et `sinh(x)` ;
  - Tab donne `sin(` ;
  - dans `round(3,1; `, le rappel `round(x; décimales)` s'affiche ;
  - F1, `?` et le bouton ouvrent l'aide, et Échap la ferme ;
  - cliquer sur un exemple de l'aide l'insère ;
  - chaque fonction du §8.3 et chaque raccourci du §7.3 apparaissent dans l'aide.
- [ ] **Step 2 :** Lancez clippy et les tests : PASS. Puis commitez avec le message `feat(ui): suggestions, rappel de syntaxe et aide`.

### Task 14 : Premier lancement, sauvegarde automatique, fermeture

**Files:** Modify `src/ui/mod.rs`, `src/ui/notebook.rs`

**Interfaces:**
- Consumes : `persist::{load, save, default_path, Loaded, SavedState}`.
- Produces :
  - `Message::Tick` (abonnement `iced::time::every(250 ms)`) ;
  - `Message::Resized(Size)` (`window::resize_events`) ;
  - `Message::CloseRequested` (`window::close_requests`, avec `exit_on_close_request(false)`).

**Comportement :**
- **Au démarrage** : `launch_count += 1`.
- **Selon le résultat de `load`** :
  - `FirstLaunch` : `first_launch = true` ;
  - `Restored` : on recharge les lignes, le mode d'angle, l'état du pavé et la taille de fenêtre ;
  - `Recovered` : bloc-notes vide, et un message discret d'une ligne pendant 5 s (« Le bloc-notes précédent était illisible ; une copie a été gardée (notebook.toml.bak) »).
- **Premier lancement** (§6.4) :
  - l'éditeur est vide, avec `placeholder("12 * (3 + 4)\ntva = 0,2\n100 * (1 + tva)")` ;
  - la colonne de résultats affiche en gris l'évaluation de ces 3 lignes (`84`, `0,2`, `120`) ;
  - la première action d'édition règle `first_launch = false`, ce qui fait disparaître les deux ;
  - les exemples ne sont jamais sauvegardés.
- **Sauvegarde automatique** :
  - chaque modification (texte, mode d'angle, pavé, aide, taille) règle `dirty_since = Some(now)` ;
  - à chaque `Tick`, si `dirty_since` remonte à plus de 300 ms : `save`, puis `dirty_since = None` ;
  - une erreur d'écriture n'interrompt rien et s'affiche sur une ligne discrète.
- **Fermeture** : `save` immédiate, puis `window::close`.

- [ ] **Step 1 :** Lancez `cargo run` avec `XDG_DATA_HOME` pointant vers un dossier vide : les exemples s'affichent. Tapez `2+2`, fermez, puis relancez : la ligne `2+2` = 4 est restaurée, les exemples ont disparu, et le mode d'angle et la taille de fenêtre sont conservés. Remplacez enfin le fichier par du texte invalide, puis relancez : le message s'affiche et le fichier `.bak` existe.
- [ ] **Step 2 :** Lancez clippy et les tests : PASS. Puis commitez avec le message `feat(ui): premier lancement et sauvegarde automatique`.

### Task 15 : Vérification finale et liste de contrôle manuelle

**Files:** Create `docs/verification-manuelle.md`

- [ ] **Step 1 :** Écrivez `docs/verification-manuelle.md`, une liste à cocher qui reprend chaque puce des §6.1 à 6.5, §7.1 à 7.3 et §9, avec le résultat attendu. Ajoutez une colonne par système (Linux, Windows, macOS).
- [ ] **Step 2 :** Lancez `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` : tout passe.
- [ ] **Step 3 :** Lancez `cargo build --release`, puis déroulez la liste de contrôle sous Linux et cochez-la. Toute ligne en échec donne lieu à une correction avant de commiter.
- [ ] **Step 4 :** Commitez avec le message `docs: liste de vérification manuelle`.

---

## Limites connues (acceptées pour la version 1)

- **Lignes trop longues :** une expression plus large que le bloc-notes est coupée visuellement (pas de retour à la ligne), afin que les résultats restent alignés. Elle reste éditable au clavier.
- **Vérification de l'interface :** elle est manuelle. Les tests automatiques couvrent le moteur, le formatage, le catalogue, la sauvegarde, l'historique et la traduction des touches.

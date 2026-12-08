# AGENTS.md — consignes pour les agents de code

Jlaude est une calculatrice de bureau « bloc-notes de calcul », écrite en Rust avec iced. Ses cibles sont Windows, macOS et Linux. Le [README](README.md) décrit ce qu'elle fait. La [spécification](docs/superpowers/specs/2026-12-08-jlaude-calculatrice-design.md) fait autorité : en cas de doute ou de conflit, c'est elle qui tranche.

## Commandes

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test   # obligatoire avant chaque commit
cargo run --release                                                            # lancer l'application
cargo build --profile dist                                                     # binaire de distribution
```

Si `cargo` n'est pas dans le `PATH`, utilisez `~/.cargo/bin/cargo`.

## Règles du projet

- **Langue.** Interface, messages d'erreur, commentaires, documentation et messages de commit sont en **français**. Les messages de commit suivent le style conventionnel : `feat(ui): …`, `fix(engine): …`, `docs: …`, `ci: …`.
- **Rien à deviner (spec §6.5).** Tout ce qui est utilisable doit être indiqué dans l'interface : raccourci visible ou en infobulle, entrée dans l'aide. Aucune action ne doit être accessible uniquement par un raccourci, un clic droit ou un geste caché.
- **Source unique : `src/catalog.rs`.** Les fonctions, constantes et raccourcis se déclarent là, et nulle part ailleurs. Ce fichier alimente l'aide, les infobulles, les suggestions et le clavier. Une fonction ajoutée au catalogue doit aussi être évaluable : un test vérifie chaque exemple du catalogue.
- **Moteur sans interface.** `src/engine/` et `src/format.rs` ne dépendent pas d'iced. L'interface appelle `engine::evaluate_notebook(&[&str], AngleMode)` sur tout le bloc-notes à chaque modification, et ne contient aucune logique de calcul.
- **Pas de panique sur une saisie utilisateur.** Toute entrée, collée ou tapée, doit donner un résultat ou une erreur, rapidement : le bloc-notes est réévalué à chaque frappe et au démarrage.
  - Imbrication bornée : `MAX_DEPTH` = 200, au-delà l'erreur est « Expression trop complexe ».
  - Valeurs bornées : |x| ≥ 10¹⁰⁰⁰⁰ donne « Nombre trop grand », et |x| < 10⁻¹⁰⁰⁰⁰ est ramené à 0.
  - Factorielle limitée à 3000.
  - Trigonométrie en RAD refusée au-delà de 10¹⁰⁰⁰.

  Tout nouveau calcul coûteux doit être borné de la même façon, avec un test de durée.
- **Précision.** Le calcul se fait en décimal avec `dashu-float` : `WORK_PREC` = 50 chiffres et `MATH_PREC` = 60 pour les fonctions transcendantes. Le résultat est affiché avec au plus 15 chiffres significatifs.
  - Les valeurs remarquables en DEG doivent être exactes (`sin(30) = 0,5`).
  - Aucun résidu binaire ne doit apparaître (`0,1 + 0,2 = 0,3`).
- **Affichage.** Le séparateur de milliers est U+202F (espace fine insécable) et le signe moins U+2212. La notation scientifique s'écrit `1,234 × 10¹⁸`. La copie et l'insertion au clic utilisent la forme brute (`format_plain`, sans séparateur).
- **Sauvegarde.** Le format est TOML, avec `format_version` obligatoire, écrit de façon atomique (`.tmp`, `sync_all`, puis renommage).
  - Un fichier illisible est renommé en `.bak`.
  - Les lignes d'exemple du premier lancement ne sont **jamais** écrites. Rien n'est sauvegardé tant que l'utilisateur n'a rien tapé.
  - Tout nouveau champ de `SavedState` doit rester compatible avec les fichiers existants grâce à `#[serde(default)]`.

## Pièges connus

- **Clavier iced : lire `modified_key`, pas `key`, pour les touches nommées.** `key` ignore les modificateurs, y compris Verr Num : le 9 du pavé numérique y apparaît comme `PageUp`, le 3 comme `PageDown`, le 8 et le 2 comme ↑ et ↓. Pour les raccourcis-lettres, on passe par `key.to_latin(physical_key)`, qui reste correct sur un clavier AZERTY.
- **Touche de commande selon le système.** `modifiers.command()` vaut ⌘ (LOGO) sur macOS et Ctrl ailleurs. Dans les tests de raccourcis, utilisez `Modifiers::COMMAND`, jamais `Modifiers::CTRL`, sinon ils échouent sur macOS.
- **Colonnes du curseur.** Le `text_editor` d'iced (cosmic-text) donne la colonne du curseur en **octets**. Pour le catalogue, convertissez-la en caractères avec `char_col`.
- **Raccourcis sans focus.** Quand l'éditeur a le focus, `key_binding` traite les raccourcis. Sinon, c'est l'abonnement global (`listen_with`), qui ne reçoit que les événements non capturés. Ces deux chemins ne doivent jamais déclencher deux fois la même commande.
- **Glyphes.** Inter n'a pas `∛` ni `∜`, et JetBrains Mono n'a pas `ˣ`, `ʸ`, `∛` ni `∜`. Utilisez `³√` et vérifiez qu'un nouveau symbole existe dans la police qui l'affichera.
- **Pile.** Les versions de débogage peuvent déborder une pile de 1 Mo (thread principal Windows) près de la profondeur 200. Les versions release n'ont pas ce problème.

## Tests

- **Logique pure et sans affichage.** Moteur, formatage, catalogue, sauvegarde, historique, suggestions, mise en page et traduction des touches sont testés unitairement. Les tests d'intégration sont dans `tests/engine.rs`.
- **Méthode.** Corrigez un bug en écrivant d'abord un test qui le reproduit. Pour l'interface, extrayez la décision dans une fonction pure et testez-la. Les tests d'interface construisent des `KeyPress` réalistes, avec `modified_key` cohérent avec `key`.
- **Ce qui ne peut pas être vérifié automatiquement.** Un agent ne voit pas l'écran. Pour l'interface, vérifiez au minimum que `timeout 5 ./target/release/jlaude` sort avec le code 124 (l'application tourne toujours, sans panique). Signalez ensuite les contrôles visuels à faire, et mettez à jour [docs/verification-manuelle.md](docs/verification-manuelle.md) si un comportement décrit change.

## Publication

- Les binaires se compilent sur GitHub Actions (`.github/workflows/release.yml`), déclenché par une étiquette `vX.Y.Z` qui correspond à `version` dans `Cargo.toml`.
- On ne compile pas pour macOS en local : il faudrait le SDK Apple.
- Ne poussez pas, ne créez pas d'étiquette et ne publiez pas sans l'accord explicite du mainteneur.

## Écarts assumés par rapport à la spécification

- **Pavé.** Il a 8 rangées : une rangée `2nde ^ ; ⌫` s'ajoute en haut.
- **Barre d'actions.** Elle a trois niveaux selon la largeur : complet (icône, libellé, raccourci), intermédiaire (raccourci en infobulle), icônes seules.
- **Sauvegarde sous Windows.** Le fichier est dans `%APPDATA%\jlaude\data\` (choix de la crate `directories`), et non dans `%APPDATA%\jlaude`.
- **Fenêtre étroite et basse.** Le pavé se replie automatiquement, et cet état est mémorisé.
- **Limites connues de la version 1.**
  - Une ligne trop longue est coupée visuellement, sans retour à la ligne, pour garder les résultats alignés.
  - Deux instances ouvertes en même temps écrasent mutuellement leur sauvegarde.
  - Un nom partiel tapé (`t`, `tv`) affiche brièvement « Variable inconnue ».

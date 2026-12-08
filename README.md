# Jlaude

**Jlaude** est une calculatrice de bureau pour Windows, macOS et Linux, pensée comme un **bloc-notes de calcul** : chaque ligne est un calcul qu'on peut modifier à tout moment, et son résultat s'affiche à droite, à jour à chaque frappe.

```
┌ Jlaude ──────────────────── DEG ┬───────────────────┐
│ tva = 0,2                   0,2 │ 2nde  ^   ;   ⌫   │
│ 12 * (3 + 4)                 84 │ sin cos tan  π    │
│ ans * (1 + tva)           100,8 │  √  x²  ln  log   │
│ sin(30) + 1|                1,5 │  (   )   !   ÷    │
│                                 │  7   8   9   ×    │
│                                 │  4   5   6   −    │
│                                 │  1   2   3   +    │
│                                 │  0   ,  ans  =    │
└─────────────────────────────────┴───────────────────┘
```

Elle vise à être plus belle et plus pratique que les calculatrices habituelles, en réglant deux défauts :

- **Corriger une faute de frappe est facile.** Le bloc-notes est un vrai éditeur de texte sur plusieurs lignes : on clique, on sélectionne (à la souris ou avec Maj + flèches), on corrige n'importe où.
- **Réutiliser un calcul est immédiat.** Il y a `ans`, des variables nommées (`tva = 0,2`), et un clic sur un résultat l'insère au curseur.

Elle doit aussi se comprendre **dès le premier lancement**, sans rien deviner. Chaque raccourci est affiché dans l'interface, chaque touche a une infobulle, des suggestions apparaissent pendant la frappe, et une aide complète s'ouvre avec F1 ou `?`.

## Fonctionnalités

- **Calcul décimal exact.** `0,1 + 0,2 = 0,3`, calculé avec 50 chiffres significatifs et affiché avec au plus 15.
- **Affichage à la française.** Virgule décimale, espace fine entre les milliers (`1 234 567,89`), notation scientifique au-delà de 10¹⁵ ou en dessous de 10⁻⁹ (`1,234 × 10¹⁸`).
- **Calcul scientifique :**
  - trigonométrie, en DEG ou RAD, avec des valeurs remarquables exactes : `sin(30) = 0,5`, `cos(90) = 0` ;
  - fonctions hyperboliques ;
  - `sqrt`/`√`, `cbrt`, `exp` ;
  - `ln`, `log`, `log2`, `log(x; base)` ;
  - `abs`, `round`, `floor`, `ceil` ;
  - `n!`, `%`, `mod` ;
  - les constantes `pi`/`π` et `e`.
- **Syntaxe naturelle.**
  - Les arguments se séparent par `;` : `round(3,14159; 2)`.
  - La multiplication peut être implicite : `2pi`, `3(4+1)`.
  - La puissance s'associe à droite : `2^3^2 = 512`.
- **Pavé scientifique toujours visible**, avec une touche « 2nde » pour les fonctions secondaires. Il passe sous le bloc-notes quand la fenêtre est étroite, et peut être replié.
- **Annuler et Rétablir** sur tout le document, y compris l'effacement complet du bloc-notes.
- **Messages d'erreur utiles**, par exemple : « Fonction inconnue : sni, vouliez-vous dire sin ? ».
- **Sauvegarde automatique** environ 300 ms après chaque modification et à la fermeture, puis restauration au lancement suivant.
- **Thème clair par défaut.** Une variante sombre suit le thème du système. Les polices sont embarquées : Inter pour l'interface, JetBrains Mono pour les expressions.

L'interface est en français uniquement.

## Raccourcis

Sur macOS, `Ctrl` devient `⌘`.

| Raccourci | Action |
|---|---|
| Entrée | Nouvelle ligne (coupe la ligne au curseur) |
| Ctrl + Z / Ctrl + Maj + Z (ou Ctrl + Y) | Annuler / Rétablir |
| Ctrl + D | Basculer DEG / RAD |
| Ctrl + Maj + C | Copier le résultat de la ligne active |
| Ctrl + Maj + Retour arrière | Effacer le bloc-notes (annulable) |
| F1 ou `?` | Ouvrir / fermer l'aide |
| Tab | Accepter une suggestion |
| Échap | Fermer les suggestions ou l'aide |

Les raccourcis d'édition habituels (copier, coller, tout sélectionner…) fonctionnent aussi.

## Installation

Les binaires de chaque version sont sur la page [Releases](https://github.com/jjth/jlaude/releases).

| Système | Archive | Remarque |
|---|---|---|
| Linux x86_64 | `jlaude-X.Y.Z-linux-x86_64.tar.gz` | Exige la glibc 2.35 ou plus récente (Ubuntu 22.04, Debian 12…). |
| Windows x86_64 | `jlaude-X.Y.Z-windows-x86_64.zip` | Le binaire n'est pas signé : SmartScreen peut demander « Exécuter quand même ». |
| macOS 11+ (Apple Silicon et Intel) | `jlaude-X.Y.Z-macos-universal.zip` | `Jlaude.app` a une signature ad hoc : au premier lancement, faites clic droit → Ouvrir. |

Le fichier `SHA256SUMS.txt` de la release permet de vérifier les archives : `sha256sum -c SHA256SUMS.txt`.

### Où est enregistré le bloc-notes

| Système | Fichier |
|---|---|
| Linux | `~/.local/share/jlaude/notebook.toml` |
| macOS | `~/Library/Application Support/jlaude/notebook.toml` |
| Windows | `%APPDATA%\jlaude\data\notebook.toml` |

Pour revenir à l'état d'un premier lancement, avec les exemples, supprimez ce fichier. Si le fichier est illisible, il est renommé en `.bak` et Jlaude démarre avec un bloc-notes vide.

## Compiler depuis les sources

Il faut Rust stable (1.85 ou plus récent pour l'édition 2024 ; développé avec 1.100), installé via [rustup](https://rustup.rs).

```sh
cargo run --release          # lancer
cargo test                   # tests
cargo build --profile dist   # binaire de distribution (LTO, symboles retirés) : target/dist/jlaude
```

Sous Linux, la compilation n'a pas besoin de bibliothèque système particulière sur un bureau courant. Sur une machine minimale, installez `libxkbcommon-dev`, `libwayland-dev` et `pkg-config`.

Chaque commit doit passer :

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Publier une version

La compilation des trois systèmes se fait sur GitHub Actions. On ne compile pas pour macOS depuis Linux, faute de SDK Apple.

1. Mettez à jour `version` dans `Cargo.toml`, puis commitez.
2. Créez et poussez l'étiquette correspondante :
   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```
3. Le workflow **Release** construit les trois archives et publie une Release GitHub avec `SHA256SUMS.txt`.

| Workflow | Déclencheur | Rôle |
|---|---|---|
| `.github/workflows/ci.yml` | push sur `master`, pull request | fmt, clippy et tests sur Linux, Windows et macOS |
| `.github/workflows/release.yml` | étiquette `v*`, ou lancement manuel depuis l'onglet Actions | binaires Linux (compilés sous Ubuntu 22.04), Windows (CRT statique, sans console) et macOS (`.app` universel) ; publication seulement pour une étiquette |

## Architecture

Un seul paquet Rust. Le moteur de calcul ne dépend pas de l'interface.

```
src/
├── engine/        moteur de calcul (sans dépendance d'interface)
│   ├── lexer.rs   analyse lexicale
│   ├── parser.rs  analyse syntaxique vers un arbre
│   ├── eval.rs    évaluation d'un bloc-notes entier (ans, variables, DEG/RAD)
│   ├── math.rs    fonctions transcendantes en décimal (dashu-float)
│   ├── number.rs  nombres décimaux, précision et bornes
│   └── error.rs   erreurs et leurs messages
├── format.rs      affichage des nombres à la française
├── catalog.rs     source unique des fonctions, constantes et raccourcis
├── persist.rs     sauvegarde TOML (écriture atomique, .bak si fichier corrompu)
└── ui/            interface iced 0.14 (bloc-notes, pavé, aide, suggestions…)
```

- **API du moteur :** `engine::evaluate_notebook(&[&str], AngleMode) -> Vec<LineResult>`. L'interface rappelle cette fonction sur tout le bloc-notes à chaque modification.
- **Source unique :** `catalog.rs` alimente le panneau d'aide, les infobulles, les suggestions et la gestion du clavier, ce qui empêche l'affichage de diverger du comportement réel.

## Documentation

- [Spécification](docs/superpowers/specs/2026-12-08-jlaude-calculatrice-design.md) : intention, interface, comportements, langage d'expression.
- [Plan d'implémentation](docs/superpowers/plans/2026-12-08-jlaude-calculatrice.md).
- [Liste de vérification manuelle](docs/verification-manuelle.md) : contrôles de l'interface à faire sur chaque système.

## Licence

Jlaude est distribué sous licence [MIT](LICENSE).

## Licences tierces

- Polices **Inter** et **JetBrains Mono** : SIL Open Font License 1.1 (`assets/fonts/*-OFL.txt`).
- Icônes **Lucide** : licence ISC (`assets/icons/LICENSE-lucide.txt`).

Ces licences sont incluses dans chaque archive publiée.

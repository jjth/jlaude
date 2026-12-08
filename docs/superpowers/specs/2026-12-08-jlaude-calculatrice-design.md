# Jlaude : spécification de la calculatrice

Date : 2026-12-08
Statut : validée

## 1. Intention

Jlaude est une calculatrice de bureau pour Windows, macOS et Linux. Le but est qu'elle soit **plus belle et plus pratique que les autres**. C'est un projet personnel, écrit en Rust.

Deux défauts des calculatrices habituelles motivent le projet :

1. **Corriger une erreur de saisie est pénible.** On voit mal ce qu'on a tapé, et on ne peut pas facilement sélectionner le passage fautif pour le corriger.
2. **Réutiliser un calcul précédent est difficile.** On doit souvent retaper un résultat ou une expression déjà saisis.

Le calcul scientifique est également demandé.

Exigence transversale : Jlaude doit rester **ergonomique et facile à comprendre, y compris lorsqu'on l'ouvre pour la première fois**. En cas de doute, on choisit ce qui se découvre sans explication.

## 2. Objectifs, non-objectifs, anti-objectifs

### Objectifs (version 1)

- Un bloc-notes de calcul : chaque ligne est une expression éditable, et son résultat s'affiche à droite, mis à jour à chaque frappe.
- La correction directe de n'importe quelle partie de n'importe quelle ligne, à la souris ou au clavier.
- La réutilisation des calculs précédents : `ans`, des variables nommées, et un clic sur un résultat pour l'insérer.
- Le calcul scientifique : trigonométrie, logarithmes, puissances, racines, factorielle et constantes.
- Un pavé de touches scientifiques toujours visible.
- Le même rendu soigné sur Windows, macOS et Linux.
- La sauvegarde automatique du bloc-notes entre deux lancements.

### Non-objectifs (version 1)

Ces points pourront venir plus tard, mais n'entrent pas dans la version 1 :

- installateurs ou paquets par plateforme, et mises à jour automatiques ;
- traduction : l'interface est en français uniquement ;
- travail spécifique d'accessibilité (lecteur d'écran, etc.) au-delà de ce que le framework fournit ;
- graphiques de fonctions ;
- conversions d'unités ou de devises ;
- calcul symbolique : résolution d'équations, dérivées, simplification ;
- plusieurs bloc-notes ou onglets.

### Anti-objectifs (échec même si « ça marche »)

- Une interface qu'il faut apprendre avant de pouvoir s'en servir, ou qui déroute au premier lancement.
- Des erreurs d'arrondi visibles, comme `0,1 + 0,2 = 0,30000000000000004`.
- Une saisie qui fait perdre le travail, par exemple une ligne effacée sans possibilité d'annuler ou un bloc-notes perdu à la fermeture.
- Un rendu qui paraît bricolé ou très différent d'un système à l'autre.

## 3. Contraintes

- Langage : Rust, toolchain stable (1.100 au moment de l'écriture), edition 2024. Le projet `jlaude` existe déjà, sous forme de crate binaire.
- Plateformes : Windows 10+, macOS 12+ et Linux de bureau (X11 et Wayland).
- La seule chaîne de compilation est cargo. Il n'y a ni Node.js ni outils web dans la chaîne de build.
- Chaque commit doit passer `cargo fmt --check`, `cargo clippy -- -D warnings` et `cargo test`.

## 4. Approches envisagées

Le choix de fond, c'est la technologie de l'interface. Ce choix a été laissé au rédacteur ; il peut être revu.

| Approche | Avantages | Inconvénients |
|---|---|---|
| **A. iced** (GUI 100 % Rust, architecture Elm) — **retenue** | Tout en Rust, en cohérence avec l'envie d'un projet Rust. Rendu identique sur les trois systèmes, car il est dessiné par l'application elle-même. Thèmes et styles entièrement personnalisables. Binaire unique. | La saisie ligne par ligne avec les résultats alignés demande un peu de travail sur mesure. Moins de widgets tout faits que le web. |
| B. Tauri 2 (moteur en Rust, interface en HTML/CSS/TS) | Le plus rapide pour obtenir un rendu très soigné, et les maquettes se transposent presque directement. | Ajoute toute une chaîne web (TypeScript, bundler). Une grande partie du code n'est plus en Rust. La webview diffère selon le système. |
| C. egui (mode immédiat) | Très simple à démarrer. | Son allure « outil de développeur » se personnalise difficilement, ce qui va contre l'objectif « plus belle ». |

Slint a aussi été considéré. Il a été écarté, car iced couvre le même besoin sans imposer un langage de description d'interface séparé.

**Approche retenue : A (iced).** Le moteur de calcul est une bibliothèque Rust pure, indépendante de l'interface, ce qui permettrait de passer à B plus tard sans le réécrire.

## 5. Décisions validées avec le demandeur

- **Interaction :** un bloc-notes de calcul (et non une calculatrice à touches classique).
- **Disposition :** le bloc-notes à gauche et le pavé de touches scientifiques toujours visible à droite. C'est la maquette « C » : interface claire et nette, résultats en bleu.
- **Édition :** le bloc-notes se comporte comme un véritable éditeur de texte sur plusieurs lignes : sélection sur plusieurs lignes, collage de plusieurs lignes, Entrée qui coupe une ligne, Retour arrière qui recolle (§7.1). Le demandeur accepte que ce soit la partie la plus longue de l'interface.
- **Facilité de prise en main** dès le premier lancement (voir §1).
- Installation, mises à jour, langues et accessibilité sont reportées à plus tard.

Les choix détaillés ci-dessous ont été proposés par le rédacteur et acceptés tels quels par le demandeur, sauf ceux marqués *[choix du rédacteur]*. Ces derniers ont été tranchés après la discussion.

## 6. Interface

### 6.1 Disposition

```
┌ Jlaude ──────────────────── DEG ┬───────────────────┐
│ 12 * (3 + 4)                 84 │ sin cos tan  π    │
│ tva = 0,2                   0,2 │  √  x²  ln  log   │
│ ans * (1 + tva)           100,8 │  (   )   !   ÷    │
│ sin(30) + 1|                1,5 │  7   8   9   ×    │
│ Tapez un calcul…                │  4   5   6   −    │
│                                 │  1   2   3   +    │
│                                 │  0   ,  ans  =    │
└─────────────────────────────────┴───────────────────┘
```

- **En-tête :** le nom « Jlaude » et un indicateur `DEG` / `RAD`, cliquable pour basculer d'une unité d'angle à l'autre.
- **Bloc-notes (gauche) :**
  - Une ligne par calcul. L'expression est alignée à gauche, en police à chasse fixe ; le résultat est aligné à droite, en couleur d'accent.
  - La ligne qui a le focus est surlignée.
  - La dernière ligne, vide, affiche le texte d'invite « Tapez un calcul… ».
  - Le bloc-notes défile verticalement.
- **Pavé (droite) :**
  - 7 rangées de 4 touches, comme sur la maquette.
  - Les touches d'opérateur `÷ × − + =` sont dans la couleur d'accent, en fond plein.
  - Touches retenues :
    - `sin cos tan π`
    - `√ x² ln log`
    - `( ) ! ÷`
    - `7 8 9 ×`
    - `4 5 6 −`
    - `1 2 3 +`
    - `0 , ans =`
  - Les autres fonctions (asin, acos, atan, sinh…, `e`, `^`, `mod`, `exp`, `abs`, etc.) sont accessibles par une touche « 2nde ». Elles se tapent aussi au clavier.
    - Cette touche bascule une partie des touches vers leur fonction secondaire, comme sur les calculatrices scientifiques *[choix du rédacteur]*.
    - La fonction secondaire de chaque touche est **écrite en petit au-dessus de la touche**, en permanence (voir §6.5).
- **Barre d'actions** en haut du bloc-notes. Chaque bouton porte une icône **et** un libellé court, et son raccourci est affiché (voir §6.5). Boutons :
  - Annuler et Rétablir ;
  - Copier le résultat ;
  - DEG/RAD ;
  - Effacer le bloc-notes ;
  - Aide (`?`).

### 6.2 Fenêtre adaptative

- Si la fenêtre est large, le bloc-notes et le pavé sont côte à côte.
- Si elle devient trop étroite *[choix du rédacteur : seuil vers 640 px de large]*, le pavé passe sous le bloc-notes.
- Le pavé peut être replié par un bouton ; l'état replié est mémorisé.
- Taille minimale de la fenêtre : environ 360 × 480 px.

### 6.3 Thème

- L'interface est claire par défaut, comme sur la maquette C : fond très légèrement bleuté, bloc-notes sur fond blanc, accent bleu (env. `#3457D5`).
- Une variante sombre suit automatiquement le thème du système.
- Polices embarquées, pour un rendu identique partout *[choix du rédacteur]* :
  - une sans-serif pour l'interface (Inter, par exemple) ;
  - une à chasse fixe pour les expressions (JetBrains Mono, par exemple).
  
  Elles doivent être sous licence libre (OFL).

### 6.4 Premier lancement

- Le bloc-notes contient 2 ou 3 lignes d'exemple qui montrent les possibilités, par exemple :
  - `12 * (3 + 4)`
  - `tva = 0,2`
  - `100 * (1 + tva)`
  
  Ces lignes sont affichées en grisé. Elles disparaissent dès la première frappe ou le premier clic sur une touche.
- Le curseur est déjà placé sur la ligne vide : on peut taper tout de suite.
- Survoler une touche affiche une infobulle avec son nom complet et son raccourci clavier (§6.5).

### 6.5 Rien à deviner (exigence du demandeur)

L'utilisateur ne doit **jamais avoir à deviner** une touche, un raccourci, une fonction ou une syntaxe. Tout ce qui est utilisable doit être indiqué dans l'interface elle-même. Concrètement :

- **Raccourcis visibles.**
  - Chaque bouton de la barre d'actions affiche son raccourci clavier, adapté au système (`Ctrl` sur Windows et Linux, `⌘` sur macOS) :
    - à côté du libellé si la place le permet ;
    - sinon dans une infobulle qui apparaît rapidement (moins de 500 ms).
  - Aucune action n'est accessible *uniquement* par un raccourci.
- **Touches du pavé.**
  - Chaque touche a une infobulle qui indique :
    - son nom complet (« sinus ») ;
    - ce qu'elle insère (`sin(`) ;
    - l'équivalent clavier s'il y en a un (« ou tapez `sin` »).
  - Les fonctions secondaires sont écrites en permanence au-dessus des touches (§6.1).
  - Quand « 2nde » est active, la touche reste visiblement enfoncée, et les touches affichent leur fonction secondaire.
- **Panneau d'aide (`?`, F1).** Il s'ouvre par-dessus le pavé, sans masquer le bloc-notes. On le ferme par Échap ou par le même bouton. Il présente, sur une seule page qu'on peut faire défiler :
  1. la liste **complète** des fonctions et constantes, avec leur syntaxe et un exemple ;
  2. les opérateurs et leurs priorités ;
  3. la syntaxe : virgule décimale, `;` entre les arguments, `ans`, variables, `%` ;
  4. **tous** les raccourcis clavier.

  Un clic sur une fonction ou un exemple l'insère dans la ligne active.
- **Suggestions pendant la frappe.**
  - Dès qu'on tape les premières lettres d'un nom (`si`…), une petite liste propose les fonctions, constantes et variables qui commencent ainsi, avec leur syntaxe (`sin(x)`, `sinh(x)`).
  - Tab ou Entrée accepte la suggestion, et Échap ferme la liste.
  - On peut l'ignorer et continuer à taper.
- **Syntaxe d'une fonction.** Quand le curseur est à l'intérieur de `fonction(…)`, une info discrète sous la ligne en rappelle la syntaxe (« `round(x; décimales)` »).
- **Messages d'erreur utiles.** Chaque message dit quoi faire quand c'est possible : « Fonction inconnue : sni, vouliez-vous dire sin ? » ou « Séparez les arguments par ; ».
- **Premier lancement.** Une ligne d'invite discrète, en bas du bloc-notes, signale l'aide : « Appuyez sur F1 ou ? pour voir toutes les fonctions et raccourcis ». Elle disparaît après quelques utilisations.
- **Rien de caché.** Aucun comportement important ne dépend d'un clic droit, d'un appui long ou d'un geste non signalé. Le clic sur un résultat (insertion) et le bouton « Copier » sont signalés au survol : le curseur change, et une infobulle indique « Cliquer pour insérer ».

## 7. Comportements

### 7.1 Saisie et édition

- Taper au clavier modifie la ligne active.
- Une touche du pavé insère son texte **à la position du curseur**. Les fonctions insèrent `nom(`, avec le curseur après la parenthèse. `x²` insère `^2`.
- **Le bloc-notes se comporte comme un seul document texte, sur plusieurs lignes** (décision du demandeur). Chaque ligne de texte correspond à un calcul. Concrètement :
  - **Entrée** coupe la ligne à la position du curseur, comme dans un éditeur de texte. En fin de ligne, elle crée donc une nouvelle ligne vide en dessous.
  - La touche **`=` du pavé** ne coupe jamais la ligne : elle crée une nouvelle ligne vide sous la ligne active, et y place le curseur.
  - **Retour arrière** en début de ligne recolle la ligne à la fin de la précédente. **Suppr** en fin de ligne y ramène la ligne suivante. Sur une ligne vide, la ligne disparaît.
  - **Sélection** :
    - Un clic place le curseur.
    - Glisser à la souris ou Maj + flèches sélectionne, **y compris sur plusieurs lignes**.
    - Double-clic : sélectionne un mot. Triple-clic : sélectionne la ligne.
    - Ctrl/Cmd + A sélectionne tout le bloc-notes.
  - **Couper, copier et coller** une sélection sur plusieurs lignes fonctionne comme dans un éditeur de texte. On copie le texte des expressions, pas les résultats.
  - **Coller un texte de plusieurs lignes** insère autant de lignes, donc autant de calculs.
  - **Flèches haut et bas** : passer à la ligne précédente ou suivante, en gardant si possible la colonne. Origine/Fin vont au début ou à la fin de la ligne, Ctrl/Cmd + Origine/Fin au début ou à la fin du bloc-notes.
- Le résultat se recalcule à chaque frappe. Une expression incomplète (`12 * (`) n'affiche pas d'erreur tant qu'on est en train de la taper ; elle affiche simplement un résultat vide *[choix du rédacteur : l'erreur ne s'affiche qu'une fois la ligne quittée ou validée]*.
- Annuler et Rétablir (Ctrl+Z / Ctrl+Maj+Z, Cmd sur macOS) couvrent toutes les modifications, y compris la suppression de lignes et l'effacement du bloc-notes.
  - Il y a un seul historique, pour tout le document.
  - La frappe continue est regroupée en une seule étape d'annulation, comme dans un éditeur de texte.

### 7.2 Réutilisation

- `ans` vaut le résultat de la ligne **non vide** la plus proche au-dessus *[choix du rédacteur : on ne saute pas les lignes en erreur]*.
  - Si cette ligne est en erreur, ou incomplète (même si son erreur n'est pas encore affichée, cf. §7.1), la ligne qui utilise `ans` est elle aussi en erreur. Une calculatrice ne doit jamais prendre en silence un résultat plus ancien.
  - Sans ligne non vide au-dessus, l'erreur « Aucun résultat précédent » s'affiche.
- Variables :
  - `nom = expression` définit une variable, utilisable sur les lignes suivantes.
  - Le résultat affiché est la valeur.
  - Un nom commence par une lettre et contient lettres, chiffres ou `_`.
  - Il ne peut pas reprendre un nom de fonction ou de constante (erreur « Nom réservé »).
  - Si on redéfinit une variable, la nouvelle valeur vaut à partir de cette ligne.
  - Utiliser une variable avant sa définition provoque l'erreur « Variable inconnue : nom ».
- Cliquer sur un résultat insère sa valeur à la position du curseur dans la ligne active *[choix du rédacteur : la valeur est insérée avec la précision affichée]*.
- Survoler un résultat fait apparaître un petit bouton « Copier », qui copie le résultat dans le presse-papiers.
- Modifier une ligne recalcule tout le bloc-notes, dans l'ordre. Les lignes qui dépendent de la ligne modifiée (`ans`, variables) sont donc à jour immédiatement.

### 7.3 Raccourcis clavier *[choix du rédacteur]*

| Raccourci | Action |
|---|---|
| Entrée | Nouvelle ligne (coupe la ligne au curseur) |
| ↑ / ↓ | Ligne précédente / suivante |
| Ctrl/Cmd + Z, Ctrl/Cmd + Maj + Z | Annuler / Rétablir |
| Ctrl/Cmd + D | Basculer DEG / RAD |
| Ctrl/Cmd + Maj + C | Copier le résultat de la ligne active |
| Ctrl/Cmd + Maj + Retour arrière | Effacer le bloc-notes (annulable) |
| F1, ou `?` (ce caractère n'existe pas dans les expressions) | Ouvrir / fermer l'aide |
| Tab | Accepter une suggestion |
| Échap | Fermer une suggestion ou l'aide |

Les raccourcis habituels d'édition de texte (copier, coller, tout sélectionner…) fonctionnent dans le bloc-notes.

Cette table est la source unique des raccourcis. Le panneau d'aide et les infobulles s'en servent, pour que l'affichage ne puisse jamais diverger du comportement réel.

## 8. Langage d'expression

### 8.1 Nombres et notation

- La virgule est le séparateur décimal. Le point est aussi accepté en saisie : `1,5` et `1.5` sont équivalents.
- Le point-virgule sépare les arguments des fonctions : `round(3,14159; 2)`.
- Notation scientifique en saisie : `1,5e3`, `2E-4`.
- Les espaces sont ignorés.

### 8.2 Opérateurs (du moins au plus prioritaire)

| Opérateur | Sens | Associativité |
|---|---|---|
| `=` | définition de variable (une fois, en tête de ligne) | — |
| `+ -` | addition, soustraction | gauche |
| `* / ×  ÷ mod` | multiplication, division, modulo | gauche |
| `-` unaire | opposé | — |
| `^` | puissance | **droite** (`2^3^2 = 512`) |
| `!` `%` postfixes | factorielle, pourcentage (`x% = x / 100`) | — |

- `-2^2` vaut `-4` : la puissance passe avant le moins unaire.
- Multiplication implicite entre un nombre et une constante, une variable, une fonction ou une parenthèse : `2pi`, `3(4+1)`, `2sin(30)`, `(1+2)(3+4)`. Elle a la même priorité que `*` *[choix du rédacteur]*.
- Les symboles `× ÷ − √ π` du pavé sont acceptés en saisie, au même titre que `* / - sqrt pi`.

### 8.3 Fonctions et constantes

- Trigonométrie : `sin cos tan asin acos atan`. Elles suivent le mode DEG / RAD : en entrée pour `sin cos tan`, en sortie pour leurs réciproques.
- Hyperboliques : `sinh cosh tanh asinh acosh atanh`.
- Racines et puissances : `sqrt` (et `√`), `cbrt`, `exp`.
- Logarithmes : `ln`, `log` (base 10), `log2`, et `log(x; b)` pour une base quelconque.
- Arrondis et divers : `abs`, `round(x)`, `round(x; n)`, `floor`, `ceil`.
- Factorielle : `n!`, uniquement pour les entiers positifs ou nuls, jusqu'à au moins `170!`.
- Constantes : `pi` (et `π`), `e`.

### 8.4 Précision et affichage

- Le calcul est **décimal**, pas binaire, avec au moins 28 chiffres significatifs, si bien que `0,1 + 0,2 = 0,3` exactement. Les fonctions transcendantes (sin, ln…) sont calculées à la même précision.
- Affichage *[choix du rédacteur]* :
  - au plus 15 chiffres significatifs, sans zéros inutiles ;
  - séparateur de milliers par espace fine : `1 234 567,89` ;
  - notation scientifique si |x| ≥ 10¹⁵ ou |x| < 10⁻⁹ et x ≠ 0 : `1,234 × 10¹⁸`.
- Le mode DEG est appliqué de façon à ce que les valeurs remarquables soient exactes : `sin(30) = 0,5`, `cos(90) = 0`, `tan(45) = 1`. Les résidus du type `6,1e-17` n'apparaissent jamais.
- En mode RAD, le résultat d'une fonction `sin`, `cos` ou `tan` est arrondi à 0 si sa valeur absolue est inférieure à 10⁻²⁵. On obtient ainsi `sin(pi) = 0` et `cos(pi/2) = 0` *[choix du rédacteur]*.
  - Cette règle ne s'applique qu'aux sorties de ces fonctions.
  - Un petit nombre tapé à la main, comme `1e-30`, ou issu d'un autre calcul, n'est jamais arrondi.

### 8.5 Erreurs

- Une ligne invalide affiche, à la place du résultat, un court message en couleur discrète. Le message complet est visible au survol.
- Les autres lignes ne sont pas bloquées. Une ligne qui dépend d'une ligne en erreur (via `ans` ou une variable) affiche elle aussi une erreur.
- Messages minimum :
  - « Division par zéro »
  - « Hors du domaine » (par exemple `sqrt(-1)`, `ln(0)`, `asin(2)`, `(-1)!`, `2,5!`)
  - « Variable inconnue : x »
  - « Fonction inconnue : f »
  - « Nom réservé »
  - « Aucun résultat précédent »
  - « Nombre trop grand »
  - « Expression incomplète »
  - « Caractère inattendu »
- Une ligne vide n'affiche rien et n'a pas d'effet sur `ans`.

## 9. Sauvegarde

- Le bloc-notes est enregistré automatiquement, quelques centaines de millisecondes après chaque modification, ainsi qu'à la fermeture.
- Contenu sauvegardé :
  - le texte des lignes ;
  - le mode DEG / RAD ;
  - l'état du pavé (déplié ou replié) ;
  - la taille de la fenêtre.
- Emplacement : le dossier de données d'application standard du système (`~/.local/share/jlaude` sur Linux, `~/Library/Application Support/jlaude` sur macOS, `%APPDATA%\jlaude` sur Windows).
- Format : un fichier texte lisible, comportant un numéro de version de format *[choix du rédacteur : TOML ou JSON]*.
- Si le fichier est illisible ou corrompu, il est renommé en `.bak`, et l'application démarre avec un bloc-notes vide, sans planter.
- Les lignes d'exemple du premier lancement ne sont jamais sauvegardées.

## 10. Architecture

- Le **moteur de calcul** forme une bibliothèque sans aucune dépendance d'interface :
  - analyse lexicale ;
  - analyse syntaxique vers un arbre ;
  - évaluation d'un bloc-notes entier, c'est-à-dire d'une liste de lignes, avec son contexte (`ans`, variables, mode d'angle) ;
  - formatage des nombres.
  
  Son API principale prend une liste de lignes et le mode d'angle, et renvoie pour chaque ligne un résultat ou une erreur.
- L'**interface iced** ne contient aucune logique de calcul. Elle appelle le moteur sur tout le bloc-notes à chaque modification.
- La **persistance** est un module séparé.
- Organisation du code *[choix du rédacteur]* : un seul paquet `jlaude`. Il contient `src/lib.rs` (moteur et persistance) et `src/main.rs` (interface). On passera à un workspace seulement si le besoin apparaît.

## 11. Tests

- Le moteur est testé de façon exhaustive par des tests unitaires :
  - priorité et associativité des opérateurs, multiplication implicite ;
  - virgule et point, séparateur `;` ;
  - chaque fonction, y compris les valeurs remarquables en DEG et RAD ;
  - chaque message d'erreur ;
  - `ans`, variables, redéfinition, dépendances entre lignes ;
  - précision (`0,1 + 0,2`) et formatage, y compris la notation scientifique, les séparateurs de milliers et les nombres négatifs.
- La persistance est testée sur l'aller-retour (sauvegarde puis rechargement), le fichier corrompu et le fichier absent.
- L'interface est vérifiée manuellement, sur au moins Linux, avec une liste de contrôle qui reprend les §6 et §7.

## 12. Laissé au développeur

- Le choix des crates :
  - arithmétique décimale avec fonctions transcendantes, par exemple `rust_decimal` avec la fonctionnalité `maths`, ou une autre si sa précision ou son domaine est insuffisant ;
  - dossiers système (`directories`) ;
  - sérialisation.
- La façon de réaliser l'éditeur dans iced.
  - Ce doit être **un seul éditeur sur plusieurs lignes** (§7.1), et non un champ par ligne. Par exemple, le widget `text_editor` d'iced avec la colonne des résultats dessinée à côté et alignée sur chaque ligne, ou un widget sur mesure.
  - C'est le point le plus risqué. Il est conseillé de le prototyper tôt.
- Les valeurs exactes des couleurs, marges et rayons, dans l'esprit de la maquette C.
- Le contenu exact des lignes d'exemple et la disposition de la touche « 2nde ».

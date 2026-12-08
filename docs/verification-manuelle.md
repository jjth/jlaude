# Jlaude : liste de vérification manuelle

L'interface n'est pas couverte par des tests automatiques (spec §11). Cette liste se déroule à la main, sur Linux, Windows et macOS. Cochez `[x]` dans la colonne du système testé ; toute ligne en échec doit être corrigée avant livraison.

## Préparation

- **Lancer :** `cargo run --release` (ou `cargo build --release` puis `./target/release/jlaude`).
- **Fichier de sauvegarde :**

  | Système | Chemin |
  |---|---|
  | Linux | `~/.local/share/jlaude/notebook.toml` |
  | Windows | `%APPDATA%\jlaude\data\notebook.toml` |
  | macOS | `~/Library/Application Support/jlaude/notebook.toml` |

  (Le code utilise `ProjectDirs::from("", "", "jlaude")` : ni qualificateur ni organisation, d'où ces chemins.)
- **Revenir à un premier lancement :** fermer l'application, supprimer `notebook.toml` (et `notebook.toml.bak` s'il existe), relancer.
- Sous Linux, `XDG_DATA_HOME=$(mktemp -d) cargo run --release` donne un premier lancement sans toucher à vos données.
- Raccourcis : `Ctrl` sous Windows et Linux, `⌘` sous macOS.

Légende : chaque ligne a trois cases, `L` = Linux, `W` = Windows, `M` = macOS.

## §6.1 Disposition

Saisir au départ : `tva = 0,2`, `12 * (3 + 4)`, `ans * (1 + tva)`, `sin(30) + 1`.

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| En-tête | Regarder le haut de la fenêtre | « Jlaude » et un indicateur `DEG` | [ ] | [ ] | [ ] |
| Indicateur DEG/RAD | Cliquer sur `DEG` | Passe à `RAD` ; `sin(30)` change en conséquence ; un second clic revient à `DEG` | [ ] | [ ] | [ ] |
| Expression à gauche, police à chasse fixe | Regarder les 4 lignes | Expressions alignées à gauche, en JetBrains Mono | [ ] | [ ] | [ ] |
| Résultat à droite, couleur d'accent | Idem | Chaque résultat est sur la **même ligne** que son expression, aligné à droite, en bleu | [ ] | [ ] | [ ] |
| Résultats alignés avec leurs lignes | Défiler, ajouter des lignes | Aucun décalage entre une expression et son résultat | [ ] | [ ] | [ ] |
| Ligne active surlignée | Cliquer sur une autre ligne, utiliser ↑ / ↓ | Le surlignage suit le curseur | [ ] | [ ] | [ ] |
| Invite « Tapez un calcul… » | Regarder la dernière ligne vide | Le texte d'invite y est affiché | [ ] | [ ] | [ ] |
| Défilement vertical | Saisir 40 lignes, molette sur les expressions puis sur les résultats | Le bloc-notes défile dans les deux cas ; les résultats restent alignés | [ ] | [ ] | [ ] |
| Défilement au pavé tactile | Faire défiler au pavé tactile sur l'éditeur, puis sur les résultats | Vitesse comparable dans les deux zones | [ ] | [ ] | [ ] |
| Curseur toujours visible | En bas de 40 lignes : flèches, Entrée, coller du texte | Le curseur reste dans la zone visible | [ ] | [ ] | [ ] |
| Sélection par glisser au-delà de la zone | Glisser depuis une ligne vers le bas/haut, hors de la zone visible | Le bloc-notes défile pendant la sélection (autoscroll) | [ ] | [ ] | [ ] |
| Pavé : 7 rangées de 4 touches | Regarder le pavé | `sin cos tan π` / `√ x² ln log` / `( ) ! ÷` / `7 8 9 ×` / `4 5 6 −` / `1 2 3 +` / `0 , ans =` | [ ] | [ ] | [ ] |
| Opérateurs en accent, fond plein | Regarder `÷ × − + =` | Fond bleu plein | [ ] | [ ] | [ ] |
| Glyphes des touches | Regarder tous les libellés (dont `³√`, `∜`, exposants, `⌫`, `log₂`, `eˣ`), avec « 2nde » active et non active | Aucun carré « tofu » ; rendu correct dans Inter **et** JetBrains Mono | [ ] | [ ] | [ ] |
| Touche « 2nde » | Cliquer sur « 2nde » | Les touches affichent leur fonction secondaire (asin, acos, atan, sinh…, e, ^, mod, exp, abs…) | [ ] | [ ] | [ ] |
| Fonction secondaire écrite en petit | Regarder le dessus des touches, « 2nde » inactive | La fonction secondaire est écrite en petit en permanence | [ ] | [ ] | [ ] |
| Barre d'actions | Fenêtre à la taille par défaut (900 px), regarder le haut du bloc-notes | Boutons Annuler, Rétablir, Copier, DEG/RAD, Effacer, Aide, chacun avec icône **et** libellé, sur une seule ligne ; raccourci en infobulle ; icônes lisibles en thème sombre | [ ] | [ ] | [ ] |
| Pas de saut de focus | Cliquer sur chaque touche du pavé | Le focus revient à l'éditeur après chaque clic | [ ] | [ ] | [ ] |

## §6.2 Fenêtre adaptative

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Fenêtre large : côte à côte | Fenêtre large (> 640 px) | Bloc-notes à gauche, pavé à droite | [ ] | [ ] | [ ] |
| Fenêtre étroite : pavé dessous | Réduire sous 640 px de large | Le pavé passe sous le bloc-notes, reste utilisable | [ ] | [ ] | [ ] |
| Barre d'actions : trois présentations | Élargir au-delà d'environ 1020 px ; revenir à 900 px ; réduire la fenêtre large vers 700 px ; passer en étroit (< 640 px) puis réduire vers 360 px | Large : icône, libellé et raccourci sous le libellé. 900 px : icône et libellé, raccourci en infobulle. Bloc-notes de moins de 420 px (fenêtre large sous ~750 px, ou étroite sous ~450 px) : icônes seules, libellé et raccourci en infobulle. Entre les deux, les boutons peuvent passer sur deux lignes. Jamais de débordement ni de bouton coupé | [ ] | [ ] | [ ] |
| Repli du pavé | Cliquer sur le bouton de repli (en large puis en étroit) | Le pavé se replie / se déplie | [ ] | [ ] | [ ] |
| État replié mémorisé | Replier, attendre, fermer, relancer | Le pavé est toujours replié | [ ] | [ ] | [ ] |
| Taille minimale | Tenter de réduire sous 360 × 480 px | Impossible ; l'ensemble reste utilisable | [ ] | [ ] | [ ] |
| Pavé dessous : touches réduites | Fenêtre étroite (< 640 px), réduire la hauteur de ~900 px vers ~560 px | Les touches rapetissent (jusqu'à ~26 px) ; le pavé prend au plus ~45 % de la hauteur ; le bloc-notes garde au moins 3 lignes visibles | [ ] | [ ] | [ ] |
| Pavé dessous : repli automatique | Fenêtre étroite, réduire la hauteur jusqu'à 480 px (ou relancer à 360 × 480) | Le pavé se replie de lui-même ; le bloc-notes garde la place. « Afficher le pavé » le rouvre, et il ne se replie plus tant que la fenêtre n'est pas d'abord agrandie | [ ] | [ ] | [ ] |

## §6.3 Thème

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Thème clair par défaut | Système en thème clair | Fond légèrement bleuté, bloc-notes blanc, accent bleu (~ `#3457D5`) | [ ] | [ ] | [ ] |
| Thème sombre automatique | Système en thème sombre, relancer | Variante sombre lisible (texte, résultats, icônes, pavé, aide, suggestions) | [ ] | [ ] | [ ] |
| Changement à chaud | Changer le thème du système pendant l'exécution | L'application suit | [ ] | [ ] | [ ] |
| Polices embarquées | Regarder l'interface et les expressions | Inter (interface) et JetBrains Mono (expressions), identiques d'un système à l'autre | [ ] | [ ] | [ ] |

## §6.4 Premier lancement

Partir d'un premier lancement (voir Préparation).

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Lignes d'exemple en grisé | Lancer | 2 ou 3 lignes d'exemple, texte et résultats en gris (par ex. `84`, `0,2`, `120`), alignés avec leurs lignes | [ ] | [ ] | [ ] |
| Curseur sur la ligne vide | Lancer, taper tout de suite | La frappe va dans la ligne vide, sans clic préalable | [ ] | [ ] | [ ] |
| Exemples disparaissent à la frappe | Taper un caractère | Les exemples disparaissent | [ ] | [ ] | [ ] |
| Exemples disparaissent au clic de touche | Nouveau premier lancement, cliquer sur une touche du pavé | Les exemples disparaissent | [ ] | [ ] | [ ] |
| Infobulles des touches | Survoler une touche (dont la rangée du haut) | Infobulle avec nom complet, texte inséré, équivalent clavier ; non coupée en haut de fenêtre | [ ] | [ ] | [ ] |
| Premier lancement intact : rien n'est sauvegardé | Premier lancement, redimensionner la fenêtre, basculer DEG/RAD, fermer sans rien taper, relancer | Les exemples reviennent ; `notebook.toml` n'existe pas | [ ] | [ ] | [ ] |
| Exemples jamais sauvegardés | Premier lancement, taper `2+2`, attendre, fermer, ouvrir `notebook.toml` | Seul `2+2` figure dans le fichier, pas les exemples | [ ] | [ ] | [ ] |

## §6.5 Rien à deviner

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Raccourcis visibles (barre) | Regarder la barre, puis survoler chaque bouton | Raccourci affiché (`Ctrl` ou `⌘` selon le système), à côté du libellé ou en infobulle | [ ] | [ ] | [ ] |
| Infobulles rapides | Survoler un bouton | Infobulle en moins de 500 ms | [ ] | [ ] | [ ] |
| Aucune action uniquement au clavier | Comparer les raccourcis de §7.3 aux boutons | Chaque action a un bouton ou une touche | [ ] | [ ] | [ ] |
| Infobulles du pavé | Survoler `sin` | « sinus », insère `sin(`, « ou tapez `sin` » | [ ] | [ ] | [ ] |
| « 2nde » enfoncée | Activer « 2nde » | La touche reste visiblement enfoncée, la touche `sin` insère `asin(`, puis « 2nde » se désactive | [ ] | [ ] | [ ] |
| Panneau d'aide : ouverture | Presser `F1`, puis `?`, puis le bouton Aide | Le panneau s'ouvre par-dessus le pavé, sans masquer le bloc-notes | [ ] | [ ] | [ ] |
| Panneau d'aide : fermeture | Échap, le bouton Aide, le bouton « Fermer » | Le panneau se ferme dans les trois cas | [ ] | [ ] | [ ] |
| Panneau d'aide : contenu | Faire défiler | Une seule page : fonctions et constantes (syntaxe + exemple), opérateurs et priorités, syntaxe (virgule, `;`, `ans`, variables, `%`), tous les raccourcis | [ ] | [ ] | [ ] |
| Panneau d'aide : mise en page | Voir en fenêtre large (colonne étroite du pavé) et en fenêtre étroite | Lisible, défilable, sans débordement | [ ] | [ ] | [ ] |
| Clic dans l'aide | Cliquer sur une fonction, puis sur un exemple | Le texte est inséré dans la ligne active | [ ] | [ ] | [ ] |
| Suggestions : apparition | Taper `si` | Liste avec `sin(x)`, `sinh(x)`… (et constantes / variables qui commencent pareil) | [ ] | [ ] | [ ] |
| Suggestions : position | Taper sur une ligne du milieu, sur la **dernière** ligne, sur une ligne longue près du bord droit, après avoir défilé | La liste est alignée sous le curseur, visible et non rognée ; sur la dernière ligne le contenu s'allonge pour la montrer | [ ] | [ ] | [ ] |
| Suggestions : Tab | Taper `si`, Tab | Suggestion acceptée | [ ] | [ ] | [ ] |
| Suggestions : Entrée | Taper `si`, Entrée | Suggestion acceptée | [ ] | [ ] | [ ] |
| Entrée après un nom complet | Taper `2*pi`, Entrée | La ligne est coupée (Entrée n'est pas avalée) | [ ] | [ ] | [ ] |
| Suggestions : ↑ / ↓ / clic | Naviguer, cliquer sur une entrée | La sélection suit ; le clic choisit et garde le focus | [ ] | [ ] | [ ] |
| Suggestions : Échap | Échap avec la liste ouverte | La liste se ferme, la frappe continue normalement | [ ] | [ ] | [ ] |
| Rappel de syntaxe | Placer le curseur dans `round(3,14; 2)` | Info discrète sous la ligne : `round(x; décimales)` ; visible sans chevaucher la ligne suivante | [ ] | [ ] | [ ] |
| Messages d'erreur utiles | Taper `sni(2)`, puis `round(3,1, 2)` | « Fonction inconnue : sni, vouliez-vous dire sin ? » ; « Séparez les arguments par ; » ; message complet en infobulle au survol | [ ] | [ ] | [ ] |
| Invite du premier lancement | Premier lancement | Ligne d'invite « Appuyez sur F1 ou ? pour voir toutes les fonctions et raccourcis », en bas, discrète | [ ] | [ ] | [ ] |
| Invite : disparition | Ouvrir l'aide, utiliser l'application sur quelques lancements | L'invite disparaît | [ ] | [ ] | [ ] |
| Clic sur un résultat signalé | Survoler un résultat valide | Curseur « main », infobulle « Cliquer pour insérer », bouton « Copier » | [ ] | [ ] | [ ] |
| Clic sur une cellule vide ou en erreur | Long bloc-notes défilé vers le haut ; cliquer à droite d'une ligne vide, puis sur le message d'une ligne en erreur | Le curseur va en fin de **cette** ligne ; pas de défilement, rien n'est inséré | [ ] | [ ] | [ ] |

## §7.1 Saisie et édition

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Frappe | Taper `1+2` | La ligne active change ; le résultat suit à chaque frappe | [ ] | [ ] | [ ] |
| Touche du pavé à la position du curseur | Placer le curseur au milieu d'une ligne, cliquer sur `7` | Insère `7` à cet endroit | [ ] | [ ] | [ ] |
| Fonctions : `nom(` | Cliquer sur `sin` | Insère `sin(`, curseur après la parenthèse | [ ] | [ ] | [ ] |
| `x²` | Cliquer sur `x²` | Insère `^2` | [ ] | [ ] | [ ] |
| Touche `π` | Après `x = 2`, taper `x` sur une nouvelle ligne, cliquer sur `π` | Insère le symbole `π` (pas `pi`) : `xπ` affiche `6,283185…` | [ ] | [ ] | [ ] |
| Touche de fonction après un nom | Taper `x`, cliquer sur `sin` | Insère ` sin(` avec une espace : `x sin(` (pas `xsin(`) ; après un chiffre (`2`), pas d'espace : `2sin(` | [ ] | [ ] | [ ] |
| Entrée coupe la ligne | Curseur au milieu de `12*34`, Entrée | Deux lignes : `12*` et `34` | [ ] | [ ] | [ ] |
| Entrée en fin de ligne | Entrée en fin de ligne | Nouvelle ligne vide dessous | [ ] | [ ] | [ ] |
| `=` du pavé | Curseur au milieu d'une ligne **au milieu du document**, cliquer sur `=` | La ligne n'est pas coupée ; ligne vide créée dessous, curseur dedans | [ ] | [ ] | [ ] |
| Retour arrière en début de ligne | Curseur en début de ligne 2, Retour arrière | Recolle à la fin de la ligne 1 | [ ] | [ ] | [ ] |
| Suppr en fin de ligne | Curseur en fin de ligne 1, Suppr | La ligne 2 est ramenée sur la ligne 1 | [ ] | [ ] | [ ] |
| Ligne vide supprimée | Sur une ligne vide, Retour arrière | La ligne disparaît | [ ] | [ ] | [ ] |
| Clic place le curseur | Cliquer dans une ligne | Curseur à l'endroit du clic | [ ] | [ ] | [ ] |
| Clic hors ligne | Cliquer sous la dernière ligne (zone vide) | Le focus va en fin de document | [ ] | [ ] | [ ] |
| Clic sur une cellule de résultat vide ou en erreur | Cliquer sur la cellule de résultat d'une ligne vide / en erreur | Pas d'insertion ; le curseur va en fin de document (comportement accepté) | [ ] | [ ] | [ ] |
| Sélection à la souris, multi-lignes | Glisser sur 3 lignes | Sélection visible sur plusieurs lignes | [ ] | [ ] | [ ] |
| Maj + flèches | Maj+↓ puis Maj+→ | Sélection multi-lignes | [ ] | [ ] | [ ] |
| Double-clic | Double-cliquer sur un mot | Le mot est sélectionné | [ ] | [ ] | [ ] |
| Triple-clic | Triple-cliquer | La ligne est sélectionnée | [ ] | [ ] | [ ] |
| Tout sélectionner | `Ctrl/⌘ + A` | Tout le bloc-notes est sélectionné | [ ] | [ ] | [ ] |
| Couper / copier / coller multi-lignes | Sélectionner 3 lignes, `Ctrl/⌘ + X`, coller ailleurs ; idem avec `C` | Texte des expressions (pas les résultats) ; comportement d'un éditeur | [ ] | [ ] | [ ] |
| Coller plusieurs lignes | Coller 3 lignes depuis un autre programme | 3 lignes, donc 3 résultats | [ ] | [ ] | [ ] |
| ↑ / ↓ gardent la colonne | Passer d'une ligne longue à une courte, puis à une longue | La colonne est conservée si possible | [ ] | [ ] | [ ] |
| Origine / Fin | `Origine`, `Fin` | Début / fin de ligne | [ ] | [ ] | [ ] |
| Ctrl/⌘ + Origine / Fin | Combinaison avec Origine / Fin | Début / fin du bloc-notes | [ ] | [ ] | [ ] |
| PageHaut / PageBas | Dans un long bloc-notes | Défilement d'une page, sans saut incohérent | [ ] | [ ] | [ ] |
| Expression incomplète | Taper `12 * (` | Résultat vide, aucune erreur tant que le curseur est sur la ligne | [ ] | [ ] | [ ] |
| Erreur après avoir quitté la ligne | Quitter la ligne (flèche ou clic ailleurs) | « Expression incomplète » s'affiche | [ ] | [ ] | [ ] |
| Annuler / Rétablir | `Ctrl/⌘ + Z`, `Ctrl/⌘ + Maj + Z` | Annule / rétablit | [ ] | [ ] | [ ] |
| Frappe continue groupée | Taper une rafale de texte, un seul `Ctrl/⌘ + Z` | Toute la rafale est annulée en une étape | [ ] | [ ] | [ ] |
| Annuler après suppression de lignes | Supprimer des lignes, `Ctrl/⌘ + Z` | Les lignes reviennent | [ ] | [ ] | [ ] |
| Effacer puis annuler | Bouton Effacer (ou `Ctrl/⌘ + Maj + Retour arrière`), puis `Ctrl/⌘ + Z` | Le bloc-notes est restauré | [ ] | [ ] | [ ] |
| Échap puis Ctrl+Z | Presser Échap (focus perdu), puis `Ctrl/⌘ + Z` | Annulation toujours effective ; aucun raccourci mort quand l'éditeur n'a pas le focus | [ ] | [ ] | [ ] |

## §7.2 Réutilisation

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| `ans` | `5`, puis `ans*2` | `10` | [ ] | [ ] | [ ] |
| `ans` saute les lignes vides | `5`, ligne vide, `ans*2` | `10` | [ ] | [ ] | [ ] |
| `ans` après une erreur | `5`, `sni(1)`, `ans` | La 3e ligne est en erreur (pas `5`) | [ ] | [ ] | [ ] |
| `ans` sans ligne au-dessus | `ans` sur la 1re ligne | « Aucun résultat précédent » | [ ] | [ ] | [ ] |
| Variable | `tva = 0,2`, `100*(1+tva)` | `0,2` puis `120` | [ ] | [ ] | [ ] |
| Nom réservé | `sin = 3` | « Nom réservé » | [ ] | [ ] | [ ] |
| Variable inconnue | `x+1` sans définition | « Variable inconnue : x » | [ ] | [ ] | [ ] |
| Redéfinition | `a=1`, `a`, `a=2`, `a` | `1`, `1`, `2`, `2` | [ ] | [ ] | [ ] |
| Clic sur un résultat | Cliquer sur le résultat `84` | `84` est inséré à la position du curseur dans la ligne active ; le focus reste dans l'éditeur | [ ] | [ ] | [ ] |
| Précision affichée | Cliquer sur le résultat `1 234 567,89` (espaces fines insécables U+202F) | Insère `1234567,89` en forme brute, sans séparateur de milliers, même valeur, jusqu'à 15 chiffres significatifs | [ ] | [ ] | [ ] |
| Survol : bouton « Copier » | Survoler un résultat | Bouton « Copier » visible, curseur « main », infobulle « Cliquer pour insérer » | [ ] | [ ] | [ ] |
| Copier, puis coller | Cliquer sur « Copier » sur `84`, coller ailleurs | `84` | [ ] | [ ] | [ ] |
| Copie sans séparateur de milliers | Copier le résultat `1 234 567,89` (espaces fines insécables U+202F) | Collé : `1234567,89` (format brut : sans séparateur de milliers, virgule décimale, signe `-` ASCII) | [ ] | [ ] | [ ] |
| Survol obsolète | Survoler un résultat, puis modifier la ligne pour le vider | Le bouton « Copier » ne reste pas affiché | [ ] | [ ] | [ ] |
| Recalcul en cascade | Modifier la ligne `tva = 0,2` en `0,5` | Les lignes dépendantes sont à jour immédiatement | [ ] | [ ] | [ ] |

## §7.3 Raccourcis clavier

Vérifier chaque raccourci **avec le focus dans l'éditeur** et **après un clic hors de l'éditeur / Échap**.

| Raccourci | Résultat attendu | L | W | M |
|---|---|---|---|---|
| Entrée | Coupe la ligne au curseur | [ ] | [ ] | [ ] |
| ↑ / ↓ | Ligne précédente / suivante | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + Z` | Annule (identique au bouton Annuler) | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + Maj + Z` | Rétablit (identique au bouton Rétablir) | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + Y` | Rétablit aussi | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + D` | Bascule DEG / RAD (identique au clic sur l'indicateur) | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + Maj + C` | Copie le résultat de la ligne active (pas la sélection de texte) | [ ] | [ ] | [ ] |
| `Ctrl/⌘ + Maj + Retour arrière` | Efface le bloc-notes, annulable | [ ] | [ ] | [ ] |
| `F1` | Ouvre / ferme l'aide | [ ] | [ ] | [ ] |
| `?` | Ouvre / ferme l'aide (le caractère n'est pas inséré) | [ ] | [ ] | [ ] |
| Tab | Accepte la suggestion | [ ] | [ ] | [ ] |
| Échap | Ferme la suggestion, puis l'aide ; sinon aucun effet | [ ] | [ ] | [ ] |
| Copier / coller / tout sélectionner | Fonctionnent dans le bloc-notes | [ ] | [ ] | [ ] |
| Cohérence | Comparer les raccourcis affichés (barre, infobulles, aide) : identiques entre eux et au comportement réel ; `⌘` sur macOS | [ ] | [ ] | [ ] |

## §8.4 Format d'affichage

| Saisie | Résultat attendu | L | W | M |
|---|---|---|---|---|
| `0,1+0,2` | `0,3` (exactement) | [ ] | [ ] | [ ] |
| `1/3` | `0,333333333333333` (15 chiffres significatifs) | [ ] | [ ] | [ ] |
| `10^18` | `1 × 10¹⁸` | [ ] | [ ] | [ ] |
| `1e-10` | `1 × 10⁻¹⁰` (notation scientifique sous 10⁻⁹) | [ ] | [ ] | [ ] |
| `0-5` | `−5` (vrai signe moins U+2212, pas `-`) | [ ] | [ ] | [ ] |
| `1234567,89` | `1 234 567,89` (espaces fines insécables U+202F) | [ ] | [ ] | [ ] |

## §9 Sauvegarde

| Point de la spec | Action | Résultat attendu | L | W | M |
|---|---|---|---|---|---|
| Sauvegarde automatique | Taper `2+2`, attendre moins d'1 s (délai 300 ms), vérifier le fichier (sans fermer) | `notebook.toml` existe et contient `2+2` | [ ] | [ ] | [ ] |
| Sauvegarde à la fermeture | Taper `3+3`, fermer aussitôt avec la croix | Le fichier contient `3+3` | [ ] | [ ] | [ ] |
| Restauration | Relancer | `2+2` et `3+3` sont là avec leurs résultats ; exemples absents | [ ] | [ ] | [ ] |
| Mode DEG/RAD conservé | Passer en RAD, attendre, fermer, relancer | Toujours en RAD | [ ] | [ ] | [ ] |
| État du pavé conservé | Replier le pavé, fermer, relancer | Toujours replié | [ ] | [ ] | [ ] |
| Taille de fenêtre conservée | Redimensionner, fermer, relancer | Même taille | [ ] | [ ] | [ ] |
| Taille aberrante | Mettre une taille nulle ou énorme dans le fichier, relancer | L'application démarre à une taille raisonnable (au moins 360 × 480) | [ ] | [ ] | [ ] |
| Emplacement | Chercher le fichier | Chemin du tableau de la section Préparation | [ ] | [ ] | [ ] |
| Format lisible avec version | Ouvrir le fichier | Texte TOML lisible avec un numéro de version de format | [ ] | [ ] | [ ] |
| Fichier corrompu | Remplacer le contenu par du texte invalide, relancer | Pas de plantage ; bloc-notes vide ; message affiché ~5 s ; `notebook.toml.bak` créé | [ ] | [ ] | [ ] |
| Fichier vide ou tronqué | Vider `notebook.toml` (ou n'y laisser que `lines = ["1+1"]`, sans `format_version`), relancer | Même comportement que le fichier corrompu : message ~5 s et `notebook.toml.bak` créé | [ ] | [ ] | [ ] |
| Exemples jamais sauvegardés | Voir §6.4 | Aucune trace des exemples dans le fichier | [ ] | [ ] | [ ] |
| Séquence complète | Taper, attendre, fermer, relancer, retaper, fermer, relancer | À chaque relance l'état est celui de la fermeture précédente | [ ] | [ ] | [ ] |

## Limites connues

Acceptées pour la version 1 (voir « Limites connues » du plan) :

- **Lignes trop longues :** une expression plus large que le bloc-notes est coupée visuellement, sans retour à la ligne, pour que les résultats restent alignés. Elle reste éditable au clavier. Ce n'est pas un échec de la liste.
- **Vérification de l'interface :** elle est manuelle (cette liste). Les tests automatiques couvrent le moteur, le formatage, le catalogue, la sauvegarde, l'historique et la traduction des touches.
- Sous Windows, le fichier est dans `%APPDATA%\jlaude\data` (et non `%APPDATA%\jlaude` comme écrit au §9 de la spec) : écart accepté.
- Un arrêt par signal (SIGTERM) ne déclenche pas la sauvegarde de fermeture ; la sauvegarde automatique couvre ce cas.
- Les modifications de préférences (taille, DEG/RAD, pavé) faites pendant un premier lancement intact ne sont pas sauvegardées.

# Rusty Mockup

Concepteur d'interfaces de la **Rusty Suite** : on dessine les écrans d'un programme,
page par page, avec les composants de la charte (en-tête, menu latéral, cartes, boutons,
curseurs, listes, tableaux…), on les montre, on les corrige, puis on exporte une
**description structurée** (YAML ou JSON) qui sert à coder l'interface telle qu'elle a
été validée — par une personne ou par une IA.

## Fonctionnalités

- **Pages en onglets**, comme un navigateur, rangées dans des **groupes** nommés et
  colorés (écrans, boîtes de dialogue, états…) qu'un clic replie.
- **Plusieurs pages** par projet (fenêtre principale, boîtes de dialogue, réglages…),
  tailles toutes prêtes (bureau, fenêtre, dialogue, téléphone, tablette).
- **26 sortes d'éléments**, chacune liée au composant de la charte (`rusty_ui`) à
  utiliser : la spécification indique, pour chaque élément, l'appel à écrire.
- **Plan de travail** : poser depuis la palette, déplacer, redimensionner par poignées,
  sélection multiple (Maj, cadre), aimantation à la grille et **guides d'alignement**
  sur les autres éléments, alignement / répartition / même taille, premier ou arrière-plan,
  zoom, annuler / rétablir (une saisie = une étape).
- **Comportement** décrit sur chaque élément : ce qu'il fait, la page qu'il ouvre, des
  remarques pour le code ; notes par page et description du projet.
- **Style** : couleurs et tailles du projet (charte Rusty Suite par défaut), apparence
  propre à chaque sorte d'élément ou à un élément (couleurs, arrondi, image de fond) ;
  **import / export de styles** (`.rmstyle`).
- **Images** importées (PNG, JPEG, WebP, GIF, BMP) : éléments image ou fonds.
- **Ouvrir depuis GitHub** : un compte ou un dépôt liste ses maquettes et styles ; un clic
  en ouvre une copie locale (l'original n'est jamais modifié).
- **Aperçu** cliquable : les liens mènent d'une page à l'autre, le survol montre ce que
  fait chaque élément.
- **Aller vite** : cadre de fenêtre Rusty Suite en un clic, liste des éléments de la page,
  **bibliothèque de composants** réutilisables d'un projet à l'autre.
- **Exports** : squelette de code **Rust / egui** (une fonction par page, appels du kit,
  clés de langue et textes anglais), spécification YAML ou JSON (projet + composant de la charte de chaque
  élément), page web HTML autonome (images incluses, liens entre pages).
- 7 langues (EN, FR, DE, IT, CH-fr, CH-de, CH-it), interface Rusty Suite, mise à jour
  intégrée avec contrôle SHA-256 et retour arrière automatique.
- **Portable** : un seul exécutable ; réglages et journal dans `rusty_mockup-data` à côté.

## Connecteur IA

Un agent IA (Claude Code, goose, n8n…) peut travailler sur la maquette ouverte par MCP,
sous vos yeux : chaque modification s'affiche, l'élément touché est sélectionné, et tout
s'annule (Ctrl+Z). À activer dans les paramètres (désactivé par défaut) ; le bouton
« Copier la commande Claude Code » donne la ligne à coller dans un terminal. Pour parler
à l'IA, utilisez le mode vocal de votre client ou la dictée Windows (Win+H).

Sécurité : écoute sur 127.0.0.1 seulement, jeton secret de 256 bits (gardé chiffré pour ce
compte, renouvelable), en-têtes `Host` et `Origin` vérifiés, requêtes limitées, arguments
validés ; l'agent n'a accès ni aux fichiers ni au système, seulement à la maquette.

## Fichiers

Rusty Mockup peut s'inscrire dans l'explorateur (avec une icône de document propre à chaque
type, distincte de l'icône du programme) (« Ouvrir avec », clic droit, programme
par défaut) pour ses fichiers ; la question est posée une fois, au premier lancement.


- `nom.rmock` : le projet, en YAML lisible (par une personne, une IA et git). Le JSON est
  accepté à l'ouverture. Les images sont dans le dossier `nom_assets` à côté.
- `nom.rmstyle` : un style seul, à réutiliser d'un projet à l'autre.
- `examples/demo.rmock` : petit exemple à ouvrir.

## Raccourcis

Ctrl+N / Ctrl+O / Ctrl+S nouveau / ouvrir / enregistrer, Ctrl+Z / Ctrl+Y annuler /
rétablir ; sur le plan de travail : Suppr, Ctrl+D dupliquer, Ctrl+C / Ctrl+V, Ctrl+A,
flèches (Maj : un pas de grille), Échap, Ctrl + molette zoomer, bouton du milieu pour
déplacer la vue, Alt enfoncée pour placer sans aimantation.

## Compilation

```
cargo build --release
```

## Licence

GPL-3.0-or-later. Police Inter (OFL) et icônes Phosphor (MIT) fournies par le kit Rusty
Suite.

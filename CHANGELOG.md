# Changelog

Toutes les modifications notables de ce projet sont documentées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/)
et le projet respecte le [Versionnage sémantique](https://semver.org/lang/fr/) :
`MAJEUR.MINEUR.CORRECTIF`, tags Git `vX.Y.Z` identiques à la version de `Cargo.toml`.

## [Non publié]

## [0.7.0] - 2026-12-23

### Ajouté
- Palette rendue : chaque sorte d'élément et chaque composant est dessiné tel qu'il apparaîtra sur la page.
- Glisser-déposer de la palette vers le plan de travail (contour à l'endroit visé, pose au lâcher) ; le clic puis clic sur la page reste possible.
- Composants écrits en texte : éditeur au format des fichiers .rmock (YAML) avec aperçu en direct, pour créer un composant ou modifier un composant de la bibliothèque (clic droit). Les tailles écrites sont gardées à la pose.
- Panneaux de gauche (éléments, palette, composants) et de droite (propriétés) repliables depuis la barre du plan de travail ; le choix est gardé.

## [0.6.0] - 2026-12-23

### Modifié
- Barre des onglets sur une seule ligne par défaut : elle défile horizontalement et ramène l'onglet affiché en vue, au lieu de s'étaler sur plusieurs lignes et de prendre la place du plan de travail sur un petit écran.

### Ajouté
- Menu « tous les onglets » à droite de la barre : chaque page par groupe (même repliés) et choix d'afficher les onglets sur plusieurs lignes (réglage gardé).

## [0.5.0] - 2026-12-22

### Ajouté
- « Ouvrir depuis GitHub » : comptes et dépôts enregistrés (étoile pour ajouter, croix pour retirer), à part des sources récentes.

### Modifié
- Le champ du compte ou du dépôt est vide au départ (aucune source imposée).

### Corrigé
- Les maquettes encore sur la branche de travail `dev` d'un dépôt n'apparaissaient pas : elles sont listées, marquées « dev » (la version publiée est préférée quand un fichier est sur les deux branches).

## [0.4.0] - 2026-12-22

### Ajouté
- Connecteur IA (MCP) : un agent (Claude Code, goose, n8n…) lit et modifie la maquette ouverte sous vos yeux (pages, éléments, style, annulation) ; chaque action est montrée, sélectionnée, annulable et notée dans un journal. Désactivé par défaut ; écoute sur 127.0.0.1 seulement, jeton secret de 256 bits gardé chiffré pour ce compte et renouvelable, en-têtes Host et Origin vérifiés, arguments validés et bornés, aucun accès aux fichiers ni au système. Commande Claude Code prête à copier ; la voix passe par le client IA (mode vocal, dictée Windows).
- Icônes de document pour les fichiers `.rmock` et `.rmstyle` (feuille à coin plié, distinctes de l'icône du programme), dans l'explorateur Windows et Linux.
- « Ouvrir depuis GitHub » : un compte (`rusty-suite`) ou un dépôt (`rusty-suite/rusty_photo`) liste ses maquettes `.rmock` et ses styles `.rmstyle` ; un clic en fait une copie locale (images comprises) dans le dossier du programme et l'ouvre comme nouveau document, l'original n'est jamais modifié. Listes demandées de façon conditionnelle et gardées (hors quota de GitHub quand rien n'a changé), sources récentes mémorisées.

## [0.3.0] - 2026-12-22

### Ajouté
- Pages en onglets comme un navigateur, rangés dans des groupes nommés et colorés qu'un clic replie ou déplie ; clic droit sur un onglet : dupliquer, déplacer, ranger dans un groupe, supprimer ; sur un groupe : renommer, couleur, dissoudre. Mêmes onglets dans l'aperçu.
- Prise en charge des fichiers de Rusty Mockup par l'explorateur : « Ouvrir avec » et clic droit pour les maquettes `.rmock` et les styles `.rmstyle`, demande pour devenir le programme par défaut (question au premier lancement, réglages dans les paramètres). Ouvrir un style l'applique au projet affiché (annulable).

### Modifié
- La liste des pages du panneau de gauche est remplacée par la barre d'onglets.

## [0.2.0] - 2026-12-22

### Ajouté
- Cadre de fenêtre Rusty Suite en un clic (en-tête, menu latéral, barre d'outils, barre d'état), pour une nouvelle page ou la page affichée.
- Liste des éléments de la page : choisir, sélection multiple, avancer ou reculer d'un cran.
- Bibliothèque de composants réutilisables dans tous les projets : enregistrer une sélection, la poser d'un clic (identifiants rendus uniques).
- Export d'un squelette de code Rust / egui : une fonction par page, éléments dans l'ordre de lecture avec l'appel du kit, la clé de langue, l'action et la page ouverte, puis les textes anglais du fichier de langue.

## [0.1.0] - 2026-12-22

### Ajouté
- Première version : projets multi-pages `.rmock` (YAML), 26 sortes d'éléments liées aux composants de la charte Rusty Suite, plan de travail (poser, déplacer, poignées, sélection multiple, grille, guides d'alignement, alignement et répartition, zoom, annuler / rétablir), comportement et remarques par élément et par page, style du projet et par sorte d'élément, import / export de styles `.rmstyle`, images importées, aperçu cliquable, exports YAML / JSON (spécification pour le code) et HTML, 7 langues.

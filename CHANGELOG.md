# Changelog

Toutes les modifications notables de ce projet sont documentées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/)
et le projet respecte le [Versionnage sémantique](https://semver.org/lang/fr/) :
`MAJEUR.MINEUR.CORRECTIF`, tags Git `vX.Y.Z` identiques à la version de `Cargo.toml`.

## [Non publié]

## [0.2.0] - 2026-12-22

### Ajouté
- Cadre de fenêtre Rusty Suite en un clic (en-tête, menu latéral, barre d'outils, barre d'état), pour une nouvelle page ou la page affichée.
- Liste des éléments de la page : choisir, sélection multiple, avancer ou reculer d'un cran.
- Bibliothèque de composants réutilisables dans tous les projets : enregistrer une sélection, la poser d'un clic (identifiants rendus uniques).
- Export d'un squelette de code Rust / egui : une fonction par page, éléments dans l'ordre de lecture avec l'appel du kit, la clé de langue, l'action et la page ouverte, puis les textes anglais du fichier de langue.

## [0.1.0] - 2026-12-22

### Ajouté
- Première version : projets multi-pages `.rmock` (YAML), 26 sortes d'éléments liées aux composants de la charte Rusty Suite, plan de travail (poser, déplacer, poignées, sélection multiple, grille, guides d'alignement, alignement et répartition, zoom, annuler / rétablir), comportement et remarques par élément et par page, style du projet et par sorte d'élément, import / export de styles `.rmstyle`, images importées, aperçu cliquable, exports YAML / JSON (spécification pour le code) et HTML, 7 langues.

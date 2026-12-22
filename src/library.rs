//! Bibliothèque de composants : groupes d'éléments enregistrés une fois (barre de
//! recherche, ligne de réglage, pied de boîte de dialogue…) et réinsérés dans n'importe
//! quel projet. Rangée dans le dossier de données (`library.yaml`), indépendante des
//! projets ; elle peut aussi être exportée pour être partagée ou archivée.

use crate::model::{Element, Page};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Groupe d'éléments, positions relatives à son coin haut gauche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub name: String,
    pub elements: Vec<Element>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub components: Vec<Component>,
}

pub fn path(work_dir: &Path) -> PathBuf {
    work_dir.join("library.yaml")
}

impl Library {
    /// Bibliothèque enregistrée (vide si absente ou illisible).
    pub fn load(work_dir: &Path) -> Library {
        std::fs::read_to_string(path(work_dir)).ok().and_then(|t| serde_yaml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, work_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;
        let text = serde_yaml::to_string(self).map_err(|e| e.to_string())?;
        std::fs::write(path(work_dir), text).map_err(|e| e.to_string())
    }

    /// Ajoute (ou remplace, même nom) un composant fait des éléments donnés.
    pub fn add(&mut self, name: &str, elements: &[Element]) {
        let (x0, y0) = elements.iter().fold((f32::MAX, f32::MAX), |(x, y), e| (x.min(e.x), y.min(e.y)));
        let elements = elements
            .iter()
            .map(|e| {
                let mut e = e.clone();
                e.x -= x0;
                e.y -= y0;
                // Les liens visent des pages d'un autre projet : ils ne suivent pas.
                e.link = None;
                e
            })
            .collect();
        let c = Component { name: name.to_string(), elements };
        match self.components.iter_mut().find(|c| c.name == name) {
            Some(old) => *old = c,
            None => self.components.push(c),
        }
    }
}

impl Component {
    /// Éléments prêts à poser sur `page` en (`x`, `y`) : identifiants rendus uniques.
    pub fn place(&self, page: &Page, x: f32, y: f32) -> Vec<Element> {
        let mut taken: Vec<String> = page.elements.iter().map(|e| e.id.clone()).collect();
        self.elements
            .iter()
            .map(|e| {
                let mut e = e.clone();
                e.x += x;
                e.y += y;
                if taken.contains(&e.id) {
                    let base = e.id.clone();
                    e.id = (2..).map(|n| format!("{base}_{n}")).find(|id| !taken.contains(id)).expect("identifiant libre");
                }
                taken.push(e.id.clone());
                e
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Kind;

    #[test]
    fn components_are_relative_unique_and_saved() {
        let dir = std::env::temp_dir().join(format!("rusty_mockup_lib_{}", std::process::id()));
        let mut lib = Library::default();
        let mut a = Element::new(Kind::TextField, "search".into(), 100.0, 50.0);
        a.link = Some("other".into());
        let b = Element::new(Kind::Button, "go".into(), 350.0, 50.0);
        lib.add("Search bar", &[a, b]);
        let c = &lib.components[0];
        assert_eq!((c.elements[0].x, c.elements[0].y, c.elements[1].x), (0.0, 0.0, 250.0));
        assert!(c.elements[0].link.is_none());
        // Posé deux fois sur la même page : identifiants distincts.
        let mut page = Page::new("p", "P");
        page.elements.extend(c.place(&page, 10.0, 20.0));
        let again = c.place(&page, 10.0, 80.0);
        assert_eq!(again[0].id, "search_2");
        assert_eq!((again[1].x, again[1].y), (260.0, 80.0));
        // Même nom : remplacé, pas doublé.
        lib.add("Search bar", &[Element::new(Kind::Button, "x".into(), 0.0, 0.0)]);
        assert_eq!(lib.components.len(), 1);
        lib.save(&dir).unwrap();
        assert_eq!(Library::load(&dir), lib);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

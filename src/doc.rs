//! Document ouvert : projet, fichier, images et historique (annuler / rétablir).
//!
//! Sur le disque : `nom.rmock` (YAML) et, à côté, le dossier `nom_assets` avec les images
//! importées. En mémoire, les images restent sous forme d'octets jusqu'à l'enregistrement :
//! un projet pas encore enregistré peut déjà en contenir.

use crate::model::{Asset, Project, Style, EXTENSION};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Étapes d'annulation gardées.
const HISTORY: usize = 200;

#[derive(Default)]
pub struct Doc {
    pub project: Project,
    pub path: Option<PathBuf>,
    /// Octets des images (clé : `Asset::id`).
    pub images: BTreeMap<String, Vec<u8>>,
    pub dirty: bool,
    undo: Vec<Project>,
    redo: Vec<Project>,
    /// Change à chaque modification (textures et aperçus à refaire).
    pub revision: u64,
    /// Dernier champ modifié et l'instant : une saisie continue = une seule étape.
    last_edit: Option<(String, f64)>,
}

/// Dossier des images d'un projet enregistré dans `path`.
pub fn assets_dir(path: &Path) -> PathBuf {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "project".into());
    path.with_file_name(format!("{stem}_assets"))
}

/// Type MIME d'une image d'après son extension.
pub fn mime(file: &str) -> &'static str {
    match file.rsplit('.').next().map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        _ => "image/png",
    }
}

/// Nom d'identifiant sûr (lettres, chiffres, `_`), tiré d'un nom de fichier.
fn slug(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    let s = s.trim_matches('_').to_string();
    if s.is_empty() { "image".into() } else { s }
}

impl Doc {
    pub fn new(project: Project) -> Doc {
        Doc { project, ..Default::default() }
    }

    pub fn open(path: &Path) -> Result<Doc, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let project = Project::from_text(&text)?;
        let dir = assets_dir(path);
        let mut images = BTreeMap::new();
        for a in &project.assets {
            // Seulement un nom de fichier simple : rien n'est lu hors du dossier des images.
            if a.file.contains(['/', '\\']) || a.file.starts_with('.') {
                return Err(format!("image refused: {}", a.file));
            }
            if let Ok(bytes) = std::fs::read(dir.join(&a.file)) {
                images.insert(a.id.clone(), bytes);
            }
        }
        Ok(Doc { project, path: Some(path.to_path_buf()), images, ..Default::default() })
    }

    /// Enregistre le projet (et ses images) dans `path` (extension `.rmock` ajoutée).
    pub fn save(&mut self, path: &Path) -> Result<PathBuf, String> {
        let path = if path.extension().is_some_and(|e| e == EXTENSION) { path.to_path_buf() } else { path.with_extension(EXTENSION) };
        if !self.project.assets.is_empty() {
            let dir = assets_dir(&path);
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            for a in &self.project.assets {
                if let Some(bytes) = self.images.get(&a.id) {
                    std::fs::write(dir.join(&a.file), bytes).map_err(|e| e.to_string())?;
                }
            }
        }
        // Écriture dans un fichier temporaire puis remplacement : un échec ne laisse jamais
        // un projet à moitié écrit.
        let tmp = path.with_extension(format!("{EXTENSION}.tmp"));
        std::fs::write(&tmp, self.project.to_yaml()?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        self.path = Some(path.clone());
        self.dirty = false;
        Ok(path)
    }

    /// Importe une image (PNG, JPEG, WebP, GIF, BMP) ; renvoie son identifiant.
    pub fn add_image(&mut self, file_name: &str, bytes: Vec<u8>) -> Result<String, String> {
        let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
        let stem = file_name.rsplit_once('.').map_or(file_name, |(s, _)| s);
        let ext = file_name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).filter(|e| ["png", "jpg", "jpeg", "webp", "gif", "bmp"].contains(&e.as_str())).unwrap_or_else(|| "png".into());
        let base = slug(stem);
        let id = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base}_{n}"))).find(|id| self.project.asset(id).is_none()).expect("identifiant libre");
        self.checkpoint();
        self.project.assets.push(Asset { id: id.clone(), file: format!("{id}.{ext}"), width: img.width(), height: img.height() });
        self.images.insert(id.clone(), bytes);
        Ok(id)
    }

    /// Octets et type d'une image du projet.
    pub fn image(&self, id: &str) -> Option<(Vec<u8>, &'static str)> {
        let a = self.project.asset(id)?;
        self.images.get(id).map(|b| (b.clone(), mime(&a.file)))
    }

    /// À appeler avant chaque modification : l'état actuel devient annulable.
    pub fn checkpoint(&mut self) {
        self.undo.push(self.project.clone());
        if self.undo.len() > HISTORY {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.touched();
    }

    /// Modification d'un champ (`key`) à l'instant `now` (secondes) : nouvelle étape
    /// d'annulation seulement si c'est un autre champ ou après une pause d'une seconde.
    pub fn edit(&mut self, key: &str, now: f64) {
        let same = self.last_edit.as_ref().is_some_and(|(k, t)| k == key && now - *t < 1.0);
        if same {
            self.touched();
        } else {
            self.checkpoint();
        }
        self.last_edit = Some((key.to_string(), now));
    }

    /// Modification faite (sans nouvelle étape d'annulation : glissement en cours…).
    pub fn touched(&mut self) {
        self.dirty = true;
        self.revision += 1;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        if let Some(p) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.project, p));
            self.touched();
        }
    }

    pub fn redo(&mut self) {
        if let Some(p) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.project, p));
            self.touched();
        }
    }

    /// Remplace le style du projet (import d'un style).
    pub fn set_style(&mut self, style: Style) {
        self.checkpoint();
        self.project.style = style;
    }

    pub fn title(&self) -> String {
        let name = self.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| self.project.name.clone());
        if self.dirty { format!("{name} •") } else { name }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Element, Kind};

    fn png() -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 255])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn save_and_open_keep_project_and_images() {
        let dir = std::env::temp_dir().join(format!("rusty_mockup_doc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut d = Doc::new(Project::default());
        let id = d.add_image("My Logo.png", png()).unwrap();
        assert_eq!(id, "my_logo");
        let mut el = Element::new(Kind::Image, "logo".into(), 0.0, 0.0);
        el.image = Some(id.clone());
        d.project.pages[0].elements.push(el);
        let saved = d.save(&dir.join("demo")).unwrap();
        assert_eq!(saved.extension().unwrap(), "rmock");
        assert!(!d.dirty);
        assert!(assets_dir(&saved).join("my_logo.png").is_file());
        let back = Doc::open(&saved).unwrap();
        assert_eq!(back.project, d.project);
        assert_eq!(back.images.get(&id), d.images.get(&id));
        assert_eq!(back.project.assets[0].width, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn image_ids_stay_unique_and_bad_images_are_refused() {
        let mut d = Doc::new(Project::default());
        assert_eq!(d.add_image("a.png", png()).unwrap(), "a");
        assert_eq!(d.add_image("a.png", png()).unwrap(), "a_2");
        assert!(d.add_image("x.png", b"not an image".to_vec()).is_err());
    }

    #[test]
    fn undo_and_redo_walk_the_history() {
        let mut d = Doc::new(Project::default());
        d.checkpoint();
        d.project.name = "Changed".into();
        assert!(d.can_undo() && !d.can_redo());
        d.undo();
        assert_eq!(d.project.name, "New program");
        d.redo();
        assert_eq!(d.project.name, "Changed");
        // Une nouvelle modification efface ce qui pouvait être rétabli.
        d.undo();
        d.checkpoint();
        assert!(!d.can_redo());
    }

    #[test]
    fn continuous_typing_is_one_undo_step() {
        let mut d = Doc::new(Project::default());
        for (i, t) in [0.0, 0.2, 0.4].iter().enumerate() {
            d.edit("name", *t);
            d.project.name = format!("v{i}");
        }
        d.edit("name", 3.0);
        d.project.name = "later".into();
        d.undo();
        assert_eq!(d.project.name, "v2", "pause : nouvelle étape");
        d.undo();
        assert_eq!(d.project.name, "New program", "saisie continue : une seule étape");
    }

    #[test]
    fn asset_paths_cannot_escape_the_folder() {
        let dir = std::env::temp_dir().join(format!("rusty_mockup_escape_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Project::default();
        p.assets.push(Asset { id: "x".into(), file: "../secret.png".into(), width: 1, height: 1 });
        let path = dir.join("bad.rmock");
        std::fs::write(&path, p.to_yaml().unwrap()).unwrap();
        assert!(Doc::open(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

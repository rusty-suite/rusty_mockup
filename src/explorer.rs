//! Intégration à l'explorateur de fichiers : Rusty Mockup proposé dans « Ouvrir avec »
//! pour ses fichiers (`.rmock` projets, `.rmstyle` styles), clic droit « Ouvrir avec
//! Rusty Mockup », et demande pour devenir le programme par défaut.
//!
//! Le mécanisme (registre de l'utilisateur sous Windows, sans droits administrateur ;
//! fichiers `.desktop` et types MIME sous Linux) est dans le kit (`rusty_core::shell`) ;
//! ce module dit seulement ce qui est inscrit, avec des libellés dans la langue en cours.
//! Windows 10/11 ne laisse aucun programme se déclarer seul « par défaut » : la page des
//! Paramètres s'ouvre et la personne confirme.

use crate::app::{APP_ID, APP_NAME};
use crate::model::{EXTENSION, STYLE_EXTENSION};
use rusty_core::shell::{DocumentType, FileType, Verb};
use rusty_core::Lang;
use std::path::PathBuf;

/// Types MIME propres (Linux) : projet et style, tous deux en YAML.
pub const MIME_PROJECT: &str = "application/x-rusty-mockup";
pub const MIME_STYLE: &str = "application/x-rusty-mockup-style";

fn extensions() -> Vec<String> {
    vec![format!(".{EXTENSION}"), format!(".{STYLE_EXTENSION}")]
}

fn mimes() -> Vec<String> {
    vec![MIME_PROJECT.into(), MIME_STYLE.into()]
}

/// Numéros des icônes de document dans les ressources de l'exe (voir `build.rs`).
const ICON_PROJECT: u16 = 2;
const ICON_STYLE: u16 = 3;

/// Rusty Mockup comme programme de ses fichiers (« Ouvrir avec »), chacun avec son icône
/// de document (feuille à coin plié, distincte de l'icône du programme).
pub fn file_type(lang: &Lang) -> FileType {
    FileType {
        app_id: APP_ID.into(),
        app_name: APP_NAME.into(),
        description: lang.t("explorer.type"),
        extensions: extensions(),
        mime_types: mimes(),
        documents: vec![
            DocumentType { extension: format!(".{EXTENSION}"), mime_type: MIME_PROJECT.into(), description: lang.t("explorer.type_project"), icon_resource: ICON_PROJECT, icon_png: include_bytes!("../assets/doc/doc-rmock-256.png") },
            DocumentType { extension: format!(".{STYLE_EXTENSION}"), mime_type: MIME_STYLE.into(), description: lang.t("explorer.type_style"), icon_resource: ICON_STYLE, icon_png: include_bytes!("../assets/doc/doc-rmstyle-256.png") },
        ],
    }
}

/// Clic droit « Ouvrir avec Rusty Mockup ».
pub fn open_verb(lang: &Lang) -> Verb {
    Verb { key: "RustyMockupOpen".into(), label: lang.t("explorer.verb_open"), args: vec![], extensions: extensions(), mime_types: mimes() }
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Inscrit ou retire Rusty Mockup dans « Ouvrir avec » ; renvoie l'erreur à afficher.
pub fn set_open_with(lang: &Lang, on: bool) -> Result<(), String> {
    let ft = file_type(lang);
    let r = if on { exe().ok_or_else(|| std::io::Error::other("exe")).and_then(|e| ft.register(&e)) } else { ft.unregister() };
    r.map_err(|e| e.to_string())
}

/// Ajoute ou retire l'entrée du clic droit.
pub fn set_verb(lang: &Lang, on: bool) -> Result<(), String> {
    let v = open_verb(lang);
    let r = if on { exe().ok_or_else(|| std::io::Error::other("exe")).and_then(|e| v.register(&e)) } else { v.unregister() };
    r.map_err(|e| e.to_string())
}

/// Demande à devenir le programme par défaut des maquettes et des styles.
pub fn request_default(lang: &Lang) -> Result<rusty_core::shell::DefaultRequest, String> {
    let exe = exe().ok_or("exe")?;
    file_type(lang).request_default(&exe).map_err(|e| e.to_string())
}

/// Au démarrage : réécrit les inscriptions actives avec l'emplacement actuel du programme
/// (application portable : le dossier a pu changer) et dans la langue en cours.
pub fn refresh(lang: &Lang) {
    let Some(exe) = exe() else { return };
    let (ft, verb) = (file_type(lang), open_verb(lang));
    let mut results = vec![];
    if ft.is_registered() {
        results.push(ft.register(&exe));
    }
    if verb.is_registered() {
        results.push(verb.register(&exe));
    }
    for e in results.into_iter().filter_map(Result::err) {
        log::warn!("Intégration à l'explorateur : {e}");
    }
}

/// Fichier de style (et non projet) d'après son extension.
pub fn is_style_file(path: &std::path::Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(STYLE_EXTENSION))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_own_extensions_are_offered() {
        let lang = crate::lang::load(&std::env::temp_dir(), "EN_en");
        let ft = file_type(&lang);
        assert_eq!(ft.extensions, vec![".rmock".to_string(), ".rmstyle".to_string()]);
        assert_eq!(ft.mime_types.len(), 2);
        assert_eq!(open_verb(&lang).extensions, ft.extensions);
        assert!(is_style_file(std::path::Path::new("x/theme.RMSTYLE")));
        assert!(!is_style_file(std::path::Path::new("x/app.rmock")));
        // Une icône de document par extension, distinctes de celle de l'exe (ressource 1).
        assert_eq!(ft.documents.len(), 2);
        assert!(ft.documents.iter().all(|d| d.icon_resource > 1 && d.icon_png.starts_with(b"\x89PNG")));
    }
}

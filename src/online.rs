//! Maquettes et styles d'un compte ou d'un dépôt GitHub : liste des fichiers compatibles
//! (`.rmock`, `.rmstyle`) et copie locale pour les ouvrir.
//!
//! - Listes : interface de GitHub (60 requêtes par heure sans compte), demandées de façon
//!   **conditionnelle** (`If-None-Match`) et gardées sur le disque : une liste inchangée
//!   ne compte pas dans la limite, et la dernière liste sert si GitHub ne répond pas.
//! - Branches : la branche principale du dépôt et, si elle existe, la branche de travail
//!   `dev` (un fichier qui n'y est pas encore publié reste visible, marqué « dev »).
//! - Fichiers : adresse `raw.githubusercontent.com` (sans limite), copiés dans le dossier
//!   des données (`online/<compte>/<dépôt>/<chemin>`) avec les images de la maquette.
//!   L'original n'est jamais modifié : la copie s'ouvre comme un nouveau document.

use crate::model::{Project, EXTENSION, STYLE_EXTENSION};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const API: &str = "https://api.github.com";
const RAW: &str = "https://raw.githubusercontent.com";
/// Dépôts examinés au plus pour un compte (une liste de fichiers par dépôt et par branche).
const MAX_REPOS: usize = 40;
/// Branche de travail examinée en plus de la branche principale.
const WORK_BRANCH: &str = "dev";

/// Ce que l'utilisateur a saisi : compte seul ou compte/dépôt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub owner: String,
    pub repo: Option<String>,
}

/// Compte ou dépôt GitHub : `compte`, `compte/dépôt` ou adresse `https://github.com/…`.
pub fn parse_source(text: &str) -> Option<Source> {
    let t = text.trim().trim_end_matches('/');
    let t = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")).unwrap_or(t);
    let t = t.strip_prefix("www.").unwrap_or(t);
    let t = t.strip_prefix("github.com/").unwrap_or(t);
    let mut parts = t.split('/').filter(|p| !p.is_empty());
    let owner = parts.next()?.to_string();
    let repo = parts.next().map(|r| r.trim_end_matches(".git").to_string());
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) && s != "." && s != "..";
    (ok(&owner) && repo.as_deref().is_none_or(ok)).then_some(Source { owner, repo })
}

/// Fichier compatible trouvé dans un dépôt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFile {
    pub owner: String,
    pub repo: String,
    pub branch: String,
    /// Chemin dans le dépôt (`ui/rusty_photo.rmock`).
    pub path: String,
    /// Fichier de la branche principale (sinon : branche de travail, pas encore publiée).
    pub main_branch: bool,
}

impl RemoteFile {
    pub fn is_style(&self) -> bool {
        self.path.ends_with(&format!(".{STYLE_EXTENSION}"))
    }

    pub fn raw_url(&self, path: &str) -> String {
        format!("{RAW}/{}/{}/{}/{}", self.owner, self.repo, self.branch, path)
    }

    /// Emplacement de la copie locale (chemin de l'archive vérifié : aucune sortie du
    /// dossier, pas de `..`).
    pub fn local_path(&self, work_dir: &Path) -> Option<PathBuf> {
        let mut p = work_dir.join("online").join(&self.owner).join(&self.repo);
        for part in self.path.split('/') {
            if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':']) {
                return None;
            }
            p.push(part);
        }
        Some(p)
    }
}

/// Fichiers compatibles d'un arbre de dépôt (réponse JSON de l'interface « git/trees »).
pub fn files_in_tree(owner: &str, repo: &str, branch: &str, main_branch: bool, tree_json: &str) -> Vec<RemoteFile> {
    #[derive(Deserialize)]
    struct Tree {
        tree: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        path: String,
        #[serde(rename = "type")]
        kind: String,
    }
    let Ok(t) = serde_json::from_str::<Tree>(tree_json) else { return vec![] };
    let mut out: Vec<RemoteFile> = t
        .tree
        .into_iter()
        .filter(|e| e.kind == "blob" && (e.path.ends_with(&format!(".{EXTENSION}")) || e.path.ends_with(&format!(".{STYLE_EXTENSION}"))))
        .map(|e| RemoteFile { owner: owner.into(), repo: repo.into(), branch: branch.into(), path: e.path, main_branch })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// Réponses gardées : adresse → (étiquette de version, texte).
#[derive(Default, Serialize, Deserialize)]
struct Cache {
    entries: BTreeMap<String, (Option<String>, String)>,
}

fn cache_path(work_dir: &Path) -> PathBuf {
    work_dir.join("online").join("cache.json")
}

impl Cache {
    fn load(work_dir: &Path) -> Cache {
        std::fs::read_to_string(cache_path(work_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn save(&self, work_dir: &Path) {
        if let Ok(t) = serde_json::to_string(self) {
            let _ = std::fs::create_dir_all(work_dir.join("online"));
            let _ = std::fs::write(cache_path(work_dir), t);
        }
    }
}

/// Requête d'interface conditionnelle : texte frais, gardé, ou erreur si rien n'est connu.
fn api_get(cache: &mut Cache, url: &str, user_agent: &str) -> Result<String, String> {
    let known = cache.entries.get(url).cloned();
    let mut req = ureq::get(url).set("User-Agent", user_agent).set("Accept", "application/vnd.github+json");
    if let Some((Some(tag), _)) = &known {
        req = req.set("If-None-Match", tag);
    }
    match req.call() {
        Ok(r) if r.status() == 304 => known.map(|(_, b)| b).ok_or_else(|| "empty cache".into()),
        Ok(r) => {
            let tag = r.header("ETag").map(str::to_string);
            let body = r.into_string().map_err(|e| e.to_string())?;
            cache.entries.insert(url.to_string(), (tag, body.clone()));
            Ok(body)
        }
        // Limite atteinte ou réseau absent : dernière réponse connue.
        Err(e) => known.map(|(_, b)| b).ok_or_else(|| match e {
            ureq::Error::Status(404, _) => "not found".to_string(),
            ureq::Error::Status(403 | 429, _) => "GitHub request limit reached, try again later".to_string(),
            other => other.to_string(),
        }),
    }
}

/// Fichiers compatibles du compte ou du dépôt.
pub fn list(source: &Source, work_dir: &Path, user_agent: &str) -> Result<Vec<RemoteFile>, String> {
    #[derive(Deserialize)]
    struct Repo {
        name: String,
        #[serde(default)]
        default_branch: String,
        #[serde(default)]
        fork: bool,
    }
    let mut cache = Cache::load(work_dir);
    let repos: Vec<(String, String)> = match &source.repo {
        Some(r) => {
            let body = api_get(&mut cache, &format!("{API}/repos/{}/{r}", source.owner), user_agent)?;
            let repo: Repo = serde_json::from_str(&body).map_err(|e| e.to_string())?;
            vec![(repo.name, repo.default_branch)]
        }
        None => {
            let body = api_get(&mut cache, &format!("{API}/users/{}/repos?per_page=100&type=public", source.owner), user_agent)?;
            let list: Vec<Repo> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
            list.into_iter().filter(|r| !r.fork).take(MAX_REPOS).map(|r| (r.name, r.default_branch)).collect()
        }
    };
    let mut out = Vec::new();
    let mut last_err = None;
    for (name, branch) in repos {
        let branch = if branch.is_empty() { "main".to_string() } else { branch };
        let main = match api_get(&mut cache, &format!("{API}/repos/{}/{name}/git/trees/{branch}?recursive=1", source.owner), user_agent) {
            Ok(body) => files_in_tree(&source.owner, &name, &branch, true, &body),
            Err(e) => {
                last_err = Some(e);
                Vec::new()
            }
        };
        // Branche de travail : absente de beaucoup de dépôts, son absence n'est pas une erreur.
        let work = if branch != WORK_BRANCH {
            api_get(&mut cache, &format!("{API}/repos/{}/{name}/git/trees/{WORK_BRANCH}?recursive=1", source.owner), user_agent).map(|b| files_in_tree(&source.owner, &name, WORK_BRANCH, false, &b)).unwrap_or_default()
        } else {
            Vec::new()
        };
        out.extend(merge_branches(main, work));
    }
    cache.save(work_dir);
    match (out.is_empty(), last_err) {
        (true, Some(e)) => Err(e),
        _ => Ok(out),
    }
}

/// Fichiers de la branche principale, puis ceux qui n'existent que sur la branche de
/// travail (la version publiée est préférée quand un fichier est sur les deux).
pub fn merge_branches(main: Vec<RemoteFile>, work: Vec<RemoteFile>) -> Vec<RemoteFile> {
    let mut out = main;
    for f in work {
        if !out.iter().any(|m| m.path == f.path) {
            out.push(f);
        }
    }
    out
}

fn download(url: &str, user_agent: &str) -> Result<Vec<u8>, String> {
    let r = ureq::get(url).set("User-Agent", user_agent).call().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    // Au plus 64 Mo : une maquette ou une image n'en approche pas.
    std::io::Read::read_to_end(&mut std::io::Read::take(r.into_reader(), 64 << 20), &mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Copie locale du fichier (et, pour une maquette, de ses images) ; renvoie son chemin.
pub fn fetch(file: &RemoteFile, work_dir: &Path, user_agent: &str) -> Result<PathBuf, String> {
    let local = file.local_path(work_dir).ok_or("path refused")?;
    let bytes = download(&file.raw_url(&file.path), user_agent)?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    // Vérifié avant d'écrire : seul un fichier valide est gardé.
    let project = if file.is_style() {
        crate::model::Style::from_text(&text)?;
        None
    } else {
        Some(Project::from_text(&text)?)
    };
    if let Some(dir) = local.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&local, &text).map_err(|e| e.to_string())?;
    if let Some(p) = project.filter(|p| !p.assets.is_empty()) {
        let assets_local = crate::doc::assets_dir(&local);
        let stem = local.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let remote_dir = file.path.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
        std::fs::create_dir_all(&assets_local).map_err(|e| e.to_string())?;
        for a in &p.assets {
            // Nom simple seulement (comme à l'ouverture d'un projet).
            if a.file.contains(['/', '\\']) || a.file.starts_with('.') {
                continue;
            }
            if let Ok(b) = download(&file.raw_url(&format!("{remote_dir}{stem}_assets/{}", a.file)), user_agent) {
                let _ = std::fs::write(assets_local.join(&a.file), b);
            }
        }
    }
    Ok(local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_accept_accounts_repos_and_links() {
        assert_eq!(parse_source("rusty-suite"), Some(Source { owner: "rusty-suite".into(), repo: None }));
        assert_eq!(parse_source(" rusty-suite/rusty_photo "), Some(Source { owner: "rusty-suite".into(), repo: Some("rusty_photo".into()) }));
        assert_eq!(parse_source("https://github.com/rusty-suite/rusty_photo.git/"), Some(Source { owner: "rusty-suite".into(), repo: Some("rusty_photo".into()) }));
        assert_eq!(parse_source(""), None);
        assert_eq!(parse_source("../etc"), None);
        assert_eq!(parse_source("a b"), None);
    }

    #[test]
    fn only_compatible_files_are_listed() {
        let json = r#"{"tree":[{"path":"ui/rusty_photo.rmock","type":"blob"},{"path":"ui","type":"tree"},{"path":"src/main.rs","type":"blob"},{"path":"style/a.rmstyle","type":"blob"},{"path":"x.rmock.bak","type":"blob"}]}"#;
        let f = files_in_tree("o", "r", "main", true, json);
        assert_eq!(f.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), vec!["style/a.rmstyle", "ui/rusty_photo.rmock"]);
        assert!(f[0].is_style() && !f[1].is_style());
        assert_eq!(f[1].raw_url("ui/rusty_photo.rmock"), "https://raw.githubusercontent.com/o/r/main/ui/rusty_photo.rmock");
        assert!(files_in_tree("o", "r", "main", true, "not json").is_empty());
        // Branche de travail : seulement ce qui n'est pas déjà publié.
        let dev = files_in_tree("o", "r", "dev", false, r#"{"tree":[{"path":"ui/rusty_photo.rmock","type":"blob"},{"path":"ui/new.rmock","type":"blob"}]}"#);
        let all = merge_branches(f.clone(), dev);
        assert_eq!(all.len(), 3);
        assert!(all.iter().find(|x| x.path == "ui/rusty_photo.rmock").unwrap().main_branch, "version publiée préférée");
        assert!(!all.iter().find(|x| x.path == "ui/new.rmock").unwrap().main_branch);
    }

    #[test]
    fn local_copies_stay_inside_the_data_folder() {
        let w = Path::new("data");
        let f = |p: &str| RemoteFile { owner: "o".into(), repo: "r".into(), branch: "main".into(), path: p.into(), main_branch: true };
        assert_eq!(f("ui/a.rmock").local_path(w), Some(Path::new("data").join("online").join("o").join("r").join("ui").join("a.rmock")));
        assert_eq!(f("../a.rmock").local_path(w), None);
        assert_eq!(f("ui/../../a.rmock").local_path(w), None);
        assert_eq!(f("C:/a.rmock").local_path(w), None);
    }

    /// Réseau : le dépôt rusty-suite/rusty_mockup publie un exemple ; sa copie locale
    /// s'ouvre comme projet.
    #[test]
    #[ignore]
    fn live_account_lists_and_copies_mockups() {
        let dir = std::env::temp_dir().join(format!("rusty_mockup_online_{}", std::process::id()));
        let src = parse_source("rusty-suite/rusty_mockup").unwrap();
        let files = list(&src, &dir, "rusty_mockup-tests").unwrap();
        let f = files.iter().find(|f| f.path == "examples/demo.rmock").expect("exemple publié");
        let local = fetch(f, &dir, "rusty_mockup-tests").unwrap();
        assert!(crate::doc::Doc::open(&local).is_ok());
        // Compte entier : maquettes des autres programmes, publiées ou encore sur « dev ».
        let all = list(&parse_source("rusty-suite").unwrap(), &dir, "rusty_mockup-tests").unwrap();
        for p in ["rusty_photo", "rusty_pdf", "rusty_share"] {
            assert!(all.iter().any(|f| f.repo == p && f.path == format!("ui/{p}.rmock")), "maquette de {p}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

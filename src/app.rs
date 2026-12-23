//! État de Rusty Mockup et châssis de la charte (menu latéral, barre d'outils, barre
//! d'état, fenêtres communes : langue, paramètres, mise à jour).
//!
//! Les actions qui changent de document (nouveau, ouvrir, fermer) passent par
//! `pending` : demandées pendant le dessin, appliquées à la fin de l'image, après la
//! question « enregistrer les modifications ? » s'il y en a.

use crate::doc::Doc;
use crate::lang::{self, Lang};
use crate::model::Project;
use rusty_core::settings::CommonSettings;
use rusty_core::update::{self, Release, UpdateStatus};
use rusty_ui::rusty_logo::{Logo, LogoAnim};
use rusty_ui::{self as ui_kit, Tone};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Identifiant (dossier portable, journal, dépôt, mises à jour).
pub const APP_ID: &str = "rusty_mockup";
pub const APP_NAME: &str = "Rusty Mockup";
pub const LICENSE: &str = env!("CARGO_PKG_LICENSE");
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Agent HTTP générique (jamais d'information personnelle).
pub fn user_agent() -> String {
    format!("{APP_ID}/{VERSION}")
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Settings {
    #[serde(default)]
    pub common: CommonSettings,
    /// Dernier dossier utilisé dans les boîtes de dialogue.
    #[serde(default)]
    pub last_dir: Option<PathBuf>,
    /// Aimantation à la grille et pas de la grille (points).
    #[serde(default = "yes")]
    pub snap: bool,
    #[serde(default = "default_grid")]
    pub grid: f32,
    /// Question « ouvrir les maquettes avec Rusty Mockup ? » déjà posée.
    #[serde(default)]
    pub explorer_asked: bool,
    /// Comptes ou dépôts GitHub consultés récemment (« Ouvrir depuis GitHub »).
    #[serde(default)]
    pub recent_sources: Vec<String>,
    /// Comptes ou dépôts enregistrés par l'utilisateur pour les revoir d'un clic.
    #[serde(default)]
    pub saved_sources: Vec<String>,
    /// Connecteur IA (désactivé par défaut), son port et son jeton chiffré pour ce compte.
    #[serde(default)]
    pub ai_connector: bool,
    #[serde(default = "default_ai_port")]
    pub ai_port: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ai_token: String,
    /// Barre d'onglets sur plusieurs lignes (défaut : une ligne qui défile, pour les petits écrans).
    #[serde(default)]
    pub tabs_wrap: bool,
    /// Panneaux de la page « Conception » affichés : à gauche (éléments, palette, composants)
    /// et à droite (propriétés). Les replier laisse toute la place au plan de travail.
    #[serde(default = "yes")]
    pub left_panel: bool,
    #[serde(default = "yes")]
    pub right_panel: bool,
}

fn default_ai_port() -> u16 {
    crate::agent::DEFAULT_PORT
}

fn yes() -> bool {
    true
}

fn default_grid() -> f32 {
    8.0
}

impl Default for Settings {
    fn default() -> Self {
        Settings { common: CommonSettings::default(), last_dir: None, snap: true, grid: 8.0, explorer_asked: false, recent_sources: Vec::new(), saved_sources: Vec::new(), ai_connector: false, ai_port: crate::agent::DEFAULT_PORT, ai_token: String::new(), tabs_wrap: false, left_panel: true, right_panel: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Plan de travail : pages, éléments, propriétés.
    Design,
    /// Style du projet : couleurs, tailles, apparence par sorte d'élément.
    Style,
    /// Aperçu cliquable : les liens mènent d'une page à l'autre.
    Preview,
}

pub const SECTIONS: [(Section, &str, &str); 3] = [
    (Section::Design, "nav.design", ui_kit::icons::phosphor::LAYOUT),
    (Section::Style, "nav.style", ui_kit::icons::phosphor::PALETTE),
    (Section::Preview, "nav.preview", ui_kit::icons::phosphor::PLAY),
];

/// Action qui remplace le document, appliquée après le dessin (et après la question
/// d'enregistrement si le document a des modifications).
#[derive(Clone, Debug, PartialEq)]
pub enum Pending {
    New,
    Open(PathBuf),
    /// Copie locale d'un fichier en ligne : ouverte comme nouveau document (l'original
    /// n'est jamais réécrit), avec sa provenance.
    OpenCopy(PathBuf, String),
    Browse,
    Quit,
}

pub struct App {
    pub lang: Lang,
    pub work_dir: PathBuf,
    pub settings: Settings,
    pub logo: Logo,
    pub toasts: ui_kit::Toasts,
    /// Éditeur de composant en texte ouvert (palette → « Nouveau composant » ou crayon).
    pub component_editor: Option<crate::ui::component_editor::ComponentEditor>,
    pub zones: ui_kit::Zones,
    pub show_language: bool,
    pub show_settings: bool,
    pub show_update: bool,
    pub online: Option<bool>,
    net_rx: Option<Receiver<bool>>,
    lang_rx: Option<Receiver<Result<usize, String>>>,
    pub update: Option<Release>,
    update_rx: Option<Receiver<UpdateStatus>>,
    update_manual: bool,
    pub install_rx: Option<Receiver<Result<(), String>>>,
    args_rx: Receiver<Vec<String>>,

    pub section: Section,
    pub doc: Doc,
    /// Page affichée (index dans `doc.project.pages`).
    pub page: usize,
    pub canvas: crate::ui::canvas::State,
    pub preview: crate::ui::preview::State,
    /// Fenêtre « Ouvrir depuis GitHub ».
    pub github: crate::ui::online::State,
    /// Connecteur IA en marche et appels reçus ; journal de ses actions.
    pub agent: Option<(rusty_core::mcp::Server, Receiver<crate::agent::Request>)>,
    pub agent_log: Vec<String>,
    /// Textures des images du projet : (texture, révision du document).
    pub textures: std::collections::HashMap<String, egui::TextureHandle>,
    /// Composants réutilisables (communs à tous les projets).
    pub library: crate::library::Library,
    /// Action demandée, en attente (question d'enregistrement éventuelle).
    pub pending: Option<Pending>,
    pub ask_save: bool,
    /// Question de l'explorateur remise au prochain lancement (« Plus tard »).
    pub explorer_later: bool,
    allow_close: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, lang: Lang, work_dir: PathBuf, settings: Settings, args_rx: Receiver<Vec<String>>, rolled_back: Option<String>, open: Option<PathBuf>) -> Self {
        ui_kit::install(&cc.egui_ctx);
        let tr = lang.clone();
        ui_kit::set_texts(&cc.egui_ctx, ui_kit::KitTexts::from_lookup(|k| tr.t(k)));
        let mut logo = Logo::new(LogoAnim::Scan);
        logo.play_launch(0.0);
        let mut app = Self::base(lang, work_dir, settings, args_rx, logo);
        app.library = crate::library::Library::load(&app.work_dir);
        app.net_rx = Some(rusty_core::net::check_in_background(user_agent()));
        app.online = None;
        if let Some(v) = rolled_back {
            let text = app.lang.tf("kit.update_restored_text", &[("version", &v)]);
            app.toasts.push(Tone::Warning, app.lang.t("kit.update_restored"), text);
        }
        if let Some(p) = open {
            app.open_now(&p);
        }
        if app.settings.ai_connector {
            app.start_agent(&cc.egui_ctx);
        }
        // Inscriptions de l'explorateur remises à jour (programme portable : il a pu
        // changer de dossier), sans ralentir l'ouverture.
        let tr = app.lang.clone();
        std::thread::spawn(move || crate::explorer::refresh(&tr));
        app
    }

    fn base(lang: Lang, work_dir: PathBuf, settings: Settings, args_rx: Receiver<Vec<String>>, logo: Logo) -> App {
        App {
            lang,
            work_dir,
            settings,
            logo,
            toasts: ui_kit::Toasts::default(),
            component_editor: None,
            zones: ui_kit::Zones::default(),
            show_language: false,
            show_settings: false,
            show_update: false,
            online: Some(false),
            net_rx: None,
            lang_rx: None,
            update: None,
            update_rx: None,
            update_manual: false,
            install_rx: None,
            args_rx,
            section: Section::Design,
            doc: Doc::new(Project::default()),
            page: 0,
            canvas: Default::default(),
            preview: Default::default(),
            github: Default::default(),
            agent: None,
            agent_log: Vec::new(),
            textures: Default::default(),
            library: Default::default(),
            pending: None,
            ask_save: false,
            explorer_later: false,
            allow_close: false,
        }
    }

    /// Application sans fenêtre ni réseau, pour les tests de l'interface.
    #[cfg(test)]
    pub fn for_tests(ctx: &egui::Context, work_dir: PathBuf) -> App {
        ui_kit::install(ctx);
        let lang = lang::load(&work_dir, "EN_en");
        let (_tx, args_rx) = mpsc::channel();
        // Jamais de question ni d'écriture dans l'explorateur pendant les tests.
        let settings = Settings { explorer_asked: true, ..Settings::default() };
        Self::base(lang, work_dir, settings, args_rx, Logo::new(LogoAnim::Scan))
    }

    pub fn save_settings(&self) {
        if let Err(e) = rusty_core::settings::save(&self.work_dir, &self.settings) {
            log::warn!("Réglages non enregistrés : {e}");
        }
    }

    pub fn reload_language(&mut self, ctx: &egui::Context) {
        self.lang = lang::load(&self.work_dir, &self.settings.common.language);
        let tr = self.lang.clone();
        ui_kit::set_texts(ctx, ui_kit::KitTexts::from_lookup(|k| tr.t(k)));
    }

    /// Boîte de dialogue de fichier, dans le dernier dossier utilisé.
    pub fn file_dialog(&self) -> rfd::FileDialog {
        let d = rfd::FileDialog::new();
        match self.settings.last_dir.as_ref().filter(|p| p.is_dir()) {
            Some(dir) => d.set_directory(dir),
            None => d,
        }
    }

    pub fn remember_dir(&mut self, file: &Path) {
        if let Some(dir) = file.parent() {
            self.settings.last_dir = Some(dir.to_path_buf());
            self.save_settings();
        }
    }

    /// Demande une action qui remplace le document (appliquée en fin d'image).
    pub fn request(&mut self, p: Pending) {
        self.pending = Some(p);
    }

    /// Remplace le document affiché.
    pub fn set_doc(&mut self, doc: Doc) {
        self.doc = doc;
        self.page = 0;
        self.canvas = Default::default();
        self.preview = Default::default();
        self.textures.clear();
    }

    pub fn open_now(&mut self, path: &Path) {
        // Fichier de style : appliqué au projet affiché (annulable), le projet reste ouvert.
        if crate::explorer::is_style_file(path) {
            match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| crate::model::Style::from_text(&t)) {
                Ok(s) => {
                    self.doc.set_style(s);
                    self.section = Section::Style;
                    self.toasts.push(Tone::Success, self.lang.t("export.style_imported"), String::new());
                }
                Err(e) => {
                    self.toasts.push(Tone::Error, self.lang.t("file.open_failed"), e);
                }
            }
            return;
        }
        match Doc::open(path) {
            Ok(d) => {
                self.set_doc(d);
                self.remember_dir(path);
                log::info!("Projet ouvert");
            }
            Err(e) => {
                self.toasts.push(Tone::Error, self.lang.t("file.open_failed"), e);
            }
        }
    }

    /// Enregistre (sous le nom connu, ou en demandant où). Vrai si c'est fait.
    pub fn save(&mut self, ask: bool) -> bool {
        let target = match self.doc.path.clone().filter(|_| !ask) {
            Some(p) => Some(p),
            None => {
                let name = format!("{}.{}", self.doc.project.name, crate::model::EXTENSION);
                self.file_dialog().add_filter("Rusty Mockup", &[crate::model::EXTENSION]).set_file_name(name).save_file()
            }
        };
        let Some(path) = target else { return false };
        match self.doc.save(&path) {
            Ok(p) => {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.toasts.push(Tone::Success, self.lang.t("file.saved"), name);
                self.remember_dir(&p);
                true
            }
            Err(e) => {
                self.toasts.push(Tone::Error, self.lang.t("file.save_failed"), e);
                false
            }
        }
    }

    /// Applique l'action en attente si le document peut être remplacé.
    pub(crate) fn apply_pending(&mut self, ctx: &egui::Context) {
        let Some(p) = self.pending.clone() else { return };
        if self.doc.dirty && !self.ask_save {
            self.ask_save = true;
            return;
        }
        if self.ask_save {
            return; // réponse attendue
        }
        self.pending = None;
        match p {
            Pending::New => self.set_doc(Doc::new(Project::default())),
            Pending::Open(path) => self.open_now(&path),
            Pending::OpenCopy(path, label) => {
                self.open_now(&path);
                // Sans chemin : « Enregistrer » demande où ranger sa propre version.
                self.doc.path = None;
                self.toasts.push(Tone::Info, self.lang.t("online.copy_opened"), label);
            }
            Pending::Browse => {
                let filter = self.lang.t("file.projects");
                if let Some(path) = self.file_dialog().add_filter(filter, &[crate::model::EXTENSION, "yaml", "yml", "json"]).pick_file() {
                    self.open_now(&path);
                }
            }
            Pending::Quit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Question « enregistrer les modifications ? » avant de remplacer le document.
    fn save_question(&mut self, ctx: &egui::Context) {
        if !self.ask_save {
            return;
        }
        let lang = self.lang.clone();
        let mut open = true;
        let mut answer = None;
        ui_kit::dialog(
            ctx,
            "ask_save",
            ui_kit::icons::phosphor::FLOPPY_DISK,
            &lang.t("close.title"),
            &mut open,
            |ui| {
                ui.label(rusty_ui::Text::Body.rich(lang.tf("close.text", &[("name", &self.doc.title())])).color(rusty_ui::tokens::TEXT_SECONDARY));
            },
            |ui| {
                if ui_kit::button(ui, &lang.t("close.save"), ui_kit::ButtonKind::Primary).clicked() {
                    answer = Some(true);
                }
                if ui_kit::button(ui, &lang.t("close.discard"), ui_kit::ButtonKind::Destructive).clicked() {
                    answer = Some(false);
                }
            },
        );
        match answer {
            Some(true) => {
                if self.save(false) {
                    self.ask_save = false;
                } else {
                    // Enregistrement annulé : rien n'est remplacé.
                    self.ask_save = false;
                    self.pending = None;
                }
            }
            Some(false) => {
                self.doc.dirty = false;
                self.ask_save = false;
            }
            None if !open => {
                self.ask_save = false;
                self.pending = None;
            }
            None => {}
        }
    }

    /// Jeton du connecteur : celui gardé (déchiffré pour ce compte), sinon un nouveau.
    fn agent_token(&mut self) -> Result<String, String> {
        if let Ok(t) = rusty_core::secret::unprotect(&self.settings.ai_token) {
            if t.len() >= 32 {
                return Ok(t);
            }
        }
        self.new_agent_token()
    }

    /// Nouveau jeton (l'ancien ne vaut plus) ; gardé chiffré dans les réglages.
    pub fn new_agent_token(&mut self) -> Result<String, String> {
        let t = rusty_core::mcp::new_token().map_err(|e| e.to_string())?;
        self.settings.ai_token = rusty_core::secret::protect(&t)?;
        self.save_settings();
        Ok(t)
    }

    /// Démarre le connecteur IA (127.0.0.1, jeton).
    pub fn start_agent(&mut self, ctx: &egui::Context) {
        self.stop_agent();
        let token = match self.agent_token() {
            Ok(t) => t,
            Err(e) => {
                self.toasts.push(Tone::Error, self.lang.t("agent.start_failed"), e);
                return;
            }
        };
        let (host, rx) = crate::agent::Host::new(ctx.clone());
        match rusty_core::mcp::start(std::sync::Arc::new(host), APP_ID, VERSION, self.settings.ai_port, &token) {
            Ok(server) => self.agent = Some((server, rx)),
            Err(e) => {
                self.toasts.push(Tone::Error, self.lang.t("agent.start_failed"), e.to_string());
            }
        }
    }

    pub fn stop_agent(&mut self) {
        if let Some((mut server, _)) = self.agent.take() {
            server.stop();
        }
    }

    /// Appels de l'agent arrivés : exécutés ici, entre deux images (visibles, annulables).
    pub(crate) fn poll_agent(&mut self) {
        let requests: Vec<crate::agent::Request> = match &self.agent {
            Some((_, rx)) => rx.try_iter().collect(),
            None => return,
        };
        for r in requests {
            let answer = crate::agent::handle(self, &r.tool, &r.args);
            let _ = r.reply.send(answer);
        }
    }

    /// Texture d'une image du projet (créée au premier usage).
    pub fn texture(&mut self, ctx: &egui::Context, id: &str) -> Option<egui::TextureId> {
        if let Some(t) = self.textures.get(id) {
            return Some(t.id());
        }
        let bytes = self.doc.images.get(id)?;
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        let t = ctx.load_texture(format!("asset_{id}"), ci, egui::TextureOptions::LINEAR);
        let tid = t.id();
        self.textures.insert(id.to_string(), t);
        Some(tid)
    }

    /// Textures de toutes les images du projet (avant un dessin qui en a besoin).
    pub fn texture_map(&mut self, ctx: &egui::Context) -> std::collections::HashMap<String, egui::TextureId> {
        let ids: Vec<String> = self.doc.project.assets.iter().map(|a| a.id.clone()).collect();
        ids.into_iter().filter_map(|id| self.texture(ctx, &id).map(|t| (id, t))).collect()
    }

    fn poll_kit(&mut self, ctx: &egui::Context) {
        if let Some(online) = self.net_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.net_rx = None;
            self.online = Some(online);
            if online {
                let (dir, ua) = (self.work_dir.clone(), user_agent());
                let (tx, rx) = mpsc::channel();
                std::thread::spawn(move || {
                    let _ = tx.send(rusty_core::lang::refresh_remote(APP_ID, lang::PACKS, &dir, &ua));
                });
                self.lang_rx = Some(rx);
                if self.settings.common.check_updates {
                    self.start_update_check(false);
                }
            }
        }
        if let Some(Ok(n)) = self.lang_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.lang_rx = None;
            if n > 0 {
                self.reload_language(ctx);
            }
        }
        if let Some(status) = self.update_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.update_rx = None;
            let manual = std::mem::take(&mut self.update_manual);
            match status {
                UpdateStatus::Available(release) => {
                    self.update = Some(release);
                    if manual {
                        self.show_update = true;
                    }
                }
                UpdateStatus::UpToDate => {
                    if manual {
                        self.toasts.push(Tone::Success, self.lang.t("kit.update_up_to_date"), String::new());
                    }
                }
                UpdateStatus::RateLimited => {
                    self.toasts.push(Tone::Warning, self.lang.t("kit.update_rate_limited"), String::new());
                }
                UpdateStatus::Failed(e) => {
                    log::warn!("Vérification des mises à jour impossible : {e}");
                    if manual {
                        self.toasts.push(Tone::Error, self.lang.t("kit.update_failed"), e);
                    }
                }
            }
        }
        if let Some(result) = self.install_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.install_rx = None;
            match result {
                Ok(()) => {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                    }
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Err(e) => {
                    self.show_update = false;
                    self.toasts.push(Tone::Error, self.lang.t("kit.update_failed"), e);
                }
            }
        }
        // Second lancement : projet transmis ouvert ici, fenêtre ramenée au premier plan.
        let forwarded: Vec<Vec<String>> = self.args_rx.try_iter().collect();
        if !forwarded.is_empty() {
            if let Some(p) = forwarded.into_iter().flatten().map(PathBuf::from).find(|p| p.is_file()) {
                // Un style s'applique au projet ouvert ; un projet le remplace (après question).
                if crate::explorer::is_style_file(&p) {
                    self.open_now(&p);
                } else {
                    self.request(Pending::Open(p));
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    pub fn start_update_check(&mut self, manual: bool) {
        if self.update_rx.is_some() {
            return;
        }
        let (dir, ua) = (self.work_dir.clone(), user_agent());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let f = if manual { update::check_now } else { update::check_throttled };
            let _ = tx.send(f(&dir, APP_ID, APP_ID, VERSION, &ua));
        });
        self.update_rx = Some(rx);
        self.update_manual = manual;
    }

    pub fn checking_update(&self) -> bool {
        self.update_rx.is_some()
    }

    fn start_install(&mut self) {
        let Some(release) = self.update.clone() else { return };
        let (dir, ua) = (self.work_dir.clone(), user_agent());
        let checksum_text = self.lang.t("kit.update_checksum");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let r = update::install(&release, VERSION, &dir, &ua).map_err(|e| match e {
                update::UpdateError::Checksum => checksum_text,
                other => other.to_string(),
            });
            let _ = tx.send(r);
        });
        self.install_rx = Some(rx);
    }

    pub fn app_info(&self) -> ui_kit::AppInfo {
        ui_kit::AppInfo { name: APP_NAME.into(), description: self.lang.t("app.description"), version: VERSION.into() }
    }

    fn kit_windows(&mut self, ctx: &egui::Context) {
        let lang = self.lang.clone();
        let tr = |k: &str| lang.t(k);
        let langs: Vec<(String, String)> = rusty_core::lang::STEMS.iter().map(|s| (s.to_string(), rusty_core::lang::language_name(lang::PACKS, s))).collect();
        let folder = self.work_dir.join("lang").display().to_string();
        if let Some(stem) = ui_kit::language_window(ctx, &mut self.show_language, &tr, &lang.stem, &langs, &folder) {
            self.settings.common.language = stem;
            self.save_settings();
            self.reload_language(ctx);
        }
        crate::ui::settings::show(self, ctx);
        if let Some(v) = self.update.as_ref().map(|r| r.version.clone()) {
            let installing = self.install_rx.is_some();
            if ui_kit::update_window(ctx, &mut self.show_update, &tr, &v, installing) == ui_kit::UpdateChoice::Install && !installing {
                self.start_install();
            }
        }
    }

    /// Fichiers glissés sur la fenêtre : un projet s'ouvre, une image est importée.
    fn handle_drop(&mut self, ctx: &egui::Context) {
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for f in files {
            let ext = f.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if ext == crate::model::STYLE_EXTENSION {
                self.open_now(&f);
            } else if [crate::model::EXTENSION, "yaml", "yml", "json"].contains(&ext.as_str()) {
                self.request(Pending::Open(f));
            } else {
                crate::ui::import_image_file(self, &f);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Fermeture avec des modifications non enregistrées : question d'abord.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.doc.dirty {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request(Pending::Quit);
        }
        self.zones.begin_frame(ctx);
        self.poll_kit(ctx);
        crate::ui::online::poll(self, ctx);
        self.poll_agent();
        self.handle_drop(ctx);

        let languages = self.lang.tf("kit.languages_count", &[("count", &rusty_core::lang::STEMS.len().to_string())]);
        let update_version = self.update.as_ref().map(|r| r.version.clone());
        let mut action = ui_kit::status_bar(ctx, &ui_kit::StatusInfo { online: self.online, languages: &languages, update: update_version.as_deref(), version: VERSION });
        let info = self.app_info();
        let labels: Vec<String> = SECTIONS.iter().map(|(_, key, _)| self.lang.t(key)).collect();
        let items: Vec<ui_kit::SidebarItem> = SECTIONS.iter().zip(&labels).map(|((_, _, icon), label)| ui_kit::SidebarItem { icon, label }).collect();
        let mut selected = SECTIONS.iter().position(|(s, _, _)| *s == self.section).unwrap_or(0);
        let collapsed_before = self.settings.common.sidebar_collapsed;
        let a = ui_kit::sidebar(ctx, &mut self.logo, &info, &items, &mut selected, &mut self.settings.common.sidebar_collapsed);
        if a != ui_kit::ChromeAction::None {
            action = a;
        }
        self.section = SECTIONS[selected.min(SECTIONS.len() - 1)].0;
        if self.settings.common.sidebar_collapsed != collapsed_before {
            self.save_settings();
        }
        let title = self.doc.title();
        let mut file_action = None;
        let a = ui_kit::toolbar(ctx, &title, |ui| file_action = crate::ui::file_toolbar(self, ui));
        if a != ui_kit::ChromeAction::None {
            action = a;
        }
        if let Some(fa) = file_action {
            crate::ui::run_file_action(self, ctx, fa);
        }
        match action {
            ui_kit::ChromeAction::Settings | ui_kit::ChromeAction::About => self.show_settings = true,
            ui_kit::ChromeAction::Language => self.show_language = true,
            ui_kit::ChromeAction::Update => self.show_update = true,
            ui_kit::ChromeAction::None => {}
        }
        crate::ui::shortcuts(self, ctx);
        match self.section {
            Section::Design => crate::ui::design::show(self, ctx),
            Section::Style => ui_kit::content(ctx, false, |ui| crate::ui::style::show(self, ui)),
            Section::Preview => ui_kit::content(ctx, false, |ui| crate::ui::preview::show(self, ui)),
        }
        crate::ui::settings::explorer_question(self, ctx);
        crate::ui::online::window(self, ctx);
        self.kit_windows(ctx);
        self.save_question(ctx);
        self.toasts.show(ctx);
        self.zones.end_frame(ctx);
        // Actions différées : le document n'a pas changé pendant le dessin.
        self.apply_pending(ctx);
    }
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// =============================================================================
// Rusty Mockup : point d'entrée
//
// Concepteur d'interfaces de la Rusty Suite : les écrans d'un programme, page par page,
// avec les composants de la charte ; styles et images importés ; export d'une
// description structurée (YAML, JSON) pour coder l'interface, et d'une page web.
// Avant l'interface : dossier de données portable, journal, réglages, contrôle de la
// dernière mise à jour (retour arrière automatique) et instance unique.
// =============================================================================

mod agent;
mod app;
mod codegen;
mod doc;
mod explorer;
mod export;
mod lang;
mod library;
mod model;
mod online;
mod render;
mod ui;

use rusty_core::{instance, journal, settings, update};

fn main() -> eframe::Result<()> {
    let work_dir = rusty_core::paths::data_dir(app::APP_ID);
    journal::init(app::APP_ID, app::VERSION, &work_dir);
    rusty_core::lang::install_local(lang::PACKS, &work_dir, app::VERSION);

    let settings: app::Settings = settings::load(&work_dir);
    let rolled_back = match update::startup(&work_dir, app::VERSION) {
        update::Startup::Relaunched => return Ok(()),
        update::Startup::RolledBack(v) => Some(v),
        update::Startup::Normal => None,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args_rx = match instance::start(app::APP_ID, &args) {
        instance::Instance::Primary(rx) => rx,
        instance::Instance::Secondary => return Ok(()),
    };
    update::mark_healthy_later(work_dir.clone());
    // Projet passé en argument (« Ouvrir avec ») : ouvert au démarrage.
    let open = args.iter().map(std::path::PathBuf::from).find(|p| p.is_file());

    let lang = lang::load(&work_dir, &settings.common.language);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            // Linux (Wayland) : identifiant = nom du lanceur du paquet (.desktop).
            .with_app_id("rusty_mockup")
            .with_inner_size([1360.0, 800.0])
            .with_min_inner_size([960.0, 560.0])
            .with_title(app::APP_NAME)
            .with_drag_and_drop(true)
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/img/logo-app-256.png")).unwrap_or_default()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(app::APP_NAME, options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, lang, work_dir, settings, args_rx, rolled_back, open)))))
}

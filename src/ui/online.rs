//! Fenêtre « Ouvrir depuis GitHub » : compte ou dépôt saisi (champ vide au départ),
//! sources enregistrées par l'utilisateur et sources récentes, fichiers compatibles listés
//! par dépôt (marqués « dev » s'ils ne sont pas encore publiés), un clic en fait une copie
//! locale et l'ouvre. Listes et téléchargements en
//! arrière-plan : la fenêtre reste réactive.

use crate::app::{App, Pending};
use crate::online::{self, RemoteFile};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text, Tone};
use std::sync::mpsc::{self, Receiver};

/// Sources récentes gardées dans les réglages.
const RECENT: usize = 8;

#[derive(Default)]
pub struct State {
    pub open: bool,
    input: String,
    listing: Option<Receiver<Result<Vec<RemoteFile>, String>>>,
    fetching: Option<Receiver<Result<(RemoteFile, std::path::PathBuf), String>>>,
    files: Vec<RemoteFile>,
    error: Option<String>,
    /// Source de la liste affichée.
    listed: String,
}

pub fn busy(app: &App) -> bool {
    app.github.listing.is_some() || app.github.fetching.is_some()
}

pub fn poll(app: &mut App, ctx: &egui::Context) {
    if busy(app) {
        ctx.request_repaint_after(std::time::Duration::from_millis(150));
    }
    if let Some(r) = app.github.listing.as_ref().and_then(|rx| rx.try_recv().ok()) {
        app.github.listing = None;
        match r {
            Ok(files) => {
                app.github.files = files;
                app.github.error = None;
            }
            Err(e) => app.github.error = Some(e),
        }
    }
    if let Some(r) = app.github.fetching.as_ref().and_then(|rx| rx.try_recv().ok()) {
        app.github.fetching = None;
        match r {
            Ok((file, path)) => {
                let label = format!("{}/{} · {}", file.owner, file.repo, file.path);
                if file.is_style() {
                    app.open_now(&path);
                } else {
                    app.request(Pending::OpenCopy(path, label));
                }
                app.github.open = false;
            }
            Err(e) => {
                app.toasts.push(Tone::Error, app.lang.t("online.fetch_failed"), e);
            }
        }
    }
}

fn start_list(app: &mut App) {
    let Some(src) = online::parse_source(&app.github.input) else {
        app.github.error = Some(app.lang.t("online.bad_source"));
        return;
    };
    let text = app.github.input.trim().to_string();
    // Source gardée en tête des récentes.
    app.settings.recent_sources.retain(|s| s != &text);
    app.settings.recent_sources.insert(0, text.clone());
    app.settings.recent_sources.truncate(RECENT);
    app.save_settings();
    app.github.listed = text;
    app.github.files.clear();
    app.github.error = None;
    let (dir, ua) = (app.work_dir.clone(), crate::app::user_agent());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(online::list(&src, &dir, &ua));
    });
    app.github.listing = Some(rx);
}

fn start_fetch(app: &mut App, file: RemoteFile) {
    let (dir, ua) = (app.work_dir.clone(), crate::app::user_agent());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let r = online::fetch(&file, &dir, &ua).map(|p| (file, p));
        let _ = tx.send(r);
    });
    app.github.fetching = Some(rx);
}

pub fn window(app: &mut App, ctx: &egui::Context) {
    if !app.github.open {
        return;
    }
    let lang = app.lang.clone();
    let mut open = true;
    let (mut list, mut fetch) = (false, None);
    let (mut save, mut unsave) = (false, None);
    let saved = app.settings.saved_sources.clone();
    let recent: Vec<String> = app.settings.recent_sources.iter().filter(|r| !saved.contains(r)).cloned().collect();
    let st = &mut app.github;
    let (listing, fetching) = (st.listing.is_some(), st.fetching.is_some());
    ui_kit::dialog(
        ctx,
        "online",
        ph::GITHUB_LOGO,
        &lang.t("online.title"),
        &mut open,
        |ui| {
            ui.set_min_width(560.0);
            ui.add(egui::Label::new(Text::Body.rich(lang.t("online.intro")).color(tk::TEXT_SECONDARY)).wrap());
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut st.input).hint_text(lang.t("online.hint")).desired_width(340.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    list = true;
                }
                ui.add_enabled_ui(!listing, |ui| {
                    if ui_kit::button_icon(ui, ph::MAGNIFYING_GLASS, &lang.t("online.list"), ButtonKind::Primary).clicked() {
                        list = true;
                    }
                });
                let text = st.input.trim().to_string();
                let can_save = online::parse_source(&text).is_some() && !saved.contains(&text);
                ui.add_enabled_ui(can_save, |ui| {
                    if ui_kit::icon_button(ui, ph::STAR, &lang.t("online.save")).clicked() {
                        save = true;
                    }
                });
            });
            if !saved.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(Text::Caption.rich(lang.t("online.saved")).color(tk::TEXT_MUTED));
                    for (k, r) in saved.iter().enumerate() {
                        if ui.button(Text::Label.rich(format!("{} {r}", ph::STAR))).clicked() {
                            st.input = r.clone();
                            list = true;
                        }
                        if ui.small_button("×").on_hover_text(lang.t("online.unsave")).clicked() {
                            unsave = Some(k);
                        }
                    }
                });
            }
            if !recent.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(Text::Caption.rich(lang.t("online.recent")).color(tk::TEXT_MUTED));
                    for r in &recent {
                        if ui.small_button(r).clicked() {
                            st.input = r.clone();
                            list = true;
                        }
                    }
                });
            }
            ui.separator();
            if listing || fetching {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(Text::Caption.rich(lang.t(if listing { "online.listing" } else { "online.fetching" })).color(tk::TEXT_MUTED));
                });
            }
            if let Some(e) = &st.error {
                ui_kit::banner(ui, Tone::Error, &lang.t("online.list_failed"), Some(e));
            } else if !listing && !st.listed.is_empty() && st.files.is_empty() {
                ui_kit::banner(ui, Tone::Info, &lang.tf("online.none", &[("source", &st.listed)]), None);
            }
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                let mut current_repo = String::new();
                for f in &st.files {
                    if f.repo != current_repo {
                        current_repo = f.repo.clone();
                        ui.add_space(tk::SPACE_2);
                        ui.label(Text::LabelStrong.rich(format!("{}/{}", f.owner, f.repo)).color(tk::TEXT_PRIMARY));
                    }
                    ui.horizontal(|ui| {
                        let (icon, kind) = if f.is_style() { (ph::PALETTE, "online.kind_style") } else { (ph::LAYOUT, "online.kind_mockup") };
                        ui.label(Text::Label.rich(icon).color(tk::ACCENT_TEAL));
                        ui.label(Text::Mono.rich(&f.path).color(tk::TEXT_SECONDARY));
                        ui.label(Text::Caption.rich(lang.t(kind)).color(tk::TEXT_MUTED));
                        if !f.main_branch {
                            ui.label(Text::Caption.rich(format!("· {}", f.branch)).color(tk::WARNING)).on_hover_text(lang.t("online.work_branch"));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_enabled_ui(!fetching, |ui| {
                                if ui_kit::button_icon(ui, ph::CLOUD_ARROW_DOWN, &lang.t("online.open"), ButtonKind::Secondary).on_hover_text(lang.t("online.open_tip")).clicked() {
                                    fetch = Some(f.clone());
                                }
                            });
                        });
                    });
                }
            });
        },
        |_| {},
    );
    if save {
        let text = app.github.input.trim().to_string();
        app.settings.saved_sources.push(text);
        app.save_settings();
    }
    if let Some(k) = unsave {
        if k < app.settings.saved_sources.len() {
            app.settings.saved_sources.remove(k);
            app.save_settings();
        }
    }
    if list {
        start_list(app);
    }
    if let Some(f) = fetch {
        start_fetch(app, f);
    }
    if !open {
        app.github.open = false;
    }
}

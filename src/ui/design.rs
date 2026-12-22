//! Page « Conception » : pages du programme et palette d'éléments à gauche, plan de
//! travail au centre, propriétés de la sélection (ou de la page) à droite.

use crate::app::App;
use crate::model::Kind;
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text};

pub fn show(app: &mut App, ctx: &egui::Context) {
    let frame = egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::same(10));
    egui::SidePanel::left("mock_left").resizable(true).default_width(230.0).frame(frame).show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("left_scroll").show(ui, |ui| {
            outline(app, ui);
            ui.add_space(tk::SPACE_3);
            palette(app, ui);
            ui.add_space(tk::SPACE_3);
            components(app, ui);
        });
    });
    egui::SidePanel::right("mock_props").resizable(true).default_width(300.0).frame(frame).show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("props_scroll").show(ui, |ui| super::props::show(app, ui));
    });
    egui::CentralPanel::default().frame(egui::Frame::new().fill(tk::BG_WINDOW)).show(ctx, |ui| {
        // Onglets des pages : dessinés en lecture seule, action appliquée aussitôt après.
        egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            if let Some(a) = super::tabs::bar(app, ui, app.page, true) {
                let next = super::tabs::apply(app, a, app.page);
                if next != app.page {
                    select_page(app, next);
                }
            }
        });
        view_bar(app, ui);
        super::canvas::show(app, ui);
    });
}

fn select_page(app: &mut App, i: usize) {
    app.page = i.min(app.doc.project.pages.len().saturating_sub(1));
    app.canvas.selection.clear();
    app.canvas.fit = true;
}

/// Éléments de la page, du premier plan à l'arrière-plan : choisir (Maj : ajouter),
/// monter ou descendre d'un cran.
fn outline(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    let page_i = app.page.min(app.doc.project.pages.len() - 1);
    let n = app.doc.project.pages[page_i].elements.len();
    egui::CollapsingHeader::new(Text::Overline.rich(lang.tf("design.outline", &[("count", &n.to_string())])).color(tk::TEXT_MUTED)).id_salt("outline").default_open(true).show(ui, |ui| {
        let shift = ui.input(|i| i.modifiers.shift);
        let mut action = None;
        egui::ScrollArea::vertical().id_salt("outline_scroll").max_height(220.0).show(ui, |ui| {
            for i in (0..n).rev() {
                let e = &app.doc.project.pages[page_i].elements[i];
                let selected = app.canvas.selection.contains(&i);
                ui.horizontal(|ui| {
                    let label = format!("{} · {}", lang.t(&format!("kind.{}", e.kind.name())), e.id);
                    if ui.selectable_label(selected, Text::Caption.rich(label)).clicked() {
                        action = Some((i, 0i32));
                    }
                    if selected {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if i > 0 && ui.small_button("↓").on_hover_text(lang.t("design.layer_down")).clicked() {
                                action = Some((i, -1));
                            }
                            if i + 1 < n && ui.small_button("↑").on_hover_text(lang.t("design.layer_up")).clicked() {
                                action = Some((i, 1));
                            }
                        });
                    }
                });
            }
        });
        match action {
            Some((i, 0)) => {
                if shift {
                    if let Some(k) = app.canvas.selection.iter().position(|&s| s == i) {
                        app.canvas.selection.remove(k);
                    } else {
                        app.canvas.selection.push(i);
                    }
                } else {
                    app.canvas.selection = vec![i];
                }
            }
            Some((i, d)) => {
                let j = (i as i32 + d) as usize;
                app.doc.checkpoint();
                app.doc.project.pages[page_i].elements.swap(i, j);
                app.canvas.selection = vec![j];
            }
            None => {}
        }
    });
}

/// Composants réutilisables : un clic les pose sur la page (zone de contenu).
fn components(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    ui.label(Text::Overline.rich(lang.t("design.components")).color(tk::TEXT_MUTED));
    if app.library.components.is_empty() {
        ui.label(Text::Caption.rich(lang.t("design.components_empty")).color(tk::TEXT_MUTED));
        return;
    }
    let mut insert = None;
    let mut delete = None;
    for (k, c) in app.library.components.iter().enumerate() {
        ui.horizontal(|ui| {
            if ui_kit::button(ui, &c.name, ButtonKind::Secondary).on_hover_text(lang.tf("design.component_insert", &[("count", &c.elements.len().to_string())])).clicked() {
                insert = Some(k);
            }
            if ui_kit::icon_button(ui, ph::TRASH, &lang.t("design.component_delete")).clicked() {
                delete = Some(k);
            }
        });
    }
    let page_i = app.page.min(app.doc.project.pages.len() - 1);
    if let Some(k) = insert {
        let page = &app.doc.project.pages[page_i];
        let (x, y) = page.content_origin();
        let els = app.library.components[k].place(page, x, y);
        app.doc.checkpoint();
        let page = &mut app.doc.project.pages[page_i];
        let start = page.elements.len();
        page.elements.extend(els);
        app.canvas.selection = (start..page.elements.len()).collect();
    }
    if let Some(k) = delete {
        app.library.components.remove(k);
        save_library(app);
    }
}

/// Enregistre la bibliothèque (message en cas d'échec).
pub fn save_library(app: &mut App) {
    if let Err(e) = app.library.save(&app.work_dir) {
        app.toasts.push(rusty_ui::Tone::Error, app.lang.t("file.save_failed"), e);
    }
}

/// Palette : un clic choisit la sorte, un clic sur la page la pose.
fn palette(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    ui.label(Text::Overline.rich(lang.t("design.palette")).color(tk::TEXT_MUTED));
    ui.label(Text::Caption.rich(lang.t("design.palette_help")).color(tk::TEXT_MUTED));
    egui::Grid::new("palette").num_columns(2).spacing([4.0, 4.0]).show(ui, |ui| {
        for (n, k) in Kind::ALL.iter().enumerate() {
            let on = app.canvas.placing == Some(*k);
            let kind = if on { ButtonKind::Primary } else { ButtonKind::Secondary };
            if ui_kit::button(ui, &lang.t(&format!("kind.{}", k.name())), kind).on_hover_text(k.kit("")).clicked() {
                app.canvas.placing = if on { None } else { Some(*k) };
            }
            if n % 2 == 1 {
                ui.end_row();
            }
        }
    });
}

/// Barre au-dessus du plan de travail : zoom, ajuster, grille.
fn view_bar(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui_kit::icon_button(ui, ph::MAGNIFYING_GLASS_MINUS, &lang.t("design.zoom_out")).clicked() {
                app.canvas.zoom = (app.canvas.zoom / 1.25).max(0.1);
            }
            ui.label(Text::Mono.rich(format!("{:.0} %", app.canvas.zoom * 100.0)).color(tk::TEXT_SECONDARY));
            if ui_kit::icon_button(ui, ph::MAGNIFYING_GLASS_PLUS, &lang.t("design.zoom_in")).clicked() {
                app.canvas.zoom = (app.canvas.zoom * 1.25).min(8.0);
            }
            if ui_kit::button(ui, &lang.t("design.fit"), ButtonKind::Quiet).clicked() {
                app.canvas.fit = true;
            }
            ui.separator();
            let before = (app.settings.snap, app.settings.grid);
            ui.checkbox(&mut app.settings.snap, Text::Label.rich(lang.t("design.snap")));
            ui.add(egui::DragValue::new(&mut app.settings.grid).range(1.0..=64.0).speed(0.2).suffix(" pt"));
            if before != (app.settings.snap, app.settings.grid) {
                app.save_settings();
            }
            // Voyant du connecteur IA : visible tant qu'un agent peut agir sur la maquette.
            if let Some((server, _)) = &app.agent {
                ui.separator();
                ui.label(Text::Caption.rich(lang.tf("agent.badge", &[("calls", &server.calls().to_string())])).color(tk::ACCENT_TEAL)).on_hover_text(lang.t("agent.badge_tip"));
            }
            if let Some(k) = app.canvas.placing {
                ui.separator();
                ui.label(Text::Caption.rich(lang.tf("design.placing", &[("kind", &lang.t(&format!("kind.{}", k.name())))])).color(tk::ACCENT_TEAL));
            }
        });
    });
}

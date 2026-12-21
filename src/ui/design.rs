//! Page « Conception » : pages du programme et palette d'éléments à gauche, plan de
//! travail au centre, propriétés de la sélection (ou de la page) à droite.

use crate::app::App;
use crate::model::{Kind, Page};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text};

pub fn show(app: &mut App, ctx: &egui::Context) {
    let frame = egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::same(10));
    egui::SidePanel::left("mock_left").resizable(true).default_width(230.0).frame(frame).show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("left_scroll").show(ui, |ui| {
            pages(app, ui);
            ui.add_space(tk::SPACE_3);
            palette(app, ui);
        });
    });
    egui::SidePanel::right("mock_props").resizable(true).default_width(300.0).frame(frame).show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("props_scroll").show(ui, |ui| super::props::show(app, ui));
    });
    egui::CentralPanel::default().frame(egui::Frame::new().fill(tk::BG_WINDOW)).show(ctx, |ui| {
        view_bar(app, ui);
        super::canvas::show(app, ui);
    });
}

/// Liste des pages : choisir, ajouter, dupliquer, déplacer, supprimer.
fn pages(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    ui.horizontal(|ui| {
        ui.label(Text::Overline.rich(lang.t("design.pages")).color(tk::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui_kit::icon_button(ui, ph::PLUS, &lang.t("design.page_add")).clicked() {
                let id = app.doc.project.new_page_id();
                let title = lang.tf("design.page_title", &[("n", &(app.doc.project.pages.len() + 1).to_string())]);
                app.doc.checkpoint();
                let mut p = Page::new(&id, &title);
                // Même taille que la page affichée (même fenêtre).
                if let Some(cur) = app.doc.project.pages.get(app.page) {
                    (p.width, p.height) = (cur.width, cur.height);
                }
                app.doc.project.pages.push(p);
                select_page(app, app.doc.project.pages.len() - 1);
            }
        });
    });
    let n = app.doc.project.pages.len();
    let mut action = None;
    for i in 0..n {
        let p = &app.doc.project.pages[i];
        let selected = i == app.page;
        ui.horizontal(|ui| {
            let label = format!("{}  ({} × {})", p.title, p.width, p.height);
            if ui.selectable_label(selected, Text::Label.rich(label)).clicked() {
                action = Some(("select", i));
            }
            if selected {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if n > 1 && ui_kit::icon_button(ui, ph::TRASH, &lang.t("design.page_delete")).clicked() {
                        action = Some(("delete", i));
                    }
                    if ui_kit::icon_button(ui, ph::COPY, &lang.t("design.page_duplicate")).clicked() {
                        action = Some(("duplicate", i));
                    }
                    if i + 1 < n && ui_kit::icon_button(ui, ph::ARROW_DOWN, &lang.t("design.page_down")).clicked() {
                        action = Some(("down", i));
                    }
                    if i > 0 && ui_kit::icon_button(ui, ph::ARROW_UP, &lang.t("design.page_up")).clicked() {
                        action = Some(("up", i));
                    }
                });
            }
        });
    }
    let Some((what, i)) = action else { return };
    if what == "select" {
        select_page(app, i);
        return;
    }
    app.doc.checkpoint();
    let pages = &mut app.doc.project.pages;
    match what {
        "delete" => {
            let id = pages.remove(i).id;
            // Les liens vers la page supprimée disparaissent avec elle.
            for p in pages.iter_mut() {
                for e in &mut p.elements {
                    if e.link.as_deref() == Some(id.as_str()) {
                        e.link = None;
                    }
                }
            }
            select_page(app, i.saturating_sub(1));
        }
        "duplicate" => {
            let mut copy = pages[i].clone();
            copy.id = app.doc.project.new_page_id();
            copy.title = format!("{} (2)", copy.title);
            app.doc.project.pages.insert(i + 1, copy);
            select_page(app, i + 1);
        }
        "up" => {
            pages.swap(i, i - 1);
            app.page = i - 1;
        }
        "down" => {
            pages.swap(i, i + 1);
            app.page = i + 1;
        }
        _ => {}
    }
}

fn select_page(app: &mut App, i: usize) {
    app.page = i.min(app.doc.project.pages.len().saturating_sub(1));
    app.canvas.selection.clear();
    app.canvas.fit = true;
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
            if let Some(k) = app.canvas.placing {
                ui.separator();
                ui.label(Text::Caption.rich(lang.tf("design.placing", &[("kind", &lang.t(&format!("kind.{}", k.name())))])).color(tk::ACCENT_TEAL));
            }
        });
    });
}

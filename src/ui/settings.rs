//! Fenêtre des paramètres (rouage de l'en-tête) : réglages généraux et « À propos ».

use crate::app::{App, LICENSE, REPOSITORY};
use rusty_ui::{self as ui_kit, tokens as tk, Text};

fn info_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(Text::Label.rich(label).color(tk::TEXT_SECONDARY));
    ui.label(Text::Body.rich(value).color(tk::TEXT_PRIMARY));
    ui.end_row();
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.show_settings {
        return;
    }
    let title = app.lang.t("settings.title");
    let info = app.app_info();
    let mut open = true;
    let mut check_updates = app.settings.common.check_updates;
    let lang = app.lang.clone();
    let (checking, mut check_now) = (app.checking_update(), false);
    let (mut snap, mut grid) = (app.settings.snap, app.settings.grid);
    ui_kit::dialog(
        ctx,
        "settings",
        ui_kit::icons::GEAR,
        &title,
        &mut open,
        |ui| {
            ui.spacing_mut().item_spacing.y = tk::SPACE_3;
            ui_kit::setting_row(ui, &lang.t("settings.check_updates"), Some(&lang.t("settings.check_updates_help")), |ui| {
                let text = lang.t(if check_updates { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut check_updates, &text);
            });
            ui.add_enabled_ui(!checking, |ui| {
                if ui_kit::button_icon(ui, ui_kit::icons::UPDATE, &lang.t("kit.update_check_now"), ui_kit::ButtonKind::Secondary).clicked() {
                    check_now = true;
                }
            });
            ui_kit::setting_row(ui, &lang.t("design.snap"), Some(&lang.t("settings.snap_help")), |ui| {
                let text = lang.t(if snap { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut snap, &text);
            });
            ui_kit::setting_row(ui, &lang.t("settings.grid"), None, |ui| {
                ui.add(egui::DragValue::new(&mut grid).range(1.0..=64.0).suffix(" pt"));
            });
            ui.separator();
            ui.label(Text::Heading.rich(lang.t("settings.about")).color(tk::TEXT_PRIMARY));
            ui.label(Text::BodyStrong.rich(&info.name).color(tk::TEXT_PRIMARY));
            ui.label(Text::Body.rich(&info.description).color(tk::TEXT_SECONDARY));
            egui::Grid::new("about_grid").num_columns(2).spacing([tk::SPACE_4, tk::SPACE_1]).show(ui, |ui| {
                info_row(ui, &lang.t("settings.version"), &info.version);
                info_row(ui, &lang.t("settings.license"), LICENSE);
                info_row(ui, &lang.t("settings.repository"), REPOSITORY);
                info_row(ui, &lang.t("settings.format"), &format!(".{} (YAML), .{}", crate::model::EXTENSION, crate::model::STYLE_EXTENSION));
            });
        },
        |_| {},
    );
    if check_updates != app.settings.common.check_updates || snap != app.settings.snap || grid != app.settings.grid {
        app.settings.common.check_updates = check_updates;
        app.settings.snap = snap;
        app.settings.grid = grid;
        app.save_settings();
    }
    if check_now {
        app.start_update_check(true);
    }
    app.show_settings = open;
}

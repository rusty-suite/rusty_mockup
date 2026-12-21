//! Page « Style » : couleurs et tailles du projet (charte Rusty Suite par défaut),
//! apparence propre à chaque sorte d'élément, import / export d'un style, et aperçu
//! en direct sur des éléments types.

use crate::app::App;
use crate::model::{Element, Kind, Look, Style};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text};

/// Couleurs du style : clé de langue et champ.
fn colours(s: &mut Style) -> [(&'static str, &mut String); 12] {
    let c = &mut s.colors;
    [
        ("style.c_window", &mut c.window),
        ("style.c_panel", &mut c.panel),
        ("style.c_raised", &mut c.raised),
        ("style.c_border", &mut c.border),
        ("style.c_text", &mut c.text),
        ("style.c_muted", &mut c.text_muted),
        ("style.c_primary", &mut c.primary),
        ("style.c_on_primary", &mut c.on_primary),
        ("style.c_accent", &mut c.accent),
        ("style.c_success", &mut c.success),
        ("style.c_warning", &mut c.warning),
        ("style.c_danger", &mut c.danger),
    ]
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    let now = ui.input(|i| i.time);
    let mut style = app.doc.project.style.clone();
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(Text::Title.rich(lang.t("nav.style")).color(tk::TEXT_PRIMARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui_kit::button_icon(ui, ph::DOWNLOAD_SIMPLE, &lang.t("export.style_export"), ButtonKind::Secondary).clicked() {
                action = Some(super::FileAction::ExportStyle);
            }
            if ui_kit::button_icon(ui, ph::UPLOAD_SIMPLE, &lang.t("export.style_import"), ButtonKind::Secondary).clicked() {
                action = Some(super::FileAction::ImportStyle);
            }
            if ui_kit::button(ui, &lang.t("style.reset"), ButtonKind::Quiet).clicked() {
                style = Style::default();
            }
        });
    });
    ui.label(Text::Body.rich(lang.t("style.intro")).color(tk::TEXT_SECONDARY));
    ui.columns(2, |cols| {
        let ui = &mut cols[0];
        egui::ScrollArea::vertical().id_salt("style_left").show(ui, |ui| {
            ui_kit::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(Text::Label.rich(lang.t("props.name")).color(tk::TEXT_SECONDARY));
                    ui.text_edit_singleline(&mut style.name);
                });
                egui::Grid::new("colours").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    for (key, value) in colours(&mut style) {
                        ui.label(Text::Label.rich(lang.t(key)).color(tk::TEXT_SECONDARY));
                        ui.horizontal(|ui| super::color_field(ui, value));
                        ui.end_row();
                    }
                    ui.label(Text::Label.rich(lang.t("style.radius")).color(tk::TEXT_SECONDARY));
                    ui.add(egui::Slider::new(&mut style.radius, 0.0..=24.0));
                    ui.end_row();
                    ui.label(Text::Label.rich(lang.t("style.font_size")).color(tk::TEXT_SECONDARY));
                    ui.add(egui::Slider::new(&mut style.font_size, 8.0..=24.0));
                    ui.end_row();
                });
            });
            ui_kit::card(ui, |ui| {
                ui.label(Text::Heading.rich(lang.t("style.components")).color(tk::TEXT_PRIMARY));
                ui.label(Text::Caption.rich(lang.t("style.components_help")).color(tk::TEXT_MUTED));
                let id = ui.id().with("style_kind");
                let mut k: usize = ui.data(|d| d.get_temp(id)).unwrap_or(9);
                let labels: Vec<String> = Kind::ALL.iter().map(|k| lang.t(&format!("kind.{}", k.name()))).collect();
                ui_kit::select(ui, "style_kind_sel", &mut k, &labels);
                ui.data_mut(|d| d.insert_temp(id, k));
                let kind = Kind::ALL[k.min(Kind::ALL.len() - 1)];
                let mut look = style.components.get(&kind).cloned().unwrap_or_default();
                super::props::look(ui, &lang, &mut look);
                if look == Look::default() {
                    style.components.remove(&kind);
                } else {
                    style.components.insert(kind, look);
                }
            });
        });
        sample(app, &mut cols[1], &style);
    });
    if style != app.doc.project.style {
        app.doc.edit("style", now);
        app.doc.project.style = style;
    }
    if let Some(a) = action {
        let ctx = ui.ctx().clone();
        super::run_file_action(app, &ctx, a);
    }
}

/// Éléments types dessinés avec le style en cours.
fn sample(app: &mut App, ui: &mut egui::Ui, style: &Style) {
    let textures = app.texture_map(ui.ctx());
    let items: Vec<Element> = [
        (Kind::Card, 0.0, 0.0, 420.0, 300.0),
        (Kind::Heading, 20.0, 20.0, 300.0, 28.0),
        (Kind::Text, 20.0, 56.0, 380.0, 40.0),
        (Kind::TextField, 20.0, 104.0, 240.0, 32.0),
        (Kind::Toggle, 20.0, 146.0, 240.0, 28.0),
        (Kind::Slider, 20.0, 184.0, 240.0, 24.0),
        (Kind::Banner, 20.0, 216.0, 380.0, 32.0),
        (Kind::Button, 280.0, 256.0, 120.0, 32.0),
    ]
    .iter()
    .map(|&(k, x, y, w, h)| {
        let mut e = Element::new(k, k.name().into(), x, y);
        (e.w, e.h) = (w, h);
        if k == Kind::Toggle {
            e.value = 1.0;
        }
        e
    })
    .collect();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(440.0, 320.0), egui::Sense::hover());
    let pal = crate::render::Palette::of(style);
    ui.painter().rect_filled(rect, 0.0, pal.window);
    let origin = rect.min + egui::vec2(10.0, 10.0);
    let tex = |id: &str| textures.get(id).copied();
    for e in &items {
        crate::render::draw(ui.painter(), e.rect().translate(origin.to_vec2()), e, style, 1.0, &tex);
    }
}

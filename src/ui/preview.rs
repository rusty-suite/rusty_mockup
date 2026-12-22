//! Page « Aperçu » : la maquette comme le programme fini, sans poignées. Un élément qui a
//! un lien ouvre la page visée ; le survol montre ce qu'il fait et ses remarques.

use crate::app::App;
use rusty_ui::{icons::phosphor as ph, tokens as tk, Text};

#[derive(Default)]
pub struct State {
    pub page: usize,
    /// Pages visitées (retour).
    history: Vec<usize>,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    let n = app.doc.project.pages.len();
    app.preview.page = app.preview.page.min(n - 1);
    ui.horizontal(|ui| {
        if !app.preview.history.is_empty() && rusty_ui::icon_button(ui, ph::ARROW_LEFT, &lang.t("preview.back")).clicked() {
            app.preview.page = app.preview.history.pop().unwrap_or(0);
        }
        // Mêmes onglets et groupes que le plan de travail (sans modification).
        match super::tabs::bar(app, ui, app.preview.page, false) {
            Some(super::tabs::TabAction::Select(i)) if i != app.preview.page => {
                app.preview.history.push(app.preview.page);
                app.preview.page = i;
            }
            Some(a @ (super::tabs::TabAction::ToggleGroup(_) | super::tabs::TabAction::ToggleWrap)) => {
                super::tabs::apply(app, a, app.preview.page);
            }
            _ => {}
        }
    });
    ui.label(Text::Caption.rich(lang.t("preview.help")).color(tk::TEXT_MUTED));
    let textures = app.texture_map(ui.ctx());
    let page = app.doc.project.pages[app.preview.page].clone();
    let avail = ui.available_size();
    let zoom = ((avail.x - 8.0) / page.width).min((avail.y - 8.0) / page.height).clamp(0.1, 2.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(page.width, page.height) * zoom, egui::Sense::click());
    let pal = crate::render::Palette::of(&app.doc.project.style);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, pal.window);
    let tex = |id: &str| textures.get(id).copied();
    let to_screen = |r: egui::Rect| egui::Rect::from_min_max(rect.min + r.min.to_vec2() * zoom, rect.min + r.max.to_vec2() * zoom);
    for el in &page.elements {
        crate::render::draw(&painter, to_screen(el.rect()), el, &app.doc.project.style, zoom, &tex);
    }
    // Élément sous le pointeur (le plus haut) : lien, action, remarques.
    let hovered = resp.hover_pos().and_then(|p| page.elements.iter().rev().find(|e| to_screen(e.rect()).contains(p)));
    if let Some(e) = hovered {
        let r = to_screen(e.rect());
        if e.link.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            painter.rect_stroke(r, 2.0, egui::Stroke::new(1.5, tk::ACCENT_TEAL), egui::StrokeKind::Outside);
        }
        let tip: Vec<&str> = [e.action.as_str(), e.notes.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
        if !tip.is_empty() {
            resp.clone().on_hover_text(tip.join("\n"));
        }
        if resp.clicked() {
            if let Some(target) = e.link.as_ref().and_then(|l| app.doc.project.pages.iter().position(|p| &p.id == l)) {
                app.preview.history.push(app.preview.page);
                app.preview.page = target;
            }
        }
    }
}

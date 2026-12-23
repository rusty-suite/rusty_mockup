//! Page « Conception » : pages du programme et palette d'éléments à gauche, plan de
//! travail au centre, propriétés de la sélection (ou de la page) à droite. Les deux
//! panneaux se replient (boutons de la barre du plan de travail) pour les petits écrans.
//!
//! La palette montre chaque sorte d'élément et chaque composant RENDUS comme sur la page :
//! on les glisse sur le plan de travail (ou clic, puis clic sur la page). Les composants
//! s'écrivent aussi en texte (`component_editor`).

use crate::app::App;
use crate::model::{Element, Kind, Style};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text};

/// Ce qu'on glisse de la palette vers le plan de travail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Depot {
    Kind(Kind),
    Component(usize),
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let frame = egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::same(10));
    // Éditeur de composant (fenêtre) : action appliquée après le dessin.
    if let Some(mut ed) = app.component_editor.take() {
        match super::component_editor::show(app, ctx, &mut ed) {
            Some(super::component_editor::EditorAction::Save { name, elements, replaces }) => {
                if let Some(old) = replaces.filter(|o| *o != name) {
                    app.library.components.retain(|c| c.name != old);
                }
                app.library.add(&name, &elements);
                save_library(app);
                app.toasts.push(rusty_ui::Tone::Success, app.lang.t("props.component_saved"), name);
            }
            Some(super::component_editor::EditorAction::Close) => {}
            None => app.component_editor = Some(ed),
        }
    }
    egui::SidePanel::left("mock_left").resizable(true).default_width(230.0).frame(frame).show_animated(ctx, app.settings.left_panel, |ui| {
        egui::ScrollArea::vertical().id_salt("left_scroll").show(ui, |ui| {
            outline(app, ui);
            ui.add_space(tk::SPACE_3);
            palette(app, ui);
            ui.add_space(tk::SPACE_3);
            components(app, ui);
        });
    });
    egui::SidePanel::right("mock_props").resizable(true).default_width(300.0).frame(frame).show_animated(ctx, app.settings.right_panel, |ui| {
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
    ui.horizontal(|ui| {
        ui.label(Text::Overline.rich(lang.t("design.components")).color(tk::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui_kit::icon_button(ui, ph::PLUS, &lang.t("design.component_new")).clicked() {
                app.component_editor = Some(super::component_editor::ComponentEditor::new_component());
            }
        });
    });
    if app.library.components.is_empty() {
        ui.label(Text::Caption.rich(lang.t("design.components_empty")).color(tk::TEXT_MUTED));
        return;
    }
    let mut insert = None;
    let mut delete = None;
    let mut edit = None;
    let style = app.doc.project.style.clone();
    let width = ui.available_width();
    for (k, c) in app.library.components.iter().enumerate() {
        let r = tile(ui, egui::vec2(width, 72.0), &c.name, |p, rect| draw_group(p, rect, &c.elements, &style));
        let r = r.on_hover_text(lang.tf("design.component_insert", &[("count", &c.elements.len().to_string())]));
        if r.dragged() {
            r.dnd_set_drag_payload(Depot::Component(k));
        }
        if r.clicked() {
            insert = Some(k);
        }
        r.context_menu(|ui| {
            if ui.button(lang.t("design.component_edit")).clicked() {
                edit = Some(k);
                ui.close_menu();
            }
            if ui.button(lang.t("design.component_delete")).clicked() {
                delete = Some(k);
                ui.close_menu();
            }
        });
    }
    if let Some(k) = edit {
        let c = &app.library.components[k];
        app.component_editor = Some(super::component_editor::ComponentEditor::edit(&c.name, &c.elements));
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

/// Palette : chaque sorte d'élément rendue comme sur la page. Glisser sur le plan de
/// travail la pose à cet endroit ; un clic la choisit, un clic sur la page la pose.
fn palette(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    ui.label(Text::Overline.rich(lang.t("design.palette")).color(tk::TEXT_MUTED));
    ui.label(Text::Caption.rich(lang.t("design.palette_help")).color(tk::TEXT_MUTED));
    let style = app.doc.project.style.clone();
    let gap = 4.0;
    let w = ((ui.available_width() - gap) / 2.0).max(60.0);
    let mut choose = None;
    for pair in Kind::ALL.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for k in pair {
                let on = app.canvas.placing == Some(*k);
                let sample = preview_element(*k);
                let r = tile(ui, egui::vec2(w, 64.0), &lang.t(&format!("kind.{}", k.name())), |p, rect| draw_group(p, rect, std::slice::from_ref(&sample), &style));
                if on {
                    ui.painter().rect_stroke(r.rect, 4.0, egui::Stroke::new(2.0, tk::ACCENT_TEAL), egui::StrokeKind::Inside);
                }
                let r = r.on_hover_text(k.kit(""));
                if r.dragged() {
                    r.dnd_set_drag_payload(Depot::Kind(*k));
                }
                if r.clicked() {
                    choose = Some(if on { None } else { Some(*k) });
                }
            }
        });
        ui.add_space(gap);
    }
    if let Some(c) = choose {
        app.canvas.placing = c;
    }
}

/// Élément d'exemple pour la palette : taille par défaut, bornée pour qu'un en-tête ou une
/// barre latérale restent lisibles une fois réduits.
pub fn preview_element(kind: Kind) -> Element {
    let mut e = Element::new(kind, String::new(), 0.0, 0.0);
    e.w = e.w.min(260.0);
    e.h = e.h.min(150.0);
    e
}

/// Tuile de palette : aperçu dessiné par `draw` (zone au-dessus du nom), nom en dessous ;
/// cliquable et glissable.
fn tile(ui: &mut egui::Ui, size: egui::Vec2, name: &str, draw: impl FnOnce(&egui::Painter, egui::Rect)) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let hover = r.hovered() || r.dragged();
    ui.painter().rect_filled(rect, 4.0, if hover { tk::BG_WINDOW } else { tk::BG_WINDOW.gamma_multiply(0.6) });
    ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, tk::BORDER), egui::StrokeKind::Inside);
    let area = egui::Rect::from_min_max(rect.min + egui::vec2(6.0, 6.0), rect.max - egui::vec2(6.0, 18.0));
    draw(&ui.painter().with_clip_rect(area.expand(1.0)), area);
    ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 9.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(11.0), tk::TEXT_SECONDARY);
    if hover {
        ui.ctx().set_cursor_icon(if r.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }
    r
}

/// Dessine un groupe d'éléments (positions page) réduit pour tenir dans `rect`, centré,
/// sans jamais l'agrandir.
pub fn draw_group(painter: &egui::Painter, rect: egui::Rect, els: &[Element], style: &Style) {
    if els.is_empty() {
        return;
    }
    let bbox = els.iter().map(|e| e.rect()).reduce(|a, b| a.union(b)).unwrap_or(egui::Rect::NOTHING);
    let scale = (rect.width() / bbox.width().max(1.0)).min(rect.height() / bbox.height().max(1.0)).min(1.0);
    let offset = rect.center() - bbox.center().to_vec2() * scale;
    let none = |_: &str| None;
    for e in els {
        let r = egui::Rect::from_min_size(offset + e.rect().min.to_vec2() * scale, e.rect().size() * scale);
        crate::render::draw(painter, r, e, style, scale, &none);
    }
}

/// Barre au-dessus du plan de travail : zoom, ajuster, grille.
fn view_bar(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.lang.clone();
    egui::Frame::new().fill(tk::BG_PANEL).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let left = if app.settings.left_panel { ph::CARET_LEFT } else { ph::SIDEBAR_SIMPLE };
            if ui_kit::icon_button(ui, left, &lang.t("design.panel_left")).clicked() {
                app.settings.left_panel = !app.settings.left_panel;
                app.save_settings();
            }
            ui.separator();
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let right = if app.settings.right_panel { ph::CARET_RIGHT } else { ph::SIDEBAR_SIMPLE };
                if ui_kit::icon_button(ui, right, &lang.t("design.panel_right")).clicked() {
                    app.settings.right_panel = !app.settings.right_panel;
                    app.save_settings();
                }
            });
        });
    });
}

//! Propriétés : de l'élément choisi, des éléments choisis (alignement, répartition) ou,
//! sans sélection, de la page et du projet.
//!
//! On modifie une copie ; si elle diffère, elle remplace l'original après une étape
//! d'annulation (une saisie continue dans le même champ n'en crée qu'une).

use crate::app::App;
use crate::model::{Element, Kind, Look, Page};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, tokens as tk, ButtonKind, Text};

/// Tailles de page courantes (largeur, hauteur, clé de langue).
const PAGE_SIZES: [(f32, f32, &str); 5] = [(1360.0, 800.0, "props.size_desktop"), (1200.0, 720.0, "props.size_window"), (480.0, 320.0, "props.size_dialog"), (390.0, 844.0, "props.size_phone"), (800.0, 1280.0, "props.size_tablet")];

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let page_i = app.page.min(app.doc.project.pages.len() - 1);
    let sel = app.canvas.selection.clone();
    match sel.len() {
        0 => page_and_project(app, ui, page_i),
        1 => element(app, ui, page_i, sel[0]),
        _ => several(app, ui, page_i, &sel),
    }
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized([86.0, 20.0], egui::Label::new(Text::Label.rich(label).color(tk::TEXT_SECONDARY)));
        add(ui);
    });
}

fn page_and_project(app: &mut App, ui: &mut egui::Ui, page_i: usize) {
    let lang = app.lang.clone();
    let now = ui.input(|i| i.time);
    let mut page: Page = app.doc.project.pages[page_i].clone();
    ui.label(Text::Heading.rich(lang.t("props.page")).color(tk::TEXT_PRIMARY));
    row(ui, &lang.t("props.title"), |ui| {
        ui.text_edit_singleline(&mut page.title);
    });
    row(ui, &lang.t("props.id"), |ui| {
        ui.text_edit_singleline(&mut page.id);
    });
    row(ui, &lang.t("props.size"), |ui| {
        ui.add(egui::DragValue::new(&mut page.width).range(100.0..=8000.0));
        ui.label("×");
        ui.add(egui::DragValue::new(&mut page.height).range(100.0..=8000.0));
    });
    ui.horizontal_wrapped(|ui| {
        for (w, h, key) in PAGE_SIZES {
            if ui.small_button(lang.t(key)).on_hover_text(format!("{w} × {h}")).clicked() {
                (page.width, page.height) = (w, h);
                app.canvas.fit = true;
            }
        }
    });
    if !page.elements.iter().any(|e| e.kind == Kind::Header) && ui_kit::button_icon(ui, ph::LAYOUT, &lang.t("props.add_frame"), ButtonKind::Secondary).on_hover_text(lang.t("props.add_frame_tip")).clicked() {
        page.add_window_frame();
    }
    ui.label(Text::Label.rich(lang.t("props.notes")).color(tk::TEXT_SECONDARY));
    ui.add(egui::TextEdit::multiline(&mut page.notes).desired_rows(3).hint_text(lang.t("props.page_notes_hint")).desired_width(f32::INFINITY));
    if page != app.doc.project.pages[page_i] {
        let old_id = app.doc.project.pages[page_i].id.clone();
        app.doc.edit(&format!("page/{page_i}"), now);
        // Identifiant changé : les liens qui y menaient suivent.
        if page.id != old_id && !page.id.is_empty() {
            for p in &mut app.doc.project.pages {
                for e in &mut p.elements {
                    if e.link.as_deref() == Some(old_id.as_str()) {
                        e.link = Some(page.id.clone());
                    }
                }
            }
        }
        app.doc.project.pages[page_i] = page;
    }
    ui.add_space(tk::SPACE_4);
    ui.label(Text::Heading.rich(lang.t("props.project")).color(tk::TEXT_PRIMARY));
    let (mut name, mut description) = (app.doc.project.name.clone(), app.doc.project.description.clone());
    row(ui, &lang.t("props.name"), |ui| {
        ui.text_edit_singleline(&mut name);
    });
    ui.label(Text::Label.rich(lang.t("props.description")).color(tk::TEXT_SECONDARY));
    ui.add(egui::TextEdit::multiline(&mut description).desired_rows(3).hint_text(lang.t("props.description_hint")).desired_width(f32::INFINITY));
    if (name.as_str(), description.as_str()) != (app.doc.project.name.as_str(), app.doc.project.description.as_str()) {
        app.doc.edit("project", now);
        app.doc.project.name = name;
        app.doc.project.description = description;
    }
    ui.add_space(tk::SPACE_3);
    ui.label(Text::Caption.rich(lang.t("props.nothing_selected")).color(tk::TEXT_MUTED));
}

fn element(app: &mut App, ui: &mut egui::Ui, page_i: usize, i: usize) {
    let lang = app.lang.clone();
    let now = ui.input(|i| i.time);
    let Some(orig) = app.doc.project.pages[page_i].elements.get(i).cloned() else { return };
    let mut e: Element = orig.clone();
    let pages: Vec<(String, String)> = app.doc.project.pages.iter().map(|p| (p.id.clone(), p.title.clone())).collect();
    let assets: Vec<String> = app.doc.project.assets.iter().map(|a| a.id.clone()).collect();
    ui.label(Text::Heading.rich(lang.t(&format!("kind.{}", e.kind.name()))).color(tk::TEXT_PRIMARY));
    ui.label(Text::Mono.rich(e.kind.kit(&e.variant)).color(tk::TEXT_MUTED));
    row(ui, &lang.t("props.id"), |ui| {
        ui.text_edit_singleline(&mut e.id);
    });
    row(ui, &lang.t("props.position"), |ui| {
        ui.add(egui::DragValue::new(&mut e.x).speed(1.0).prefix("x "));
        ui.add(egui::DragValue::new(&mut e.y).speed(1.0).prefix("y "));
    });
    row(ui, &lang.t("props.size"), |ui| {
        ui.add(egui::DragValue::new(&mut e.w).range(4.0..=8000.0).prefix("w "));
        ui.add(egui::DragValue::new(&mut e.h).range(2.0..=8000.0).prefix("h "));
    });
    if !matches!(e.kind, Kind::Separator | Kind::Slider | Kind::Progress) {
        ui.label(Text::Label.rich(lang.t("props.text")).color(tk::TEXT_SECONDARY));
        let multiline = matches!(e.kind, Kind::Text | Kind::TextArea | Kind::Banner | Kind::Placeholder);
        if multiline {
            ui.add(egui::TextEdit::multiline(&mut e.text).desired_rows(3).desired_width(f32::INFINITY));
        } else {
            ui.add(egui::TextEdit::singleline(&mut e.text).desired_width(f32::INFINITY));
        }
    }
    let variants = e.kind.variants();
    if !variants.is_empty() {
        row(ui, &lang.t("props.variant"), |ui| {
            let labels: Vec<String> = variants.iter().map(|v| v.to_string()).collect();
            let mut k = variants.iter().position(|v| *v == e.variant).unwrap_or(0);
            ui_kit::select(ui, "variant", &mut k, &labels);
            e.variant = variants[k].to_string();
        });
    }
    if matches!(e.kind, Kind::Sidebar | Kind::Select | Kind::Tabs | Kind::Steps | Kind::List | Kind::Table | Kind::Dialog) {
        ui.label(Text::Label.rich(lang.t("props.items")).color(tk::TEXT_SECONDARY));
        let mut text = e.items.join("\n");
        if ui.add(egui::TextEdit::multiline(&mut text).desired_rows(3).desired_width(f32::INFINITY)).changed() {
            e.items = text.lines().map(str::to_string).collect();
        }
    }
    match e.kind {
        Kind::Slider | Kind::Progress => row(ui, &lang.t("props.value"), |ui| {
            ui.add(egui::Slider::new(&mut e.value, 0.0..=1.0));
        }),
        Kind::Checkbox | Kind::Toggle => {
            let mut on = e.value >= 0.5;
            ui.checkbox(&mut on, Text::Label.rich(lang.t("props.checked")));
            e.value = if on { 1.0 } else { 0.0 };
        }
        Kind::Sidebar | Kind::Select | Kind::Tabs | Kind::Steps | Kind::List if !e.items.is_empty() => row(ui, &lang.t("props.current"), |ui| {
            let mut k = (e.value.max(0.0) as usize).min(e.items.len() - 1);
            ui_kit::select(ui, "current", &mut k, &e.items);
            e.value = k as f32;
        }),
        _ => {}
    }
    if e.kind == Kind::Image || !assets.is_empty() {
        row(ui, &lang.t("props.image"), |ui| {
            let mut labels = vec![lang.t("props.none")];
            labels.extend(assets.iter().cloned());
            let target = if e.kind == Kind::Image { &mut e.image } else { &mut e.style.image };
            let mut k = target.as_ref().and_then(|id| assets.iter().position(|a| a == id)).map_or(0, |p| p + 1);
            ui_kit::select(ui, "image", &mut k, &labels);
            *target = (k > 0).then(|| assets[k - 1].clone());
        });
    }
    ui.separator();
    ui.label(Text::Label.rich(lang.t("props.behaviour")).color(tk::TEXT_SECONDARY));
    row(ui, &lang.t("props.link"), |ui| {
        let mut labels = vec![lang.t("props.none")];
        labels.extend(pages.iter().map(|(_, t)| t.clone()));
        let mut k = e.link.as_ref().and_then(|l| pages.iter().position(|(id, _)| id == l)).map_or(0, |p| p + 1);
        ui_kit::select(ui, "link", &mut k, &labels);
        e.link = (k > 0).then(|| pages[k - 1].0.clone());
    });
    ui.add(egui::TextEdit::singleline(&mut e.action).hint_text(lang.t("props.action_hint")).desired_width(f32::INFINITY));
    ui.add(egui::TextEdit::multiline(&mut e.notes).hint_text(lang.t("props.notes_hint")).desired_rows(2).desired_width(f32::INFINITY));
    ui.separator();
    look(ui, &lang, &mut e.style);
    ui.separator();
    save_component(app, ui, page_i, &[i]);
    let mut order = None;
    let mut delete = false;
    ui.horizontal_wrapped(|ui| {
        if ui_kit::icon_button(ui, ph::ARROW_UP, &lang.t("props.front")).clicked() {
            order = Some(true);
        }
        if ui_kit::icon_button(ui, ph::ARROW_DOWN, &lang.t("props.back")).clicked() {
            order = Some(false);
        }
        if ui_kit::button_icon(ui, ph::TRASH, &lang.t("props.delete"), ButtonKind::Destructive).clicked() {
            delete = true;
        }
    });
    // Identifiant unique sur la page (sinon on garde l'ancien).
    if e.id != orig.id && (e.id.is_empty() || app.doc.project.pages[page_i].elements.iter().enumerate().any(|(j, o)| j != i && o.id == e.id)) {
        e.id = orig.id.clone();
    }
    if e != orig {
        app.doc.edit(&format!("el/{page_i}/{i}"), now);
        app.doc.project.pages[page_i].elements[i] = e;
    }
    if let Some(front) = order {
        app.doc.checkpoint();
        let els = &mut app.doc.project.pages[page_i].elements;
        let el = els.remove(i);
        let to = if front { els.len() } else { 0 };
        els.insert(to, el);
        app.canvas.selection = vec![to];
    } else if delete {
        app.doc.checkpoint();
        app.doc.project.pages[page_i].elements.remove(i);
        app.canvas.selection.clear();
    }
}

/// « Enregistrer comme composant » : la sélection rejoint la bibliothèque.
fn save_component(app: &mut App, ui: &mut egui::Ui, page_i: usize, sel: &[usize]) {
    let lang = app.lang.clone();
    let id = ui.id().with("component_name");
    let mut name: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut save = false;
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut name).hint_text(lang.t("props.component_name")).desired_width(140.0));
        ui.add_enabled_ui(!name.trim().is_empty(), |ui| {
            save = ui_kit::button_icon(ui, ph::STACK, &lang.t("props.component_save"), ButtonKind::Secondary).clicked();
        });
    });
    if save {
        let els: Vec<crate::model::Element> = sel.iter().filter_map(|&i| app.doc.project.pages[page_i].elements.get(i).cloned()).collect();
        app.library.add(name.trim(), &els);
        super::design::save_library(app);
        app.toasts.push(rusty_ui::Tone::Success, lang.t("props.component_saved"), name.trim().to_string());
        name.clear();
    }
    ui.data_mut(|d| d.insert_temp(id, name));
}

/// Apparence propre (couleurs, arrondi) : chaque valeur peut être activée ou laissée au
/// style du projet.
pub fn look(ui: &mut egui::Ui, lang: &crate::lang::Lang, look: &mut Look) {
    ui.label(Text::Label.rich(lang.t("props.look")).color(tk::TEXT_SECONDARY));
    for (key, value) in [("style.fill", &mut look.fill), ("style.text", &mut look.text), ("style.border", &mut look.border)] {
        ui.horizontal(|ui| {
            let mut on = value.is_some();
            if ui.checkbox(&mut on, Text::Label.rich(lang.t(key))).changed() {
                *value = on.then(|| "#888888".to_string());
            }
            if let Some(v) = value.as_mut() {
                super::color_field(ui, v);
            }
        });
    }
    ui.horizontal(|ui| {
        let mut on = look.radius.is_some();
        if ui.checkbox(&mut on, Text::Label.rich(lang.t("style.radius"))).changed() {
            look.radius = on.then_some(6.0);
        }
        if let Some(r) = look.radius.as_mut() {
            ui.add(egui::DragValue::new(r).range(0.0..=64.0));
        }
    });
}

/// Plusieurs éléments : alignement, répartition, même taille, suppression.
fn several(app: &mut App, ui: &mut egui::Ui, page_i: usize, sel: &[usize]) {
    let lang = app.lang.clone();
    ui.label(Text::Heading.rich(lang.tf("props.selected", &[("count", &sel.len().to_string())])).color(tk::TEXT_PRIMARY));
    let mut op = None;
    ui.label(Text::Label.rich(lang.t("props.align")).color(tk::TEXT_SECONDARY));
    ui.horizontal_wrapped(|ui| {
        for (key, o) in [("props.align_left", Op::Left), ("props.align_center", Op::CenterX), ("props.align_right", Op::Right), ("props.align_top", Op::Top), ("props.align_middle", Op::CenterY), ("props.align_bottom", Op::Bottom)] {
            if ui.button(lang.t(key)).clicked() {
                op = Some(o);
            }
        }
    });
    ui.label(Text::Label.rich(lang.t("props.distribute")).color(tk::TEXT_SECONDARY));
    ui.horizontal_wrapped(|ui| {
        for (key, o) in [("props.distribute_h", Op::SpreadX), ("props.distribute_v", Op::SpreadY), ("props.same_width", Op::SameW), ("props.same_height", Op::SameH)] {
            if ui.button(lang.t(key)).clicked() {
                op = Some(o);
            }
        }
    });
    save_component(app, ui, page_i, sel);
    let delete = ui_kit::button_icon(ui, ph::TRASH, &lang.t("props.delete"), ButtonKind::Destructive).clicked();
    if let Some(o) = op {
        app.doc.checkpoint();
        let els = &mut app.doc.project.pages[page_i].elements;
        let mut rects: Vec<egui::Rect> = sel.iter().filter_map(|&i| els.get(i).map(|e| e.rect())).collect();
        arrange(&mut rects, o);
        for (&i, r) in sel.iter().zip(rects) {
            if let Some(e) = els.get_mut(i) {
                e.set_rect(r);
            }
        }
    }
    if delete {
        app.doc.checkpoint();
        let mut sorted = sel.to_vec();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        for i in sorted {
            if i < app.doc.project.pages[page_i].elements.len() {
                app.doc.project.pages[page_i].elements.remove(i);
            }
        }
        app.canvas.selection.clear();
    }
}

/// Opérations sur plusieurs éléments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Left,
    CenterX,
    Right,
    Top,
    CenterY,
    Bottom,
    SpreadX,
    SpreadY,
    SameW,
    SameH,
}

/// Aligne, répartit ou égalise des rectangles (le premier choisi sert de référence pour
/// les tailles ; la répartition garde les deux extrêmes et égalise les espaces).
pub fn arrange(rects: &mut [egui::Rect], op: Op) {
    if rects.len() < 2 {
        return;
    }
    let bb = rects.iter().fold(egui::Rect::NOTHING, |a, r| a.union(*r));
    let first = rects[0];
    let n = rects.len();
    match op {
        Op::Left => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(bb.left() - r.left(), 0.0))),
        Op::Right => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(bb.right() - r.right(), 0.0))),
        Op::CenterX => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(bb.center().x - r.center().x, 0.0))),
        Op::Top => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(0.0, bb.top() - r.top()))),
        Op::Bottom => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(0.0, bb.bottom() - r.bottom()))),
        Op::CenterY => rects.iter_mut().for_each(|r| *r = r.translate(egui::vec2(0.0, bb.center().y - r.center().y))),
        Op::SameW => rects.iter_mut().for_each(|r| r.set_width(first.width())),
        Op::SameH => rects.iter_mut().for_each(|r| r.set_height(first.height())),
        Op::SpreadX | Op::SpreadY => {
            let horizontal = op == Op::SpreadX;
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| if horizontal { rects[a].left().total_cmp(&rects[b].left()) } else { rects[a].top().total_cmp(&rects[b].top()) });
            let total: f32 = rects.iter().map(|r| if horizontal { r.width() } else { r.height() }).sum();
            let span = if horizontal { bb.width() } else { bb.height() };
            let gap = (span - total) / (n - 1) as f32;
            let mut pos = if horizontal { bb.left() } else { bb.top() };
            for &k in &order {
                let r = rects[k];
                rects[k] = if horizontal { r.translate(egui::vec2(pos - r.left(), 0.0)) } else { r.translate(egui::vec2(0.0, pos - r.top())) };
                pos += (if horizontal { r.width() } else { r.height() }) + gap;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, Rect};

    #[test]
    fn align_and_distribute_are_exact() {
        let mut r = vec![Rect::from_min_size(pos2(10.0, 0.0), vec2(20.0, 10.0)), Rect::from_min_size(pos2(50.0, 30.0), vec2(40.0, 10.0)), Rect::from_min_size(pos2(200.0, 5.0), vec2(20.0, 30.0))];
        let mut l = r.clone();
        arrange(&mut l, Op::Left);
        assert!(l.iter().all(|x| x.left() == 10.0));
        let mut b = r.clone();
        arrange(&mut b, Op::Bottom);
        assert!(b.iter().all(|x| x.bottom() == 40.0));
        // Répartition : extrêmes gardés, espaces égaux ((220 − 10 − 80) / 2 = 65).
        arrange(&mut r, Op::SpreadX);
        assert_eq!((r[0].left(), r[2].right()), (10.0, 220.0));
        assert_eq!(r[1].left() - r[0].right(), 65.0);
        assert_eq!(r[2].left() - r[1].right(), 65.0);
        let mut w = r.clone();
        arrange(&mut w, Op::SameW);
        assert!(w.iter().all(|x| x.width() == 20.0));
    }
}

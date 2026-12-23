//! Plan de travail : la page à l'échelle, ses éléments, la sélection et les gestes.
//!
//! - clic : choisir (Maj : ajouter / retirer de la sélection) ; glisser : déplacer ;
//!   poignées : redimensionner ; glisser dans le vide : cadre de sélection ;
//! - aimantation à la grille et guides d'alignement sur les autres éléments (bords et
//!   centres), pour des écrans propres sans mesurer ;
//! - Ctrl + molette : zoom autour du pointeur ; molette : défilement ; bouton du milieu :
//!   déplacer la vue ;
//! - Suppr, Ctrl+D (dupliquer), Ctrl+C / Ctrl+V, Ctrl+A, flèches (Maj : pas de la grille).
//!
//! Chaque geste crée une seule étape d'annulation, au premier changement réel.

use crate::app::App;
use crate::model::{Element, Kind};
use egui::{Pos2, Rect, Sense, Stroke, Vec2};
use rusty_ui::tokens as tk;

/// Distance d'aimantation aux autres éléments (points d'écran).
const SNAP_PX: f32 = 6.0;
/// Côté des poignées (points d'écran).
const HANDLE: f32 = 8.0;

/// Poignée : bords concernés (gauche, haut, droite, bas).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    l: bool,
    t: bool,
    r: bool,
    b: bool,
}

const HANDLES: [Handle; 8] = [
    Handle { l: true, t: true, r: false, b: false },
    Handle { l: false, t: true, r: false, b: false },
    Handle { l: false, t: true, r: true, b: false },
    Handle { l: false, t: false, r: true, b: false },
    Handle { l: false, t: false, r: true, b: true },
    Handle { l: false, t: false, r: false, b: true },
    Handle { l: true, t: false, r: false, b: true },
    Handle { l: true, t: false, r: false, b: false },
];

impl Handle {
    fn pos(self, r: Rect) -> Pos2 {
        let x = if self.l { r.left() } else if self.r { r.right() } else { r.center().x };
        let y = if self.t { r.top() } else if self.b { r.bottom() } else { r.center().y };
        Pos2::new(x, y)
    }

    fn cursor(self) -> egui::CursorIcon {
        match (self.l || self.r, self.t || self.b, self.l == self.t) {
            (true, false, _) => egui::CursorIcon::ResizeHorizontal,
            (false, true, _) => egui::CursorIcon::ResizeVertical,
            (_, _, true) => egui::CursorIcon::ResizeNwSe,
            _ => egui::CursorIcon::ResizeNeSw,
        }
    }
}

#[derive(Clone, Debug)]
enum Gesture {
    Move,
    Resize(Handle),
    Marquee,
    Pan,
}

#[derive(Clone, Debug)]
struct Drag {
    gesture: Gesture,
    /// Point de départ (coordonnées de la page, puis de l'écran).
    start: Pos2,
    start_screen: Pos2,
    /// Rectangles des éléments sélectionnés au départ.
    originals: Vec<(usize, Rect)>,
    /// Étape d'annulation déjà créée pour ce geste.
    recorded: bool,
    pan0: Vec2,
}

pub struct State {
    pub selection: Vec<usize>,
    pub zoom: f32,
    pub pan: Vec2,
    /// Ajuster la page à la vue au prochain dessin.
    pub fit: bool,
    /// Sorte choisie dans la palette : un clic sur la page la pose.
    pub placing: Option<Kind>,
    pub clipboard: Vec<Element>,
    drag: Option<Drag>,
    /// Guides d'alignement affichés pendant un déplacement (x, y en page).
    guides: (Option<f32>, Option<f32>),
    /// Origine de la page à l'écran lors du dernier dessin (tests, conversions).
    pub origin: Pos2,
}

impl Default for State {
    fn default() -> Self {
        State { selection: Vec::new(), zoom: 1.0, pan: Vec2::ZERO, fit: true, placing: None, clipboard: Vec::new(), drag: None, guides: (None, None), origin: Pos2::ZERO }
    }
}

/// Ajoute un élément à la page affichée et le sélectionne.
pub fn add_element(app: &mut App, el: Element) {
    let page = app.page.min(app.doc.project.pages.len() - 1);
    app.doc.checkpoint();
    let els = &mut app.doc.project.pages[page].elements;
    // Conteneurs sous les éléments déjà posés, contrôles au-dessus.
    let at = if el.kind.is_container() { els.iter().take_while(|e| e.kind.is_container()).count() } else { els.len() };
    els.insert(at, el);
    app.canvas.selection = vec![at];
}

/// Valeur aimantée à la grille.
pub fn snap(v: f32, grid: f32) -> f32 {
    if grid > 0.0 { (v / grid).round() * grid } else { v }
}

/// Aimantation sur un axe : (décalage à appliquer, position du guide).
pub type Snap = Option<(f32, f32)>;

/// Aimantation d'un rectangle aux bords et centres des autres : décalage (x, y) à
/// appliquer et position du guide (en page), si un repère est à moins de `tol`.
pub fn align(r: Rect, others: &[Rect], tol: f32) -> (Snap, Snap) {
    let best = |mine: [f32; 3], theirs: &mut dyn Iterator<Item = [f32; 3]>| {
        let mut found: Option<(f32, f32)> = None;
        for t in theirs {
            for m in mine {
                for v in t {
                    let d = v - m;
                    if d.abs() <= tol && found.is_none_or(|(fd, _)| d.abs() < fd.abs()) {
                        found = Some((d, v));
                    }
                }
            }
        }
        found
    };
    let x = best([r.left(), r.center().x, r.right()], &mut others.iter().map(|o| [o.left(), o.center().x, o.right()]));
    let y = best([r.top(), r.center().y, r.bottom()], &mut others.iter().map(|o| [o.top(), o.center().y, o.bottom()]));
    (x, y)
}

/// Rectangle redimensionné par une poignée (taille minimale 4 points).
pub fn resize(r: Rect, h: Handle, delta: Vec2) -> Rect {
    let mut out = r;
    if h.l {
        out.min.x = (r.min.x + delta.x).min(r.max.x - 4.0);
    }
    if h.r {
        out.max.x = (r.max.x + delta.x).max(r.min.x + 4.0);
    }
    if h.t {
        out.min.y = (r.min.y + delta.y).min(r.max.y - 4.0);
    }
    if h.b {
        out.max.y = (r.max.y + delta.y).max(r.min.y + 4.0);
    }
    out
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let textures = app.texture_map(ui.ctx());
    let page_i = app.page.min(app.doc.project.pages.len() - 1);
    let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let view = resp.rect;
    painter.rect_filled(view, 0.0, tk::BG_WINDOW.gamma_multiply(0.7));
    let (pw, ph) = (app.doc.project.pages[page_i].width, app.doc.project.pages[page_i].height);
    let st = &mut app.canvas;
    if st.fit {
        st.zoom = ((view.width() - 48.0) / pw).min((view.height() - 48.0) / ph).clamp(0.1, 2.0);
        st.pan = Vec2::new((view.width() - pw * st.zoom) / 2.0, (view.height() - ph * st.zoom) / 2.0);
        st.fit = false;
    }
    // Zoom (Ctrl + molette, autour du pointeur) et défilement.
    if resp.hovered() {
        let (scroll, zoom_delta, pointer) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.pointer.hover_pos()));
        if zoom_delta != 1.0 {
            if let Some(p) = pointer {
                let before = (p - view.min - st.pan) / st.zoom;
                st.zoom = (st.zoom * zoom_delta).clamp(0.1, 8.0);
                st.pan = p - view.min - before * st.zoom;
            }
        } else {
            st.pan += scroll;
        }
    }
    let (zoom, origin) = (st.zoom, view.min + st.pan);
    st.origin = origin;
    let to_screen = |r: Rect| Rect::from_min_max(origin + r.min.to_vec2() * zoom, origin + r.max.to_vec2() * zoom);
    let to_page = |p: Pos2| ((p - origin) / zoom).to_pos2();
    let page_rect = to_screen(Rect::from_min_size(Pos2::ZERO, Vec2::new(pw, ph)));
    let pal = crate::render::Palette::of(&app.doc.project.style);
    painter.rect_filled(page_rect.translate(Vec2::splat(4.0)), 2.0, egui::Color32::from_black_alpha(80));
    painter.rect_filled(page_rect, 0.0, pal.window);
    // Grille légère quand elle est assez espacée pour être utile.
    let grid = app.settings.grid.max(1.0);
    if app.settings.snap && grid * zoom >= 6.0 {
        let step = grid * zoom * ((24.0 / (grid * zoom)).ceil()).max(1.0);
        let gc = pal.border.gamma_multiply(0.25);
        let mut x = page_rect.left();
        while x <= page_rect.right() {
            painter.line_segment([Pos2::new(x, page_rect.top()), Pos2::new(x, page_rect.bottom())], Stroke::new(1.0, gc));
            x += step;
        }
        let mut y = page_rect.top();
        while y <= page_rect.bottom() {
            painter.line_segment([Pos2::new(page_rect.left(), y), Pos2::new(page_rect.right(), y)], Stroke::new(1.0, gc));
            y += step;
        }
    }
    let page_painter = painter.with_clip_rect(page_rect.intersect(view));
    let style = app.doc.project.style.clone();
    let tex = |id: &str| textures.get(id).copied();
    for el in &app.doc.project.pages[page_i].elements {
        crate::render::draw(&page_painter, to_screen(el.rect()), el, &style, zoom, &tex);
    }

    // Gestes.
    let pointer = resp.interact_pointer_pos().or(resp.hover_pos());
    let els_rects: Vec<Rect> = app.doc.project.pages[page_i].elements.iter().map(|e| e.rect()).collect();
    let st = &mut app.canvas;
    st.selection.retain(|&i| i < els_rects.len());
    let hit = |p: Pos2| els_rects.iter().rposition(|r| to_screen(*r).contains(p));
    let single = (st.selection.len() == 1).then(|| st.selection[0]);
    let on_handle = |p: Pos2| single.and_then(|i| HANDLES.iter().copied().find(|h| (h.pos(to_screen(els_rects[i])) - p).length() <= HANDLE)).map(|h| (single.unwrap_or(0), h));
    if let Some(p) = resp.hover_pos() {
        if st.placing.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        } else if let Some((_, h)) = on_handle(p) {
            ui.ctx().set_cursor_icon(h.cursor());
        } else if hit(p).is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
    }
    let shift = ui.input(|i| i.modifiers.shift);
    let middle = ui.input(|i| i.pointer.middle_down());
    // Élément ou composant glissé depuis la palette : contour à l'endroit visé, pose au lâcher.
    if let (Some(depot), Some(p)) = (resp.dnd_hover_payload::<super::design::Depot>(), resp.hover_pos()) {
        let size = match *depot {
            super::design::Depot::Kind(k) => { let (w, h) = k.default_size(); Vec2::new(w, h) }
            super::design::Depot::Component(k) => app.library.components.get(k).and_then(|c| c.elements.iter().map(|e| e.rect()).reduce(|a, b| a.union(b))).map(|r| r.max.to_vec2()).unwrap_or(Vec2::splat(40.0)),
        };
        painter.rect_stroke(Rect::from_min_size(p, size * zoom), 2.0, Stroke::new(1.5, tk::ACCENT_TEAL), egui::StrokeKind::Outside);
    }
    if let (Some(depot), Some(p)) = (resp.dnd_release_payload::<super::design::Depot>(), pointer.or(resp.hover_pos())) {
        let at = to_page(p);
        let (gx, gy) = if app.settings.snap { (snap(at.x, grid), snap(at.y, grid)) } else { (at.x, at.y) };
        match *depot {
            super::design::Depot::Kind(kind) => {
                let id = app.doc.project.pages[page_i].new_id(kind);
                add_element(app, Element::new(kind, id, gx, gy));
            }
            super::design::Depot::Component(k) => {
                if let Some(c) = app.library.components.get(k) {
                    let els = c.place(&app.doc.project.pages[page_i], gx, gy);
                    app.doc.checkpoint();
                    let page = &mut app.doc.project.pages[page_i];
                    let start = page.elements.len();
                    page.elements.extend(els);
                    app.canvas.selection = (start..page.elements.len()).collect();
                }
            }
        }
        return;
    }
    // Pose d'un élément choisi dans la palette.
    if let (Some(kind), true, Some(p)) = (st.placing, resp.clicked(), pointer) {
        let at = to_page(p);
        let page = &app.doc.project.pages[page_i];
        let id = page.new_id(kind);
        let (gx, gy) = if app.settings.snap { (snap(at.x, grid), snap(at.y, grid)) } else { (at.x, at.y) };
        let el = Element::new(kind, id, gx, gy);
        app.canvas.placing = None;
        add_element(app, el);
        return;
    }
    if resp.drag_started() {
        // Point d'appui (et non celui où le glissement est reconnu, quelques pixels plus
        // loin) : rien du mouvement n'est perdu.
        if let Some(p) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()) {
            let start = to_page(p);
            let gesture = if middle {
                Gesture::Pan
            } else if let Some((_, h)) = on_handle(p) {
                Gesture::Resize(h)
            } else if let Some(i) = hit(p) {
                if !st.selection.contains(&i) {
                    if !shift {
                        st.selection.clear();
                    }
                    st.selection.push(i);
                }
                Gesture::Move
            } else {
                if !shift {
                    st.selection.clear();
                }
                Gesture::Marquee
            };
            let originals = st.selection.iter().map(|&i| (i, els_rects[i])).collect();
            st.drag = Some(Drag { gesture, start, start_screen: p, originals, recorded: false, pan0: st.pan });
        }
    }
    if resp.clicked() {
        if let Some(p) = pointer {
            match hit(p) {
                Some(i) if shift => {
                    if let Some(k) = st.selection.iter().position(|&s| s == i) {
                        st.selection.remove(k);
                    } else {
                        st.selection.push(i);
                    }
                }
                Some(i) => st.selection = vec![i],
                None if !shift => st.selection.clear(),
                None => {}
            }
        }
    }
    st.guides = (None, None);
    if let (Some(drag), Some(p)) = (st.drag.clone(), resp.interact_pointer_pos()) {
        let now = to_page(p);
        let delta = now - drag.start;
        match drag.gesture {
            Gesture::Pan => st.pan = drag.pan0 + (p - drag.start_screen),
            Gesture::Marquee => {
                let m = Rect::from_two_pos(to_screen(Rect::from_min_size(drag.start, Vec2::ZERO)).min, p);
                painter.rect(m, 0.0, tk::ACCENT_TEAL.gamma_multiply(0.08), Stroke::new(1.0, tk::ACCENT_TEAL), egui::StrokeKind::Inside);
                let picked: Vec<usize> = els_rects.iter().enumerate().filter(|(_, r)| m.contains_rect(to_screen(**r))).map(|(i, _)| i).collect();
                for i in picked {
                    if !st.selection.contains(&i) {
                        st.selection.push(i);
                    }
                }
            }
            Gesture::Move | Gesture::Resize(_) if delta.length() > 0.0 => {
                let bbox = drag.originals.iter().fold(Rect::NOTHING, |a, (_, r)| a.union(*r));
                let others: Vec<Rect> = els_rects.iter().enumerate().filter(|(i, _)| !drag.originals.iter().any(|(j, _)| j == i)).map(|(_, r)| *r).chain([Rect::from_min_size(Pos2::ZERO, Vec2::new(pw, ph))]).collect();
                let mut d = delta;
                let moved = match drag.gesture {
                    Gesture::Resize(h) => resize(bbox, h, d),
                    _ => bbox.translate(d),
                };
                // Guides d'alignement d'abord (plus précis que la grille), sinon grille.
                let (ax, ay) = align(moved, &others, SNAP_PX / zoom);
                let snap_on = app.settings.snap && !ui.input(|i| i.modifiers.alt);
                match ax {
                    Some((dx, gx)) => {
                        d.x += dx;
                        st.guides.0 = Some(gx);
                    }
                    None if snap_on => d.x += snap(moved.left(), grid) - moved.left(),
                    None => {}
                }
                match ay {
                    Some((dy, gy)) => {
                        d.y += dy;
                        st.guides.1 = Some(gy);
                    }
                    None if snap_on => d.y += snap(moved.top(), grid) - moved.top(),
                    None => {}
                }
                if !drag.recorded {
                    app.doc.checkpoint();
                    if let Some(dr) = app.canvas.drag.as_mut() {
                        dr.recorded = true;
                    }
                } else {
                    app.doc.touched();
                }
                let els = &mut app.doc.project.pages[page_i].elements;
                for (i, r) in &drag.originals {
                    let new = match drag.gesture {
                        Gesture::Resize(h) => resize(*r, h, d),
                        _ => r.translate(d),
                    };
                    if let Some(e) = els.get_mut(*i) {
                        e.set_rect(Rect::from_min_max(new.min.round(), new.max.round()));
                    }
                }
            }
            _ => {}
        }
    }
    let st = &mut app.canvas;
    if resp.drag_stopped() {
        st.drag = None;
    }
    // Guides, sélection et poignées.
    let guide = Stroke::new(1.0, tk::WARNING);
    if let Some(x) = st.guides.0 {
        let sx = origin.x + x * zoom;
        painter.line_segment([Pos2::new(sx, view.top()), Pos2::new(sx, view.bottom())], guide);
    }
    if let Some(y) = st.guides.1 {
        let sy = origin.y + y * zoom;
        painter.line_segment([Pos2::new(view.left(), sy), Pos2::new(view.right(), sy)], guide);
    }
    let els = &app.doc.project.pages[page_i].elements;
    for &i in &st.selection {
        if let Some(e) = els.get(i) {
            painter.rect_stroke(to_screen(e.rect()), 0.0, Stroke::new(1.5, tk::ACCENT_TEAL), egui::StrokeKind::Outside);
        }
    }
    if let Some(i) = (st.selection.len() == 1).then(|| st.selection[0]) {
        if let Some(e) = els.get(i) {
            let r = to_screen(e.rect());
            for h in HANDLES {
                let hr = Rect::from_center_size(h.pos(r), Vec2::splat(HANDLE));
                painter.rect(hr, 1.0, tk::BG_WINDOW, Stroke::new(1.5, tk::ACCENT_TEAL), egui::StrokeKind::Middle);
            }
            // Taille et position sous la sélection.
            let label = format!("{} · {:.0}, {:.0} · {:.0} × {:.0}", e.id, e.x, e.y, e.w, e.h);
            painter.text(r.left_bottom() + Vec2::new(0.0, 6.0), egui::Align2::LEFT_TOP, label, egui::FontId::proportional(11.0), tk::ACCENT_TEAL);
        }
    }
    if resp.hovered() || resp.has_focus() {
        keys(app, ui, page_i, grid);
    }
}

/// Raccourcis du plan de travail.
fn keys(app: &mut App, ui: &egui::Ui, page_i: usize, grid: f32) {
    if ui.ctx().wants_keyboard_input() {
        return;
    }
    let m = egui::Modifiers::COMMAND;
    let (del, dup, copy, paste, all, esc, arrows, shift) = ui.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace),
            i.consume_key(m, egui::Key::D),
            i.consume_key(m, egui::Key::C),
            i.consume_key(m, egui::Key::V),
            i.consume_key(m, egui::Key::A),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            [egui::Key::ArrowLeft, egui::Key::ArrowRight, egui::Key::ArrowUp, egui::Key::ArrowDown].map(|k| i.key_pressed(k)),
            i.modifiers.shift,
        )
    });
    let st = &mut app.canvas;
    if esc {
        st.placing = None;
        st.selection.clear();
    }
    let n = app.doc.project.pages[page_i].elements.len();
    if all {
        st.selection = (0..n).collect();
    }
    let sel: Vec<usize> = st.selection.clone();
    if copy && !sel.is_empty() {
        st.clipboard = sel.iter().filter_map(|&i| app.doc.project.pages[page_i].elements.get(i).cloned()).collect();
    }
    if (dup && !sel.is_empty()) || (paste && !app.canvas.clipboard.is_empty()) {
        let src: Vec<Element> = if dup { sel.iter().filter_map(|&i| app.doc.project.pages[page_i].elements.get(i).cloned()).collect() } else { app.canvas.clipboard.clone() };
        app.doc.checkpoint();
        let page = &mut app.doc.project.pages[page_i];
        let mut new_sel = Vec::new();
        for mut e in src {
            e.id = page.new_id(e.kind);
            e.x += grid * 2.0;
            e.y += grid * 2.0;
            page.elements.push(e);
            new_sel.push(page.elements.len() - 1);
        }
        app.canvas.selection = new_sel;
    }
    if del && !sel.is_empty() {
        app.doc.checkpoint();
        let mut sorted = sel.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        for i in sorted {
            if i < app.doc.project.pages[page_i].elements.len() {
                app.doc.project.pages[page_i].elements.remove(i);
            }
        }
        app.canvas.selection.clear();
    }
    let step = if shift { grid } else { 1.0 };
    let d = Vec2::new(
        if arrows[1] { step } else if arrows[0] { -step } else { 0.0 },
        if arrows[3] { step } else if arrows[2] { -step } else { 0.0 },
    );
    if d != Vec2::ZERO && !sel.is_empty() {
        app.doc.checkpoint();
        for &i in &sel {
            if let Some(e) = app.doc.project.pages[page_i].elements.get_mut(i) {
                e.x += d.x;
                e.y += d.y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_snapping_rounds_to_the_nearest_step() {
        assert_eq!(snap(13.0, 8.0), 16.0);
        assert_eq!(snap(11.9, 8.0), 8.0);
        assert_eq!(snap(5.5, 0.0), 5.5);
    }

    #[test]
    fn alignment_finds_the_closest_edge_or_centre() {
        let me = Rect::from_min_size(Pos2::new(103.0, 50.0), Vec2::new(40.0, 20.0));
        let other = Rect::from_min_size(Pos2::new(100.0, 200.0), Vec2::new(60.0, 30.0));
        let (x, y) = align(me, &[other], 6.0);
        // Bord gauche 103 → 100 (écart −3), aucun repère vertical proche.
        assert_eq!(x, Some((-3.0, 100.0)));
        assert_eq!(y, None);
        // Bords 110 / 123 / 136 contre 100 / 130 / 160 : le plus proche est le bord droit
        // (136) sur le centre de l'autre (130), écart −6, avant le centre (+7).
        let (x, _) = align(Rect::from_min_size(Pos2::new(110.0, 0.0), Vec2::new(26.0, 10.0)), &[other], 8.0);
        assert_eq!(x, Some((-6.0, 130.0)));
    }

    #[test]
    fn resizing_respects_the_handle_and_a_minimum_size() {
        let r = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(100.0, 50.0));
        let br = resize(r, HANDLES[4], Vec2::new(20.0, 10.0));
        assert_eq!(br, Rect::from_min_max(Pos2::new(10.0, 10.0), Pos2::new(130.0, 70.0)));
        let left = resize(r, HANDLES[7], Vec2::new(500.0, 0.0));
        assert_eq!(left.width(), 4.0, "taille minimale");
        let top = resize(r, HANDLES[1], Vec2::new(30.0, -5.0));
        assert_eq!((top.min.x, top.min.y), (10.0, 5.0), "la poignée du haut ne bouge pas en x");
    }
}

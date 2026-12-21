//! Dessin des éléments de la maquette, à l'image des composants de la charte, avec les
//! couleurs du style du projet (et l'apparence propre à chaque élément s'il en a une).
//!
//! Le même dessin sert au plan de travail et à l'aperçu ; l'export HTML reprend les mêmes
//! choix (voir `export`), pour que ce qui est validé à l'écran soit ce qui est codé.

use crate::model::{parse_hex, Element, Kind, Look, Style};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

/// Couleurs résolues du style.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub window: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub radius: f32,
    pub font: f32,
}

impl Palette {
    pub fn of(style: &Style) -> Palette {
        let c = |s: &str, d: Color32| parse_hex(s).unwrap_or(d);
        let k = &style.colors;
        Palette {
            window: c(&k.window, Color32::from_gray(17)),
            panel: c(&k.panel, Color32::from_gray(24)),
            raised: c(&k.raised, Color32::from_gray(32)),
            border: c(&k.border, Color32::from_gray(60)),
            text: c(&k.text, Color32::from_gray(230)),
            muted: c(&k.text_muted, Color32::from_gray(150)),
            primary: c(&k.primary, Color32::from_rgb(249, 115, 22)),
            on_primary: c(&k.on_primary, Color32::WHITE),
            accent: c(&k.accent, Color32::from_rgb(20, 184, 166)),
            success: c(&k.success, Color32::from_rgb(34, 197, 94)),
            warning: c(&k.warning, Color32::from_rgb(234, 179, 8)),
            danger: c(&k.danger, Color32::from_rgb(239, 68, 68)),
            radius: style.radius.max(0.0),
            font: style.font_size.clamp(6.0, 48.0),
        }
    }
}

/// Fond, texte, bordure et arrondi d'un élément : son apparence, sinon les valeurs données.
struct Resolved {
    fill: Color32,
    text: Color32,
    border: Color32,
    radius: f32,
}

fn resolve(look: &Look, fill: Color32, text: Color32, border: Color32, radius: f32) -> Resolved {
    let c = |s: &Option<String>, d: Color32| s.as_deref().and_then(parse_hex).unwrap_or(d);
    Resolved { fill: c(&look.fill, fill), text: c(&look.text, text), border: c(&look.border, border), radius: look.radius.unwrap_or(radius) }
}

/// Dessine `el` dans `rect` (écran) au facteur `zoom`. `texture` donne la texture d'une
/// image du projet.
pub fn draw(painter: &Painter, rect: Rect, el: &Element, style: &Style, zoom: f32, texture: &dyn Fn(&str) -> Option<egui::TextureId>) {
    let pal = Palette::of(style);
    let look = style.look(el);
    let p = painter.with_clip_rect(rect.expand(2.0).intersect(painter.clip_rect()));
    let f = |scale: f32| FontId::proportional(pal.font * scale * zoom);
    let pad = 10.0 * zoom;
    let r = |base: f32| base * zoom;
    let text = el.text.as_str();
    let index = el.value.max(0.0) as usize;
    match el.kind {
        Kind::Header | Kind::Toolbar | Kind::StatusBar | Kind::Sidebar => {
            let bg = if el.kind == Kind::Toolbar { pal.window } else { pal.panel };
            let s = resolve(&look, bg, pal.text, pal.border, 0.0);
            p.rect_filled(rect, r(s.radius), s.fill);
            background_image(&p, rect, &look, texture);
            let edge = match el.kind {
                Kind::Header | Kind::Toolbar => [rect.left_bottom(), rect.right_bottom()],
                Kind::StatusBar => [rect.left_top(), rect.right_top()],
                _ => [rect.right_top(), rect.right_bottom()],
            };
            p.line_segment(edge, Stroke::new(1.0, s.border));
            match el.kind {
                Kind::Header => {
                    let logo = Rect::from_min_size(rect.left_center() + Vec2::new(pad, -r(14.0)), Vec2::splat(r(28.0)));
                    p.rect_filled(logo, r(7.0), pal.accent);
                    p.text(logo.right_center() + Vec2::new(pad, 0.0), Align2::LEFT_CENTER, text, f(1.2), s.text);
                }
                Kind::Toolbar => {
                    p.text(rect.left_center() + Vec2::new(pad, 0.0), Align2::LEFT_CENTER, text, f(1.1), s.text);
                }
                Kind::StatusBar => {
                    p.text(rect.left_center() + Vec2::new(pad, 0.0), Align2::LEFT_CENTER, text, f(0.85), pal.muted);
                }
                _ => {
                    let row = r(36.0);
                    for (i, item) in el.items.iter().enumerate() {
                        let rr = Rect::from_min_size(rect.min + Vec2::new(r(8.0), r(12.0) + i as f32 * (row + r(2.0))), Vec2::new(rect.width() - r(16.0), row));
                        if i == index {
                            p.rect_filled(rr, r(pal.radius), pal.raised);
                            p.rect_filled(Rect::from_min_size(rr.min, Vec2::new(r(3.0), rr.height())), r(1.5), pal.accent);
                        }
                        p.circle_stroke(rr.left_center() + Vec2::new(r(16.0), 0.0), r(6.0), Stroke::new(r(1.5), if i == index { pal.accent } else { pal.muted }));
                        p.text(rr.left_center() + Vec2::new(r(32.0), 0.0), Align2::LEFT_CENTER, item, f(0.95), if i == index { s.text } else { pal.muted });
                    }
                }
            }
        }
        Kind::Panel | Kind::Card | Kind::Dialog => {
            let s = resolve(&look, pal.panel, pal.text, pal.border, if el.kind == Kind::Card { pal.radius * 1.5 } else { pal.radius });
            if el.kind == Kind::Dialog {
                p.rect_filled(rect.translate(Vec2::splat(r(4.0))), r(s.radius), Color32::from_black_alpha(90));
            }
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            background_image(&p, rect, &look, texture);
            if !text.is_empty() {
                p.text(rect.min + Vec2::splat(pad + r(4.0)), Align2::LEFT_TOP, text, f(1.15), s.text);
            }
            if el.kind == Kind::Dialog {
                // Boutons en bas à droite ; le dernier est l'action principale.
                let mut x = rect.right() - pad;
                for (i, item) in el.items.iter().enumerate().rev() {
                    let w = r(16.0) + item.chars().count() as f32 * pal.font * 0.6 * zoom;
                    let b = Rect::from_min_max(Pos2::new(x - w, rect.bottom() - pad - r(30.0)), Pos2::new(x, rect.bottom() - pad));
                    let last = i + 1 == el.items.len();
                    p.rect(b, r(pal.radius), if last { pal.primary } else { pal.raised }, Stroke::new(1.0, if last { pal.primary } else { pal.border }), StrokeKind::Inside);
                    p.text(b.center(), Align2::CENTER_CENTER, item, f(0.95), if last { pal.on_primary } else { pal.text });
                    x -= w + r(8.0);
                }
            }
        }
        Kind::Heading => {
            let scale = if el.variant == "title" { 1.55 } else { 1.15 };
            let s = resolve(&look, Color32::TRANSPARENT, pal.text, Color32::TRANSPARENT, 0.0);
            wrapped(&p, rect, text, f(scale), s.text);
        }
        Kind::Text => {
            let (font, color) = match el.variant.as_str() {
                "caption" => (f(0.85), pal.muted),
                "mono" => (FontId::monospace(pal.font * 0.9 * zoom), pal.text),
                _ => (f(1.0), pal.text),
            };
            let s = resolve(&look, Color32::TRANSPARENT, color, Color32::TRANSPARENT, 0.0);
            if s.fill != Color32::TRANSPARENT {
                p.rect_filled(rect, r(s.radius), s.fill);
            }
            wrapped(&p, rect, text, font, s.text);
        }
        Kind::Button => {
            let (fill, txt, border) = match el.variant.as_str() {
                "secondary" => (pal.raised, pal.text, pal.border),
                "link" => (Color32::TRANSPARENT, pal.accent, Color32::TRANSPARENT),
                "quiet" => (Color32::TRANSPARENT, pal.muted, Color32::TRANSPARENT),
                "destructive" => (pal.danger.gamma_multiply(0.18), pal.danger, pal.danger),
                _ => (pal.primary, pal.on_primary, pal.primary),
            };
            let s = resolve(&look, fill, txt, border, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            background_image(&p, rect, &look, texture);
            p.text(rect.center(), Align2::CENTER_CENTER, text, f(0.95), s.text);
        }
        Kind::IconButton => {
            let s = resolve(&look, pal.raised, pal.text, pal.border, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            background_image(&p, rect, &look, texture);
            let glyph = if text.is_empty() { "◆" } else { text };
            p.text(rect.center(), Align2::CENTER_CENTER, glyph, f(1.0), s.text);
        }
        Kind::TextField | Kind::TextArea | Kind::Select => {
            let s = resolve(&look, pal.window, pal.text, pal.border, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            let shown = if el.kind == Kind::Select { el.items.get(index).map(String::as_str).unwrap_or(text) } else { text };
            if el.kind == Kind::TextArea {
                wrapped(&p, rect.shrink(pad), shown, f(0.95), pal.muted);
            } else {
                p.text(rect.left_center() + Vec2::new(pad, 0.0), Align2::LEFT_CENTER, shown, f(0.95), if el.kind == Kind::Select { s.text } else { pal.muted });
            }
            if el.kind == Kind::Select {
                p.text(rect.right_center() - Vec2::new(pad, 0.0), Align2::RIGHT_CENTER, "▾", f(1.0), pal.muted);
            }
        }
        Kind::Checkbox => {
            let s = resolve(&look, pal.window, pal.text, pal.border, r(3.0) / zoom.max(0.01));
            let b = Rect::from_center_size(rect.left_center() + Vec2::new(r(9.0), 0.0), Vec2::splat(r(16.0)));
            let on = el.value >= 0.5;
            p.rect(b, r(3.0), if on { pal.accent } else { s.fill }, Stroke::new(1.0, if on { pal.accent } else { s.border }), StrokeKind::Inside);
            if on {
                p.line_segment([b.left_center() + Vec2::new(r(3.5), 0.0), b.center_bottom() + Vec2::new(-r(1.0), -r(4.0))], Stroke::new(r(2.0), pal.window));
                p.line_segment([b.center_bottom() + Vec2::new(-r(1.0), -r(4.0)), b.right_top() + Vec2::new(-r(3.5), r(4.0))], Stroke::new(r(2.0), pal.window));
            }
            p.text(b.right_center() + Vec2::new(r(8.0), 0.0), Align2::LEFT_CENTER, text, f(0.95), s.text);
        }
        Kind::Toggle => {
            let s = resolve(&look, pal.raised, pal.text, pal.border, 0.0);
            p.text(rect.left_center(), Align2::LEFT_CENTER, text, f(0.95), s.text);
            let on = el.value >= 0.5;
            let track = Rect::from_center_size(rect.right_center() - Vec2::new(r(20.0), 0.0), Vec2::new(r(36.0), r(18.0)));
            p.rect(track, r(9.0), if on { pal.accent } else { s.fill }, Stroke::new(1.0, if on { pal.accent } else { s.border }), StrokeKind::Inside);
            let knob = if on { track.right_center() - Vec2::new(r(9.0), 0.0) } else { track.left_center() + Vec2::new(r(9.0), 0.0) };
            p.circle_filled(knob, r(6.5), pal.text);
        }
        Kind::Slider | Kind::Progress => {
            let v = el.value.clamp(0.0, 1.0);
            let s = resolve(&look, pal.raised, pal.accent, pal.border, 0.0);
            let h = if el.kind == Kind::Slider { r(4.0) } else { rect.height().min(r(8.0)) };
            let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - if el.kind == Kind::Slider { r(16.0) } else { 0.0 }, h));
            p.rect_filled(track, h / 2.0, s.fill);
            let done = Rect::from_min_size(track.min, Vec2::new(track.width() * v, h));
            p.rect_filled(done, h / 2.0, s.text);
            if el.kind == Kind::Slider {
                p.circle(Pos2::new(done.right(), track.center().y), r(8.0), pal.text, Stroke::new(r(2.0), s.text));
            }
        }
        Kind::Tabs => {
            let s = resolve(&look, Color32::TRANSPARENT, pal.text, pal.border, 0.0);
            p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, s.border));
            let mut x = rect.left();
            for (i, item) in el.items.iter().enumerate() {
                let w = r(24.0) + item.chars().count() as f32 * pal.font * 0.6 * zoom;
                let t = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(x + w, rect.bottom()));
                let on = i == index;
                p.text(t.center(), Align2::CENTER_CENTER, item, f(0.95), if on { s.text } else { pal.muted });
                if on {
                    p.line_segment([t.left_bottom(), t.right_bottom()], Stroke::new(r(2.0), pal.accent));
                }
                x += w;
            }
        }
        Kind::Steps => {
            let n = el.items.len().max(1);
            let w = rect.width() / n as f32;
            for (i, item) in el.items.iter().enumerate() {
                let c = Pos2::new(rect.left() + w * i as f32 + r(11.0), rect.center().y);
                let on = i <= index;
                p.circle_filled(c, r(11.0), if i == index { pal.accent } else if on { pal.accent.gamma_multiply(0.4) } else { pal.raised });
                p.text(c, Align2::CENTER_CENTER, (i + 1).to_string(), f(0.8), pal.text);
                p.text(c + Vec2::new(r(18.0), 0.0), Align2::LEFT_CENTER, item, f(0.9), if on { pal.text } else { pal.muted });
            }
        }
        Kind::Image => {
            let id = el.image.as_deref().or(look.image.as_deref());
            match id.and_then(texture) {
                Some(t) => {
                    p.image(t, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                None => placeholder(&p, rect, if text.is_empty() { "Image" } else { text }, &pal, zoom),
            }
        }
        Kind::List => {
            let s = resolve(&look, pal.panel, pal.text, pal.border, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            let row = r(32.0);
            for (i, item) in el.items.iter().enumerate() {
                let rr = Rect::from_min_size(rect.min + Vec2::new(0.0, i as f32 * row), Vec2::new(rect.width(), row));
                if rr.bottom() > rect.bottom() {
                    break;
                }
                if i == index {
                    p.rect_filled(rr.shrink(r(2.0)), r(pal.radius), pal.raised);
                }
                p.text(rr.left_center() + Vec2::new(pad, 0.0), Align2::LEFT_CENTER, item, f(0.95), s.text);
                p.line_segment([rr.left_bottom(), rr.right_bottom()], Stroke::new(1.0, s.border.gamma_multiply(0.5)));
            }
        }
        Kind::Table => {
            let s = resolve(&look, pal.panel, pal.text, pal.border, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            let row = r(30.0);
            let n = el.items.len().max(1);
            let cw = rect.width() / n as f32;
            p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), row)), r(s.radius), pal.raised);
            for (i, col) in el.items.iter().enumerate() {
                p.text(rect.min + Vec2::new(cw * i as f32 + pad, row / 2.0), Align2::LEFT_CENTER, col, f(0.85), pal.muted);
            }
            let mut y = rect.top() + row;
            let mut k = 0;
            while y + row <= rect.bottom() {
                if k % 2 == 1 {
                    p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), row)), 0.0, pal.window.gamma_multiply(0.5));
                }
                for i in 0..n {
                    let bar = Rect::from_min_size(Pos2::new(rect.left() + cw * i as f32 + pad, y + row * 0.4), Vec2::new(cw * 0.5, row * 0.2));
                    p.rect_filled(bar, r(2.0), pal.border);
                }
                y += row;
                k += 1;
            }
        }
        Kind::Banner => {
            let tone = match el.variant.as_str() {
                "success" => pal.success,
                "warning" => pal.warning,
                "error" => pal.danger,
                _ => pal.accent,
            };
            let s = resolve(&look, tone.gamma_multiply(0.15), pal.text, tone, pal.radius);
            p.rect(rect, r(s.radius), s.fill, Stroke::new(1.0, s.border), StrokeKind::Inside);
            p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(r(4.0), rect.height())), r(2.0), tone);
            wrapped(&p, rect.shrink2(Vec2::new(pad + r(4.0), pad / 2.0)), text, f(0.95), s.text);
        }
        Kind::Separator => {
            let s = resolve(&look, Color32::TRANSPARENT, pal.text, pal.border, 0.0);
            p.line_segment([rect.left_center(), rect.right_center()], Stroke::new(1.0, s.border));
        }
        Kind::Placeholder => {
            let s = resolve(&look, pal.window, pal.muted, pal.border, pal.radius);
            p.rect_filled(rect, r(s.radius), s.fill);
            placeholder(&p, rect, text, &pal, zoom);
        }
    }
}

/// Texte coupé à la largeur du cadre.
fn wrapped(p: &Painter, rect: Rect, text: &str, font: FontId, color: Color32) {
    let galley = p.layout(text.to_string(), font, color, rect.width().max(1.0));
    p.galley(rect.min, galley, color);
}

/// Cadre en pointillés barré d'une croix, avec un libellé.
fn placeholder(p: &Painter, rect: Rect, label: &str, pal: &Palette, zoom: f32) {
    let stroke = Stroke::new(1.0, pal.border);
    for (a, b) in [(rect.left_top(), rect.right_top()), (rect.right_top(), rect.right_bottom()), (rect.right_bottom(), rect.left_bottom()), (rect.left_bottom(), rect.left_top())] {
        p.add(egui::Shape::dashed_line(&[a, b], stroke, 6.0 * zoom, 4.0 * zoom));
    }
    p.line_segment([rect.left_top(), rect.right_bottom()], Stroke::new(1.0, pal.border.gamma_multiply(0.5)));
    p.line_segment([rect.right_top(), rect.left_bottom()], Stroke::new(1.0, pal.border.gamma_multiply(0.5)));
    p.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(pal.font * 0.9 * zoom), pal.muted);
}

/// Image de fond de l'apparence, étirée sur l'élément.
fn background_image(p: &Painter, rect: Rect, look: &Look, texture: &dyn Fn(&str) -> Option<egui::TextureId>) {
    if let Some(t) = look.image.as_deref().and_then(texture) {
        p.image(t, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque sorte d'élément se dessine à plusieurs zooms, y compris vide ou minuscule,
    /// sans jamais planter.
    #[test]
    fn every_kind_draws_at_any_zoom() {
        let ctx = egui::Context::default();
        let style = Style::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for zoom in [0.5, 1.0, 2.0] {
                    for k in Kind::ALL {
                        let mut el = Element::new(k, k.name().into(), 0.0, 0.0);
                        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), el.rect().size() * zoom);
                        draw(ui.painter(), rect, &el, &style, zoom, &|_| None);
                        el.items.clear();
                        el.text.clear();
                        el.value = 7.0;
                        draw(ui.painter(), Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::splat(1.0)), &el, &style, zoom, &|_| None);
                    }
                }
            });
        });
    }

    #[test]
    fn element_look_overrides_palette() {
        let mut style = Style::default();
        style.colors.primary = "#123456".into();
        assert_eq!(Palette::of(&style).primary, Color32::from_rgb(0x12, 0x34, 0x56));
        // Couleur invalide : valeur de repli, jamais de plantage.
        style.colors.primary = "oops".into();
        assert_eq!(Palette::of(&style).primary, Color32::from_rgb(249, 115, 22));
        let r = resolve(&Look { fill: Some("#ff0000".into()), ..Default::default() }, Color32::BLACK, Color32::WHITE, Color32::GRAY, 3.0);
        assert_eq!((r.fill, r.text, r.radius), (Color32::RED, Color32::WHITE, 3.0));
    }
}

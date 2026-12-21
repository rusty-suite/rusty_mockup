//! Exports de la maquette :
//! - **spécification** YAML ou JSON : le projet complet, plus, pour chaque élément, le
//!   composant de la charte à utiliser (`kit`) — ce que lit l'IA qui code l'interface ;
//! - **page web** HTML autonome (images incluses) : toutes les pages, liens entre pages
//!   actifs, pour montrer ou valider la maquette dans un navigateur.

use crate::model::{Element, Kind, Project};
use crate::render::Palette;
use base64::Engine;

/// Octets et type MIME d'une image du projet, d'après son identifiant.
pub type ImageSource<'a> = &'a dyn Fn(&str) -> Option<(Vec<u8>, &'static str)>;

/// Mode d'emploi placé en tête de la spécification YAML.
const GUIDE: &str = "\
# Rusty Mockup specification — screens of a program to build with the Rusty Suite kit.
# Coordinates are logical points from the top-left corner of each page (egui units).
# For each element: `kind` (component), `kit` (rusty_ui call to use), `text`/`items`
# (English default texts, to become language keys), `action` (what it does), `link`
# (page it opens), `notes` (behaviour to respect), `style` (look overriding the theme).
# `style` at project level is the theme; `components` overrides one kind of element.
";

/// Projet en valeur générique, chaque élément complété par son composant (`kit`).
fn spec_value(project: &Project) -> Result<serde_json::Value, String> {
    let mut v = serde_json::to_value(project).map_err(|e| e.to_string())?;
    if let Some(pages) = v.get_mut("pages").and_then(|p| p.as_array_mut()) {
        for (page, src) in pages.iter_mut().zip(&project.pages) {
            if let Some(els) = page.get_mut("elements").and_then(|e| e.as_array_mut()) {
                for (el, e) in els.iter_mut().zip(&src.elements) {
                    if let Some(obj) = el.as_object_mut() {
                        obj.insert("kit".into(), e.kind.kit(&e.variant).into());
                    }
                }
            }
        }
    }
    if let Some(obj) = v.as_object_mut() {
        obj.insert("generator".into(), format!("{} {}", crate::app::APP_NAME, crate::app::VERSION).into());
    }
    Ok(v)
}

pub fn spec_yaml(project: &Project) -> Result<String, String> {
    let v = spec_value(project)?;
    Ok(format!("{GUIDE}{}", serde_yaml::to_string(&v).map_err(|e| e.to_string())?))
}

pub fn spec_json(project: &Project) -> Result<String, String> {
    serde_json::to_string_pretty(&spec_value(project)?).map_err(|e| e.to_string())
}

/// Texte sûr dans du HTML.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn css_color(c: egui::Color32) -> String {
    format!("rgba({},{},{},{:.3})", c.r(), c.g(), c.b(), c.a() as f32 / 255.0)
}

/// Page web autonome. `image` donne les octets PNG/JPEG d'une image du projet.
pub fn html(project: &Project, image: ImageSource) -> String {
    let pal = Palette::of(&project.style);
    let mut out = String::new();
    out.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\">");
    out.push_str(&format!("<title>{}</title>\n<style>\n", esc(&project.name)));
    out.push_str(&format!(
        "body{{margin:0;background:#0b0f17;color:{text};font:{font}px system-ui,sans-serif}}\nnav{{position:sticky;top:0;background:#0b0f17;padding:8px 16px;border-bottom:1px solid {border};z-index:9}}\nnav a{{color:{accent};margin-right:16px;text-decoration:none}}\nsection{{margin:24px}}\nh2{{font-size:14px;color:{muted};margin:0 0 8px}}\n.page{{position:relative;background:{window};border:1px solid {border};overflow:hidden}}\n.el{{position:absolute;box-sizing:border-box;overflow:hidden;display:flex;align-items:center}}\n.el[title]{{cursor:help}}\na.el{{text-decoration:none}}\n",
        text = css_color(pal.text),
        font = pal.font,
        border = css_color(pal.border),
        accent = css_color(pal.accent),
        muted = css_color(pal.muted),
        window = css_color(pal.window),
    ));
    out.push_str("</style></head><body>\n<nav>");
    for p in &project.pages {
        out.push_str(&format!("<a href=\"#{}\">{}</a>", esc(&p.id), esc(&p.title)));
    }
    out.push_str("</nav>\n");
    for p in &project.pages {
        out.push_str(&format!("<section id=\"{}\"><h2>{} — {}×{}</h2>", esc(&p.id), esc(&p.title), p.width, p.height));
        out.push_str(&format!("<div class=\"page\" style=\"width:{}px;height:{}px\">", p.width, p.height));
        // Conteneurs d'abord (dessous), comme dans le plan de travail.
        let mut order: Vec<&Element> = p.elements.iter().collect();
        order.sort_by_key(|e| !e.kind.is_container());
        for el in order {
            out.push_str(&element_html(project, el, &pal, image));
        }
        out.push_str("</div></section>\n");
    }
    out.push_str("</body></html>\n");
    out
}

fn element_html(project: &Project, el: &Element, pal: &Palette, image: ImageSource) -> String {
    let look = project.style.look(el);
    let c = |s: &Option<String>, d: egui::Color32| s.as_deref().and_then(crate::model::parse_hex).map(css_color).unwrap_or_else(|| css_color(d));
    let (fill, text, border, radius) = match el.kind {
        Kind::Button => match el.variant.as_str() {
            "secondary" => (pal.raised, pal.text, pal.border, pal.radius),
            "link" => (egui::Color32::TRANSPARENT, pal.accent, egui::Color32::TRANSPARENT, pal.radius),
            "quiet" => (egui::Color32::TRANSPARENT, pal.muted, egui::Color32::TRANSPARENT, pal.radius),
            "destructive" => (pal.danger.gamma_multiply(0.18), pal.danger, pal.danger, pal.radius),
            _ => (pal.primary, pal.on_primary, pal.primary, pal.radius),
        },
        Kind::Header | Kind::Sidebar | Kind::StatusBar => (pal.panel, pal.text, pal.border, 0.0),
        Kind::Toolbar => (pal.window, pal.text, pal.border, 0.0),
        Kind::Panel | Kind::Card | Kind::Dialog | Kind::List | Kind::Table => (pal.panel, pal.text, pal.border, pal.radius),
        Kind::IconButton => (pal.raised, pal.text, pal.border, pal.radius),
        Kind::TextField | Kind::TextArea | Kind::Select | Kind::Placeholder => (pal.window, pal.text, pal.border, pal.radius),
        Kind::Banner => (pal.accent.gamma_multiply(0.15), pal.text, pal.accent, pal.radius),
        Kind::Progress | Kind::Slider => (pal.raised, pal.text, egui::Color32::TRANSPARENT, pal.radius),
        _ => (egui::Color32::TRANSPARENT, pal.text, egui::Color32::TRANSPARENT, 0.0),
    };
    let mut style = format!(
        "left:{}px;top:{}px;width:{}px;height:{}px;background:{};color:{};border:1px solid {};border-radius:{}px;",
        el.x,
        el.y,
        el.w,
        el.h,
        c(&look.fill, fill),
        c(&look.text, text),
        c(&look.border, border),
        look.radius.unwrap_or(radius)
    );
    let img = |id: &str| image(id).map(|(bytes, mime)| format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
    if let Some(src) = look.image.as_deref().and_then(img) {
        style.push_str(&format!("background-image:url({src});background-size:100% 100%;"));
    }
    let items = el.items.iter().map(|i| esc(i)).collect::<Vec<_>>();
    let inner = match el.kind {
        Kind::Button | Kind::IconButton => {
            style.push_str("justify-content:center;");
            esc(&el.text)
        }
        Kind::Sidebar | Kind::List => {
            style.push_str("flex-direction:column;align-items:stretch;padding:8px;");
            items.iter().map(|i| format!("<div style=\"padding:8px\">{i}</div>")).collect()
        }
        Kind::Tabs | Kind::Steps | Kind::Table => {
            style.push_str("gap:16px;padding:0 8px;");
            items.iter().map(|i| format!("<span>{i}</span>")).collect()
        }
        Kind::Select => format!("<span style=\"padding:0 8px\">{} ▾</span>", items.get(el.value.max(0.0) as usize).cloned().unwrap_or_else(|| esc(&el.text))),
        Kind::Checkbox => format!("<input type=\"checkbox\" {}> {}", if el.value >= 0.5 { "checked" } else { "" }, esc(&el.text)),
        Kind::Toggle => format!("<span>{}</span><input type=\"checkbox\" style=\"margin-left:auto\" {}>", esc(&el.text), if el.value >= 0.5 { "checked" } else { "" }),
        Kind::Slider => format!("<input type=\"range\" style=\"width:100%\" value=\"{}\">", (el.value.clamp(0.0, 1.0) * 100.0).round()),
        Kind::Progress => format!("<div style=\"height:100%;width:{}%;background:{}\"></div>", (el.value.clamp(0.0, 1.0) * 100.0).round(), css_color(pal.accent)),
        Kind::Image => match el.image.as_deref().and_then(img) {
            Some(src) => format!("<img src=\"{src}\" style=\"width:100%;height:100%\" alt=\"\">"),
            None => "<span style=\"margin:auto\">Image</span>".into(),
        },
        Kind::Separator => {
            style = format!("left:{}px;top:{}px;width:{}px;height:1px;background:{};", el.x, el.y + el.h / 2.0, el.w, css_color(pal.border));
            String::new()
        }
        Kind::Heading => format!("<b style=\"font-size:{}em\">{}</b>", if el.variant == "title" { 1.55 } else { 1.15 }, esc(&el.text)),
        _ => format!("<span style=\"padding:0 8px\">{}</span>", esc(&el.text)),
    };
    if el.kind.is_container() || matches!(el.kind, Kind::Text | Kind::TextArea | Kind::Banner) {
        style.push_str("align-items:flex-start;padding:8px;");
    }
    let tip = [el.action.as_str(), el.notes.as_str()].iter().filter(|s| !s.is_empty()).map(|s| esc(s)).collect::<Vec<_>>().join(" — ");
    let title = if tip.is_empty() { String::new() } else { format!(" title=\"{tip}\"") };
    match el.link.as_deref() {
        Some(target) => format!("<a class=\"el\" href=\"#{}\" style=\"{style}\"{title}>{inner}</a>\n", esc(target)),
        None => format!("<div class=\"el\" id=\"{}\" style=\"{style}\"{title}>{inner}</div>\n", esc(&el.id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Element, Page};

    fn project() -> Project {
        let mut p = Project::default();
        let mut b = Element::new(Kind::Button, "save".into(), 10.0, 20.0);
        b.text = "Save <now>".into();
        b.link = Some("settings".into());
        b.action = "Saves".into();
        p.pages[0].elements.push(b);
        p.pages[0].elements.push(Element::new(Kind::Card, "card".into(), 0.0, 0.0));
        p.pages.push(Page::new("settings", "Settings"));
        p
    }

    #[test]
    fn spec_lists_the_kit_component_of_each_element() {
        let y = spec_yaml(&project()).unwrap();
        assert!(y.starts_with("# Rusty Mockup specification"));
        assert!(y.contains("kit: rusty_ui::button(ui, .., ButtonKind::Primary)"), "{y}");
        // La spécification se relit comme un projet (les champs ajoutés sont ignorés).
        let back = Project::from_text(&y).unwrap();
        assert_eq!(back, project());
        let j: serde_json::Value = serde_json::from_str(&spec_json(&project()).unwrap()).unwrap();
        assert_eq!(j["pages"][0]["elements"][0]["kit"], "rusty_ui::button(ui, .., ButtonKind::Primary)");
    }

    #[test]
    fn html_is_escaped_linked_and_layered() {
        let h = html(&project(), &|_| None);
        assert!(h.contains("Save &lt;now&gt;") && !h.contains("Save <now>"), "texte échappé");
        assert!(h.contains("href=\"#settings\""), "lien vers la page");
        assert!(h.contains("<section id=\"settings\">"));
        // Le conteneur (carte) est écrit avant le bouton, donc dessous.
        assert!(h.find("id=\"card\"").unwrap() < h.find("Save &lt;now&gt;").unwrap());
        assert!(h.contains("title=\"Saves\""));
    }
}

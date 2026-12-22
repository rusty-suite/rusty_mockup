//! Squelette de code Rust / egui tiré de la maquette : une fonction par page, les
//! éléments dans l'ordre de lecture (haut → bas, gauche → droite), chacun avec l'appel du
//! kit `rusty_ui`, sa clé de langue et, en commentaire, sa position, son action, la page
//! qu'il ouvre et ses remarques. Suivent les textes anglais à mettre dans le fichier de
//! langue `EN_en.default.toml`.
//!
//! C'est un point de départ fidèle à la maquette, à compléter (état, actions) : la mise
//! en page exacte reste décrite par les coordonnées en commentaire.

use crate::model::{Element, Kind, Page, Project};

/// Nom d'identifiant Rust sûr (`a-b c` → `a_b_c`).
fn ident(s: &str) -> String {
    let mut out: String = s.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// Texte dans une chaîne Rust ou TOML.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Clé de langue d'un élément.
fn key(page: &Page, e: &Element) -> String {
    format!("{}.{}", ident(&page.id), ident(&e.id))
}

/// Écart vertical (points) sous lequel deux éléments sont sur la même rangée.
const ROW_TOLERANCE: f32 = 12.0;

/// Éléments dans l'ordre de lecture : rangées (éléments dont le haut est à moins de
/// `ROW_TOLERANCE` du premier de la rangée), puis de gauche à droite dans chaque rangée.
fn reading_order(page: &Page) -> Vec<&Element> {
    let mut by_y: Vec<&Element> = page.elements.iter().collect();
    by_y.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut rows: Vec<Vec<&Element>> = Vec::new();
    for e in by_y {
        match rows.last_mut() {
            Some(row) if e.y - row[0].y <= ROW_TOLERANCE => row.push(e),
            _ => rows.push(vec![e]),
        }
    }
    rows.into_iter()
        .flat_map(|mut row| {
            row.sort_by(|a, b| a.x.total_cmp(&b.x));
            row
        })
        .collect()
}

/// Lignes de code d'un élément (indentées de 4).
fn element_code(page: &Page, e: &Element) -> Vec<String> {
    let k = key(page, e);
    let t = format!("&lang.t({})", quoted(&k));
    let mut out = vec![format!("    // {} `{}` — x {:.0}, y {:.0}, {:.0} × {:.0}", e.kind.name(), e.id, e.x, e.y, e.w, e.h)];
    for (label, v) in [("action", &e.action), ("notes", &e.notes)] {
        if !v.is_empty() {
            out.push(format!("    // {label} : {}", v.replace('\n', " ")));
        }
    }
    let opens = e.link.as_ref().map(|l| format!(" /* ouvre la page `{l}` */")).unwrap_or_default();
    let call = match e.kind {
        Kind::Button => {
            let kind = match e.variant.as_str() {
                "secondary" => "Secondary",
                "link" => "Link",
                "quiet" => "Quiet",
                "destructive" => "Destructive",
                _ => "Primary",
            };
            format!("    if rusty_ui::button(ui, {t}, rusty_ui::ButtonKind::{kind}).clicked() {{{opens}}}")
        }
        Kind::IconButton => format!("    if rusty_ui::icon_button(ui, rusty_ui::icons::phosphor::GEAR, {t}).clicked() {{{opens}}}"),
        Kind::Heading => format!("    ui.label(rusty_ui::Text::{}.rich({t}));", if e.variant == "title" { "Title" } else { "Heading" }),
        Kind::Text => format!("    ui.label(rusty_ui::Text::{}.rich({t}));", match e.variant.as_str() { "caption" => "Caption", "mono" => "Mono", _ => "Body" }),
        Kind::TextField => format!("    ui.add(egui::TextEdit::singleline(&mut state.{}).hint_text({t}));", ident(&e.id)),
        Kind::TextArea => format!("    ui.add(egui::TextEdit::multiline(&mut state.{}).hint_text({t}));", ident(&e.id)),
        Kind::Checkbox => format!("    ui.checkbox(&mut state.{}, {t});", ident(&e.id)),
        Kind::Toggle => format!("    rusty_ui::setting_row(ui, {t}, None, |ui| {{ rusty_ui::slider2(ui, &mut state.{}, \"\"); }});", ident(&e.id)),
        Kind::Slider => format!("    ui.add(egui::Slider::new(&mut state.{}, 0.0..=1.0));", ident(&e.id)),
        Kind::Select => format!("    rusty_ui::select(ui, {}, &mut state.{}, &labels_{});", quoted(&e.id), ident(&e.id), ident(&e.id)),
        Kind::Progress => format!("    rusty_ui::progress_bar(ui, {}, state.{}, {t}, \"\", &[]);", quoted(&e.id), ident(&e.id)),
        Kind::Steps => format!("    rusty_ui::steps_indicator(ui, &steps_{}, state.{});", ident(&e.id), ident(&e.id)),
        Kind::Banner => {
            let tone = match e.variant.as_str() { "success" => "Success", "warning" => "Warning", "error" => "Error", _ => "Info" };
            format!("    rusty_ui::banner(ui, rusty_ui::Tone::{tone}, {t}, None);")
        }
        Kind::Separator => "    ui.separator();".into(),
        Kind::Card => format!("    rusty_ui::card(ui, |ui| {{ ui.label(rusty_ui::Text::Heading.rich({t})); /* contenu */ }});"),
        _ => format!("    // {}", e.kind.kit(&e.variant)),
    };
    out.push(call);
    if !e.items.is_empty() {
        let items: Vec<String> = (0..e.items.len()).map(|i| format!("lang.t(\"{k}_{i}\")")).collect();
        out.push(format!("    // entrées : [{}]", items.join(", ")));
    }
    out
}

/// Squelette Rust complet du projet.
pub fn rust(project: &Project) -> String {
    let mut out = format!(
        "// Squelette d'interface généré par {} {} depuis « {} ».\n// Une fonction par page ; `state` porte les valeurs modifiables, `lang` les textes.\n\n",
        crate::app::APP_NAME,
        crate::app::VERSION,
        project.name
    );
    for page in &project.pages {
        out.push_str(&format!("/// {} ({} × {})", page.title, page.width, page.height));
        for line in page.notes.lines() {
            out.push_str(&format!("\n/// {line}"));
        }
        out.push_str(&format!("\npub fn page_{}(ui: &mut egui::Ui, lang: &rusty_core::Lang, state: &mut State) {{\n", ident(&page.id)));
        for e in reading_order(page) {
            for l in element_code(page, e) {
                out.push_str(&l);
                out.push('\n');
            }
        }
        out.push_str("}\n\n");
    }
    out.push_str("// ── Textes anglais (EN_en.default.toml) ──\n");
    for page in &project.pages {
        out.push_str(&format!("// [{}]\n", ident(&page.id)));
        for e in reading_order(page) {
            if !e.text.is_empty() {
                out.push_str(&format!("// {} = {}\n", ident(&e.id), quoted(&e.text)));
            }
            for (i, item) in e.items.iter().enumerate() {
                out.push_str(&format!("// {}_{i} = {}\n", ident(&e.id), quoted(item)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_follows_reading_order_with_kit_calls_and_texts() {
        let mut p = Project::default();
        let page = &mut p.pages[0];
        let mut save = Element::new(Kind::Button, "save".into(), 300.0, 100.0);
        save.text = "Save \"now\"".into();
        save.link = Some("done".into());
        save.action = "Saves the file".into();
        let mut title = Element::new(Kind::Heading, "title".into(), 20.0, 20.0);
        title.variant = "title".into();
        page.elements = vec![save, title, Element::new(Kind::Select, "lang-choice".into(), 20.0, 104.0)];
        let code = rust(&p);
        let (t, s, c) = (code.find("Text::Title").unwrap(), code.find("rusty_ui::select").unwrap(), code.find("ButtonKind::Primary").unwrap());
        assert!(t < s && s < c, "ordre de lecture : titre, puis rangée y≈100 de gauche à droite");
        assert!(code.contains("pub fn page_main("));
        assert!(code.contains("ouvre la page `done`") && code.contains("// action : Saves the file"));
        assert!(code.contains("state.lang_choice"), "identifiant Rust sûr");
        assert!(code.contains(r#"// save = "Save \"now\"""#), "texte échappé pour le fichier de langue");
        assert!(code.contains("// lang_choice_1 = \"Other choice\""));
    }

    #[test]
    fn identifiers_are_always_valid() {
        assert_eq!(ident("2nd page"), "_2nd_page");
        assert_eq!(ident(""), "_");
        assert_eq!(ident("Main-Window"), "main_window");
    }
}

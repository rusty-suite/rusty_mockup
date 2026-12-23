//! Éditeur de composant en texte : un composant de la bibliothèque s'écrit (ou se corrige)
//! dans le format des fichiers `.rmock` (liste d'éléments en YAML), avec un aperçu rendu
//! comme sur le plan de travail à chaque frappe. Le composant enregistré apparaît dans la
//! palette, rendu tel quel, et se glisse sur la page à sa taille.
//!
//! La fenêtre est dessinée en lecture seule ; l'enregistrement est appliqué ensuite
//! (`show` renvoie l'action), comme le reste de l'interface.

use crate::app::App;
use crate::model::{Element, Kind};
use rusty_ui::{self as ui_kit, tokens as tk, ButtonKind, Text};

/// Composant en cours d'écriture.
#[derive(Clone, Debug, Default)]
pub struct ComponentEditor {
    pub name: String,
    pub text: String,
    /// Nom du composant modifié (None : nouveau) ; s'il est renommé, l'ancien est remplacé.
    pub original: Option<String>,
}

impl ComponentEditor {
    /// Nouveau composant, prérempli avec un exemple (bouton et curseur) à adapter.
    pub fn new_component() -> ComponentEditor {
        let sample = vec![Element::new(Kind::Button, "valider".into(), 0.0, 0.0), Element::new(Kind::Slider, "volume".into(), 0.0, 48.0)];
        ComponentEditor { name: String::new(), text: serde_yaml::to_string(&sample).unwrap_or_default(), original: None }
    }

    /// Composant existant de la bibliothèque, en texte.
    pub fn edit(name: &str, elements: &[Element]) -> ComponentEditor {
        ComponentEditor { name: name.to_string(), text: serde_yaml::to_string(elements).unwrap_or_default(), original: Some(name.to_string()) }
    }

    /// Éléments lus dans le texte, ou l'erreur à afficher.
    pub fn parse(&self) -> Result<Vec<Element>, String> {
        let els: Vec<Element> = serde_yaml::from_str(&self.text).map_err(|e| e.to_string())?;
        if els.is_empty() {
            return Err(String::new());
        }
        Ok(els)
    }
}

/// Ce que demande la fenêtre.
pub enum EditorAction {
    Save { name: String, elements: Vec<Element>, replaces: Option<String> },
    Close,
}

/// Fenêtre de l'éditeur ; `ed` est modifié sur place (nom, texte).
pub fn show(app: &App, ctx: &egui::Context, ed: &mut ComponentEditor) -> Option<EditorAction> {
    let lang = &app.lang;
    let mut act = None;
    let mut open = true;
    let parsed = ed.parse();
    egui::Window::new(lang.t("editor.title")).open(&mut open).collapsible(false).resizable(true).default_size([760.0, 480.0]).show(ctx, |ui| {
        ui.label(Text::Caption.rich(lang.t("editor.help")).color(tk::TEXT_MUTED));
        ui.add_space(tk::SPACE_2);
        ui.horizontal(|ui| {
            ui.label(Text::Label.rich(lang.t("editor.name")));
            ui.add(egui::TextEdit::singleline(&mut ed.name).desired_width(240.0));
        });
        ui.add_space(tk::SPACE_2);
        ui.columns(2, |cols| {
            egui::ScrollArea::vertical().id_salt("editor_text").max_height(360.0).show(&mut cols[0], |ui| {
                ui.add(egui::TextEdit::multiline(&mut ed.text).code_editor().desired_rows(20).desired_width(f32::INFINITY));
            });
            let ui = &mut cols[1];
            ui.label(Text::Overline.rich(lang.t("editor.preview")).color(tk::TEXT_MUTED));
            let size = egui::vec2(ui.available_width(), 320.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter().rect_filled(rect, 4.0, crate::render::Palette::of(&app.doc.project.style).window);
            match &parsed {
                Ok(els) => super::design::draw_group(ui.painter(), rect.shrink(8.0), els, &app.doc.project.style),
                Err(e) if e.is_empty() => {
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, lang.t("editor.empty"), egui::FontId::proportional(13.0), tk::TEXT_MUTED);
                }
                Err(e) => {
                    ui.painter().text(rect.left_top() + egui::vec2(8.0, 8.0), egui::Align2::LEFT_TOP, lang.tf("editor.error", &[("error", e)]), egui::FontId::proportional(12.0), tk::DANGER);
                }
            }
        });
        ui.add_space(tk::SPACE_2);
        ui.horizontal(|ui| {
            let ok = parsed.is_ok() && !ed.name.trim().is_empty();
            if ui.add_enabled(ok, egui::Button::new(lang.t("editor.save"))).clicked() {
                if let Ok(els) = &parsed {
                    act = Some(EditorAction::Save { name: ed.name.trim().to_string(), elements: els.clone(), replaces: ed.original.clone() });
                }
            }
            if ui_kit::button(ui, &lang.t("editor.cancel"), ButtonKind::Quiet).clicked() {
                act = Some(EditorAction::Close);
            }
        });
    });
    if !open {
        act = Some(EditorAction::Close);
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_and_existing_components_round_trip_through_text() {
        let ed = ComponentEditor::new_component();
        let els = ed.parse().expect("l'exemple se relit");
        assert_eq!(els.len(), 2);
        assert_eq!((els[1].kind, els[1].y), (Kind::Slider, 48.0));
        let again = ComponentEditor::edit("Réglage", &els);
        assert_eq!(again.parse().unwrap(), els, "aller-retour sans perte (tailles gardées)");
        let bad = ComponentEditor { text: "- kind: Nope".into(), ..Default::default() };
        assert!(bad.parse().is_err());
        let empty = ComponentEditor { text: "[]".into(), ..Default::default() };
        assert_eq!(empty.parse(), Err(String::new()));
    }
}

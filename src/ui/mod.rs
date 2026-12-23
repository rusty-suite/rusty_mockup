//! Interface : barre d'outils (fichiers, exports, annuler), raccourcis clavier, import
//! d'images et de styles. Les pages sont dans `design`, `style` et `preview`.

pub mod canvas;
pub mod component_editor;
pub mod design;
pub mod online;
pub mod preview;
pub mod props;
pub mod settings;
pub mod style;
pub mod tabs;

use crate::app::{App, Pending};
use crate::model::{Style, STYLE_EXTENSION};
use rusty_ui::{self as ui_kit, icons::phosphor as ph, Tone};
use std::path::Path;

/// Action de la barre d'outils, appliquée après son dessin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileAction {
    New,
    Open,
    Save,
    SaveAs,
    ExportYaml,
    ExportJson,
    ExportHtml,
    ExportRust,
    ImportImage,
    OpenOnline,
    ImportStyle,
    ExportStyle,
    Undo,
    Redo,
}

/// Boutons de la barre d'outils. La barre les place de droite à gauche (comme dans le
/// reste de la suite) : ils sont donc ajoutés dans l'ordre inverse de lecture.
pub fn file_toolbar(app: &App, ui: &mut egui::Ui) -> Option<FileAction> {
    let l = &app.lang;
    let mut act = None;
    ui.menu_button(rusty_ui::Text::Label.rich(format!("{} {}", ph::EXPORT, l.t("export.menu"))), |ui| {
        for (key, a) in [
            ("export.yaml", FileAction::ExportYaml),
            ("export.json", FileAction::ExportJson),
            ("export.html", FileAction::ExportHtml),
            ("export.rust", FileAction::ExportRust),
            ("export.save_as", FileAction::SaveAs),
            ("export.style_import", FileAction::ImportStyle),
            ("export.style_export", FileAction::ExportStyle),
        ] {
            if ui.button(l.t(key)).clicked() {
                act = Some(a);
                ui.close_menu();
            }
        }
    });
    let mut b = |ui: &mut egui::Ui, icon: &str, key: &str, a: FileAction| {
        if ui_kit::icon_button(ui, icon, &l.t(key)).clicked() {
            act = Some(a);
        }
    };
    b(ui, ph::IMAGE, "file.import_image", FileAction::ImportImage);
    b(ui, ph::GITHUB_LOGO, "file.open_online", FileAction::OpenOnline);
    ui.add_enabled_ui(app.doc.can_redo(), |ui| b(ui, ph::ARROW_CLOCKWISE, "file.redo", FileAction::Redo));
    ui.add_enabled_ui(app.doc.can_undo(), |ui| b(ui, ph::ARROW_COUNTER_CLOCKWISE, "file.undo", FileAction::Undo));
    b(ui, ph::FLOPPY_DISK, "file.save", FileAction::Save);
    b(ui, ph::FOLDER_OPEN, "file.open", FileAction::Open);
    b(ui, ph::FILE_PLUS, "file.new", FileAction::New);
    act
}

pub fn run_file_action(app: &mut App, _ctx: &egui::Context, a: FileAction) {
    match a {
        FileAction::New => app.request(Pending::New),
        FileAction::Open => app.request(Pending::Browse),
        FileAction::Save => {
            app.save(false);
        }
        FileAction::SaveAs => {
            app.save(true);
        }
        FileAction::Undo => app.doc.undo(),
        FileAction::Redo => app.doc.redo(),
        FileAction::ImportImage => {
            let filter = app.lang.t("file.images");
            if let Some(files) = app.file_dialog().add_filter(filter, &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).pick_files() {
                for f in files {
                    import_image_file(app, &f);
                }
            }
        }
        FileAction::ImportStyle => import_style(app),
        FileAction::OpenOnline => app.github.open = true,
        FileAction::ExportStyle => {
            let text = app.doc.project.style.to_yaml();
            let name = format!("{}.{STYLE_EXTENSION}", app.doc.project.style.name);
            write_export(app, text, &name, STYLE_EXTENSION);
        }
        FileAction::ExportYaml => {
            let text = crate::export::spec_yaml(&app.doc.project);
            let name = format!("{}.spec.yaml", app.doc.project.name);
            write_export(app, text, &name, "yaml");
        }
        FileAction::ExportJson => {
            let text = crate::export::spec_json(&app.doc.project);
            let name = format!("{}.spec.json", app.doc.project.name);
            write_export(app, text, &name, "json");
        }
        FileAction::ExportRust => {
            let text = Ok(crate::codegen::rust(&app.doc.project));
            let name = format!("{}_ui.rs", app.doc.project.name.to_lowercase().replace(' ', "_"));
            write_export(app, text, &name, "rs");
        }
        FileAction::ExportHtml => {
            let doc = &app.doc;
            let text = Ok(crate::export::html(&doc.project, &|id| doc.image(id)));
            let name = format!("{}.html", app.doc.project.name);
            write_export(app, text, &name, "html");
        }
    }
}

/// Enregistre un texte exporté à l'endroit choisi.
fn write_export(app: &mut App, text: Result<String, String>, name: &str, ext: &str) {
    let text = match text {
        Ok(t) => t,
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("file.save_failed"), e);
            return;
        }
    };
    let Some(path) = app.file_dialog().add_filter(ext.to_uppercase(), &[ext]).set_file_name(name).save_file() else { return };
    match std::fs::write(&path, text) {
        Ok(()) => {
            app.remember_dir(&path);
            app.toasts.push(Tone::Success, app.lang.t("export.done"), path.display().to_string());
        }
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("file.save_failed"), e.to_string());
        }
    }
}

/// Image ajoutée au projet ; posée sur la page si le plan de travail est affiché.
pub fn import_image_file(app: &mut App, path: &Path) {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "image.png".into());
    let r = std::fs::read(path).map_err(|e| e.to_string()).and_then(|bytes| app.doc.add_image(&name, bytes));
    match r {
        Ok(id) => {
            app.remember_dir(path);
            let (w, h) = app.doc.project.asset(&id).map_or((160, 120), |a| (a.width, a.height));
            // Image posée à sa taille, réduite si elle dépasse la moitié de la page.
            let page = &app.doc.project.pages[app.page.min(app.doc.project.pages.len() - 1)];
            let k = (page.width * 0.5 / w.max(1) as f32).min(page.height * 0.5 / h.max(1) as f32).min(1.0);
            let el_id = page.new_id(crate::model::Kind::Image);
            let mut el = crate::model::Element::new(crate::model::Kind::Image, el_id, 40.0, 40.0);
            el.w = (w as f32 * k).round().max(8.0);
            el.h = (h as f32 * k).round().max(8.0);
            el.image = Some(id);
            el.text.clear();
            canvas::add_element(app, el);
        }
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("file.import_failed"), e);
        }
    }
}

fn import_style(app: &mut App) {
    let filter = app.lang.t("export.style_files");
    let Some(path) = app.file_dialog().add_filter(filter, &[STYLE_EXTENSION, "yaml", "yml"]).pick_file() else { return };
    let r = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Style::from_text(&t));
    match r {
        Ok(s) => {
            app.remember_dir(&path);
            app.doc.set_style(s);
            app.toasts.push(Tone::Success, app.lang.t("export.style_imported"), String::new());
        }
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("file.import_failed"), e);
        }
    }
}

/// Raccourcis généraux (ceux du plan de travail sont dans `canvas`).
pub fn shortcuts(app: &mut App, ctx: &egui::Context) {
    // Pas de raccourci pendant la saisie d'un texte.
    if ctx.wants_keyboard_input() {
        return;
    }
    let (save, open, new, undo, redo) = ctx.input_mut(|i| {
        let m = egui::Modifiers::COMMAND;
        (
            i.consume_key(m, egui::Key::S),
            i.consume_key(m, egui::Key::O),
            i.consume_key(m, egui::Key::N),
            i.consume_key(m, egui::Key::Z),
            i.consume_key(m, egui::Key::Y) || i.consume_key(m | egui::Modifiers::SHIFT, egui::Key::Z),
        )
    });
    if save {
        app.save(false);
    }
    if open {
        app.request(Pending::Browse);
    }
    if new {
        app.request(Pending::New);
    }
    if undo {
        app.doc.undo();
    }
    if redo {
        app.doc.redo();
    }
}

/// Champ de couleur `#rrggbb` avec pastille de choix.
pub fn color_field(ui: &mut egui::Ui, value: &mut String) -> bool {
    let mut changed = false;
    let mut c = crate::model::parse_hex(value).unwrap_or(egui::Color32::GRAY);
    if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::Opaque).changed() {
        *value = crate::model::hex(c);
        changed = true;
    }
    if ui.add(egui::TextEdit::singleline(value).desired_width(72.0)).changed() {
        changed = true;
    }
    changed
}

#[cfg(test)]
mod simulated;

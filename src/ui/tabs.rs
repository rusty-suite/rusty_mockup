//! Barre d'onglets des pages, comme dans un navigateur : un onglet par page, rangés dans
//! des groupes nommés et colorés qu'un clic replie ou déplie. Clic droit sur un onglet :
//! dupliquer, déplacer, ranger dans un groupe, supprimer ; sur un groupe : renommer,
//! couleur, dissoudre. La barre est dessinée en lecture seule ; l'action choisie est
//! appliquée ensuite (`apply`).
//!
//! Par défaut la barre tient sur UNE ligne (défilement horizontal, onglet affiché toujours
//! visible) avec un menu « tous les onglets » à droite : sur un petit écran, une barre sur
//! plusieurs lignes mangeait la place du plan de travail. L'affichage sur plusieurs lignes
//! reste un choix de ce menu (réglage `tabs_wrap`).

use crate::app::App;
use crate::model::{parse_hex, Page, GROUP_COLORS};
use rusty_ui::{icons::phosphor as ph, tokens as tk, Text};

/// Action demandée dans la barre.
#[derive(Clone, Debug, PartialEq)]
pub enum TabAction {
    Select(usize),
    Add { framed: bool },
    Duplicate(usize),
    Delete(usize),
    Move(usize, i32),
    /// Ranger la page dans un groupe (nom ; vide = hors groupe).
    SetGroup(usize, String),
    /// Nouveau groupe contenant la page.
    NewGroup(usize),
    ToggleGroup(usize),
    RenameGroup(usize, String),
    ColorGroup(usize, String),
    Ungroup(usize),
    /// Barre sur une ligne ou sur plusieurs lignes (réglage gardé).
    ToggleWrap,
}

/// Dessine la barre ; `current` : page affichée. Renvoie l'action demandée.
pub fn bar(app: &App, ui: &mut egui::Ui, current: usize, editable: bool) -> Option<TabAction> {
    let mut act = None;
    if app.settings.tabs_wrap {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            tabs(app, ui, current, editable, false, &mut act);
            add_button(app, ui, editable, &mut act);
            all_tabs_menu(app, ui, current, &mut act);
        });
        return act;
    }
    // Une ligne : les onglets défilent, les boutons « + » et « tous les onglets » restent
    // fixes à droite. L'onglet affiché n'est ramené en vue que quand il change, pour ne pas
    // bloquer le défilement fait à la main.
    let seen_id = ui.id().with(("tabs_seen", editable));
    let changed = ui.data(|d| d.get_temp::<usize>(seen_id)) != Some(current);
    ui.data_mut(|d| d.insert_temp(seen_id, current));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let buttons = if editable { 64.0 } else { 34.0 };
        let width = (ui.available_width() - buttons).max(80.0);
        egui::ScrollArea::horizontal()
            .id_salt(("tabs_row", editable))
            .max_width(width)
            .auto_shrink([true, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    tabs(app, ui, current, editable, changed, &mut act);
                });
            });
        add_button(app, ui, editable, &mut act);
        all_tabs_menu(app, ui, current, &mut act);
    });
    act
}

/// Groupes et onglets ; `reveal` : ramener l'onglet affiché en vue.
fn tabs(app: &App, ui: &mut egui::Ui, current: usize, editable: bool, reveal: bool, act: &mut Option<TabAction>) {
    let lang = &app.lang;
    let project = &app.doc.project;
    {
        for (group, pages) in project.tabs() {
            if let Some(g) = group {
                let grp = &project.groups[g];
                let color = parse_hex(&grp.color).unwrap_or(tk::ACCENT_TEAL);
                let label = if grp.collapsed { format!("{} ({})", grp.name, pages.len()) } else { grp.name.clone() };
                let chip = egui::Button::new(Text::LabelStrong.rich(label).color(tk::BG_WINDOW)).fill(color).corner_radius(10.0);
                let r = ui.add(chip).on_hover_text(lang.t("tabs.group_toggle"));
                if r.clicked() {
                    *act = Some(TabAction::ToggleGroup(g));
                }
                if editable {
                    r.context_menu(|ui| group_menu(app, ui, g, act));
                }
                if grp.collapsed {
                    // Groupe replié : la page affichée reste visible si elle en fait partie.
                    if let Some(&i) = pages.iter().find(|&&i| i == current) {
                        tab(app, ui, i, current, Some(color), editable, reveal, act);
                    }
                    continue;
                }
                for &i in &pages {
                    tab(app, ui, i, current, Some(color), editable, reveal, act);
                }
            } else {
                for &i in &pages {
                    tab(app, ui, i, current, None, editable, reveal, act);
                }
            }
        }
    }
}

/// « + » : nouvelle page (clic droit : page ou fenêtre).
fn add_button(app: &App, ui: &mut egui::Ui, editable: bool, act: &mut Option<TabAction>) {
    if !editable {
        return;
    }
    let lang = &app.lang;
    let r = ui.add(egui::Button::new(Text::Label.rich(ph::PLUS)).frame(false)).on_hover_text(lang.t("design.page_add"));
    if r.clicked() {
        *act = Some(TabAction::Add { framed: false });
    }
    r.context_menu(|ui| {
        if ui.button(lang.t("design.page_add")).clicked() {
            *act = Some(TabAction::Add { framed: false });
            ui.close_menu();
        }
        if ui.button(lang.t("design.page_add_window")).clicked() {
            *act = Some(TabAction::Add { framed: true });
            ui.close_menu();
        }
    });
}

/// Menu « tous les onglets » : chaque page par groupe (même repliés), et le choix de la
/// barre sur une ou plusieurs lignes.
fn all_tabs_menu(app: &App, ui: &mut egui::Ui, current: usize, act: &mut Option<TabAction>) {
    let lang = &app.lang;
    let project = &app.doc.project;
    let label = format!("{} {}", ph::CARET_DOWN, project.pages.len());
    ui.menu_button(Text::Label.rich(label), |ui| {
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            for (group, pages) in project.tabs() {
                if let Some(g) = group {
                    let grp = &project.groups[g];
                    let color = parse_hex(&grp.color).unwrap_or(tk::ACCENT_TEAL);
                    ui.label(Text::LabelStrong.rich(&grp.name).color(color));
                }
                for &i in &pages {
                    if ui.selectable_label(i == current, Text::Label.rich(&project.pages[i].title)).clicked() {
                        *act = Some(TabAction::Select(i));
                        ui.close_menu();
                    }
                }
            }
        });
        ui.separator();
        let mut wrap = app.settings.tabs_wrap;
        if ui.checkbox(&mut wrap, lang.t("tabs.wrap")).clicked() {
            *act = Some(TabAction::ToggleWrap);
            ui.close_menu();
        }
    })
    .response
    .on_hover_text(lang.t("tabs.all"));
}

/// Un onglet : titre, trait de la couleur du groupe, menu au clic droit.
#[allow(clippy::too_many_arguments)]
fn tab(app: &App, ui: &mut egui::Ui, i: usize, current: usize, color: Option<egui::Color32>, editable: bool, reveal: bool, act: &mut Option<TabAction>) {
    let page: &Page = &app.doc.project.pages[i];
    let selected = i == current;
    let r = ui.selectable_label(selected, Text::Label.rich(&page.title)).on_hover_text(format!("{} · {} × {}", page.id, page.width, page.height));
    if let Some(c) = color {
        let rect = r.rect;
        ui.painter().line_segment([rect.left_bottom() + egui::vec2(3.0, 0.0), rect.right_bottom() - egui::vec2(3.0, 0.0)], egui::Stroke::new(if selected { 3.0 } else { 2.0 }, c));
    }
    if selected && reveal {
        r.scroll_to_me(Some(egui::Align::Center));
    }
    if r.clicked() {
        *act = Some(TabAction::Select(i));
    }
    if editable {
        r.context_menu(|ui| tab_menu(app, ui, i, act));
    }
}

fn tab_menu(app: &App, ui: &mut egui::Ui, i: usize, act: &mut Option<TabAction>) {
    let lang = &app.lang;
    let project = &app.doc.project;
    let n = project.pages.len();
    let mut pick = |ui: &mut egui::Ui, label: String, a: TabAction| {
        if ui.button(label).clicked() {
            *act = Some(a);
            ui.close_menu();
        }
    };
    pick(ui, lang.t("design.page_duplicate"), TabAction::Duplicate(i));
    if i > 0 {
        pick(ui, lang.t("tabs.move_left"), TabAction::Move(i, -1));
    }
    if i + 1 < n {
        pick(ui, lang.t("tabs.move_right"), TabAction::Move(i, 1));
    }
    ui.menu_button(lang.t("tabs.to_group"), |ui| {
        for g in &project.groups {
            if g.name != project.pages[i].group {
                pick(ui, g.name.clone(), TabAction::SetGroup(i, g.name.clone()));
            }
        }
        if !project.pages[i].group.is_empty() {
            pick(ui, lang.t("tabs.no_group"), TabAction::SetGroup(i, String::new()));
        }
        pick(ui, lang.t("tabs.new_group"), TabAction::NewGroup(i));
    });
    if n > 1 {
        ui.separator();
        pick(ui, lang.t("design.page_delete"), TabAction::Delete(i));
    }
}

fn group_menu(app: &App, ui: &mut egui::Ui, g: usize, act: &mut Option<TabAction>) {
    let lang = &app.lang;
    let grp = &app.doc.project.groups[g];
    let id = ui.id().with(("group_name", g));
    let mut name: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| grp.name.clone());
    ui.horizontal(|ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut name).desired_width(140.0));
        if (r.lost_focus() || ui.button(lang.t("tabs.rename")).clicked()) && !name.trim().is_empty() && name != grp.name {
            *act = Some(TabAction::RenameGroup(g, name.trim().to_string()));
        }
    });
    ui.data_mut(|d| d.insert_temp(id, name));
    ui.horizontal(|ui| {
        for c in GROUP_COLORS {
            let col = parse_hex(c).unwrap_or(tk::ACCENT_TEAL);
            let (rect, r) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
            ui.painter().circle_filled(rect.center(), 8.0, col);
            if grp.color == c {
                ui.painter().circle_stroke(rect.center(), 9.5, egui::Stroke::new(1.5, tk::TEXT_PRIMARY));
            }
            if r.clicked() {
                *act = Some(TabAction::ColorGroup(g, c.to_string()));
            }
        }
    });
    if ui.button(lang.t("tabs.ungroup")).clicked() {
        *act = Some(TabAction::Ungroup(g));
        ui.close_menu();
    }
}

/// Applique l'action ; renvoie la page à afficher ensuite.
pub fn apply(app: &mut App, a: TabAction, current: usize) -> usize {
    let n = app.doc.project.pages.len();
    match a {
        TabAction::Select(i) => return i.min(n - 1),
        TabAction::ToggleWrap => {
            app.settings.tabs_wrap = !app.settings.tabs_wrap;
            app.save_settings();
            return current;
        }
        TabAction::ToggleGroup(g) => {
            // Repli : simple préférence d'affichage, gardée dans le projet sans étape
            // d'annulation.
            if let Some(grp) = app.doc.project.groups.get_mut(g) {
                grp.collapsed = !grp.collapsed;
                app.doc.touched();
            }
            return current;
        }
        _ => {}
    }
    app.doc.checkpoint();
    let p = &mut app.doc.project;
    match a {
        TabAction::Add { framed } => {
            let id = p.new_page_id();
            let title = app.lang.tf("design.page_title", &[("n", &(p.pages.len() + 1).to_string())]);
            let mut page = Page::new(&id, &title);
            if let Some(cur) = p.pages.get(current) {
                (page.width, page.height, page.group) = (cur.width, cur.height, cur.group.clone());
            }
            if framed {
                page.add_window_frame();
            }
            p.pages.push(page);
            p.pages.len() - 1
        }
        TabAction::Duplicate(i) => {
            let mut copy = p.pages[i].clone();
            copy.id = p.new_page_id();
            copy.title = format!("{} (2)", copy.title);
            p.pages.insert(i + 1, copy);
            i + 1
        }
        TabAction::Delete(i) if n > 1 => {
            let id = p.pages.remove(i).id;
            // Les liens vers la page supprimée disparaissent avec elle.
            for e in p.pages.iter_mut().flat_map(|pg| pg.elements.iter_mut()) {
                if e.link.as_deref() == Some(id.as_str()) {
                    e.link = None;
                }
            }
            i.saturating_sub(1).min(p.pages.len() - 1)
        }
        TabAction::Move(i, d) => {
            let j = (i as i32 + d).clamp(0, n as i32 - 1) as usize;
            p.pages.swap(i, j);
            if current == i { j } else if current == j { i } else { current }
        }
        TabAction::SetGroup(i, name) => {
            p.pages[i].group = name;
            current
        }
        TabAction::NewGroup(i) => {
            let name = (1..).map(|k| app.lang.tf("tabs.group_name", &[("n", &k.to_string())])).find(|nm| !p.groups.iter().any(|g| &g.name == nm)).expect("nom libre");
            p.ensure_group(&name);
            p.pages[i].group = name;
            current
        }
        TabAction::RenameGroup(g, name) => {
            if !p.groups.iter().any(|x| x.name == name) {
                let old = std::mem::replace(&mut p.groups[g].name, name.clone());
                for pg in p.pages.iter_mut().filter(|pg| pg.group == old) {
                    pg.group = name.clone();
                }
            }
            current
        }
        TabAction::ColorGroup(g, c) => {
            p.groups[g].color = c;
            current
        }
        TabAction::Ungroup(g) => {
            p.ungroup(g);
            current
        }
        _ => current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_choice_is_a_saved_setting_not_a_project_change() {
        let ctx = egui::Context::default();
        let mut app = App::for_tests(&ctx, std::env::temp_dir().join(format!("rusty_mockup_wrap_{}", std::process::id())));
        assert!(!app.settings.tabs_wrap, "une ligne par défaut (petits écrans)");
        let undo = app.doc.can_undo();
        assert_eq!(apply(&mut app, TabAction::ToggleWrap, 0), 0);
        assert!(app.settings.tabs_wrap);
        assert_eq!(app.doc.can_undo(), undo, "pas d'étape d'annulation pour un réglage d'affichage");
        apply(&mut app, TabAction::ToggleWrap, 0);
        assert!(!app.settings.tabs_wrap);
    }

    #[test]
    fn tab_actions_keep_pages_links_and_groups_consistent() {
        let ctx = egui::Context::default();
        let mut app = App::for_tests(&ctx, std::env::temp_dir().join(format!("rusty_mockup_tabs_{}", std::process::id())));
        let mut cur = apply(&mut app, TabAction::Add { framed: true }, 0);
        assert_eq!((cur, app.doc.project.pages.len()), (1, 2));
        assert_eq!(app.doc.project.pages[1].elements.len(), 4, "cadre de fenêtre");
        // Lien de la page 0 vers la page 1, puis page 1 supprimée : plus de lien orphelin.
        let target = app.doc.project.pages[1].id.clone();
        let mut b = crate::model::Element::new(crate::model::Kind::Button, "go".into(), 0.0, 0.0);
        b.link = Some(target);
        app.doc.project.pages[0].elements.push(b);
        cur = apply(&mut app, TabAction::NewGroup(1), cur);
        assert_eq!(app.doc.project.pages[1].group, app.doc.project.groups[0].name);
        cur = apply(&mut app, TabAction::RenameGroup(0, "Dialogs".into()), cur);
        assert_eq!(app.doc.project.pages[1].group, "Dialogs", "les pages suivent le nouveau nom");
        cur = apply(&mut app, TabAction::Move(1, -1), cur);
        assert_eq!((cur, app.doc.project.pages[0].group.as_str()), (0, "Dialogs"), "la page affichée suit l'onglet déplacé");
        cur = apply(&mut app, TabAction::Delete(0), cur);
        assert_eq!(app.doc.project.pages.len(), 1);
        assert!(app.doc.project.pages[0].elements[0].link.is_none());
        assert_eq!(cur, 0);
        app.doc.undo();
        assert_eq!(app.doc.project.pages.len(), 2, "suppression annulable");
    }
}

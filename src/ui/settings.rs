//! Fenêtre des paramètres (rouage de l'en-tête) : réglages généraux et « À propos ».

use crate::app::{App, LICENSE, REPOSITORY};
use rusty_ui::{self as ui_kit, tokens as tk, ButtonKind, Text, Tone};

fn info_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(Text::Label.rich(label).color(tk::TEXT_SECONDARY));
    ui.label(Text::Body.rich(value).color(tk::TEXT_PRIMARY));
    ui.end_row();
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.show_settings {
        return;
    }
    let title = app.lang.t("settings.title");
    let info = app.app_info();
    let mut open = true;
    let mut check_updates = app.settings.common.check_updates;
    let lang = app.lang.clone();
    let (checking, mut check_now) = (app.checking_update(), false);
    let (mut snap, mut grid) = (app.settings.snap, app.settings.grid);
    let (mut open_with, mut verb) = (crate::explorer::file_type(&lang).is_registered(), crate::explorer::open_verb(&lang).is_registered());
    let (open_with_before, verb_before) = (open_with, verb);
    let mut make_default = false;
    let (mut agent_on, mut agent_port) = (app.settings.ai_connector, app.settings.ai_port);
    let agent_info = app.agent.as_ref().map(|(s, _)| (s.url(), s.token().to_string(), s.calls()));
    let agent_log = app.agent_log.clone();
    let mut agent_action = None;
    ui_kit::dialog(
        ctx,
        "settings",
        ui_kit::icons::GEAR,
        &title,
        &mut open,
        |ui| {
            ui.spacing_mut().item_spacing.y = tk::SPACE_3;
            ui_kit::setting_row(ui, &lang.t("settings.check_updates"), Some(&lang.t("settings.check_updates_help")), |ui| {
                let text = lang.t(if check_updates { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut check_updates, &text);
            });
            ui.add_enabled_ui(!checking, |ui| {
                if ui_kit::button_icon(ui, ui_kit::icons::UPDATE, &lang.t("kit.update_check_now"), ui_kit::ButtonKind::Secondary).clicked() {
                    check_now = true;
                }
            });
            ui_kit::setting_row(ui, &lang.t("design.snap"), Some(&lang.t("settings.snap_help")), |ui| {
                let text = lang.t(if snap { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut snap, &text);
            });
            ui_kit::setting_row(ui, &lang.t("settings.grid"), None, |ui| {
                ui.add(egui::DragValue::new(&mut grid).range(1.0..=64.0).suffix(" pt"));
            });
            ui.separator();
            agent_section(ui, &lang, &mut agent_on, &mut agent_port, agent_info.as_ref(), &agent_log, &mut agent_action);
            ui.separator();
            ui.label(Text::Heading.rich(lang.t("explorer.title")).color(tk::TEXT_PRIMARY));
            ui_kit::setting_row(ui, &lang.t("explorer.open_with"), Some(&lang.t("explorer.open_with_help")), |ui| {
                let text = lang.t(if open_with { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut open_with, &text);
            });
            ui_kit::setting_row(ui, &lang.t("explorer.verb"), Some(&lang.t("explorer.verb_help")), |ui| {
                let text = lang.t(if verb { "settings.on" } else { "settings.off" });
                ui_kit::slider2(ui, &mut verb, &text);
            });
            if ui_kit::button(ui, &lang.t("explorer.make_default"), ButtonKind::Secondary).on_hover_text(lang.t("explorer.make_default_help")).clicked() {
                make_default = true;
            }
            ui.separator();
            ui.label(Text::Heading.rich(lang.t("settings.about")).color(tk::TEXT_PRIMARY));
            ui.label(Text::BodyStrong.rich(&info.name).color(tk::TEXT_PRIMARY));
            ui.label(Text::Body.rich(&info.description).color(tk::TEXT_SECONDARY));
            egui::Grid::new("about_grid").num_columns(2).spacing([tk::SPACE_4, tk::SPACE_1]).show(ui, |ui| {
                info_row(ui, &lang.t("settings.version"), &info.version);
                info_row(ui, &lang.t("settings.license"), LICENSE);
                info_row(ui, &lang.t("settings.repository"), REPOSITORY);
                info_row(ui, &lang.t("settings.format"), &format!(".{} (YAML), .{}", crate::model::EXTENSION, crate::model::STYLE_EXTENSION));
            });
        },
        |_| {},
    );
    if check_updates != app.settings.common.check_updates || snap != app.settings.snap || grid != app.settings.grid {
        app.settings.common.check_updates = check_updates;
        app.settings.snap = snap;
        app.settings.grid = grid;
        app.save_settings();
    }
    if check_now {
        app.start_update_check(true);
    }
    if agent_on != app.settings.ai_connector || agent_port != app.settings.ai_port {
        app.settings.ai_connector = agent_on;
        app.settings.ai_port = agent_port;
        app.save_settings();
        if agent_on {
            app.start_agent(ctx);
        } else {
            app.stop_agent();
        }
    }
    match agent_action {
        Some(AgentAction::Copy(text)) => {
            ctx.copy_text(text);
            app.toasts.push(Tone::Success, lang.t("agent.copied"), String::new());
        }
        Some(AgentAction::NewToken) => match app.new_agent_token() {
            Ok(_) => {
                app.start_agent(ctx);
                app.toasts.push(Tone::Success, lang.t("agent.token_renewed"), lang.t("agent.token_renewed_text"));
            }
            Err(e) => {
                app.toasts.push(Tone::Error, lang.t("agent.start_failed"), e);
            }
        },
        None => {}
    }
    if open_with != open_with_before {
        report(app, crate::explorer::set_open_with(&lang, open_with));
    }
    if verb != verb_before {
        report(app, crate::explorer::set_verb(&lang, verb));
    }
    if make_default {
        request_default(app);
    }
    app.show_settings = open;
}

/// Action demandée dans la section du connecteur IA.
enum AgentAction {
    Copy(String),
    NewToken,
}

/// Connecteur IA : marche/arrêt, port, adresse et jeton à donner à l'agent, activité.
fn agent_section(ui: &mut egui::Ui, lang: &crate::lang::Lang, on: &mut bool, port: &mut u16, info: Option<&(String, String, u64)>, log: &[String], action: &mut Option<AgentAction>) {
    ui.label(Text::Heading.rich(lang.t("agent.title")).color(tk::TEXT_PRIMARY));
    ui.add(egui::Label::new(Text::Caption.rich(lang.t("agent.intro")).color(tk::TEXT_SECONDARY)).wrap());
    ui_kit::setting_row(ui, &lang.t("agent.enable"), Some(&lang.t("agent.enable_help")), |ui| {
        let text = lang.t(if *on { "settings.on" } else { "settings.off" });
        ui_kit::slider2(ui, on, &text);
    });
    ui_kit::setting_row(ui, &lang.t("agent.port"), None, |ui| {
        ui.add(egui::DragValue::new(port).range(1024..=65535));
    });
    if let Some((url, token, calls)) = info {
        ui.horizontal(|ui| {
            ui.label(Text::Caption.rich(lang.tf("agent.running", &[("url", url), ("calls", &calls.to_string())])).color(tk::SUCCESS));
        });
        ui.horizontal_wrapped(|ui| {
            if ui_kit::button(ui, &lang.t("agent.copy_token"), ButtonKind::Secondary).clicked() {
                *action = Some(AgentAction::Copy(token.clone()));
            }
            // Commande toute prête pour Claude Code (le jeton reste dans le presse-papiers).
            let cmd = format!("claude mcp add --transport http rusty-mockup {url} --header \"Authorization: Bearer {token}\"");
            if ui_kit::button(ui, &lang.t("agent.copy_command"), ButtonKind::Secondary).on_hover_text(lang.t("agent.copy_command_tip")).clicked() {
                *action = Some(AgentAction::Copy(cmd));
            }
            if ui_kit::button(ui, &lang.t("agent.new_token"), ButtonKind::Quiet).on_hover_text(lang.t("agent.new_token_tip")).clicked() {
                *action = Some(AgentAction::NewToken);
            }
        });
        ui.add(egui::Label::new(Text::Caption.rich(lang.t("agent.voice")).color(tk::TEXT_MUTED)).wrap());
        if !log.is_empty() {
            ui.label(Text::Label.rich(lang.t("agent.log")).color(tk::TEXT_SECONDARY));
            for l in log.iter().rev().take(8) {
                ui.label(Text::Caption.rich(l).color(tk::TEXT_MUTED));
            }
        }
    }
}

fn report(app: &mut App, r: Result<(), String>) {
    match r {
        Ok(()) => {
            app.toasts.push(Tone::Success, app.lang.t("explorer.saved"), String::new());
        }
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("explorer.failed"), e);
        }
    }
}

fn request_default(app: &mut App) {
    match crate::explorer::request_default(&app.lang) {
        Ok(rusty_core::shell::DefaultRequest::SettingsOpened) => {
            app.toasts.push(Tone::Info, app.lang.t("explorer.settings_opened"), app.lang.t("explorer.settings_opened_text"));
        }
        Ok(rusty_core::shell::DefaultRequest::Done) => {
            app.toasts.push(Tone::Success, app.lang.t("explorer.default_done"), String::new());
        }
        Err(e) => {
            app.toasts.push(Tone::Error, app.lang.t("explorer.failed"), e);
        }
    }
}

/// Une seule fois, au premier lancement de la version installée : proposer d'ouvrir les
/// maquettes et les styles avec Rusty Mockup. Chaque choix dit ce qu'il fait ; « Plus
/// tard » repose la question au prochain lancement. Rien n'est inscrit sans réponse ;
/// jamais pendant le développement.
pub fn explorer_question(app: &mut App, ctx: &egui::Context) {
    if app.settings.explorer_asked || app.explorer_later || cfg!(debug_assertions) {
        return;
    }
    let (open, choice) = question_dialog(app, ctx);
    let lang = app.lang.clone();
    match choice {
        Choice::OpenWith => {
            let r = crate::explorer::set_open_with(&lang, true).and(crate::explorer::set_verb(&lang, true));
            report(app, r);
        }
        Choice::Default => {
            let _ = crate::explorer::set_verb(&lang, true);
            request_default(app);
        }
        Choice::Later => app.explorer_later = true,
        Choice::Nothing | Choice::None => {}
    }
    if !open && choice == Choice::None {
        app.explorer_later = true;
    }
    if matches!(choice, Choice::OpenWith | Choice::Default | Choice::Nothing) {
        app.settings.explorer_asked = true;
        app.save_settings();
    }
}

/// Dessine la question ; renvoie (fenêtre encore ouverte, choix fait).
fn question_dialog(app: &App, ctx: &egui::Context) -> (bool, Choice) {
    let lang = app.lang.clone();
    let (mut open, mut choice, mut later) = (true, Choice::None, false);
    ui_kit::dialog(
        ctx,
        "explorer_question",
        ui_kit::icons::phosphor::LAYOUT,
        &lang.t("explorer.question_title"),
        &mut open,
        |ui| {
            ui.set_max_width(520.0);
            ui.add(egui::Label::new(Text::Body.rich(lang.t("explorer.question_text")).color(tk::TEXT_SECONDARY)).wrap());
            ui.add_space(tk::SPACE_2);
            let options = [
                (Choice::OpenWith, ui_kit::icons::phosphor::LIST_PLUS, "explorer.choice_open_with", "explorer.choice_open_with_help", ButtonKind::Primary),
                (Choice::Default, ui_kit::icons::phosphor::CURSOR_CLICK, "explorer.choice_default", "explorer.choice_default_help", ButtonKind::Secondary),
                (Choice::Nothing, ui_kit::icons::phosphor::PROHIBIT, "explorer.choice_nothing", "explorer.choice_nothing_help", ButtonKind::Secondary),
            ];
            for (c, icon, label, help, kind) in options {
                ui_kit::card(ui, |ui| {
                    if ui_kit::button_icon(ui, icon, &lang.t(label), kind).clicked() {
                        choice = c;
                    }
                    ui.add(egui::Label::new(Text::Caption.rich(lang.t(help)).color(tk::TEXT_SECONDARY)).wrap());
                });
            }
        },
        |ui| {
            later = ui_kit::button(ui, &lang.t("explorer.question_later"), ButtonKind::Quiet).clicked();
        },
    );
    if later {
        choice = Choice::Later;
    }
    (open, choice)
}

/// Réponse à la question de l'explorateur.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    None,
    OpenWith,
    Default,
    Nothing,
    Later,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_question_waits_for_a_choice() {
        let ctx = egui::Context::default();
        let app = App::for_tests(&ctx, std::env::temp_dir().join(format!("rusty_mockup_q_{}", std::process::id())));
        for _ in 0..3 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                let (open, choice) = question_dialog(&app, ctx);
                assert!(open && choice == Choice::None, "aucun choix sans clic");
            });
        }
    }
}

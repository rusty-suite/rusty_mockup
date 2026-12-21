//! Le concepteur dans une fenêtre simulée (aucun écran) : chaque geste est fait à la
//! souris ou au clavier, avec le bon effet sur le projet, sans plantage.

use crate::app::{App, Pending};
use crate::model::{Element, Kind};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};

fn input(events: Vec<Event>) -> RawInput {
    RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1360.0, 800.0))), events, ..Default::default() }
}

fn frame(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
    let _ = ctx.run(input(events), |ctx| super::design::show(app, ctx));
}

fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() }
}

fn click(ctx: &egui::Context, app: &mut App, p: Pos2) {
    frame(ctx, app, vec![Event::PointerMoved(p)]);
    frame(ctx, app, vec![press(p, true)]);
    frame(ctx, app, vec![press(p, false)]);
    frame(ctx, app, vec![]);
}

fn drag(ctx: &egui::Context, app: &mut App, a: Pos2, b: Pos2) {
    frame(ctx, app, vec![Event::PointerMoved(a)]);
    frame(ctx, app, vec![press(a, true)]);
    for k in 1..=8 {
        frame(ctx, app, vec![Event::PointerMoved(a + (b - a) * (k as f32 / 8.0))]);
    }
    frame(ctx, app, vec![press(b, false)]);
    frame(ctx, app, vec![]);
}

fn key(ctx: &egui::Context, app: &mut App, k: Key, modifiers: Modifiers, hover: Pos2) {
    // Modificateurs aussi dans l'état du clavier (lu par Maj + flèche).
    let raw = RawInput { modifiers, ..input(vec![Event::PointerMoved(hover), Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers }]) };
    let _ = ctx.run(raw, |ctx| super::design::show(app, ctx));
    frame(ctx, app, vec![]);
}

fn setup() -> (egui::Context, App) {
    let ctx = egui::Context::default();
    let dir = std::env::temp_dir().join(format!("rusty_mockup_ui_{}", std::process::id()));
    let mut app = App::for_tests(&ctx, dir);
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![]);
    (ctx, app)
}

/// Point de la page → écran.
fn at(app: &App, x: f32, y: f32) -> Pos2 {
    app.canvas.origin + egui::vec2(x, y) * app.canvas.zoom
}

fn elements(app: &App) -> &Vec<Element> {
    &app.doc.project.pages[0].elements
}

#[test]
fn place_move_select_delete_and_undo() {
    let (ctx, mut app) = setup();
    // Poser un bouton (aimanté à la grille de 8).
    app.canvas.placing = Some(Kind::Button);
    let p = at(&app, 203.0, 101.0);
    click(&ctx, &mut app, p);
    assert_eq!(elements(&app).len(), 1);
    let b = elements(&app)[0].clone();
    assert_eq!((b.kind, b.x, b.y, b.id.as_str()), (Kind::Button, 200.0, 104.0, "button_1"));
    assert_eq!(app.canvas.selection, vec![0]);
    // Déplacer de (+80, +40) à la souris : une seule étape d'annulation.
    let from = at(&app, b.x + 20.0, b.y + 10.0);
    let to = at(&app, b.x + 100.0, b.y + 50.0);
    drag(&ctx, &mut app, from, to);
    let m = &elements(&app)[0];
    assert_eq!((m.x, m.y), (280.0, 144.0), "déplacé et aimanté");
    app.doc.undo();
    assert_eq!((elements(&app)[0].x, elements(&app)[0].y), (200.0, 104.0), "un seul pas d'annulation pour le geste");
    app.doc.redo();
    // Un second élément, puis cadre de sélection autour des deux.
    app.canvas.placing = Some(Kind::TextField);
    let p = at(&app, 600.0, 400.0);
    click(&ctx, &mut app, p);
    assert_eq!(elements(&app).len(), 2);
    let (a, z) = (at(&app, 150.0, 60.0), at(&app, 900.0, 500.0));
    drag(&ctx, &mut app, a, z);
    let mut sel = app.canvas.selection.clone();
    sel.sort();
    assert_eq!(sel, vec![0, 1], "cadre de sélection");
    // Flèche : décalage de 1 point ; Maj + flèche : un pas de grille.
    let hover = at(&app, 50.0, 50.0);
    key(&ctx, &mut app, Key::ArrowRight, Modifiers::NONE, hover);
    assert_eq!(elements(&app)[0].x, 281.0);
    key(&ctx, &mut app, Key::ArrowDown, Modifiers::SHIFT, hover);
    assert_eq!(elements(&app)[0].y, 152.0);
    // Dupliquer, puis supprimer.
    key(&ctx, &mut app, Key::D, Modifiers::COMMAND, hover);
    assert_eq!(elements(&app).len(), 4);
    assert!(elements(&app).iter().any(|e| e.id == "button_2"));
    key(&ctx, &mut app, Key::Delete, Modifiers::NONE, hover);
    assert_eq!(elements(&app).len(), 2);
    app.doc.undo();
    assert_eq!(elements(&app).len(), 4);
}

#[test]
fn resizing_with_a_handle_and_alignment_guide() {
    let (ctx, mut app) = setup();
    let mut a = Element::new(Kind::Card, "a".into(), 100.0, 100.0);
    (a.w, a.h) = (200.0, 100.0);
    let mut b = Element::new(Kind::Button, "b".into(), 400.0, 300.0);
    (b.w, b.h) = (120.0, 32.0);
    app.doc.project.pages[0].elements = vec![a, b];
    app.canvas.selection = vec![1];
    frame(&ctx, &mut app, vec![]);
    // Poignée bas-droite du bouton tirée de (+43, +21) : la taille suit, aimantée.
    let h = at(&app, 520.0, 332.0);
    let to = at(&app, 563.0, 353.0);
    drag(&ctx, &mut app, h, to);
    let e = &elements(&app)[1];
    assert_eq!((e.x, e.y), (400.0, 300.0), "le coin opposé ne bouge pas");
    assert!((e.w - 160.0).abs() <= 8.0 && (e.h - 56.0).abs() <= 8.0, "{} × {}", e.w, e.h);
    // Déplacé près du bord gauche de la carte (103 → 100) : le guide l'aligne exactement.
    let from = at(&app, 440.0, 320.0);
    let to = at(&app, 143.0, 271.0);
    drag(&ctx, &mut app, from, to);
    assert_eq!(elements(&app)[1].x, 100.0);
}

#[test]
fn every_page_draws_and_preview_follows_links() {
    let (ctx, mut app) = setup();
    let mut b = Element::new(Kind::Button, "go".into(), 100.0, 100.0);
    b.link = Some("settings".into());
    app.doc.project.pages[0].elements.push(b);
    app.doc.project.pages.push(crate::model::Page::new("settings", "Settings"));
    for k in Kind::ALL {
        app.doc.project.pages[1].elements.push(Element::new(k, k.name().into(), 10.0, 10.0));
    }
    let run = |app: &mut App, page: fn(&mut App, &mut egui::Ui), events: Vec<Event>| ctx.run(input(events), |ctx| rusty_ui::content(ctx, false, |ui| page(app, ui))).platform_output.cursor_icon;
    for page in [super::style::show as fn(&mut App, &mut egui::Ui), super::preview::show] {
        run(&mut app, page, vec![]);
        run(&mut app, page, vec![]);
    }
    // Aperçu : le bouton lié est sous le pointeur → la page « settings » s'ouvre. Sa position
    // à l'écran se retrouve en cherchant le point où le curseur devient une main.
    let mut opened = false;
    'search: for y in (60..800).step_by(6) {
        for x in (40..1360).step_by(6) {
            let p = Pos2::new(x as f32, y as f32);
            if run(&mut app, super::preview::show, vec![Event::PointerMoved(p)]) == egui::CursorIcon::PointingHand {
                run(&mut app, super::preview::show, vec![press(p, true)]);
                run(&mut app, super::preview::show, vec![press(p, false)]);
                opened = app.preview.page == 1;
                break 'search;
            }
        }
    }
    assert!(opened, "le lien mène à la page visée");
    // Toutes les sortes d'éléments sur le plan de travail.
    app.page = 1;
    app.canvas.fit = true;
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![]);
}

#[test]
fn replacing_a_modified_document_asks_first() {
    let (ctx, mut app) = setup();
    app.doc.checkpoint();
    app.doc.project.name = "Changed".into();
    app.request(Pending::New);
    let _ = ctx.run(input(vec![]), |ctx| app.apply_pending(ctx));
    assert!(app.ask_save, "question posée");
    assert_eq!(app.doc.project.name, "Changed", "rien remplacé avant la réponse");
    // Réponse « ne pas enregistrer » : le nouveau projet remplace l'ancien.
    app.doc.dirty = false;
    app.ask_save = false;
    let _ = ctx.run(input(vec![]), |ctx| app.apply_pending(ctx));
    assert_eq!(app.doc.project.name, "New program");
    assert!(app.pending.is_none());
}

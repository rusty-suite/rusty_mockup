//! Connecteur IA de Rusty Mockup : outils MCP (voir `rusty_core::mcp`) qui laissent un
//! agent lire et modifier la maquette ouverte, sous les yeux de l'utilisateur.
//!
//! Chaque appel est transmis au fil de l'interface (`Request`) et appliqué entre deux
//! images : la page concernée s'affiche, l'élément touché est sélectionné, un message dit
//! ce que l'IA a fait, et chaque modification est une étape d'annulation normale.
//! Les arguments sont validés et bornés ici ; l'agent n'a accès ni aux fichiers ni au
//! système, seulement à la maquette.

use crate::app::App;
use crate::model::{Element, Kind, Page};
use rusty_core::mcp::{Tool, ToolHost};
use serde_json::{json, Value};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

/// Port proposé par défaut (configurable dans les réglages).
pub const DEFAULT_PORT: u16 = 47_830;
/// Délai de réponse de l'interface avant d'abandonner un appel.
const TIMEOUT: Duration = Duration::from_secs(15);
/// Bornes des valeurs reçues.
const MAX_COORD: f64 = 20_000.0;
const MAX_TEXT: usize = 10_000;
const MAX_ITEMS: usize = 200;

/// Appel d'outil à exécuter dans le fil de l'interface.
pub struct Request {
    pub tool: String,
    pub args: Value,
    pub reply: Sender<Result<String, String>>,
}

/// Côté serveur : transmet chaque appel à l'interface et attend sa réponse.
pub struct Host {
    tx: Sender<Request>,
    ctx: egui::Context,
}

impl Host {
    pub fn new(ctx: egui::Context) -> (Host, Receiver<Request>) {
        let (tx, rx) = mpsc::channel();
        (Host { tx, ctx }, rx)
    }
}

impl ToolHost for Host {
    fn tools(&self) -> Vec<Tool> {
        tools()
    }

    fn call(&self, name: &str, args: &Value) -> Result<String, String> {
        let (reply, wait) = mpsc::channel();
        self.tx.send(Request { tool: name.to_string(), args: args.clone(), reply }).map_err(|_| "Rusty Mockup is closing".to_string())?;
        // L'interface traite l'appel à sa prochaine image.
        self.ctx.request_repaint();
        wait.recv_timeout(TIMEOUT).map_err(|_| "no answer from Rusty Mockup (busy?)".to_string())?
    }
}

fn tool(name: &str, description: &str, schema: Value) -> Tool {
    Tool { name: name.into(), description: description.into(), input_schema: schema }
}

/// Outils proposés à l'agent.
pub fn tools() -> Vec<Tool> {
    let kinds: Vec<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
    let element_props = json!({
        "kind": { "type": "string", "enum": kinds },
        "x": { "type": "number" }, "y": { "type": "number" }, "w": { "type": "number" }, "h": { "type": "number" },
        "text": { "type": "string" },
        "variant": { "type": "string", "description": "button: primary|secondary|link|quiet|destructive; banner: info|success|warning|error; heading: heading|title; text: body|caption|mono" },
        "items": { "type": "array", "items": { "type": "string" } },
        "value": { "type": "number" },
        "action": { "type": "string" },
        "link": { "type": "string", "description": "id of the page it opens" },
        "notes": { "type": "string" },
    });
    vec![
        tool("get_project", "Whole mockup as a YAML specification (pages, elements with their rusty_ui component, style).", json!({ "type": "object", "properties": {} })),
        tool("list_pages", "Pages of the mockup: id, title, size, group, number of elements.", json!({ "type": "object", "properties": {} })),
        tool("get_page", "One page with all its elements (JSON).", json!({ "type": "object", "properties": { "page": { "type": "string" } }, "required": ["page"] })),
        tool(
            "add_page",
            "Add a page (screen or dialog). window_frame adds the Rusty Suite header, side menu, toolbar and status bar.",
            json!({ "type": "object", "properties": { "title": { "type": "string" }, "width": { "type": "number" }, "height": { "type": "number" }, "group": { "type": "string" }, "window_frame": { "type": "boolean" } }, "required": ["title"] }),
        ),
        tool(
            "add_element",
            "Add an element to a page. Coordinates in points from the page's top-left corner; size defaults to the kind's usual size.",
            json!({ "type": "object", "properties": with(&element_props, json!({ "page": { "type": "string" }, "id": { "type": "string" } })), "required": ["page", "kind", "x", "y"] }),
        ),
        tool(
            "update_element",
            "Change some properties of an element (only those given).",
            json!({ "type": "object", "properties": with(&element_props, json!({ "page": { "type": "string" }, "id": { "type": "string" } })), "required": ["page", "id"] }),
        ),
        tool("delete_element", "Remove an element from a page.", json!({ "type": "object", "properties": { "page": { "type": "string" }, "id": { "type": "string" } }, "required": ["page", "id"] })),
        tool(
            "set_style",
            "Change the project's style: colours as #rrggbb (window, panel, raised, border, text, text_muted, primary, on_primary, accent, success, warning, danger), radius, font_size.",
            json!({ "type": "object", "properties": { "colors": { "type": "object", "additionalProperties": { "type": "string" } }, "radius": { "type": "number" }, "font_size": { "type": "number" } } }),
        ),
        tool("show", "Show a page (and select an element) to the user.", json!({ "type": "object", "properties": { "page": { "type": "string" }, "id": { "type": "string" } }, "required": ["page"] })),
        tool("undo", "Undo the last change.", json!({ "type": "object", "properties": {} })),
    ]
}

fn with(base: &Value, extra: Value) -> Value {
    let mut m = base.as_object().cloned().unwrap_or_default();
    m.extend(extra.as_object().cloned().unwrap_or_default());
    Value::Object(m)
}

fn s<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// Nombre borné (rejette NaN et les valeurs démesurées).
fn num(args: &Value, key: &str, lo: f64, hi: f64) -> Result<Option<f32>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
            if !n.is_finite() || n < lo || n > hi {
                return Err(format!("{key} must be between {lo} and {hi}"));
            }
            Ok(Some(n as f32))
        }
    }
}

fn text(args: &Value, key: &str) -> Result<Option<String>, String> {
    match s(args, key) {
        None => Ok(None),
        Some(t) if t.chars().count() > MAX_TEXT => Err(format!("{key} is too long")),
        Some(t) => Ok(Some(t.to_string())),
    }
}

/// Identifiant sûr (lettres, chiffres, `_`, `-`).
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn page_index(app: &App, args: &Value) -> Result<usize, String> {
    let id = s(args, "page").ok_or("page is required")?;
    app.doc.project.pages.iter().position(|p| p.id == id || p.title == id).ok_or_else(|| format!("no page {id}"))
}

/// Applique les propriétés données à un élément (validées).
fn apply_props(e: &mut Element, args: &Value, pages: &[Page]) -> Result<(), String> {
    if let Some(v) = num(args, "x", -MAX_COORD, MAX_COORD)? {
        e.x = v;
    }
    if let Some(v) = num(args, "y", -MAX_COORD, MAX_COORD)? {
        e.y = v;
    }
    if let Some(v) = num(args, "w", 1.0, MAX_COORD)? {
        e.w = v;
    }
    if let Some(v) = num(args, "h", 1.0, MAX_COORD)? {
        e.h = v;
    }
    if let Some(v) = num(args, "value", 0.0, 1000.0)? {
        e.value = v;
    }
    if let Some(t) = text(args, "text")? {
        e.text = t;
    }
    if let Some(t) = text(args, "action")? {
        e.action = t;
    }
    if let Some(t) = text(args, "notes")? {
        e.notes = t;
    }
    if let Some(v) = s(args, "variant") {
        if !e.kind.variants().contains(&v) {
            return Err(format!("variant {v} is not valid for {}", e.kind.name()));
        }
        e.variant = v.to_string();
    }
    if let Some(items) = args.get("items") {
        let list = items.as_array().ok_or("items must be a list")?;
        if list.len() > MAX_ITEMS {
            return Err("too many items".into());
        }
        e.items = list.iter().map(|i| i.as_str().map(|s| s.chars().take(MAX_TEXT).collect()).ok_or("items must be text")).collect::<Result<_, _>>()?;
    }
    if let Some(l) = args.get("link") {
        e.link = match l.as_str() {
            Some("") | None => None,
            Some(id) if pages.iter().any(|p| p.id == id) => Some(id.to_string()),
            Some(id) => return Err(format!("no page {id} to link to")),
        };
    }
    Ok(())
}

/// Exécute un appel dans le fil de l'interface ; met en avant ce qui a changé.
pub fn handle(app: &mut App, tool: &str, args: &Value) -> Result<String, String> {
    let lang = app.lang.clone();
    match tool {
        "get_project" => crate::export::spec_yaml(&app.doc.project),
        "list_pages" => {
            let pages: Vec<Value> = app.doc.project.pages.iter().map(|p| json!({ "id": p.id, "title": p.title, "width": p.width, "height": p.height, "group": p.group, "elements": p.elements.len() })).collect();
            Ok(serde_json::to_string_pretty(&pages).unwrap_or_default())
        }
        "get_page" => {
            let i = page_index(app, args)?;
            serde_json::to_string_pretty(&app.doc.project.pages[i]).map_err(|e| e.to_string())
        }
        "add_page" => {
            let title = text(args, "title")?.filter(|t| !t.trim().is_empty()).ok_or("title is required")?;
            let mut page = Page::new(&app.doc.project.new_page_id(), &title);
            if let Some(w) = num(args, "width", 100.0, 8000.0)? {
                page.width = w;
            }
            if let Some(h) = num(args, "height", 100.0, 8000.0)? {
                page.height = h;
            }
            app.doc.checkpoint();
            if let Some(g) = text(args, "group")?.filter(|g| !g.trim().is_empty()) {
                app.doc.project.ensure_group(&g);
                page.group = g;
            }
            if args.get("window_frame").and_then(Value::as_bool).unwrap_or(false) {
                page.add_window_frame();
            }
            let id = page.id.clone();
            app.doc.project.pages.push(page);
            reveal(app, app.doc.project.pages.len() - 1, None);
            notify(app, lang.tf("agent.did_add_page", &[("title", &title)]));
            Ok(format!("page added: {id}"))
        }
        "add_element" => {
            let i = page_index(app, args)?;
            let kind: Kind = serde_json::from_value(args.get("kind").cloned().unwrap_or(Value::Null)).map_err(|_| "unknown kind".to_string())?;
            let page = &app.doc.project.pages[i];
            let id = match s(args, "id") {
                Some(id) if !valid_id(id) => return Err("id: letters, digits, _ and - only".into()),
                Some(id) if page.elements.iter().any(|e| e.id == id) => return Err(format!("id {id} already used on this page")),
                Some(id) => id.to_string(),
                None => page.new_id(kind),
            };
            let x = num(args, "x", -MAX_COORD, MAX_COORD)?.ok_or("x is required")?;
            let y = num(args, "y", -MAX_COORD, MAX_COORD)?.ok_or("y is required")?;
            let mut e = Element::new(kind, id.clone(), x, y);
            apply_props(&mut e, args, &app.doc.project.pages)?;
            app.doc.checkpoint();
            let els = &mut app.doc.project.pages[i].elements;
            els.push(e);
            let at = els.len() - 1;
            reveal(app, i, Some(at));
            notify(app, lang.tf("agent.did_add", &[("id", &id)]));
            Ok(format!("element added: {id}"))
        }
        "update_element" => {
            let i = page_index(app, args)?;
            let id = s(args, "id").ok_or("id is required")?;
            let j = app.doc.project.pages[i].elements.iter().position(|e| e.id == id).ok_or_else(|| format!("no element {id}"))?;
            let mut e = app.doc.project.pages[i].elements[j].clone();
            if let Some(k) = args.get("kind") {
                e.kind = serde_json::from_value(k.clone()).map_err(|_| "unknown kind".to_string())?;
            }
            apply_props(&mut e, args, &app.doc.project.pages)?;
            app.doc.checkpoint();
            app.doc.project.pages[i].elements[j] = e;
            reveal(app, i, Some(j));
            notify(app, lang.tf("agent.did_update", &[("id", id)]));
            Ok(format!("element updated: {id}"))
        }
        "delete_element" => {
            let i = page_index(app, args)?;
            let id = s(args, "id").ok_or("id is required")?;
            let j = app.doc.project.pages[i].elements.iter().position(|e| e.id == id).ok_or_else(|| format!("no element {id}"))?;
            app.doc.checkpoint();
            app.doc.project.pages[i].elements.remove(j);
            reveal(app, i, None);
            notify(app, lang.tf("agent.did_delete", &[("id", id)]));
            Ok(format!("element deleted: {id}"))
        }
        "set_style" => {
            let mut style = app.doc.project.style.clone();
            if let Some(colors) = args.get("colors").and_then(Value::as_object) {
                for (k, v) in colors {
                    let v = v.as_str().filter(|c| crate::model::parse_hex(c).is_some()).ok_or_else(|| format!("{k}: colour must be #rrggbb"))?;
                    let c = &mut style.colors;
                    let slot = match k.as_str() {
                        "window" => &mut c.window,
                        "panel" => &mut c.panel,
                        "raised" => &mut c.raised,
                        "border" => &mut c.border,
                        "text" => &mut c.text,
                        "text_muted" => &mut c.text_muted,
                        "primary" => &mut c.primary,
                        "on_primary" => &mut c.on_primary,
                        "accent" => &mut c.accent,
                        "success" => &mut c.success,
                        "warning" => &mut c.warning,
                        "danger" => &mut c.danger,
                        other => return Err(format!("unknown colour {other}")),
                    };
                    *slot = v.to_string();
                }
            }
            if let Some(r) = num(args, "radius", 0.0, 64.0)? {
                style.radius = r;
            }
            if let Some(f) = num(args, "font_size", 6.0, 48.0)? {
                style.font_size = f;
            }
            app.doc.set_style(style);
            notify(app, lang.t("agent.did_style"));
            Ok("style changed".into())
        }
        "show" => {
            let i = page_index(app, args)?;
            let j = s(args, "id").and_then(|id| app.doc.project.pages[i].elements.iter().position(|e| e.id == id));
            reveal(app, i, j);
            Ok("shown".into())
        }
        "undo" => {
            if !app.doc.can_undo() {
                return Err("nothing to undo".into());
            }
            app.doc.undo();
            notify(app, lang.t("agent.did_undo"));
            Ok("undone".into())
        }
        other => Err(format!("unknown tool {other}")),
    }
}

/// Montre la page (et l'élément) touchés à l'utilisateur.
fn reveal(app: &mut App, page: usize, element: Option<usize>) {
    app.section = crate::app::Section::Design;
    if app.page != page {
        app.page = page;
        app.canvas.fit = true;
    }
    app.canvas.selection = element.into_iter().collect();
}

/// Message visible + journal des actions de l'IA (sans données personnelles).
fn notify(app: &mut App, what: String) {
    app.agent_log.push(what.clone());
    if app.agent_log.len() > 50 {
        app.agent_log.remove(0);
    }
    app.toasts.push(rusty_ui::Tone::Info, app.lang.t("agent.title"), what);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::for_tests(&egui::Context::default(), std::env::temp_dir().join(format!("rusty_mockup_agent_{}", std::process::id())))
    }

    #[test]
    fn agent_changes_are_visible_validated_and_undoable() {
        let mut a = app();
        let r = handle(&mut a, "add_element", &json!({ "page": "main", "kind": "button", "x": 40, "y": 60, "text": "Save", "variant": "primary" })).unwrap();
        assert_eq!(r, "element added: button_1");
        assert_eq!(a.canvas.selection, vec![0], "élément mis en avant");
        assert_eq!(a.agent_log.len(), 1);
        handle(&mut a, "update_element", &json!({ "page": "main", "id": "button_1", "x": 100, "text": "OK" })).unwrap();
        let e = &a.doc.project.pages[0].elements[0];
        assert_eq!((e.x, e.y, e.text.as_str()), (100.0, 60.0, "OK"), "seuls les champs donnés changent");
        // Valeurs refusées : rien ne change.
        for bad in [json!({ "page": "main", "id": "button_1", "x": 1e9 }), json!({ "page": "main", "id": "button_1", "variant": "evil" }), json!({ "page": "main", "id": "button_1", "link": "nowhere" }), json!({ "page": "nope", "id": "button_1" })] {
            assert!(handle(&mut a, "update_element", &bad).is_err(), "{bad}");
        }
        assert!(handle(&mut a, "add_element", &json!({ "page": "main", "kind": "rocket", "x": 0, "y": 0 })).is_err());
        assert!(handle(&mut a, "add_element", &json!({ "page": "main", "kind": "text", "x": 0, "y": 0, "id": "../x" })).is_err());
        assert!(handle(&mut a, "set_style", &json!({ "colors": { "primary": "red" } })).is_err());
        assert_eq!(a.doc.project.pages[0].elements[0].x, 100.0);
        // Page, style, annulation.
        handle(&mut a, "add_page", &json!({ "title": "Settings", "group": "Dialogs", "window_frame": false, "width": 480, "height": 320 })).unwrap();
        assert_eq!(a.page, 1);
        assert_eq!(a.doc.project.groups[0].name, "Dialogs");
        handle(&mut a, "set_style", &json!({ "colors": { "primary": "#112233" }, "radius": 8 })).unwrap();
        assert_eq!(a.doc.project.style.colors.primary, "#112233");
        handle(&mut a, "undo", &json!({})).unwrap();
        assert_ne!(a.doc.project.style.colors.primary, "#112233", "annulable");
        assert!(handle(&mut a, "get_project", &json!({})).unwrap().contains("kind: button"));
        assert!(handle(&mut a, "rm_rf", &json!({})).is_err());
    }

    /// De bout en bout : un client MCP réel (HTTP + jeton) ajoute un bouton pendant que
    /// l'application traite les appels entre deux images ; sans jeton, rien ne passe.
    #[test]
    fn real_client_changes_the_open_mockup() {
        let ctx = egui::Context::default();
        let mut a = App::for_tests(&ctx, std::env::temp_dir().join(format!("rusty_mockup_agent_e2e_{}", std::process::id())));
        a.settings.ai_port = 0;
        a.start_agent(&ctx);
        let (url, token) = a.agent.as_ref().map(|(s, _)| (s.url(), s.token().to_string())).expect("connecteur démarré");
        let client = std::thread::spawn(move || {
            let call = |auth: Option<&str>, body: &str| {
                let mut r = ureq::post(&url).set("Content-Type", "application/json");
                if let Some(t) = auth {
                    r = r.set("Authorization", &format!("Bearer {t}"));
                }
                match r.send_string(body) {
                    Ok(x) => x.into_string().unwrap_or_default(),
                    Err(ureq::Error::Status(c, _)) => format!("HTTP {c}"),
                    Err(e) => e.to_string(),
                }
            };
            let denied = call(None, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
            let added = call(Some(&token), r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"add_element","arguments":{"page":"main","kind":"button","x":10,"y":20,"text":"From AI"}}}"#);
            (denied, added)
        });
        // Boucle de l'interface : traite les appels jusqu'à la réponse du client.
        let start = std::time::Instant::now();
        while !client.is_finished() && start.elapsed().as_secs() < 15 {
            a.poll_agent();
            std::thread::sleep(Duration::from_millis(10));
        }
        let (denied, added) = client.join().unwrap();
        assert_eq!(denied, "HTTP 401");
        assert!(added.contains("element added: button_1"), "{added}");
        assert_eq!(a.doc.project.pages[0].elements[0].text, "From AI");
        a.stop_agent();
    }

    #[test]
    fn every_tool_has_a_schema() {
        let t = tools();
        assert!(t.len() >= 10);
        for x in &t {
            assert_eq!(x.input_schema["type"], "object", "{}", x.name);
        }
    }
}

//! Maquette d'interface : projet, pages, éléments et style.
//!
//! C'est aussi le format du fichier `.rmock` (YAML) : il doit rester lisible par une
//! personne, par une IA qui code l'interface, et par git (ordre stable, valeurs par défaut
//! omises). Les positions sont en points logiques de la fenêtre (comme egui), origine en
//! haut à gauche de la page.
//!
//! Chaque sorte d'élément correspond à un composant de la charte Rusty Suite (`rusty_ui`) :
//! la maquette se traduit donc directement en code (voir `Kind::kit`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Version du format (augmentée si une lecture des anciens fichiers devient nécessaire).
pub const FORMAT: u32 = 1;
/// Extension des projets.
pub const EXTENSION: &str = "rmock";
/// Extension des styles exportés seuls.
pub const STYLE_EXTENSION: &str = "rmstyle";

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Projet : un programme et ses écrans.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format: u32,
    pub name: String,
    /// À quoi sert le programme (contexte pour qui code l'interface).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub style: Style,
    /// Images du projet (fichiers dans le dossier `<projet>_assets` à côté du `.rmock`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<Asset>,
    /// Groupes d'onglets (comme dans un navigateur) : nom, couleur, replié ou non.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    pub pages: Vec<Page>,
}

/// Groupe d'onglets de pages (« Écrans », « Boîtes de dialogue », « États »…).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    /// Couleur `#rrggbb` de la pastille et du trait des onglets.
    pub color: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub collapsed: bool,
}

/// Couleurs proposées pour les groupes (lisibles sur fond sombre).
pub const GROUP_COLORS: [&str; 8] = ["#60a5fa", "#f87171", "#fbbf24", "#34d399", "#a78bfa", "#f472b6", "#22d3ee", "#fb923c"];

/// Image importée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    /// Fichier, relatif au dossier des images du projet.
    pub file: String,
    pub width: u32,
    pub height: u32,
}

/// Écran (page, fenêtre ou boîte de dialogue) du programme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub width: f32,
    pub height: f32,
    /// Ce que fait l'écran, comportements à respecter (pour qui code).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Groupe d'onglets (`Group::name`) ; vide : hors groupe.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default)]
    pub elements: Vec<Element>,
}

/// Sorte d'élément (composant de la charte).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Header,
    Sidebar,
    Toolbar,
    StatusBar,
    Panel,
    Card,
    Heading,
    Text,
    Button,
    IconButton,
    TextField,
    TextArea,
    Checkbox,
    Toggle,
    Slider,
    Select,
    Tabs,
    Steps,
    Progress,
    Image,
    List,
    Table,
    Banner,
    Separator,
    Dialog,
    Placeholder,
}

impl Kind {
    pub const ALL: [Kind; 26] = [
        Kind::Header,
        Kind::Sidebar,
        Kind::Toolbar,
        Kind::StatusBar,
        Kind::Panel,
        Kind::Card,
        Kind::Dialog,
        Kind::Heading,
        Kind::Text,
        Kind::Button,
        Kind::IconButton,
        Kind::TextField,
        Kind::TextArea,
        Kind::Checkbox,
        Kind::Toggle,
        Kind::Slider,
        Kind::Select,
        Kind::Tabs,
        Kind::Steps,
        Kind::Progress,
        Kind::Image,
        Kind::List,
        Kind::Table,
        Kind::Banner,
        Kind::Separator,
        Kind::Placeholder,
    ];

    /// Nom dans le fichier (et clé de langue `kind.<nom>`).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Header => "header",
            Kind::Sidebar => "sidebar",
            Kind::Toolbar => "toolbar",
            Kind::StatusBar => "status_bar",
            Kind::Panel => "panel",
            Kind::Card => "card",
            Kind::Heading => "heading",
            Kind::Text => "text",
            Kind::Button => "button",
            Kind::IconButton => "icon_button",
            Kind::TextField => "text_field",
            Kind::TextArea => "text_area",
            Kind::Checkbox => "checkbox",
            Kind::Toggle => "toggle",
            Kind::Slider => "slider",
            Kind::Select => "select",
            Kind::Tabs => "tabs",
            Kind::Steps => "steps",
            Kind::Progress => "progress",
            Kind::Image => "image",
            Kind::List => "list",
            Kind::Table => "table",
            Kind::Banner => "banner",
            Kind::Separator => "separator",
            Kind::Dialog => "dialog",
            Kind::Placeholder => "placeholder",
        }
    }

    /// Conteneur (dessiné derrière ce qu'il contient).
    pub fn is_container(self) -> bool {
        matches!(self, Kind::Header | Kind::Sidebar | Kind::Toolbar | Kind::StatusBar | Kind::Panel | Kind::Card | Kind::Dialog)
    }

    /// Taille proposée à la création (points).
    pub fn default_size(self) -> (f32, f32) {
        match self {
            Kind::Header => (960.0, 56.0),
            Kind::Sidebar => (220.0, 560.0),
            Kind::Toolbar => (740.0, 44.0),
            Kind::StatusBar => (960.0, 26.0),
            Kind::Panel => (320.0, 240.0),
            Kind::Card => (300.0, 160.0),
            Kind::Dialog => (420.0, 260.0),
            Kind::Heading => (240.0, 28.0),
            Kind::Text => (260.0, 40.0),
            Kind::Button => (120.0, 32.0),
            Kind::IconButton => (32.0, 32.0),
            Kind::TextField => (240.0, 32.0),
            Kind::TextArea => (300.0, 100.0),
            Kind::Checkbox => (200.0, 24.0),
            Kind::Toggle => (200.0, 28.0),
            Kind::Slider => (240.0, 24.0),
            Kind::Select => (200.0, 32.0),
            Kind::Tabs => (360.0, 34.0),
            Kind::Steps => (420.0, 28.0),
            Kind::Progress => (240.0, 12.0),
            Kind::Image => (160.0, 120.0),
            Kind::List => (240.0, 160.0),
            Kind::Table => (420.0, 180.0),
            Kind::Banner => (420.0, 56.0),
            Kind::Separator => (300.0, 2.0),
            Kind::Placeholder => (320.0, 200.0),
        }
    }

    /// Texte et éléments proposés à la création (anglais, comme les textes par défaut des
    /// programmes ; ils deviennent des clés de langue à la programmation).
    pub fn sample(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Kind::Header => ("App name", &[]),
            Kind::Sidebar => ("", &["Home", "Documents", "Settings"]),
            Kind::Toolbar => ("Page title", &[]),
            Kind::StatusBar => ("Ready", &[]),
            Kind::Panel | Kind::Card => ("Title", &[]),
            Kind::Dialog => ("Dialog title", &["Cancel", "OK"]),
            Kind::Heading => ("Heading", &[]),
            Kind::Text => ("Explanatory text.", &[]),
            Kind::Button => ("Button", &[]),
            Kind::IconButton => ("", &[]),
            Kind::TextField => ("Value", &[]),
            Kind::TextArea => ("Longer text…", &[]),
            Kind::Checkbox => ("Option", &[]),
            Kind::Toggle => ("Setting", &[]),
            Kind::Slider => ("", &[]),
            Kind::Select => ("Choice", &["Choice", "Other choice"]),
            Kind::Tabs => ("", &["First", "Second", "Third"]),
            Kind::Steps => ("", &["Choose", "Check", "Done"]),
            Kind::Progress => ("", &[]),
            Kind::Image => ("", &[]),
            Kind::List => ("", &["First item", "Second item", "Third item"]),
            Kind::Table => ("", &["Name", "Size", "Date"]),
            Kind::Banner => ("Information", &[]),
            Kind::Separator => ("", &[]),
            Kind::Placeholder => ("Canvas / chart", &[]),
        }
    }

    /// Composant de la charte (`rusty_ui`) à utiliser pour coder l'élément.
    pub fn kit(self, variant: &str) -> String {
        let button_kind = match variant {
            "secondary" => "ButtonKind::Secondary",
            "link" => "ButtonKind::Link",
            "quiet" => "ButtonKind::Quiet",
            "destructive" => "ButtonKind::Destructive",
            _ => "ButtonKind::Primary",
        };
        match self {
            Kind::Header => "rusty_ui::app_header".into(),
            Kind::Sidebar => "rusty_ui::sidebar (SidebarItem: icon + label)".into(),
            Kind::Toolbar => "rusty_ui::toolbar".into(),
            Kind::StatusBar => "rusty_ui::status_bar".into(),
            Kind::Panel => "egui::Frame with tokens::BG_PANEL (rusty_ui::content)".into(),
            Kind::Card => "rusty_ui::card".into(),
            Kind::Dialog => "rusty_ui::dialog".into(),
            Kind::Heading => "ui.label(Text::Heading.rich(..))".into(),
            Kind::Text => "ui.label(Text::Body.rich(..))".into(),
            Kind::Button => format!("rusty_ui::button(ui, .., {button_kind})"),
            Kind::IconButton => "rusty_ui::icon_button(ui, icons::.., tooltip)".into(),
            Kind::TextField => "egui::TextEdit::singleline".into(),
            Kind::TextArea => "egui::TextEdit::multiline".into(),
            Kind::Checkbox => "ui.checkbox".into(),
            Kind::Toggle => "rusty_ui::setting_row + rusty_ui::slider2".into(),
            Kind::Slider => "egui::Slider".into(),
            Kind::Select => "rusty_ui::select".into(),
            Kind::Tabs => "rusty_ui::doc_tabs or ui.selectable_value".into(),
            Kind::Steps => "rusty_ui::steps_indicator".into(),
            Kind::Progress => "rusty_ui::progress_bar".into(),
            Kind::Image => "egui::Image (texture)".into(),
            Kind::List => "egui::ScrollArea + rows".into(),
            Kind::Table => "rusty_ui::file_table or egui::Grid".into(),
            Kind::Banner => "rusty_ui::banner(ui, Tone::.., title, text)".into(),
            Kind::Separator => "ui.separator".into(),
            Kind::Placeholder => "custom painter (ui.allocate_exact_size + Painter)".into(),
        }
    }

    /// Variantes possibles (la première est celle par défaut).
    pub fn variants(self) -> &'static [&'static str] {
        match self {
            Kind::Button => &["primary", "secondary", "link", "quiet", "destructive"],
            Kind::Banner => &["info", "success", "warning", "error"],
            Kind::Heading => &["heading", "title"],
            Kind::Text => &["body", "caption", "mono"],
            _ => &[],
        }
    }
}

/// Élément posé sur une page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// Identifiant stable (sert de nom de variable ou de clé de langue).
    pub id: String,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub variant: String,
    /// Entrées (menu, onglets, étapes, liste, colonnes, boutons d'une boîte de dialogue).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    /// Valeur 0..1 (curseur, progression, case cochée, interrupteur) ou index choisi.
    #[serde(default, skip_serializing_if = "is_default")]
    pub value: f32,
    /// Image du projet (`Asset::id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Ce que fait l'élément quand on l'utilise.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub action: String,
    /// Page ouverte par l'élément (aperçu cliquable et navigation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Remarques pour qui code (comportement, cas particuliers).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Style propre à cet élément (sinon celui du projet).
    #[serde(default, skip_serializing_if = "is_default")]
    pub style: Look,
}

impl Element {
    pub fn new(kind: Kind, id: String, x: f32, y: f32) -> Element {
        let (w, h) = kind.default_size();
        let (text, items) = kind.sample();
        Element {
            id,
            kind,
            x,
            y,
            w,
            h,
            text: text.into(),
            variant: kind.variants().first().map(|v| v.to_string()).unwrap_or_default(),
            items: items.iter().map(|s| s.to_string()).collect(),
            value: if matches!(kind, Kind::Slider | Kind::Progress) { 0.4 } else { 0.0 },
            image: None,
            action: String::new(),
            link: None,
            notes: String::new(),
            style: Look::default(),
        }
    }

    pub fn rect(&self) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(self.x, self.y), egui::vec2(self.w, self.h))
    }

    pub fn set_rect(&mut self, r: egui::Rect) {
        (self.x, self.y, self.w, self.h) = (r.min.x, r.min.y, r.width(), r.height());
    }
}

/// Apparence : couleurs `#rrggbb`, arrondi, image de fond. Toute valeur absente reprend
/// celle du niveau au-dessus (élément → sorte d'élément → style du projet).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Look {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Image de fond (`Asset::id`), étirée sur l'élément.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

impl Look {
    /// Valeurs de `self`, complétées par `base`.
    pub fn over(&self, base: &Look) -> Look {
        Look {
            fill: self.fill.clone().or_else(|| base.fill.clone()),
            text: self.text.clone().or_else(|| base.text.clone()),
            border: self.border.clone().or_else(|| base.border.clone()),
            radius: self.radius.or(base.radius),
            image: self.image.clone().or_else(|| base.image.clone()),
        }
    }
}

/// Style du projet : couleurs de base (charte Rusty Suite par défaut), tailles, et
/// apparence propre à chaque sorte d'élément.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub name: String,
    pub colors: Colors,
    pub radius: f32,
    pub font_size: f32,
    /// Apparence par sorte d'élément (clé : `Kind::name`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<Kind, Look>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Colors {
    pub window: String,
    pub panel: String,
    pub raised: String,
    pub border: String,
    pub text: String,
    pub text_muted: String,
    /// Action principale (boutons « primary »).
    pub primary: String,
    pub on_primary: String,
    /// Sélection, liens, progression.
    pub accent: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
}

/// Couleur egui → `#rrggbb`.
pub fn hex(c: egui::Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

/// `#rrggbb` (ou `#rgb`) → couleur ; `None` si invalide.
pub fn parse_hex(s: &str) -> Option<egui::Color32> {
    let s = s.trim().trim_start_matches('#');
    let v = |i: usize, n: usize| u8::from_str_radix(&s[i..i + n], 16).ok();
    match s.len() {
        6 => Some(egui::Color32::from_rgb(v(0, 2)?, v(2, 2)?, v(4, 2)?)),
        3 => Some(egui::Color32::from_rgb(v(0, 1)? * 17, v(1, 1)? * 17, v(2, 1)? * 17)),
        _ => None,
    }
}

impl Default for Style {
    /// Charte Rusty Suite (jetons de `rusty_ui::tokens`).
    fn default() -> Self {
        use rusty_ui::tokens as tk;
        Style {
            name: "Rusty Suite".into(),
            colors: Colors {
                window: hex(tk::BG_WINDOW),
                panel: hex(tk::BG_PANEL),
                raised: hex(tk::BG_RAISED),
                border: hex(tk::BORDER),
                text: hex(tk::TEXT_PRIMARY),
                text_muted: hex(tk::TEXT_MUTED),
                primary: hex(tk::ACCENT_RUST),
                on_primary: "#ffffff".into(),
                accent: hex(tk::ACCENT_TEAL),
                success: hex(tk::SUCCESS),
                warning: hex(tk::WARNING),
                danger: hex(tk::DANGER),
            },
            radius: 6.0,
            font_size: 14.0,
            components: BTreeMap::new(),
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Project { format: FORMAT, name: "New program".into(), description: String::new(), style: Style::default(), assets: Vec::new(), groups: Vec::new(), pages: vec![Page::new("main", "Main window")] }
    }
}

impl Page {
    pub fn new(id: &str, title: &str) -> Page {
        Page { id: id.into(), title: title.into(), width: 1200.0, height: 720.0, notes: String::new(), group: String::new(), elements: Vec::new() }
    }

    /// Cadre standard d'une fenêtre Rusty Suite : en-tête, menu latéral, barre d'outils et
    /// barre d'état, à la taille de la page (posés sous les éléments existants).
    pub fn add_window_frame(&mut self) {
        let (w, h) = (self.width, self.height);
        let parts = [
            (Kind::Header, 0.0, 0.0, w, 56.0),
            (Kind::Sidebar, 0.0, 56.0, 220.0, h - 56.0 - 26.0),
            (Kind::Toolbar, 220.0, 56.0, w - 220.0, 44.0),
            (Kind::StatusBar, 0.0, h - 26.0, w, 26.0),
        ];
        // Ordre : en-tête, menu, barre d'outils, barre d'état, puis ce qui existait déjà.
        let mut frame: Vec<Element> = parts
            .iter()
            .map(|&(k, x, y, ew, eh)| {
                let mut e = Element::new(k, self.new_id(k), x, y);
                (e.w, e.h) = (ew, eh.max(8.0));
                e
            })
            .collect();
        frame.append(&mut self.elements);
        self.elements = frame;
    }

    /// Zone libre sous le cadre standard (pour poser le contenu).
    pub fn content_origin(&self) -> (f32, f32) {
        let has = |k: Kind| self.elements.iter().any(|e| e.kind == k);
        (if has(Kind::Sidebar) { 244.0 } else { 24.0 }, if has(Kind::Toolbar) { 124.0 } else if has(Kind::Header) { 80.0 } else { 24.0 })
    }

    /// Identifiant libre pour un nouvel élément de sorte `kind` (`button_1`, `button_2`…).
    pub fn new_id(&self, kind: Kind) -> String {
        (1..).map(|n| format!("{}_{n}", kind.name())).find(|id| !self.elements.iter().any(|e| &e.id == id)).expect("identifiant libre")
    }
}

impl Project {
    /// Identifiant libre pour une nouvelle page.
    pub fn new_page_id(&self) -> String {
        (1..).map(|n| format!("page_{n}")).find(|id| !self.pages.iter().any(|p| &p.id == id)).expect("identifiant libre")
    }

    /// Onglets dans l'ordre d'affichage : pages hors groupe, puis chaque groupe (dans
    /// l'ordre des groupes) avec ses pages. Chaque entrée : (groupe ou None, index des
    /// pages). Une page dont le groupe n'existe plus est rangée hors groupe.
    pub fn tabs(&self) -> Vec<(Option<usize>, Vec<usize>)> {
        let in_group = |p: &Page| self.groups.iter().position(|g| g.name == p.group);
        let mut out = vec![(None, (0..self.pages.len()).filter(|&i| in_group(&self.pages[i]).is_none()).collect::<Vec<_>>())];
        for (g, grp) in self.groups.iter().enumerate() {
            out.push((Some(g), (0..self.pages.len()).filter(|&i| self.pages[i].group == grp.name).collect()));
        }
        out
    }

    /// Groupe `name` (créé avec la couleur suivante s'il n'existe pas) ; renvoie son index.
    pub fn ensure_group(&mut self, name: &str) -> usize {
        if let Some(i) = self.groups.iter().position(|g| g.name == name) {
            return i;
        }
        let color = GROUP_COLORS[self.groups.len() % GROUP_COLORS.len()].to_string();
        self.groups.push(Group { name: name.to_string(), color, collapsed: false });
        self.groups.len() - 1
    }

    /// Supprime un groupe : ses pages restent, hors groupe.
    pub fn ungroup(&mut self, g: usize) {
        if g < self.groups.len() {
            let name = self.groups.remove(g).name;
            for p in self.pages.iter_mut().filter(|p| p.group == name) {
                p.group.clear();
            }
        }
    }

    pub fn asset(&self, id: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.id == id)
    }

    /// Lecture d'un projet (YAML ; le JSON, sous-ensemble du YAML, est accepté aussi).
    pub fn from_text(text: &str) -> Result<Project, String> {
        let p: Project = serde_yaml::from_str(text).map_err(|e| e.to_string())?;
        if p.format > FORMAT {
            return Err(format!("format {} (newer program needed)", p.format));
        }
        if p.pages.is_empty() {
            return Err("no page".into());
        }
        Ok(p)
    }

    pub fn to_yaml(&self) -> Result<String, String> {
        serde_yaml::to_string(self).map_err(|e| e.to_string())
    }
}

impl Style {
    pub fn from_text(text: &str) -> Result<Style, String> {
        serde_yaml::from_str(text).map_err(|e| e.to_string())
    }

    pub fn to_yaml(&self) -> Result<String, String> {
        serde_yaml::to_string(self).map_err(|e| e.to_string())
    }

    /// Apparence d'un élément : la sienne, puis celle de sa sorte.
    pub fn look(&self, el: &Element) -> Look {
        el.style.over(self.components.get(&el.kind).unwrap_or(&Look::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Project {
        let mut p = Project::default();
        let page = &mut p.pages[0];
        let id = page.new_id(Kind::Button);
        let mut b = Element::new(Kind::Button, id, 40.0, 60.0);
        b.action = "Saves the document".into();
        b.link = Some("settings".into());
        page.elements.push(b);
        p.pages.push(Page::new("settings", "Settings"));
        p.style.components.insert(Kind::Button, Look { fill: Some("#ff8800".into()), ..Default::default() });
        p
    }

    #[test]
    fn yaml_round_trip_keeps_everything() {
        let p = sample();
        let text = p.to_yaml().unwrap();
        assert_eq!(Project::from_text(&text).unwrap(), p);
        // Fichier lisible : sortes en clair, valeurs par défaut omises.
        assert!(text.contains("kind: button") && text.contains("action: Saves the document"));
        assert!(!text.contains("image:") && !text.contains("notes:"));
    }

    #[test]
    fn json_is_accepted_too() {
        let p = sample();
        let json = serde_json::to_string_pretty(&p).unwrap();
        assert_eq!(Project::from_text(&json).unwrap(), p);
    }

    #[test]
    fn newer_format_or_empty_project_is_refused() {
        let mut p = sample();
        p.format = FORMAT + 1;
        assert!(Project::from_text(&p.to_yaml().unwrap()).is_err());
        p.format = FORMAT;
        p.pages.clear();
        assert!(Project::from_text(&p.to_yaml().unwrap()).is_err());
    }

    #[test]
    fn ids_are_unique_and_readable() {
        let mut page = Page::new("p", "P");
        let a = page.new_id(Kind::Button);
        page.elements.push(Element::new(Kind::Button, a.clone(), 0.0, 0.0));
        let b = page.new_id(Kind::Button);
        assert_eq!((a.as_str(), b.as_str()), ("button_1", "button_2"));
    }

    #[test]
    fn look_falls_back_element_then_kind_then_project() {
        let p = sample();
        let mut el = p.pages[0].elements[0].clone();
        assert_eq!(p.style.look(&el).fill.as_deref(), Some("#ff8800"), "sorte");
        el.style.fill = Some("#000000".into());
        assert_eq!(p.style.look(&el).fill.as_deref(), Some("#000000"), "élément");
        assert_eq!(p.style.look(&el).radius, None, "reste au projet");
    }

    #[test]
    fn colours_parse_both_forms() {
        assert_eq!(parse_hex("#ff8800"), Some(egui::Color32::from_rgb(255, 136, 0)));
        assert_eq!(parse_hex("f80"), Some(egui::Color32::from_rgb(255, 136, 0)));
        assert_eq!(parse_hex("#zz0000"), None);
        assert_eq!(hex(egui::Color32::from_rgb(1, 2, 255)), "#0102ff");
    }

    /// L'exemple livré avec le programme se lit, et ses liens mènent à des pages qui existent.
    #[test]
    fn shipped_example_is_valid() {
        let p = Project::from_text(include_str!("../examples/demo.rmock")).unwrap();
        assert_eq!(p.pages.len(), 2);
        for e in p.pages.iter().flat_map(|pg| &pg.elements) {
            if let Some(l) = &e.link {
                assert!(p.pages.iter().any(|pg| &pg.id == l), "lien vers {l}");
            }
        }
    }

    #[test]
    fn tabs_follow_groups_like_a_browser() {
        let mut p = Project::default();
        p.pages.push(Page::new("d1", "Settings"));
        p.pages.push(Page::new("s2", "Editor"));
        p.pages.push(Page::new("d2", "Export"));
        let dialogs = p.ensure_group("Dialogs");
        let screens = p.ensure_group("Screens");
        assert_eq!(p.ensure_group("Dialogs"), dialogs, "pas de doublon");
        assert_ne!(p.groups[0].color, p.groups[1].color);
        p.pages[1].group = "Dialogs".into();
        p.pages[3].group = "Dialogs".into();
        p.pages[2].group = "Screens".into();
        let tabs = p.tabs();
        assert_eq!(tabs, vec![(None, vec![0]), (Some(dialogs), vec![1, 3]), (Some(screens), vec![2])]);
        // Supprimer un groupe garde ses pages, hors groupe.
        p.ungroup(dialogs);
        assert_eq!(p.tabs()[0], (None, vec![0, 1, 3]));
        // Ancien fichier sans groupes : tout hors groupe ; le YAML reste sans champ inutile.
        let text = Project::default().to_yaml().unwrap();
        assert!(!text.contains("groups") && !text.contains("group:"));
        let mut q = Project::default();
        q.ensure_group("Screens");
        q.pages[0].group = "Screens".into();
        assert_eq!(Project::from_text(&q.to_yaml().unwrap()).unwrap(), q);
    }

    #[test]
    fn window_frame_fills_the_page_without_overlap() {
        let mut p = Page::new("p", "P");
        p.elements.push(Element::new(Kind::Button, "ok".into(), 300.0, 200.0));
        p.add_window_frame();
        let kinds: Vec<Kind> = p.elements.iter().map(|e| e.kind).collect();
        assert_eq!(kinds, vec![Kind::Header, Kind::Sidebar, Kind::Toolbar, Kind::StatusBar, Kind::Button]);
        let status = &p.elements[3];
        assert_eq!(status.y + status.h, p.height);
        let side = &p.elements[1];
        assert_eq!(side.y + side.h, status.y, "menu entre en-tête et barre d'état");
        assert_eq!(p.content_origin(), (244.0, 124.0));
    }

    /// Maquettes des programmes de la suite (`<dépôt>/ui/<dépôt>.rmock`, dossier des
    /// dépôts dans `RUSTY_MOCKUP_REPOS`) : chacune s'ouvre, ses identifiants sont uniques
    /// par page et ses éléments restent dans la page.
    #[test]
    #[ignore]
    fn suite_mockups_open_cleanly() {
        let root = std::path::PathBuf::from(std::env::var("RUSTY_MOCKUP_REPOS").expect("RUSTY_MOCKUP_REPOS"));
        let mut checked = 0;
        for entry in std::fs::read_dir(&root).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let file = entry.path().join("ui").join(format!("{name}.{EXTENSION}"));
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let p = Project::from_text(&text).unwrap_or_else(|e| panic!("{name} : {e}"));
            for page in &p.pages {
                let mut ids = std::collections::BTreeSet::new();
                for e in &page.elements {
                    assert!(ids.insert(&e.id), "{name}/{} : identifiant en double {}", page.id, e.id);
                    assert!(e.x >= 0.0 && e.y >= 0.0 && e.x + e.w <= page.width + 0.5 && e.y + e.h <= page.height + 0.5, "{name}/{} : {} hors de la page", page.id, e.id);
                }
            }
            checked += 1;
        }
        assert!(checked >= 10, "{checked} maquettes seulement");
    }

    #[test]
    fn every_kind_has_a_kit_component_and_a_size() {
        for k in Kind::ALL {
            assert!(!k.kit("").is_empty());
            let (w, h) = k.default_size();
            assert!(w > 0.0 && h > 0.0);
        }
        assert_eq!(Kind::Button.kit("destructive"), "rusty_ui::button(ui, .., ButtonKind::Destructive)");
    }
}

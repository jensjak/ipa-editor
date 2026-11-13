//! Zustand der App: Einstellungen, Dokumente, aktuelle Sitzung.
//! Alles liegt im `localStorage` des Geräts, es gibt keinen Server.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use ipa_core::text;

const K_SETTINGS: &str = "ipa.settings";
const K_DOCS: &str = "ipa.docs";
const K_CURRENT: &str = "ipa.current";
const K_RECENT: &str = "ipa.recent";
const MAX_RECENT: usize = 16;

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn load(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn save(key: &str, value: &str) -> bool {
    storage().is_some_and(|s| s.set_item(key, value).is_ok())
}

fn remove(key: &str) {
    if let Some(s) = storage() {
        let _ = s.remove_item(key);
    }
}

fn doc_key(id: &str) -> String {
    format!("ipa.doc.{id}")
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Oberfläche englisch statt deutsch.
    pub en: bool,
    /// `auto`, `light` oder `dark`.
    pub theme: String,
    /// `serif` (Charis) oder `sans` (Noto Sans).
    pub font: String,
    /// Schriftgröße im Editor in Pixeln.
    pub size: u32,
    /// Lage der Palette: `auto`, `bottom`, `right`, `left`.
    pub dock: String,
    /// Zielsprache für die Hervorhebung, leer = alle Zeichen.
    pub lang: String,
    /// X-SAMPA beim Tippen umwandeln.
    pub live: bool,
    /// Rechtschreibprüfung des Browsers.
    pub spell: bool,
    /// Anteil der Palette an Breite bzw. Höhe.
    pub pal_w: f64,
    pub pal_h: f64,
    /// `write`, `split` oder `preview`.
    pub mode: String,
    pub palette: bool,
    pub tab: String,
    /// Palette ersetzt die Bildschirmtastatur: `auto` (bei Touch-Geräten), `on`, `off`.
    pub touch: String,
}

impl Default for Settings {
    fn default() -> Self {
        let nav_lang = window().navigator().language().unwrap_or_default().to_lowercase();
        let wide = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1000.0) >= 900.0;
        Settings {
            en: !nav_lang.starts_with("de"),
            theme: "auto".into(),
            font: "serif".into(),
            size: 19,
            dock: "auto".into(),
            lang: String::new(),
            live: false,
            spell: false,
            pal_w: 0.48,
            pal_h: 0.47,
            mode: if wide { "split".into() } else { "write".into() },
            palette: true,
            tab: "cons".into(),
            touch: "auto".into(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DocMeta {
    pub id: String,
    pub title: String,
    pub updated: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    None,
    Settings,
    Help,
    Privacy,
}

#[derive(Clone, Copy)]
pub struct Store {
    pub settings: RwSignal<Settings>,
    pub docs: RwSignal<Vec<DocMeta>>,
    pub current: RwSignal<String>,
    /// Text des aktuellen Dokuments (Spiegel des Eingabefelds).
    pub text: RwSignal<String>,
    /// Auswahl im Eingabefeld in UTF-16-Einheiten.
    pub sel: RwSignal<(usize, usize)>,
    pub recents: RwSignal<Vec<String>>,
    /// Taste, über der der Zeiger steht oder die zuletzt gedrückt wurde.
    pub info: RwSignal<Option<String>>,
    pub drawer: RwSignal<bool>,
    pub menu: RwSignal<bool>,
    pub dialog: RwSignal<Dialog>,
    pub toast: RwSignal<Option<String>>,
    pub ta: NodeRef<leptos::html::Textarea>,
    /// Gerät mit grobem Zeiger (Finger): Palette ersetzt die Bildschirmtastatur.
    pub coarse: bool,
    /// Speichern fehlgeschlagen (Speicher voll oder gesperrt).
    pub storage_error: RwSignal<bool>,
    /// Touch: Systemtastatur ist aktiv, von der Palette bleibt nur die Schnellzeile.
    pub strip: RwSignal<bool>,
}

fn new_id() -> String {
    let now = js_sys::Date::now() as u64;
    let rnd = (js_sys::Math::random() * 1_679_616.0) as u32;
    format!("{now:x}{rnd:04x}")
}

impl Store {
    pub fn new() -> Self {
        let settings: Settings = load(K_SETTINGS).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut docs: Vec<DocMeta> = load(K_DOCS).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        docs.retain(|d| load(&doc_key(&d.id)).is_some());
        let recents: Vec<String> = load(K_RECENT).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let coarse = window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|m| m.matches());

        let store = Store {
            settings: RwSignal::new(settings),
            docs: RwSignal::new(docs),
            current: RwSignal::new(String::new()),
            text: RwSignal::new(String::new()),
            sel: RwSignal::new((0, 0)),
            recents: RwSignal::new(recents),
            info: RwSignal::new(None),
            drawer: RwSignal::new(false),
            menu: RwSignal::new(false),
            dialog: RwSignal::new(Dialog::None),
            toast: RwSignal::new(None),
            ta: NodeRef::new(),
            coarse,
            storage_error: RwSignal::new(false),
            strip: RwSignal::new(false),
        };

        if store.docs.with_untracked(Vec::is_empty) {
            let en = store.settings.with_untracked(|s| s.en);
            store.create(crate::texts::welcome(en));
        } else {
            let wanted = load(K_CURRENT).unwrap_or_default();
            let id = store.docs.with_untracked(|d| {
                d.iter().find(|m| m.id == wanted).or_else(|| d.iter().max_by(|a, b| a.updated.total_cmp(&b.updated))).map(|m| m.id.clone())
            });
            if let Some(id) = id {
                store.load_into_state(&id);
            }
        }

        Effect::new(move |_| {
            let s = store.settings.get();
            if let Ok(json) = serde_json::to_string(&s) {
                save(K_SETTINGS, &json);
            }
        });
        store
    }

    pub fn en(&self) -> bool {
        self.settings.with(|s| s.en)
    }

    /// Text in der Sprache der Oberfläche (reaktiv).
    pub fn t(&self, de: &'static str, en: &'static str) -> &'static str {
        if self.en() { en } else { de }
    }

    /// Wie `t`, aber ohne Abhängigkeit (für Ereignisbehandlung).
    pub fn tu(&self, de: &'static str, en: &'static str) -> &'static str {
        if self.settings.with_untracked(|s| s.en) { en } else { de }
    }

    /// Bedienung mit dem Finger: Palette dient als Tastatur.
    pub fn touch(&self) -> bool {
        self.settings.with(|s| match s.touch.as_str() {
            "on" => true,
            "off" => false,
            _ => self.coarse,
        })
    }

    /// Die Palette ersetzt gerade die Bildschirmtastatur.
    pub fn ipa_keys(&self) -> bool {
        self.touch() && self.settings.with(|s| s.palette) && !self.strip.get()
    }

    fn save_index(&self) {
        let ok = self.docs.with_untracked(|d| serde_json::to_string(d).ok()).is_some_and(|j| save(K_DOCS, &j));
        if !ok {
            self.storage_error.set(true);
        }
    }

    fn load_into_state(&self, id: &str) {
        let body = load(&doc_key(id)).unwrap_or_default();
        self.text.set(body);
        self.current.set(id.to_string());
        self.sel.set((0, 0));
        save(K_CURRENT, id);
    }

    /// Legt ein Dokument an und öffnet es.
    pub fn create(&self, body: &str) -> String {
        let id = new_id();
        if !save(&doc_key(&id), body) {
            self.storage_error.set(true);
        }
        let meta = DocMeta { id: id.clone(), title: text::title_of(body), updated: js_sys::Date::now() };
        self.docs.update(|d| d.push(meta));
        self.save_index();
        self.load_into_state(&id);
        id
    }

    pub fn open(&self, id: &str) {
        if self.current.with_untracked(|c| c == id) {
            return;
        }
        self.load_into_state(id);
    }

    /// Löscht ein Dokument; war es das letzte, entsteht ein leeres.
    pub fn delete(&self, id: &str) {
        remove(&doc_key(id));
        self.docs.update(|d| d.retain(|m| m.id != id));
        self.save_index();
        if self.current.with_untracked(|c| c == id) {
            let next = self.docs.with_untracked(|d| d.iter().max_by(|a, b| a.updated.total_cmp(&b.updated)).map(|m| m.id.clone()));
            match next {
                Some(n) => self.load_into_state(&n),
                None => {
                    self.create("");
                }
            }
        }
    }

    /// Übernimmt den Text aus dem Eingabefeld und sichert ihn.
    pub fn on_text(&self, value: String) {
        let id = self.current.get_untracked();
        if id.is_empty() {
            return;
        }
        let ok = save(&doc_key(&id), &value);
        self.storage_error.set(!ok);
        let title = text::title_of(&value);
        let now = js_sys::Date::now();
        let changed = self.docs.with_untracked(|d| d.iter().any(|m| m.id == id && m.title != title));
        if changed {
            self.docs.update(|d| {
                if let Some(m) = d.iter_mut().find(|m| m.id == id) {
                    m.title = title;
                    m.updated = now;
                }
            });
        } else {
            self.docs.update_untracked(|d| {
                if let Some(m) = d.iter_mut().find(|m| m.id == id) {
                    m.updated = now;
                }
            });
        }
        self.save_index();
        self.text.set(value);
    }

    pub fn title(&self) -> String {
        let id = self.current.get();
        self.docs.with(|d| d.iter().find(|m| m.id == id).map(|m| m.title.clone())).unwrap_or_default()
    }

    pub fn title_untracked(&self) -> String {
        let id = self.current.get_untracked();
        self.docs.with_untracked(|d| d.iter().find(|m| m.id == id).map(|m| m.title.clone())).unwrap_or_default()
    }

    /// Merkt sich eine benutzte Taste. Schon gemerkte Tasten behalten ihren
    /// Platz, damit die Zeile nicht unter dem Finger springt.
    pub fn remember(&self, key: &str) {
        if self.recents.with_untracked(|r| r.iter().any(|k| k == key)) {
            return;
        }
        self.recents.update(|r| {
            r.insert(0, key.to_string());
            r.truncate(MAX_RECENT);
        });
        if let Some(json) = self.recents.with_untracked(|r| serde_json::to_string(r).ok()) {
            save(K_RECENT, &json);
        }
    }

    pub fn say(&self, msg: impl Into<String>) {
        let msg = msg.into();
        self.toast.set(Some(msg.clone()));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.with_untracked(|t| t.as_deref() == Some(msg.as_str())) {
                    toast.set(None);
                }
            },
            std::time::Duration::from_millis(2600),
        );
    }
}

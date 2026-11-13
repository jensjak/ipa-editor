//! Rahmen der Anwendung: Kopfzeile, Aufteilung in Arbeitsfläche und Palette.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::dom;
use crate::editor::{self, Workspace};
use crate::icons::icon;
use crate::palette::Palette;
use crate::panels::{self, Dialogs, Drawer, Menu, Toast};
use crate::store::{Dialog, Store};

/// Breite, Höhe und Falz des Fensters. Falz: 1 = zwei Hälften nebeneinander,
/// 2 = zwei Hälften übereinander (Foldables und Geräte mit zwei Bildschirmen).
fn viewport() -> (f64, f64, u8) {
    let w = window();
    let size = |v: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let matches = |q: &str| w.match_media(q).ok().flatten().is_some_and(|m| m.matches());
    let fold = if matches("(horizontal-viewport-segments: 2)") {
        1
    } else if matches("(vertical-viewport-segments: 2)") {
        2
    } else {
        0
    };
    (size(w.inner_width()), size(w.inner_height()), fold)
}

fn editor_focused() -> bool {
    document().active_element().is_some_and(|el| el.class_list().contains("ed"))
}

#[component]
pub fn App() -> impl IntoView {
    let store = Store::new();
    provide_context(store);

    let vp = RwSignal::new(viewport());
    window_event_listener(leptos::ev::resize, move |_| {
        let now = viewport();
        if vp.get_untracked() != now {
            vp.set(now);
        }
    });

    // Erscheinungsbild, Schrift und Sprache am Wurzelelement.
    Effect::new(move |_| {
        let s = store.settings.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", &s.theme);
            let _ = root.set_attribute("data-font", &s.font);
            let _ = root.set_attribute("lang", if s.en { "en" } else { "de" });
            if let Some(el) = root.dyn_ref::<web_sys::HtmlElement>() {
                let _ = el.style().set_property("--ed-size", &format!("{}px", s.size));
            }
        }
    });
    Effect::new(move |_| {
        let title = store.title();
        document().set_title(&if title.is_empty() { "IPA-Editor".to_string() } else { format!("{title} – IPA-Editor") });
    });

    window_event_listener(leptos::ev::keydown, move |ev| {
        let key = ev.key();
        if key == "Escape" {
            if store.menu.get_untracked() {
                store.menu.set(false);
            } else if store.dialog.get_untracked() != Dialog::None {
                store.dialog.set(Dialog::None);
            } else if store.drawer.get_untracked() {
                store.drawer.set(false);
            }
            return;
        }
        // AltGr meldet sich unter Windows als Strg+Alt und ist kein Kürzel.
        if !(ev.ctrl_key() || ev.meta_key()) || ev.alt_key() || ev.shift_key() {
            return;
        }
        match key.to_lowercase().as_str() {
            "s" => panels::export(store, "md"),
            "e" => store.settings.update(|s| s.palette = !s.palette),
            // Nicht jede Webansicht druckt von selbst (WebKitGTK, Android).
            "p" => panels::print(store),
            "b" if editor_focused() => editor::bold(store),
            "i" if editor_focused() => editor::italic(store),
            "k" if editor_focused() => editor::link(store),
            _ => return,
        }
        ev.prevent_default();
    });
    window_event_listener_untyped("beforeprint", move |_| panels::fill_print(store));
    // Die Formatierung der Vorschau kommt aus dem Kern, damit Export und App gleich aussehen.
    if let (Some(head), Ok(style)) = (document().head(), document().create_element("style")) {
        style.set_text_content(Some(ipa_core::markdown::CONTENT_CSS));
        let _ = head.append_child(&style);
    }
    dom::register_sw();

    let dock_pref = Memo::new(move |_| store.settings.with(|s| s.dock.clone()));
    let dock = Memo::new(move |_| {
        let (w, h, fold) = vp.get();
        // Neben der Bildschirmtastatur bleibt nur die Schnellzeile, immer unten.
        if store.touch() && store.strip.get() {
            return "bottom";
        }
        match dock_pref.get().as_str() {
            "bottom" => "bottom",
            "right" => "right",
            "left" => "left",
            _ if fold == 1 => "right",
            _ if fold == 2 => "bottom",
            _ if w >= 1100.0 || (h <= 520.0 && w >= 640.0) => "right",
            _ => "bottom",
        }
    });
    let open = Memo::new(move |_| store.settings.with(|s| s.palette));
    let mode = Memo::new(move |_| store.settings.with(|s| s.mode.clone()));
    let sizes = Memo::new(move |_| store.settings.with(|s| (s.pal_w, s.pal_h)));
    let app_class = move || {
        let (_, _, fold) = vp.get();
        let mut c = format!("app dock-{}", dock.get());
        if open.get() {
            c.push_str(" pal-open");
        }
        let strip = store.touch() && store.strip.get();
        if dock_pref.get() == "auto" && fold > 0 && !strip {
            c.push_str(if fold == 1 { " fold-h" } else { " fold-v" });
        }
        if store.touch() {
            c.push_str(" touch");
        }
        if strip {
            c.push_str(" strip");
        }
        c
    };

    // Trennlinie zwischen Arbeitsfläche und Palette ziehen.
    let main: NodeRef<leptos::html::Div> = NodeRef::new();
    let split: NodeRef<leptos::html::Div> = NodeRef::new();
    let dragging = RwSignal::new(false);
    let on_down = move |ev: leptos::ev::PointerEvent| {
        ev.prevent_default();
        if let Some(el) = split.get_untracked() {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
        dragging.set(true);
    };
    let on_move = move |ev: leptos::ev::PointerEvent| {
        if !dragging.get_untracked() {
            return;
        }
        let Some(rect) = main.get_untracked().map(|m| m.get_bounding_client_rect()) else { return };
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        match dock.get_untracked() {
            "right" => store.settings.update(|s| s.pal_w = ((rect.right() - x) / rect.width().max(1.0)).clamp(0.22, 0.72)),
            "left" => store.settings.update(|s| s.pal_w = ((x - rect.left()) / rect.width().max(1.0)).clamp(0.22, 0.72)),
            _ => store.settings.update(|s| s.pal_h = ((rect.bottom() - y) / rect.height().max(1.0)).clamp(0.18, 0.78)),
        }
    };
    let on_up = move |_| dragging.set(false);

    let mode_button = move |id: &'static str, ic: &'static str, de: &'static str, en: &'static str| {
        view! {
            <button type="button" role="radio" class:on=move || mode.get() == id title=move || store.t(de, en) aria-label=move || store.t(de, en)
                on:click=move |_| store.settings.update(|s| s.mode = id.to_string())>
                {icon(ic)}
            </button>
        }
    };

    view! {
        <div class=app_class>
            <header class="bar">
                <button type="button" class="hb" title=move || store.t("Dokumente", "Documents") aria-label=move || store.t("Dokumente", "Documents")
                    on:click=move |_| store.drawer.update(|d| *d = !*d)>{icon("menu")}</button>
                <button type="button" class="title" on:click=move |_| store.drawer.set(true)>
                    {move || {
                        let t = store.title();
                        if t.is_empty() { store.t("Ohne Titel", "Untitled").to_string() } else { t }
                    }}
                </button>
                <div class="seg modes" role="radiogroup">
                    {mode_button("write", "edit", "Schreiben", "Write")}
                    {mode_button("split", "split", "Geteilt", "Split")}
                    {mode_button("preview", "eye", "Vorschau", "Preview")}
                </div>
                <button type="button" class="ipa" class:on=move || open.get() title=move || store.t("Palette (Strg+E)", "Palette (Ctrl+E)")
                    aria-label=move || store.t("Palette", "Palette") aria-pressed=move || if open.get() { "true" } else { "false" }
                    on:click=move |_| store.settings.update(|s| s.palette = !s.palette)>"IPA"</button>
                <button type="button" class="hb" title=move || store.t("Menü", "Menu") aria-label=move || store.t("Menü", "Menu")
                    on:click=move |_| store.menu.update(|m| *m = !*m)>{icon("more")}</button>
            </header>
            <div class="main" node_ref=main style=move || {
                let (w, h) = sizes.get();
                format!("--pal-w:{w:.4};--pal-h:{h:.4}")
            }>
                <Workspace />
                <div class="split" node_ref=split class:drag=move || dragging.get() on:pointerdown=on_down on:pointermove=on_move on:pointerup=on_up
                    on:pointercancel=on_up></div>
                <aside class="pal" aria-label=move || store.t("Palette", "Palette")>
                    <Palette />
                </aside>
            </div>
            <Drawer />
            <Menu />
            <Dialogs />
            <Toast />
        </div>
        <article id="print" class="md"></article>
    }
}

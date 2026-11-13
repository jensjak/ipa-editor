//! Arbeitsfläche: Werkzeugleiste, Eingabefeld, Vorschau und Statuszeile.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use ipa_core::edit::{self, Prefix};
use ipa_core::text::utf16_to_byte;
use ipa_core::{markdown, text, xsampa};

use crate::dom;
use crate::icons::icon;
use crate::store::Store;

fn exec(cmd: &str) {
    if let Ok(doc) = document().dyn_into::<web_sys::HtmlDocument>() {
        let _ = doc.exec_command(cmd);
    }
}

fn tool(store: Store, de: &'static str, en: &'static str, content: AnyView, act: impl Fn() + 'static) -> AnyView {
    view! {
        <button type="button" class="tb" title=move || store.t(de, en) aria-label=move || store.t(de, en) on:click=move |_| act()>
            {content}
        </button>
    }
    .into_any()
}

fn label(s: &'static str) -> AnyView {
    view! { <span class="tl">{s}</span> }.into_any()
}

pub fn bold(store: Store) {
    store.apply(|src, s, e| edit::wrap(src, s, e, "**", "**"));
}

pub fn italic(store: Store) {
    store.apply(|src, s, e| edit::wrap(src, s, e, "*", "*"));
}

pub fn link(store: Store) {
    store.apply(edit::link);
}

fn gloss(store: Store) {
    let (block, first) = if store.tu("", "x") == "x" {
        ("```gloss\nobject language word by word\ngloss word by word\n'Free translation'\n```", "object language word by word")
    } else {
        ("```gloss\nObjektsprache Wort für Wort\nGlosse Wort für Wort\n‚Freie Übersetzung‘\n```", "Objektsprache Wort für Wort")
    };
    store.apply(|src, s, e| edit::block(src, s, e, block, (9, 9 + first.len())));
}

fn table(store: Store) {
    let (block, first) = if store.tu("", "x") == "x" {
        ("| Sound | Example | Transcription |\n|---|---|---|\n|  |  |  |", "Sound")
    } else {
        ("| Laut | Beispiel | Umschrift |\n|---|---|---|\n|  |  |  |", "Laut")
    };
    store.apply(|src, s, e| edit::block(src, s, e, block, (2, 2 + first.len())));
}

#[component]
fn Toolbar() -> impl IntoView {
    let store = expect_context::<Store>();
    let wrap = move |open: &'static str, close: &'static str| move || store.apply(|src, s, e| edit::wrap(src, s, e, open, close));
    let prefix = move |kind: Prefix| move || store.apply(|src, s, e| edit::line_prefix(src, s, e, kind));
    let heading = move |level: usize| move || store.apply(|src, s, _| edit::heading(src, s, level));
    let keep_focus = move |ev: leptos::ev::MouseEvent| ev.prevent_default();

    view! {
        <div class="toolbar" role="toolbar" on:mousedown=keep_focus>
            {tool(store, "Rückgängig (Strg+Z)", "Undo (Ctrl+Z)", icon("undo"), move || {
                exec("undo");
                store.sync();
            })}
            {tool(store, "Wiederholen (Strg+Y)", "Redo (Ctrl+Y)", icon("redo"), move || {
                exec("redo");
                store.sync();
            })}
            <span class="tsep"></span>
            {tool(store, "Phonetische Umschrift [ ]", "Phonetic transcription [ ]", label("[a]"), wrap("[", "]"))}
            {tool(store, "Phonemische Umschrift / /", "Phonemic transcription / /", label("/a/"), wrap("/", "/"))}
            {tool(store, "Schreibung ⟨ ⟩", "Orthography ⟨ ⟩", label("⟨a⟩"), wrap("⟨", "⟩"))}
            <span class="tsep"></span>
            {tool(store, "Fett (Strg+B)", "Bold (Ctrl+B)", view! { <b class="tl">"B"</b> }.into_any(), move || bold(store))}
            {tool(store, "Kursiv (Strg+I)", "Italic (Ctrl+I)", view! { <i class="tl serif">"I"</i> }.into_any(), move || italic(store))}
            {tool(store, "Hochgestellt, z. B. Tonziffern", "Superscript, e.g. tone digits", view! { <span class="tl">"x"<sup>"5"</sup></span> }.into_any(), wrap("^", "^"))}
            {tool(store, "Code", "Code", icon("code"), wrap("`", "`"))}
            <span class="tsep"></span>
            {tool(store, "Überschrift 1", "Heading 1", label("H1"), heading(1))}
            {tool(store, "Überschrift 2", "Heading 2", label("H2"), heading(2))}
            {tool(store, "Überschrift 3", "Heading 3", label("H3"), heading(3))}
            <span class="tsep"></span>
            {tool(store, "Liste", "Bullet list", icon("ul"), prefix(Prefix::Bullet))}
            {tool(store, "Nummerierte Liste", "Numbered list", icon("ol"), prefix(Prefix::Ordered))}
            {tool(store, "Aufgabenliste", "Task list", icon("task"), prefix(Prefix::Task))}
            {tool(store, "Zitat", "Quote", icon("quote"), prefix(Prefix::Quote))}
            <span class="tsep"></span>
            {tool(store, "Link (Strg+K)", "Link (Ctrl+K)", icon("link"), move || link(store))}
            {tool(store, "Tabelle", "Table", icon("table"), move || table(store))}
            {tool(store, "Interlinearglosse", "Interlinear gloss", label("Gl"), move || gloss(store))}
        </div>
    }
}

#[component]
fn StatusBar() -> impl IntoView {
    let store = expect_context::<Store>();
    let stats = Memo::new(move |_| store.text.with(|t| text::stats(t)));
    let selected = Memo::new(move |_| {
        let (s, e) = store.sel.get();
        if s == e {
            return 0;
        }
        store.text.with(|t| text::stats(&t[utf16_to_byte(t, s)..utf16_to_byte(t, e)]).chars)
    });
    let live = Memo::new(move |_| store.settings.with(|s| s.live));

    view! {
        <div class="status">
            <span>{move || stats.get().chars} " " {move || store.t("Zeichen", "characters")}</span>
            <span>{move || stats.get().words} " " {move || store.t("Wörter", "words")}</span>
            <Show when=move || selected.get() != 0>
                <span>{move || selected.get()} " " {move || store.t("ausgewählt", "selected")}</span>
            </Show>
            <span class="grow"></span>
            <Show when=move || store.storage_error.get()>
                <span class="warn">{move || store.t("Speichern fehlgeschlagen: Speicher voll?", "Saving failed: storage full?")}</span>
            </Show>
            <button type="button" class="chip" class:on=move || live.get() on:mousedown=move |ev| ev.prevent_default()
                title=move || store.t("X-SAMPA beim Tippen umwandeln", "Convert X-SAMPA while typing")
                on:click=move |_| store.settings.update(|s| s.live = !s.live)>"X-SAMPA"</button>
        </div>
    }
}

#[component]
pub fn Workspace() -> impl IntoView {
    let store = expect_context::<Store>();
    let mode = Memo::new(move |_| store.settings.with(|s| s.mode.clone()));
    let spell = Memo::new(move |_| store.settings.with(|s| s.spell));
    let html = Memo::new(move |_| if mode.get() == "write" { String::new() } else { store.text.with(|t| markdown::render(t)) });
    let preview: NodeRef<leptos::html::Article> = NodeRef::new();

    // Dokumentwechsel: Text ins (ungesteuerte) Eingabefeld legen.
    Effect::new(move |_| {
        store.current.track();
        if let Some(el) = store.ta.get() {
            // Safari kennt das Attribut, der Standard (noch) nicht.
            let _ = el.set_attribute("autocorrect", "off");
            let text = store.text.get_untracked();
            if el.value() != text {
                el.set_value(&text);
                let _ = el.set_selection_range(0, 0);
                el.set_scroll_top(0);
            }
        }
    });

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() != "Enter" || ev.shift_key() || ev.ctrl_key() || ev.meta_key() || ev.alt_key() || ev.is_composing() {
            return;
        }
        let Some(el) = store.textarea() else { return };
        let value = el.value();
        let (s, e) = dom::selection(&el);
        if let Some(step) = edit::newline(&value, utf16_to_byte(&value, s), utf16_to_byte(&value, e)) {
            ev.prevent_default();
            store.apply(move |_, _, _| step);
        }
    };

    // X-SAMPA beim Tippen: den Tastendruck abfangen und selbst einfügen.
    let on_beforeinput = move |ev: web_sys::InputEvent| {
        if !store.settings.with_untracked(|s| s.live) || ev.is_composing() || ev.input_type() != "insertText" {
            return;
        }
        let Some(data) = ev.data() else { return };
        let mut it = data.chars();
        let (Some(ch), None) = (it.next(), it.next()) else { return };
        let Some(el) = store.textarea() else { return };
        let (s, e) = dom::selection(&el);
        if s != e {
            return;
        }
        let value = el.value();
        let before = &value[..utf16_to_byte(&value, s)];
        if let Some(step) = xsampa::live(before, ch) {
            ev.prevent_default();
            let remove: usize = before.chars().rev().take(step.remove).map(char::len_utf16).sum();
            store.replace(s - remove, s, &step.insert, None);
        }
    };

    let on_scroll = move |_| {
        if mode.get_untracked() != "split" {
            return;
        }
        let (Some(el), Some(pv)) = (store.textarea(), preview.get_untracked()) else { return };
        let range = (el.scroll_height() - el.client_height()).max(1) as f64;
        let ratio = (el.scroll_top() as f64 / range).clamp(0.0, 1.0);
        let target = ratio * (pv.scroll_height() - pv.client_height()).max(0) as f64;
        pv.set_scroll_top(target as i32);
    };

    let on_preview_click = move |ev: leptos::ev::MouseEvent| {
        let Some(a) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|el| el.closest("a").ok().flatten()) else {
            return;
        };
        ev.prevent_default();
        let href = a.get_attribute("href").unwrap_or_default();
        if let Some(id) = href.strip_prefix('#') {
            if let Some(target) = document().get_element_by_id(id) {
                target.scroll_into_view();
            }
        } else if href.starts_with("https://") || href.starts_with("http://") || href.starts_with("mailto:") {
            dom::open_external(&href);
        }
    };

    view! {
        <section class="work">
            <Toolbar />
            <div class=move || format!("panes mode-{}", mode.get())>
                <textarea class="ed" node_ref=store.ta autocomplete="off" autocapitalize="off"
                    spellcheck=move || if spell.get() { "true" } else { "false" }
                    inputmode=move || if store.ipa_keys() { "none" } else { "text" }
                    placeholder=move || store.t("Hier schreiben …", "Write here …")
                    aria-label=move || store.t("Text", "Text")
                    on:input=move |_| store.sync()
                    on:beforeinput=on_beforeinput
                    on:keydown=on_keydown
                    on:keyup=move |_| store.sync_sel()
                    on:pointerup=move |_| store.sync_sel()
                    on:select=move |_| store.sync_sel()
                    on:focus=move |_| store.sync_sel()
                    on:scroll=on_scroll></textarea>
                <article class="md preview" node_ref=preview inner_html=move || html.get() on:click=on_preview_click></article>
            </div>
            <StatusBar />
        </section>
    }
}

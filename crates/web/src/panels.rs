//! Dokumentliste, Menü, Einstellungen, Hilfe und Meldungen.

use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};

use ipa_core::langs;
use ipa_core::{markdown, text};

use crate::dom;
use crate::icons::icon;
use crate::store::{Dialog, Settings, Store};
use crate::texts;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn stem(store: Store) -> String {
    let stem = text::file_stem(&store.title_untracked());
    if stem.is_empty() { store.tu("dokument", "document").to_string() } else { stem }
}

/// Sichert das Dokument als Datei (`md` oder `html`).
pub fn export(store: Store, kind: &'static str) {
    let body = store.text.get_untracked();
    let name = format!("{}.{kind}", stem(store));
    let (mime, content) = if kind == "html" {
        let s = store.settings.get_untracked();
        let title = store.title_untracked();
        ("text/html", markdown::export_html(&title, &body, if s.en { "en" } else { "de" }, s.font != "sans"))
    } else {
        ("text/markdown", body)
    };
    spawn_local(async move {
        let result = JsFuture::from(dom::save_file(&name, mime, &content)).await.ok().and_then(|v| v.as_string());
        match result.as_deref() {
            Some("saved") if dom::is_native() => store.say(store.tu("Gespeichert", "Saved")),
            Some("saved") => store.say(format!("{} {name}", store.tu("Gesichert als", "Saved as"))),
            Some("cancelled") => {}
            _ => store.say(store.tu("Speichern fehlgeschlagen", "Saving failed")),
        }
    });
}

fn copy(store: Store, rich: bool) {
    let body = store.text.get_untracked();
    spawn_local(async move {
        let promise = if rich {
            let html = format!("<div style=\"font-family:'Charis SIL',Charis,'Gentium Plus','Noto Serif',serif\">{}</div>", markdown::render(&body));
            dom::copy_rich(&html, &body)
        } else {
            dom::copy_text(&body)
        };
        let ok = JsFuture::from(promise).await.ok().and_then(|v| v.as_bool()).unwrap_or(false);
        store.say(if ok { store.tu("Kopiert", "Copied") } else { store.tu("Kopieren nicht möglich", "Copying failed") });
    });
}

/// Füllt den Druckbereich; aufgerufen vor jedem Druck.
pub fn fill_print(store: Store) {
    if let Some(el) = document().get_element_by_id("print") {
        el.set_inner_html(&store.text.with_untracked(|t| markdown::render(t)));
    }
}

pub fn print(store: Store) {
    if !dom::can_print() {
        return;
    }
    fill_print(store);
    let _ = window().print();
}

fn import(store: Store, input: web_sys::HtmlInputElement) {
    let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
    spawn_local(async move {
        match JsFuture::from(file.text()).await.ok().and_then(|v| v.as_string()) {
            Some(body) => {
                store.create(&body.replace("\r\n", "\n"));
                store.say(format!("{} {}", file.name(), store.tu("geöffnet", "opened")));
            }
            None => store.say(store.tu("Datei nicht lesbar", "Could not read the file")),
        }
        input.set_value("");
    });
}

fn new_doc(store: Store) {
    store.create("");
    store.drawer.set(false);
    if let Some(el) = store.textarea() {
        let _ = el.focus();
    }
}

fn date(ms: f64, en: bool) -> String {
    let d = js_sys::Date::new(&JsValue::from_f64(ms));
    String::from(d.to_locale_date_string(if en { "en-GB" } else { "de-DE" }, &JsValue::UNDEFINED))
}

#[component]
pub fn Drawer() -> impl IntoView {
    let store = expect_context::<Store>();
    let confirm: RwSignal<Option<String>> = RwSignal::new(None);
    let close = move || {
        store.drawer.set(false);
        confirm.set(None);
    };
    let sorted = move || {
        let mut docs = store.docs.get();
        docs.sort_by(|a, b| b.updated.total_cmp(&a.updated));
        docs
    };

    view! {
        <div class="scrim" class:on=move || store.drawer.get() on:click=move |_| close()></div>
        <nav class="drawer" class:on=move || store.drawer.get() aria-label=move || store.t("Dokumente", "Documents")>
            <div class="dhead">
                <strong>{move || store.t("Dokumente", "Documents")}</strong>
                <button type="button" class="btn accent" on:click=move |_| new_doc(store)>
                    {icon("plus")} <span>{move || store.t("Neu", "New")}</span>
                </button>
            </div>
            <ul class="dlist">
                {move || {
                    let en = store.en();
                    let current = store.current.get();
                    sorted()
                        .into_iter()
                        .map(|d| {
                            let (id, id2, id3, id4) = (d.id.clone(), d.id.clone(), d.id.clone(), d.id.clone());
                            let active = d.id == current;
                            let title = if d.title.is_empty() { store.t("Ohne Titel", "Untitled").to_string() } else { d.title.clone() };
                            view! {
                                <li class="ditem" class:on=active>
                                    <button type="button" class="dopen" on:click=move |_| {
                                        store.open(&id);
                                        close();
                                    }>
                                        <span class="dt">{title}</span>
                                        <span class="dd">{date(d.updated, en)}</span>
                                    </button>
                                    <Show when=move || confirm.get().as_deref() == Some(id2.as_str())
                                        fallback=move || {
                                            let id = id3.clone();
                                            view! {
                                                <button type="button" class="ib" title=store.t("Löschen", "Delete") aria-label=store.t("Löschen", "Delete")
                                                    on:click=move |_| confirm.set(Some(id.clone()))>{icon("trash")}</button>
                                            }
                                        }>
                                        <span class="dconf">
                                            <button type="button" class="btn danger" on:click={
                                                let id = id4.clone();
                                                move |_| {
                                                    store.delete(&id);
                                                    confirm.set(None);
                                                }
                                            }>{store.t("Löschen", "Delete")}</button>
                                            <button type="button" class="ib" aria-label=store.t("Abbrechen", "Cancel") on:click=move |_| confirm.set(None)>{icon("close")}</button>
                                        </span>
                                    </Show>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            <p class="dnote">{move || store.t("Gespeichert nur auf diesem Gerät.", "Stored on this device only.")}</p>
        </nav>
    }
}

fn item(store: Store, ic: &'static str, de: &'static str, en: &'static str, act: impl Fn() + 'static) -> AnyView {
    view! {
        <button type="button" class="mi" role="menuitem" on:click=move |_| {
            store.menu.set(false);
            act();
        }>
            {icon(ic)} <span>{move || store.t(de, en)}</span>
        </button>
    }
    .into_any()
}

#[component]
pub fn Menu() -> impl IntoView {
    let store = expect_context::<Store>();
    let file: NodeRef<leptos::html::Input> = NodeRef::new();

    view! {
        <input type="file" class="hidden" node_ref=file accept=".md,.markdown,.txt,text/markdown,text/plain"
            on:change=move |_| {
                if let Some(input) = file.get_untracked() {
                    import(store, input);
                }
            } />
        <Show when=move || store.menu.get()>
            <div class="scrim clear on" on:click=move |_| store.menu.set(false)></div>
            <div class="menu" role="menu">
                {item(store, "plus", "Neues Dokument", "New document", move || new_doc(store))}
                {item(store, "open", "Datei öffnen …", "Open file …", move || {
                    if let Some(input) = file.get_untracked() {
                        input.click();
                    }
                })}
                <hr />
                {item(store, "download", "Als Markdown sichern", "Save as Markdown", move || export(store, "md"))}
                {item(store, "html", "Als HTML sichern", "Save as HTML", move || export(store, "html"))}
                {dom::can_print().then(|| item(store, "print", "Drucken oder PDF", "Print or PDF", move || print(store)))}
                <hr />
                {item(store, "copy", "Text kopieren", "Copy text", move || copy(store, false))}
                {item(store, "copy", "Formatiert kopieren", "Copy formatted", move || copy(store, true))}
                <hr />
                {item(store, "settings", "Einstellungen", "Settings", move || store.dialog.set(Dialog::Settings))}
                {item(store, "help", "Hilfe", "Help", move || store.dialog.set(Dialog::Help))}
                {item(store, "shield", "Datenschutz", "Privacy", move || store.dialog.set(Dialog::Privacy))}
            </div>
        </Show>
    }
}

type Options = &'static [(&'static str, &'static str, &'static str)];

/// Auswahl aus wenigen Werten als Knopfreihe.
fn choice(store: Store, de: &'static str, en: &'static str, get: fn(&Settings) -> String, set: fn(&mut Settings, &str), options: Options) -> AnyView {
    view! {
        <div class="row">
            <span class="rlabel">{move || store.t(de, en)}</span>
            <div class="seg" role="radiogroup">
                {options
                    .iter()
                    .map(|&(value, o_de, o_en)| {
                        view! {
                            <button type="button" role="radio" class:on=move || store.settings.with(|s| get(s) == value)
                                on:click=move |_| store.settings.update(|s| set(s, value))>
                                {move || store.t(o_de, o_en)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
    .into_any()
}

fn toggle(store: Store, de: &'static str, en: &'static str, get: fn(&Settings) -> bool, set: fn(&mut Settings, bool)) -> AnyView {
    view! {
        <label class="row check">
            <span class="rlabel">{move || store.t(de, en)}</span>
            <input type="checkbox" prop:checked=move || store.settings.with(get) on:change=move |ev| store.settings.update(|s| set(s, event_target_checked(&ev))) />
        </label>
    }
    .into_any()
}

#[component]
fn SettingsBody() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = Memo::new(move |_| store.settings.with(|s| s.lang.clone()));
    let size = Memo::new(move |_| store.settings.with(|s| s.size));

    view! {
        {choice(store, "Sprache", "Language", |s| if s.en { "en".into() } else { "de".into() }, |s, v| s.en = v == "en",
            &[("de", "Deutsch", "Deutsch"), ("en", "English", "English")])}
        {choice(store, "Erscheinungsbild", "Appearance", |s| s.theme.clone(), |s, v| s.theme = v.into(),
            &[("auto", "System", "System"), ("light", "Hell", "Light"), ("dark", "Dunkel", "Dark")])}
        {choice(store, "Schrift", "Typeface", |s| s.font.clone(), |s, v| s.font = v.into(),
            &[("serif", "Charis (Serifen)", "Charis (serif)"), ("sans", "Noto Sans", "Noto Sans")])}
        <label class="row">
            <span class="rlabel">{move || store.t("Schriftgröße", "Font size")} " " <output>{move || size.get()}</output></span>
            <input type="range" min="14" max="30" step="1" prop:value=move || size.get().to_string()
                on:input=move |ev| {
                    if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                        store.settings.update(|s| s.size = v.clamp(14, 30));
                    }
                } />
        </label>
        {choice(store, "Palette", "Palette", |s| s.dock.clone(), |s, v| s.dock = v.into(),
            &[("auto", "Automatisch", "Automatic"), ("bottom", "Unten", "Bottom"), ("right", "Rechts", "Right"), ("left", "Links", "Left")])}
        {choice(store, "Palette statt Bildschirmtastatur", "Palette replaces on-screen keyboard", |s| s.touch.clone(), |s, v| s.touch = v.into(),
            &[("auto", "Automatisch", "Automatic"), ("on", "Ja", "Yes"), ("off", "Nein", "No")])}
        <label class="row">
            <span class="rlabel">{move || store.t("Laute hervorheben", "Highlight sounds")}</span>
            <select on:change=move |ev| store.settings.update(|s| s.lang = event_target_value(&ev))>
                <option value="" selected=move || lang.get().is_empty()>{move || store.t("Alle Laute", "All sounds")}</option>
                {langs::LANGS
                    .iter()
                    .map(|l| view! { <option value=l.id selected=move || lang.get() == l.id>{move || store.t(l.de, l.en)}</option> })
                    .collect_view()}
            </select>
        </label>
        {toggle(store, "X-SAMPA beim Tippen umwandeln", "Convert X-SAMPA while typing", |s| s.live, |s, v| s.live = v)}
        {toggle(store, "Rechtschreibprüfung", "Spell checking", |s| s.spell, |s, v| s.spell = v)}
        <p class="about">
            "IPA-Editor " {VERSION} " · "
            {move || store.t(
                "Freie Software unter der MIT-Lizenz. Schriften: Charis (SIL International) und Noto Sans (Google), beide unter der SIL Open Font License.",
                "Free software under the MIT licence. Typefaces: Charis (SIL International) and Noto Sans (Google), both under the SIL Open Font License.",
            )}
        </p>
    }
}

#[component]
pub fn Dialogs() -> impl IntoView {
    let store = expect_context::<Store>();
    let close = move || store.dialog.set(Dialog::None);
    let on_help_click = move |ev: leptos::ev::MouseEvent| {
        if ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|el| el.closest("a").ok().flatten()).is_some() {
            ev.prevent_default();
        }
    };

    view! {
        <Show when=move || store.dialog.get() != Dialog::None>
            <div class="modal" on:click=move |ev: leptos::ev::MouseEvent| {
                let on_backdrop = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.class_list().contains("modal"));
                if on_backdrop {
                    close();
                }
            }>
                <div class="sheet" role="dialog" aria-modal="true">
                    <div class="shead">
                        <strong>
                            {move || match store.dialog.get() {
                                Dialog::Help => store.t("Hilfe", "Help"),
                                Dialog::Privacy => store.t("Datenschutz", "Privacy"),
                                _ => store.t("Einstellungen", "Settings"),
                            }}
                        </strong>
                        <button type="button" class="ib" aria-label=move || store.t("Schließen", "Close") on:click=move |_| close()>{icon("close")}</button>
                    </div>
                    <div class="sbody">
                        {move || match store.dialog.get() {
                            Dialog::Help => view! { <article class="md" on:click=on_help_click inner_html=markdown::render(texts::help(store.en()))></article> }.into_any(),
                            Dialog::Privacy => view! { <article class="md" inner_html=markdown::render(texts::privacy(store.en()))></article> }.into_any(),
                            _ => view! { <SettingsBody /> }.into_any(),
                        }}
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn Toast() -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        <div class="toast" role="status" class:on=move || store.toast.with(Option::is_some)>
            {move || store.toast.get().unwrap_or_default()}
        </div>
    }
}

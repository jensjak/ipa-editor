//! Die Zeichenpalette: Tabellen, Suche, Schnellzeile und Werkzeuge.
//!
//! Die Tasten entstehen als HTML-Text aus den Tabellen in `ipa_core::symbols`
//! und werden über ein gemeinsames Klick-Ereignis bedient (`data-t` trägt den
//! einzufügenden Text). Das hält den Seitenaufbau klein und schnell.

use std::fmt::Write;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use ipa_core::langs::{self, Lang};
use ipa_core::symbols::{self, Cat};
use ipa_core::{edit, pinyin, text, unicode, xsampa};

use crate::icons::icon;
use crate::store::Store;

/// Trennt öffnende und schließende Klammer in `data-wrap`.
const SEP: char = '\u{1f}';

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn name_of(t: &str, en: bool) -> String {
    if let Some(s) = symbols::find(t) {
        return if en { s.en.clone() } else { s.de.clone() };
    }
    let mut it = t.chars();
    match (it.next(), it.next()) {
        (Some(c), None) => unicode::name(c).to_lowercase(),
        _ => String::new(),
    }
}

fn label_of(t: &str) -> String {
    if t == "\u{A0}" { "NBSP".to_string() } else { symbols::key_label(t) }
}

fn key(out: &mut String, t: &str, en: bool, lang: Option<&Lang>, extra: &str) {
    let dim = lang.is_some_and(|l| !l.has(t));
    let _ = write!(
        out,
        r#"<button type="button" class="k{extra}{dim}{txt}" data-t="{t}" title="{title}">{label}</button>"#,
        dim = if dim { " dim" } else { "" },
        txt = if t == "\u{A0}" { " txt" } else { "" },
        t = esc(t),
        title = esc(&name_of(t, en)),
        label = esc(&label_of(t)),
    );
}

fn groups(out: &mut String, cats: &[Cat], en: bool, lang: Option<&Lang>) {
    out.push_str(r#"<div class="grps">"#);
    for &(cat, group, title_en, title_de) in symbols::GROUP_TITLES {
        if !cats.contains(&cat) {
            continue;
        }
        let _ = write!(out, r#"<section class="grp"><h4>{}</h4><div class="keys">"#, esc(if en { title_en } else { title_de }));
        for s in symbols::in_group(cat, group) {
            key(out, s.text, en, lang, "");
        }
        out.push_str("</div></section>");
    }
    out.push_str("</div>");
}

fn cons_html(en: bool, lang: Option<&Lang>) -> String {
    let mut out = String::with_capacity(24_000);
    out.push_str(r#"<div class="cgrid"><div class="crow chead"><span class="rl"></span>"#);
    for (name_en, name_de, n) in symbols::PLACE_CLASSES {
        let _ = write!(out, r#"<span class="cls" style="grid-column:span {}">{}</span>"#, n * 2, if en { name_en } else { name_de });
    }
    out.push_str(r#"</div><div class="crow chead"><span class="rl"></span>"#);
    for (name_en, name_de, short) in symbols::PLACES {
        let _ = write!(out, r#"<span class="pl" title="{}">{}</span>"#, if en { name_en } else { name_de }, short);
    }
    out.push_str("</div>");
    for m in symbols::MANNERS.iter() {
        let _ = write!(out, r#"<div class="crow"><span class="rl">{}</span>"#, esc(if en { m.label_en } else { m.label_de }));
        for (i, &cell) in m.cells.iter().enumerate() {
            let side = if i % 2 == 0 { " c0" } else { " c1" };
            match cell {
                "" => {
                    let _ = write!(out, r#"<span class="e{side}"></span>"#);
                }
                "#" => {
                    let _ = write!(out, r#"<span class="e x{side}"></span>"#);
                }
                t => key(&mut out, t, en, lang, side),
            }
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    groups(&mut out, &[Cat::OtherConsonant], en, lang);
    out
}

fn vowel_html(en: bool, lang: Option<&Lang>) -> String {
    let mut out = String::with_capacity(12_000);
    let heads = if en { ["Front", "Central", "Back"] } else { ["Vorn", "Zentral", "Hinten"] };
    out.push_str(r#"<div class="vwrap"><div class="vchart">"#);
    for (i, h) in heads.iter().enumerate() {
        let _ = write!(out, r#"<span class="vcol vcol{i}">{h}</span>"#);
    }
    out.push_str(
        r#"<svg class="vlines" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><path vector-effect="non-scaling-stroke" d="M0 0H100V100H45ZM15 33.33H100M30 66.67H100M50 0L72.5 100"/></svg>"#,
    );
    for (h, (name_en, _, short_de)) in symbols::HEIGHTS.iter().enumerate() {
        if h % 2 == 0 {
            let label = if en { capitalise(name_en) } else { short_de.to_string() };
            let _ = write!(out, r#"<span class="vrow" style="--y:{:.4}">{}</span>"#, h as f32 / 6.0, esc(&label));
        }
    }
    for v in symbols::VOWELS.iter() {
        let y = f32::from(v.height) / 6.0;
        let front = 0.45 * y;
        let x = front + v.back * (1.0 - front);
        let side = match v.rounded {
            Some(false) => " vk u",
            Some(true) => " vk r",
            None => " vk n",
        };
        let dim = lang.is_some_and(|l| !l.has(v.text));
        let _ = write!(
            out,
            r#"<button type="button" class="k{side}{dim}" style="--x:{x:.4};--y:{y:.4}" data-t="{t}" title="{title}">{t}</button>"#,
            dim = if dim { " dim" } else { "" },
            t = esc(v.text),
            title = esc(&name_of(v.text, en)),
        );
    }
    out.push_str("</div></div>");
    groups(&mut out, &[Cat::Vowel], en, lang);
    out
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn brackets_html(en: bool) -> String {
    let mut out = String::new();
    let _ = write!(out, r#"<section class="grp"><h4>{}</h4><div class="keys">"#, if en { "Wrap selection" } else { "Auswahl einklammern" });
    for &(open, close, name_en, name_de) in symbols::BRACKETS {
        let _ = write!(
            out,
            r#"<button type="button" class="k wide" data-wrap="{o}{SEP}{c}" title="{title}">{o}<i>…</i>{c}</button>"#,
            o = esc(open),
            c = esc(close),
            title = esc(if en { name_en } else { name_de }),
        );
    }
    out.push_str("</div></section>");
    out
}

fn hits_html(query: &str, en: bool) -> String {
    let q = query.trim();
    if q.is_empty() {
        let hint = if en {
            "Search by symbol, name, X-SAMPA or code point, e.g. “voiced uvular”, “S”, “U+0259”."
        } else {
            "Suche über Zeichen, Namen, X-SAMPA oder Codepunkt, z. B. „stimmhaft uvular“, „S“, „U+0259“."
        };
        return format!(r#"<p class="hint">{hint}</p>"#);
    }
    let mut hits = symbols::search(q);
    hits.sort_by_key(|h| h.rank);
    if hits.is_empty() {
        return format!(r#"<p class="hint">{}</p>"#, if en { "Nothing found." } else { "Nichts gefunden." });
    }
    let mut out = String::from(r#"<div class="hits">"#);
    for h in hits.iter().take(80) {
        let s = h.sym;
        let codes: Vec<String> = s.text.chars().map(unicode::code).collect();
        let sampa = xsampa::from_ipa(s.text).map(|x| format!("<code>{}</code>", esc(&x))).unwrap_or_default();
        let _ = write!(
            out,
            r#"<button type="button" class="hit" data-t="{t}"><span class="hg">{label}</span><span class="hn">{name}</span><span class="hc">{sampa}<span>{codes}</span></span></button>"#,
            t = esc(s.text),
            label = esc(&s.label()),
            name = esc(if en { &s.en } else { &s.de }),
            codes = codes.join(" "),
        );
    }
    out.push_str("</div>");
    out
}

fn quick_html(recents: &[String], lang: Option<&Lang>, en: bool) -> String {
    let mut out = String::new();
    if let Some(l) = lang {
        for q in l.quick {
            key(&mut out, q, en, None, " q");
        }
        if !recents.is_empty() {
            out.push_str(r#"<span class="qsep"></span>"#);
        }
    }
    for r in recents {
        if lang.is_some_and(|l| l.quick.contains(&r.as_str())) {
            continue;
        }
        key(&mut out, r, en, None, "");
    }
    if out.is_empty() {
        let _ = write!(out, r#"<span class="qhint">{}</span>"#, if en { "Recently used symbols appear here." } else { "Hier erscheinen zuletzt benutzte Zeichen." });
    }
    out
}

/// Anzeigeform, Name, Codepunkte und X-SAMPA für die Infozeile.
fn describe(t: &str, en: bool) -> (String, String, String, String) {
    if t.is_empty() || t == "\n" {
        return Default::default();
    }
    let short: String = t.chars().take(6).collect();
    let codes: Vec<String> = short.chars().map(unicode::code).collect();
    let mut name = name_of(&short, en);
    if name.is_empty() {
        let n = text::nfc(&short);
        if n != short {
            name = name_of(&n, en);
        }
    }
    let sampa = xsampa::from_ipa(&short).filter(|x| *x != short).unwrap_or_default();
    (label_of(&short), name, codes.join(" "), sampa)
}

const TABS: [(&str, &str, &str); 6] = [
    ("cons", "Konsonanten", "Consonants"),
    ("vow", "Vokale", "Vowels"),
    ("dia", "Diakritika", "Diacritics"),
    ("supra", "Supra & Töne", "Supra & tones"),
    ("sign", "Zeichen", "Signs"),
    ("tools", "Werkzeuge", "Tools"),
];

fn target_with(ev: &web_sys::Event, selector: &str) -> Option<web_sys::Element> {
    ev.target()?.dyn_into::<web_sys::Element>().ok()?.closest(selector).ok().flatten()
}

#[component]
pub fn Palette() -> impl IntoView {
    let store = expect_context::<Store>();
    let tab = Memo::new(move |_| store.settings.with(|s| s.tab.clone()));
    let en = Memo::new(move |_| store.settings.with(|s| s.en));
    let lang_id = Memo::new(move |_| store.settings.with(|s| s.lang.clone()));
    let query = RwSignal::new(String::new());

    let body = Memo::new(move |_| {
        let en = en.get();
        let lang = langs::get(&lang_id.get());
        match tab.get().as_str() {
            "cons" => cons_html(en, lang),
            "vow" => vowel_html(en, lang),
            "dia" => {
                let mut out = String::new();
                groups(&mut out, &[Cat::Diacritic], en, None);
                out
            }
            "supra" => {
                let mut out = String::new();
                groups(&mut out, &[Cat::Supra, Cat::Tone], en, None);
                out
            }
            "sign" => {
                let mut out = String::from(r#"<div class="grps">"#);
                out.push_str(&brackets_html(en));
                out.push_str("</div>");
                groups(&mut out, &[Cat::Sign], en, None);
                out
            }
            "find" => hits_html(&query.get(), en),
            _ => String::new(),
        }
    });
    let quick = Memo::new(move |_| store.recents.with(|r| quick_html(r, langs::get(&lang_id.get()), en.get())));
    let info = Memo::new(move |_| {
        let t = store.info.get().unwrap_or_else(|| store.selected_or_before());
        describe(&t, en.get())
    });

    let set_tab = move |id: &'static str| store.settings.update(|s| s.tab = id.to_string());

    let on_click = move |ev: leptos::ev::MouseEvent| {
        let Some(el) = target_with(&ev, "[data-t],[data-wrap],[data-act]") else { return };
        if let Some(t) = el.get_attribute("data-t") {
            store.insert(&t);
            store.remember(&t);
        } else if let Some(w) = el.get_attribute("data-wrap") {
            if let Some((open, close)) = w.split_once(SEP) {
                store.apply(|src, s, e| edit::wrap(src, s, e, open, close));
            }
        } else if let Some(act) = el.get_attribute("data-act") {
            match act.as_str() {
                "left" => store.move_caret(false),
                "right" => store.move_caret(true),
                "bs" => store.backspace(),
                "space" => store.insert(" "),
                "enter" => store.insert("\n"),
                "kbd" => {
                    let strip = !store.strip.get_untracked();
                    store.strip.set(strip);
                    // Der Wechsel der Eingabeart greift erst nach neuem Fokus.
                    if let Some(ta) = store.textarea() {
                        let _ = ta.set_attribute("inputmode", if strip { "text" } else { "none" });
                        let _ = ta.blur();
                        let _ = ta.focus();
                    }
                }
                _ => {}
            }
        }
    };
    // Klicks auf Tasten sollen dem Textfeld den Fokus nicht nehmen.
    let keep_focus = move |ev: leptos::ev::MouseEvent| {
        if target_with(&ev, "button").is_some() {
            ev.prevent_default();
        }
    };
    let on_over = move |ev: leptos::ev::MouseEvent| {
        let t = target_with(&ev, "[data-t]").and_then(|el| el.get_attribute("data-t"));
        if store.info.with_untracked(|i| *i != t) {
            store.info.set(t);
        }
    };

    view! {
        <div class="pal-in" on:click=on_click on:mousedown=keep_focus on:mouseover=on_over on:mouseleave=move |_| store.info.set(None)>
            <div class="phead">
                <div class="quick">
                    <button type="button" class="nk kbd" data-act="kbd" title=move || store.t("Bildschirmtastatur", "On-screen keyboard")
                        aria-label=move || store.t("Bildschirmtastatur", "On-screen keyboard") class:on=move || store.strip.get()>
                        {icon("keyboard")}
                    </button>
                    <select class="langsel" title=move || store.t("Laute einer Sprache hervorheben", "Highlight the sounds of a language")
                        aria-label=move || store.t("Sprache", "Language")
                        on:change=move |ev| store.settings.update(|s| s.lang = event_target_value(&ev))>
                        <option value="" selected=move || lang_id.get().is_empty()>{move || store.t("Alle Laute", "All sounds")}</option>
                        {langs::LANGS
                            .iter()
                            .map(|l| {
                                view! { <option value=l.id selected=move || lang_id.get() == l.id>{move || store.t(l.de, l.en)}</option> }
                            })
                            .collect_view()}
                    </select>
                    <div class="qkeys" inner_html=move || quick.get()></div>
                </div>
                <div class="tabs" role="tablist">
                    <button type="button" class="tab tab-ic" role="tab" class:on=move || tab.get() == "find"
                        title=move || store.t("Suche", "Search") aria-label=move || store.t("Suche", "Search")
                        on:click=move |_| set_tab("find")>{icon("search")}</button>
                    {TABS
                        .iter()
                        .map(|&(id, de, en)| {
                            view! {
                                <button type="button" class="tab" role="tab" class:on=move || tab.get() == id on:click=move |_| set_tab(id)>
                                    {move || store.t(de, en)}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="info" aria-live="off">
                {move || {
                    let (label, name, codes, sampa) = info.get();
                    if label.is_empty() {
                        view! { <span class="in dimtext">{store.t("Zeichen antippen, um es einzufügen", "Tap a symbol to insert it")}</span> }.into_any()
                    } else {
                        view! {
                            <span class="ig">{label}</span>
                            <span class="in">{name}</span>
                            <span class="icode">{codes}</span>
                            <Show when={
                                let sampa = sampa.clone();
                                move || !sampa.is_empty()
                            }>
                                <span class="ix">"X-SAMPA " <code>{sampa.clone()}</code></span>
                            </Show>
                        }
                            .into_any()
                    }
                }}
            </div>
            <div class="pbody">
                <Show when=move || tab.get() == "find">
                    <div class="find">
                        {icon("search")}
                        <input type="search" class="findin" autocomplete="off" autocapitalize="off" spellcheck="false"
                            placeholder=move || store.t("Zeichen suchen …", "Search symbols …")
                            prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev)) />
                    </div>
                </Show>
                <Show when=move || tab.get() == "tools" fallback=move || view! { <div class="ptab" inner_html=move || body.get()></div> }>
                    <Tools />
                </Show>
            </div>
            <div class="nav">
                <button type="button" class="nk" data-act="left" aria-label=move || store.t("Nach links", "Left")>{icon("left")}</button>
                <button type="button" class="nk" data-act="right" aria-label=move || store.t("Nach rechts", "Right")>{icon("right")}</button>
                <button type="button" class="nk grow" data-act="space" aria-label=move || store.t("Leerzeichen", "Space")>{icon("space")}</button>
                <button type="button" class="nk" data-act="enter" aria-label=move || store.t("Neue Zeile", "New line")>{icon("enter")}</button>
                <button type="button" class="nk" data-act="bs" aria-label=move || store.t("Löschen", "Delete")>{icon("backspace")}</button>
            </div>
        </div>
    }
}

#[component]
fn Tools() -> impl IntoView {
    let store = expect_context::<Store>();
    let en = Memo::new(move |_| store.settings.with(|s| s.en));
    let live = Memo::new(move |_| store.settings.with(|s| s.live));
    let cp = RwSignal::new(String::new());
    let parsed = Memo::new(move |_| unicode::parse_codepoints(&cp.get()));
    let chars = Memo::new(move |_| {
        let s = store.selected_or_before();
        unicode::inspect(&s).into_iter().take(40).collect::<Vec<_>>()
    });
    let insert_cp = move || {
        if let Ok(t) = parsed.get_untracked() {
            if !t.is_empty() {
                store.insert(&t);
                store.remember(&t);
            }
        }
    };

    view! {
        <div class="tools">
            <div inner_html=move || brackets_html(en.get())></div>

            <section class="grp">
                <h4>"X-SAMPA"</h4>
                <label class="check">
                    <input type="checkbox" prop:checked=move || live.get() on:change=move |ev| store.settings.update(|s| s.live = event_target_checked(&ev)) />
                    <span>{move || store.t("Beim Tippen umwandeln", "Convert while typing")}</span>
                </label>
                <div class="btns">
                    <button type="button" class="btn" on:click=move |_| store.transform(xsampa::to_ipa)>"X-SAMPA → IPA"</button>
                    <button type="button" class="btn" on:click=move |_| store.transform(xsampa::ipa_to_xsampa)>"IPA → X-SAMPA"</button>
                </div>
                <p class="hint">
                    {move || store.t(
                        "Wandelt die Auswahl um, ohne Auswahl die aktuelle Zeile. Beispiel: \"haUs wird zu ˈhaʊs.",
                        "Converts the selection, or the current line if nothing is selected. Example: \"haUs becomes ˈhaʊs.",
                    )}
                </p>
            </section>

            <section class="grp">
                <h4>"Pinyin"</h4>
                <div class="btns">
                    <button type="button" class="btn" on:click=move |_| store.transform(pinyin::numbered_to_marks)>
                        {move || store.t("Ziffern → Tonzeichen", "Digits → tone marks")}
                    </button>
                </div>
                <p class="hint">{move || store.t("ni3 hao3 wird zu nǐ hǎo, lv4 zu lǜ.", "ni3 hao3 becomes nǐ hǎo, lv4 becomes lǜ.")}</p>
            </section>

            <section class="grp">
                <h4>{move || store.t("Zeichen über Codepunkt", "Symbol by code point")}</h4>
                <div class="cprow">
                    <input type="text" class="cpin" placeholder="U+0259 U+02D0" autocomplete="off" autocapitalize="off" spellcheck="false"
                        prop:value=move || cp.get() on:input=move |ev| cp.set(event_target_value(&ev))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" {
                                insert_cp();
                            }
                        } />
                    <span class="cpout" class:bad=move || parsed.get().is_err()>
                        {move || match parsed.get() {
                            Ok(t) => label_of(&t),
                            Err(tok) => format!("? {tok}"),
                        }}
                    </span>
                    <button type="button" class="btn" on:click=move |_| insert_cp()>{move || store.t("Einfügen", "Insert")}</button>
                </div>
            </section>

            <section class="grp wide">
                <h4>{move || store.t("Inspektor", "Inspector")}</h4>
                <Show when=move || !chars.get().is_empty()
                    fallback=move || view! { <p class="hint">{move || store.t("Zeigt die Codepunkte der Auswahl oder des Zeichens vor der Schreibmarke.", "Shows the code points of the selection or of the symbol before the caret.")}</p> }>
                    <table class="insp">
                        <tbody>
                            {move || chars
                                .get()
                                .into_iter()
                                .map(|c| view! { <tr><td class="ig">{c.shown}</td><td><code>{c.code}</code></td><td>{c.name.to_lowercase()}</td></tr> })
                                .collect_view()}
                        </tbody>
                    </table>
                </Show>
                <div class="btns">
                    <button type="button" class="btn" title=move || store.t("Zeichen zusammensetzen (NFC)", "Compose characters (NFC)") on:click=move |_| store.transform(text::nfc)>"NFC"</button>
                    <button type="button" class="btn" title=move || store.t("Zeichen zerlegen (NFD)", "Decompose characters (NFD)") on:click=move |_| store.transform(text::nfd)>"NFD"</button>
                </div>
            </section>
        </div>
    }
}

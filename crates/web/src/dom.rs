//! Zugriff auf das Eingabefeld und die Brücke nach `glue.js`.

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use web_sys::HtmlTextAreaElement;

use ipa_core::edit::Edit;
use ipa_core::text::{byte_to_utf16, utf16_to_byte};

use crate::store::Store;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = isNative)]
    pub fn is_native() -> bool;
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = canPrint)]
    pub fn can_print() -> bool;
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = saveFile)]
    pub fn save_file(name: &str, mime: &str, text: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = copyText)]
    pub fn copy_text(text: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = copyRich)]
    pub fn copy_rich(html: &str, text: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = openExternal)]
    pub fn open_external(url: &str);
    #[wasm_bindgen(js_namespace = ipaGlue, js_name = registerSw)]
    pub fn register_sw();
}

/// Auswahl in UTF-16-Einheiten.
pub fn selection(el: &HtmlTextAreaElement) -> (usize, usize) {
    let s = el.selection_start().ok().flatten().unwrap_or(0) as usize;
    let e = el.selection_end().ok().flatten().unwrap_or(s as u32) as usize;
    (s.min(e), s.max(e))
}

fn exec(cmd: &str, value: &str) -> bool {
    document()
        .dyn_into::<web_sys::HtmlDocument>()
        .ok()
        .and_then(|d| d.exec_command_with_show_ui_and_value(cmd, false, value).ok())
        .unwrap_or(false)
}

impl Store {
    pub fn textarea(&self) -> Option<HtmlTextAreaElement> {
        self.ta.get_untracked()
    }

    /// Liest Text und Auswahl aus dem Eingabefeld.
    pub fn sync(&self) {
        if let Some(el) = self.textarea() {
            let value = el.value();
            if self.text.with_untracked(|t| *t != value) {
                self.on_text(value);
            }
            self.sync_sel();
        }
    }

    pub fn sync_sel(&self) {
        if let Some(el) = self.textarea() {
            let sel = selection(&el);
            if self.sel.get_untracked() != sel {
                self.sel.set(sel);
            }
        }
    }

    /// Ersetzt den Bereich `start..end` (UTF-16) durch `text`. Läuft über
    /// `execCommand`, damit Strg+Z des Browsers weiter funktioniert.
    pub fn replace(&self, start: usize, end: usize, text: &str, select: Option<(usize, usize)>) {
        let Some(el) = self.textarea() else { return };
        let _ = el.focus();
        let _ = el.set_selection_range(start as u32, end as u32);
        let done = if text.is_empty() {
            start == end || exec("delete", "")
        } else {
            exec("insertText", text)
        };
        if !done {
            let _ = el.set_range_text_with_start_and_end(text, start as u32, end as u32);
            let caret = (start + text.encode_utf16().count()) as u32;
            let _ = el.set_selection_range(caret, caret);
        }
        if let Some((a, b)) = select {
            let _ = el.set_selection_range(a as u32, b as u32);
        }
        self.sync();
    }

    /// Fügt Text an der Schreibmarke ein (ersetzt die Auswahl).
    pub fn insert(&self, text: &str) {
        let Some(el) = self.textarea() else { return };
        let (s, e) = selection(&el);
        self.replace(s, e, text, None);
    }

    /// Wendet einen Bearbeitungsschritt aus `ipa_core::edit` an.
    pub fn apply(&self, f: impl FnOnce(&str, usize, usize) -> Edit) {
        let Some(el) = self.textarea() else { return };
        let value = el.value();
        let (s16, e16) = selection(&el);
        let (s, e) = (utf16_to_byte(&value, s16), utf16_to_byte(&value, e16));
        let edit = f(&value, s, e);
        let start16 = byte_to_utf16(&value, edit.start);
        let end16 = byte_to_utf16(&value, edit.end);
        let a = start16 + byte_to_utf16(&edit.text, edit.sel.0);
        let b = start16 + byte_to_utf16(&edit.text, edit.sel.1);
        self.replace(start16, end16, &edit.text, Some((a, b)));
    }

    /// Wandelt die Auswahl um; ohne Auswahl die aktuelle Zeile.
    pub fn transform(&self, f: impl FnOnce(&str) -> String) {
        self.apply(|src, s, e| {
            let (s, e) = if s == e { ipa_core::edit::line_span(src, s, e) } else { (s, e) };
            let text = f(&src[s..e]);
            let len = text.len();
            Edit { start: s, end: e, text, sel: (0, len) }
        });
    }

    /// Ausgewählter Text; ohne Auswahl das Zeichen vor der Schreibmarke.
    pub fn selected_or_before(&self) -> String {
        let (s16, e16) = self.sel.get();
        self.text.with(|t| {
            let (s, e) = (utf16_to_byte(t, s16), utf16_to_byte(t, e16));
            if s == e {
                ipa_core::text::grapheme_before(t, s).to_string()
            } else {
                t[s..e].to_string()
            }
        })
    }

    /// Löscht ein Zeichen (einen Codepunkt) vor der Schreibmarke.
    pub fn backspace(&self) {
        let Some(el) = self.textarea() else { return };
        let (s, e) = selection(&el);
        if s != e {
            self.replace(s, e, "", None);
            return;
        }
        let value = el.value();
        let b = utf16_to_byte(&value, s);
        if let Some(c) = value[..b].chars().next_back() {
            self.replace(s - c.len_utf16(), s, "", None);
        }
    }

    /// Bewegt die Schreibmarke um ein Zeichen.
    pub fn move_caret(&self, forward: bool) {
        let Some(el) = self.textarea() else { return };
        let (s, e) = selection(&el);
        let value = el.value();
        let pos = if forward {
            let b = utf16_to_byte(&value, e);
            e + value[b..].chars().next().map_or(0, char::len_utf16)
        } else {
            let b = utf16_to_byte(&value, s);
            s - value[..b].chars().next_back().map_or(0, char::len_utf16)
        };
        let _ = el.focus();
        let _ = el.set_selection_range(pos as u32, pos as u32);
        self.sync_sel();
    }
}

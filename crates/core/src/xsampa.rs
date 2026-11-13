//! X-SAMPA ↔ IPA.
//!
//! `to_ipa` wandelt einen ganzen Text, `live` einen einzelnen Tastendruck
//! (X-SAMPA beim Tippen), `from_ipa`/`ipa_to_xsampa` gehen den Weg zurück.

use unicode_normalization::UnicodeNormalization;

use crate::symbols::is_combining;

/// (X-SAMPA, IPA). Bei mehreren Schreibungen für dasselbe Zeichen steht die
/// bevorzugte zuerst, sie wird für die Rückrichtung benutzt.
pub const TABLE: &[(&str, &str)] = &[
    // Kleinbuchstaben
    ("a", "a"), ("b", "b"), ("b_<", "ɓ"), ("c", "c"), ("d", "d"), ("d`", "ɖ"), ("d_<", "ɗ"),
    ("e", "e"), ("f", "f"), ("g", "ɡ"), ("g_<", "ɠ"), ("h", "h"), ("h\\", "ɦ"), ("i", "i"),
    ("j", "j"), ("j\\", "ʝ"), ("k", "k"), ("l", "l"), ("l`", "ɭ"), ("l\\", "ɺ"), ("m", "m"),
    ("n", "n"), ("n`", "ɳ"), ("o", "o"), ("p", "p"), ("p\\", "ɸ"), ("q", "q"), ("r", "r"),
    ("r`", "ɽ"), ("r\\", "ɹ"), ("r\\`", "ɻ"), ("s", "s"), ("s`", "ʂ"), ("s\\", "ɕ"), ("t", "t"),
    ("t`", "ʈ"), ("u", "u"), ("v", "v"), ("w", "w"), ("x", "x"), ("x\\", "ɧ"), ("y", "y"),
    ("z", "z"), ("z`", "ʐ"), ("z\\", "ʑ"),
    // Großbuchstaben
    ("A", "ɑ"), ("B", "β"), ("B\\", "ʙ"), ("C", "ç"), ("D", "ð"), ("E", "ɛ"), ("F", "ɱ"),
    ("G", "ɣ"), ("G\\", "ɢ"), ("G\\_<", "ʛ"), ("H", "ɥ"), ("H\\", "ʜ"), ("I", "ɪ"), ("I\\", "ᵻ"),
    ("J", "ɲ"), ("J\\", "ɟ"), ("J\\_<", "ʄ"), ("K", "ɬ"), ("K\\", "ɮ"), ("L", "ʎ"), ("L\\", "ʟ"),
    ("M", "ɯ"), ("M\\", "ɰ"), ("N", "ŋ"), ("N\\", "ɴ"), ("O", "ɔ"), ("O\\", "ʘ"), ("P", "ʋ"),
    ("Q", "ɒ"), ("R", "ʁ"), ("R\\", "ʀ"), ("S", "ʃ"), ("T", "θ"), ("U", "ʊ"), ("U\\", "ᵿ"),
    ("V", "ʌ"), ("W", "ʍ"), ("X", "χ"), ("X\\", "ħ"), ("Y", "ʏ"), ("Z", "ʒ"),
    // Ziffern und Sonderzeichen
    ("@", "ə"), ("@\\", "ɘ"), ("@`", "ɚ"), ("{", "æ"), ("}", "ʉ"), ("1", "ɨ"), ("2", "ø"),
    ("3", "ɜ"), ("3\\", "ɞ"), ("3`", "ɝ"), ("4", "ɾ"), ("5", "ɫ"), ("6", "ɐ"), ("7", "ɤ"),
    ("8", "ɵ"), ("9", "œ"), ("&", "ɶ"), ("?", "ʔ"), ("?\\", "ʕ"), ("<\\", "ʢ"), (">\\", "ʡ"),
    ("^", "ꜛ"), ("!", "ꜜ"), ("!\\", "ǃ"), ("|\\", "ǀ"), ("||", "‖"), ("|\\|\\", "ǁ"),
    ("=\\", "ǂ"), ("-\\", "‿"), ("\"", "ˈ"), ("%", "ˌ"), (":", "ː"), (":\\", "ˑ"),
    ("<F>", "↘"), ("<R>", "↗"),
    // Diakritika
    ("_\"", "\u{308}"), ("_+", "\u{31F}"), ("_-", "\u{320}"), ("_0", "\u{325}"), ("=", "\u{329}"),
    ("_>", "ʼ"), ("_?\\", "ˤ"), ("_^", "\u{32F}"), ("_}", "\u{31A}"), ("`", "˞"), ("~", "\u{303}"),
    ("_A", "\u{318}"), ("_a", "\u{33A}"), ("_B", "\u{30F}"), ("_B_L", "\u{1DC5}"), ("_c", "\u{31C}"),
    ("_d", "\u{32A}"), ("_e", "\u{334}"), ("_F", "\u{302}"), ("_G", "ˠ"), ("_H", "\u{301}"),
    ("_H_T", "\u{1DC4}"), ("_h", "ʰ"), ("_j", "ʲ"), ("_k", "\u{330}"), ("_L", "\u{300}"),
    ("_l", "ˡ"), ("_M", "\u{304}"), ("_m", "\u{33B}"), ("_N", "\u{33C}"), ("_n", "ⁿ"),
    ("_O", "\u{339}"), ("_o", "\u{31E}"), ("_q", "\u{319}"), ("_R", "\u{30C}"), ("_R_F", "\u{1DC8}"),
    ("_r", "\u{31D}"), ("_T", "\u{30B}"), ("_t", "\u{324}"), ("_v", "\u{32C}"), ("_w", "ʷ"),
    ("_X", "\u{306}"), ("_x", "\u{33D}"),
    // Zweitschreibungen
    ("v\\", "ʋ"), ("'", "ʲ"), ("_~", "\u{303}"), ("_=", "\u{329}"), ("_\\", "\u{302}"),
    ("_/", "\u{30C}"),
];

const TIE: char = '\u{361}';

/// Längster Tabelleneintrag, mit dem `rest` beginnt.
fn longest(rest: &str) -> Option<(&'static str, &'static str)> {
    let mut best: Option<(&'static str, &'static str)> = None;
    for &(k, v) in TABLE {
        if rest.starts_with(k) && best.map_or(true, |(b, _)| k.len() > b.len()) {
            best = Some((k, v));
        }
    }
    best
}

fn exact(key: &str) -> Option<&'static str> {
    TABLE.iter().find(|(k, _)| *k == key).map(|&(_, v)| v)
}

fn starts_combining(s: &str) -> bool {
    s.chars().next().is_some_and(is_combining)
}

/// Darf an `out` ein kombinierendes Zeichen angehängt werden?
fn has_base(out: &str) -> bool {
    out.chars().next_back().is_some_and(|c| !c.is_whitespace())
}

/// Kann nach einem `_` ein Bindebogen stehen (es folgt ein Lautzeichen)?
fn tie_target(after: &str) -> bool {
    after.chars().next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '@') && longest(after).is_some()
}

/// Wandelt X-SAMPA in IPA. Unbekanntes bleibt stehen.
pub fn to_ipa(src: &str) -> String {
    let mut out = String::with_capacity(src.len() * 2);
    let mut i = 0;
    while i < src.len() {
        let rest = &src[i..];
        if let Some((k, v)) = longest(rest) {
            if !starts_combining(v) || has_base(&out) {
                out.push_str(v);
                i += k.len();
                continue;
            }
        }
        let c = rest.chars().next().unwrap();
        if c == '_' && has_base(&out) && tie_target(&rest[1..]) {
            out.push(TIE);
        } else {
            out.push(c);
        }
        i += c.len_utf8();
    }
    out
}

/// Rückrichtung für ein Stück IPA. `strict`: scheitert an unbekannten
/// Nicht-ASCII-Zeichen, sonst bleiben sie stehen.
fn back(ipa: &str, strict: bool) -> Option<String> {
    let mut out = String::new();
    let mut i = 0;
    'outer: while i < ipa.len() {
        let rest = &ipa[i..];
        let mut best: Option<(&str, &str)> = None;
        for &(k, v) in TABLE {
            if rest.starts_with(v) && best.map_or(true, |(_, b)| v.len() > b.len()) {
                best = Some((k, v));
            }
        }
        if let Some((k, v)) = best {
            out.push_str(k);
            i += v.len();
            continue;
        }
        let c = rest.chars().next().unwrap();
        i += c.len_utf8();
        if c == TIE || c == '\u{35C}' {
            out.push('_');
            continue;
        }
        if c.is_ascii() {
            out.push(c);
            continue;
        }
        // Vorkomponierte Zeichen (ä, ã …) zerlegen und erneut versuchen.
        let dec: String = c.nfd().collect();
        if dec.chars().count() > 1 {
            if let Some(s) = back(&dec, strict) {
                out.push_str(&s);
                continue 'outer;
            }
        }
        if strict {
            return None;
        }
        out.push(c);
    }
    Some(out)
}

/// X-SAMPA für ein IPA-Zeichen oder eine Folge; `None`, wenn es keine Entsprechung gibt.
pub fn from_ipa(ipa: &str) -> Option<String> {
    back(ipa, true)
}

/// Wandelt IPA in X-SAMPA, Unbekanntes bleibt stehen.
pub fn ipa_to_xsampa(ipa: &str) -> String {
    back(ipa, false).unwrap_or_else(|| ipa.to_string())
}

/// Ersetzung für einen Tastendruck: so viele Zeichen (Unicode-Skalare) vor der
/// Schreibmarke entfernen und stattdessen `insert` einfügen.
#[derive(Debug, PartialEq, Eq)]
pub struct LiveEdit {
    pub remove: usize,
    pub insert: String,
}

/// X-SAMPA beim Tippen: `before` ist der Text vor der Schreibmarke, `typed`
/// das getippte Zeichen. `None` heißt: Zeichen unverändert einfügen.
pub fn live(before: &str, typed: char) -> Option<LiveEdit> {
    if !typed.is_ascii() || typed.is_ascii_control() {
        return None;
    }
    let tail: Vec<(usize, char)> = before.char_indices().rev().take(3).collect();
    // Längste Kombination zuerst: schon gewandelte Zeichen zurückrechnen,
    // das neue Zeichen anhängen und nachsehen, ob daraus ein Eintrag wird.
    for n in (1..=tail.len()).rev() {
        let start = tail[n - 1].0;
        let piece = &before[start..];
        if piece.chars().any(char::is_whitespace) {
            continue;
        }
        let Some(mut key) = back(piece, true) else { continue };
        key.push(typed);
        if let Some(v) = exact(&key) {
            if starts_combining(v) && !has_base(&before[..start]) {
                continue;
            }
            return Some(LiveEdit { remove: n, insert: v.to_string() });
        }
    }
    let mut buf = [0u8; 4];
    let single = exact(typed.encode_utf8(&mut buf));
    // `_` + Lautzeichen: Bindebogen.
    if before.ends_with('_') && has_base(&before[..before.len() - 1]) {
        if let Some(v) = single {
            if typed.is_ascii_alphanumeric() || typed == '@' {
                return Some(LiveEdit { remove: 1, insert: format!("{TIE}{v}") });
            }
        }
    }
    let v = single?;
    if starts_combining(v) && !has_base(before) {
        return None;
    }
    if v.len() == 1 && v.starts_with(typed) {
        return None;
    }
    Some(LiveEdit { remove: 0, insert: v.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tippt eine X-SAMPA-Folge Zeichen für Zeichen.
    fn type_live(keys: &str) -> String {
        let mut text = String::new();
        for c in keys.chars() {
            match live(&text, c) {
                Some(e) => {
                    for _ in 0..e.remove {
                        text.pop();
                    }
                    text.push_str(&e.insert);
                }
                None => text.push(c),
            }
        }
        text
    }

    #[test]
    fn converts_words() {
        assert_eq!(to_ipa("\"SpRa:x@"), "ˈʃpʁaːxə");
        assert_eq!(to_ipa("D@ kwIk bRaUn fQks"), "ðə kwɪk bʁaʊn fɒks");
        assert_eq!(to_ipa("r\\`"), "ɻ");
        assert_eq!(to_ipa("G\\_<"), "ʛ");
        assert_eq!(to_ipa("|\\|\\"), "ǁ");
    }

    #[test]
    fn diacritics_and_tie() {
        assert_eq!(to_ipa("t_h"), "tʰ");
        assert_eq!(to_ipa("t_s"), "t\u{361}s");
        assert_eq!(to_ipa("d_Z"), "d\u{361}ʒ");
        assert_eq!(to_ipa("a~"), "a\u{303}");
        assert_eq!(to_ipa("n="), "n\u{329}");
        assert_eq!(to_ipa("a = b"), "a = b");
        assert_eq!(to_ipa("e_H_T"), "e\u{1DC4}");
    }

    #[test]
    fn reverse() {
        assert_eq!(from_ipa("ʃ").as_deref(), Some("S"));
        assert_eq!(from_ipa("ɻ").as_deref(), Some("r\\`"));
        assert_eq!(from_ipa("ʋ").as_deref(), Some("P"));
        assert_eq!(from_ipa("ä").as_deref(), Some("a_\""));
        assert_eq!(from_ipa("ç").as_deref(), Some("C"));
        assert_eq!(from_ipa("t\u{361}s").as_deref(), Some("t_s"));
        assert_eq!(from_ipa("˥"), None);
        assert_eq!(ipa_to_xsampa("ˈʃpʁaːxə"), "\"SpRa:x@");
        assert_eq!(ipa_to_xsampa("ma˥"), "ma˥");
    }

    #[test]
    fn roundtrip_all_table_entries() {
        for &(k, v) in TABLE {
            assert_eq!(to_ipa(&format!("a{k}")), format!("a{v}"), "{k}");
            let b = from_ipa(v).unwrap();
            assert_eq!(to_ipa(&format!("a{b}")), format!("a{v}"), "{k} -> {b}");
        }
    }

    #[test]
    fn live_typing_matches_batch() {
        for s in [
            "\"SpRa:x@", "r\\`", "G\\_<", "J\\_<", "b_<", "|\\|\\", "t_h", "t_s", "d_Z", "a~", "n=",
            "e_H_T", "e_B_L", "_?\\", "a_?\\", "<F>", "3\\", "@`", "?\\", "!\\", "=\\", "-\\", ":\\",
            "||", "a_\"", "k_p", "x\\", "a = b",
        ] {
            assert_eq!(type_live(s), to_ipa(s), "{s}");
        }
        for &(k, _) in TABLE {
            let s = format!("a{k}");
            assert_eq!(type_live(&s), to_ipa(&s), "{k}");
        }
    }

    #[test]
    fn live_keeps_plain_letters() {
        assert_eq!(live("", 'a'), None);
        assert_eq!(live("a", ' '), None);
        assert_eq!(live("", '='), None);
        assert_eq!(live("x", 'ä'), None);
        assert_eq!(live("", 'S'), Some(LiveEdit { remove: 0, insert: "ʃ".into() }));
    }
}

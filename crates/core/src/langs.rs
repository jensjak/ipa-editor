//! Lautinventare einiger Sprachen. Sie heben in der Palette die Zeichen der
//! gewählten Sprache hervor und liefern eine Schnellzeile mit häufigen Folgen.

pub struct Lang {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    /// Tasten der Palette, die zur Sprache gehören.
    pub inventory: &'static [&'static str],
    /// Schnellzeile: häufige Zeichen und Folgen.
    pub quick: &'static [&'static str],
}

impl Lang {
    pub fn has(&self, key: &str) -> bool {
        self.inventory.contains(&key)
    }
}

pub const LANGS: &[Lang] = &[
    Lang {
        id: "de",
        en: "German",
        de: "Deutsch",
        inventory: &[
            "m", "n", "ŋ", "p", "b", "t", "d", "k", "ɡ", "ʔ", "f", "v", "s", "z", "ʃ", "ʒ", "ç", "x", "χ",
            "ʁ", "h", "j", "l", "r", "ʀ", "p\u{361}f", "t\u{361}s", "t\u{361}ʃ", "d\u{361}ʒ", "i", "y", "u",
            "ɪ", "ʏ", "ʊ", "e", "ø", "o", "ə", "ɛ", "œ", "ɔ", "ɐ", "a",
        ],
        quick: &[
            "ˈ", "ˌ", "ː", "\u{32F}", "\u{329}", "ʔ", "aɪ\u{32F}", "aʊ\u{32F}", "ɔʏ\u{32F}", "ɐ\u{32F}",
            "p\u{361}f", "t\u{361}s", "n\u{329}", "l\u{329}", "\u{303}",
        ],
    },
    Lang {
        id: "en-us",
        en: "English (General American)",
        de: "Englisch (amerikanisch)",
        inventory: &[
            "m", "n", "ŋ", "p", "b", "t", "d", "k", "ɡ", "ʔ", "f", "v", "θ", "ð", "s", "z", "ʃ", "ʒ", "h",
            "ɹ", "j", "w", "l", "ɫ", "ɾ", "t\u{361}ʃ", "d\u{361}ʒ", "i", "ɪ", "e", "ɛ", "æ", "ɑ", "ɔ", "o",
            "ʊ", "u", "ʌ", "ə", "a", "ɚ", "ɝ",
        ],
        quick: &[
            "ˈ", "ˌ", "ː", "ʰ", "\u{329}", "eɪ", "aɪ", "ɔɪ", "aʊ", "oʊ", "ɚ", "ɝ", "ɾ", "t\u{361}ʃ",
            "d\u{361}ʒ",
        ],
    },
    Lang {
        id: "en-gb",
        en: "English (Received Pronunciation)",
        de: "Englisch (britisch)",
        inventory: &[
            "m", "n", "ŋ", "p", "b", "t", "d", "k", "ɡ", "ʔ", "f", "v", "θ", "ð", "s", "z", "ʃ", "ʒ", "h",
            "ɹ", "j", "w", "l", "ɫ", "t\u{361}ʃ", "d\u{361}ʒ", "i", "ɪ", "e", "ɛ", "æ", "ɑ", "ɒ", "ɔ", "ʊ",
            "u", "ʌ", "ɜ", "ə", "a",
        ],
        quick: &[
            "ˈ", "ˌ", "ː", "ʰ", "\u{329}", "eɪ", "aɪ", "ɔɪ", "aʊ", "əʊ", "ɪə", "eə", "ʊə", "t\u{361}ʃ",
            "d\u{361}ʒ",
        ],
    },
    Lang {
        id: "fr",
        en: "French",
        de: "Französisch",
        inventory: &[
            "m", "n", "ɲ", "ŋ", "p", "b", "t", "d", "k", "ɡ", "f", "v", "s", "z", "ʃ", "ʒ", "ʁ", "l", "j",
            "ɥ", "w", "i", "y", "u", "e", "ø", "o", "ə", "ɛ", "œ", "ɔ", "a", "ɑ",
        ],
        quick: &["ˈ", "ː", "\u{303}", "ɛ\u{303}", "œ\u{303}", "ɔ\u{303}", "ɑ\u{303}", "ɥ", "ʁ", "‿", "."],
    },
    Lang {
        id: "es",
        en: "Spanish",
        de: "Spanisch",
        inventory: &[
            "m", "n", "ɲ", "ŋ", "p", "b", "t", "d", "k", "ɡ", "f", "θ", "s", "x", "ʝ", "β", "ð", "ɣ", "l",
            "ʎ", "ɾ", "r", "j", "w", "t\u{361}ʃ", "a", "e", "i", "o", "u",
        ],
        quick: &["ˈ", "ˌ", ".", "β", "ð", "ɣ", "ɾ", "r", "ɲ", "ʎ", "t\u{361}ʃ", "\u{32A}", "\u{32F}"],
    },
    Lang {
        id: "it",
        en: "Italian",
        de: "Italienisch",
        inventory: &[
            "m", "n", "ɲ", "ŋ", "ɱ", "p", "b", "t", "d", "k", "ɡ", "f", "v", "s", "z", "ʃ", "l", "ʎ", "r",
            "j", "w", "t\u{361}s", "d\u{361}z", "t\u{361}ʃ", "d\u{361}ʒ", "a", "e", "ɛ", "i", "o", "ɔ", "u",
        ],
        quick: &["ˈ", "ˌ", "ː", ".", "ɲ", "ʎ", "t\u{361}s", "d\u{361}z", "t\u{361}ʃ", "d\u{361}ʒ", "\u{32F}"],
    },
    Lang {
        id: "zh",
        en: "Mandarin Chinese",
        de: "Chinesisch (Mandarin)",
        inventory: &[
            "m", "n", "ŋ", "p", "t", "k", "f", "s", "ʂ", "ɕ", "x", "l", "ɻ", "ʐ", "j", "w", "ɥ", "t\u{361}s",
            "ʈ\u{361}ʂ", "t\u{361}ɕ", "i", "y", "u", "ə", "ɤ", "a", "e", "o", "ɛ", "ɔ", "ɑ", "ʊ", "ɚ", "ɿ",
            "ʅ",
        ],
        quick: &[
            "ʰ", "˥", "˧˥", "˨˩˦", "˥˩", "pʰ", "tʰ", "kʰ", "t\u{361}sʰ", "ʈ\u{361}ʂʰ", "t\u{361}ɕʰ",
            "ɹ\u{329}", "ɻ\u{329}", "\u{32F}",
        ],
    },
    Lang {
        id: "ja",
        en: "Japanese",
        de: "Japanisch",
        inventory: &[
            "m", "n", "ɲ", "ŋ", "ɴ", "p", "b", "t", "d", "k", "ɡ", "s", "z", "ɕ", "ʑ", "ɸ", "ç", "h", "ɾ",
            "j", "w", "ɰ", "t\u{361}s", "d\u{361}z", "t\u{361}ɕ", "d\u{361}ʑ", "a", "i", "ɯ", "e", "o",
        ],
        quick: &["ː", "ꜜ", "ɯᵝ", "\u{325}", "ɰ\u{303}", "ɴ", "ɸ", "ɾ", "t\u{361}ɕ", "d\u{361}ʑ", "t\u{361}s", "."],
    },
];

pub fn get(id: &str) -> Option<&'static Lang> {
    LANGS.iter().find(|l| l.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbols;

    #[test]
    fn every_inventory_symbol_is_a_palette_key() {
        for l in LANGS {
            for s in l.inventory {
                assert!(symbols::find(s).is_some(), "{}: {s} fehlt in der Palette", l.id);
            }
            assert!(!l.quick.is_empty());
        }
        assert!(get("de").unwrap().has("ç"));
        assert!(!get("de").unwrap().has("θ"));
        assert!(get("xx").is_none());
    }
}

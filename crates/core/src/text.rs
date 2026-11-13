//! Texthilfen: Umrechnung zwischen UTF-16-Positionen (Browser) und
//! Byte-Positionen (Rust), Zählungen, Normalisierung.

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// UTF-16-Position → Byte-Position (auf Zeichengrenze, höchstens Textlänge).
pub fn utf16_to_byte(s: &str, idx16: usize) -> usize {
    let mut units = 0;
    for (b, c) in s.char_indices() {
        if units >= idx16 {
            return b;
        }
        units += c.len_utf16();
    }
    s.len()
}

/// Byte-Position → UTF-16-Position.
pub fn byte_to_utf16(s: &str, byte: usize) -> usize {
    let mut end = byte.min(s.len());
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].encode_utf16().count()
}

pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

pub fn nfd(s: &str) -> String {
    s.nfd().collect()
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Sichtbare Zeichen (Graphem-Cluster), Zeilenumbrüche nicht mitgezählt.
    pub chars: usize,
    pub words: usize,
    pub codepoints: usize,
    pub lines: usize,
}

pub fn stats(s: &str) -> Stats {
    Stats {
        chars: s.graphemes(true).filter(|g| *g != "\n" && *g != "\r\n" && *g != "\r").count(),
        words: s.unicode_words().count(),
        codepoints: s.chars().count(),
        lines: if s.is_empty() { 0 } else { s.lines().count() },
    }
}

/// Titel eines Dokuments: erste nicht leere Zeile ohne Markdown-Auszeichnung.
pub fn title_of(doc: &str) -> String {
    let line = doc.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let line = line.trim_start_matches(['#', '>', '-', '*', ' ']).trim();
    let clean: String = line.chars().filter(|c| !matches!(c, '*' | '_' | '`')).collect();
    let mut out: String = clean.chars().take(60).collect();
    if clean.chars().count() > 60 {
        out.push('…');
    }
    out
}

/// Das Graphem-Cluster unmittelbar vor der Byte-Position.
pub fn grapheme_before(s: &str, byte: usize) -> &str {
    let byte = byte.min(s.len());
    s[..byte].graphemes(true).next_back().unwrap_or("")
}

/// Macht aus einem Titel einen Dateinamen ohne Endung.
pub fn file_stem(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches('-');
    if out.is_empty() {
        "ipa".to_string()
    } else {
        out.chars().take(48).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_conversion() {
        let s = "a𝼆ʃ\u{303}b"; // 𝼆 liegt außerhalb der BMP (zwei UTF-16-Einheiten)
        assert_eq!(utf16_to_byte(s, 0), 0);
        assert_eq!(utf16_to_byte(s, 1), 1);
        assert_eq!(utf16_to_byte(s, 3), 5);
        assert_eq!(utf16_to_byte(s, 99), s.len());
        for (b, _) in s.char_indices() {
            assert_eq!(utf16_to_byte(s, byte_to_utf16(s, b)), b);
        }
        assert_eq!(byte_to_utf16(s, s.len()), 6);
    }

    #[test]
    fn counts() {
        let st = stats("ˈʃpʁaː.xə ist\nschön\u{303}");
        assert_eq!(st.words, 3);
        assert_eq!(st.lines, 2);
        assert_eq!(st.chars, 18);
        assert_eq!(st.codepoints, 20);
        assert_eq!(stats(""), Stats::default());
    }

    #[test]
    fn titles_and_names() {
        assert_eq!(title_of("\n\n# Deutsche **Vokale**\nText"), "Deutsche Vokale");
        assert_eq!(title_of(""), "");
        assert_eq!(file_stem("Deutsche Vokale: /a/"), "Deutsche-Vokale-a");
        assert_eq!(file_stem("///"), "ipa");
    }

    #[test]
    fn normalisation() {
        assert_eq!(nfd("ã"), "a\u{303}");
        assert_eq!(nfc("a\u{303}"), "ã");
        assert_eq!(grapheme_before("xa\u{303}", 4), "a\u{303}");
    }
}

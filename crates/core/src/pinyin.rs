//! Pinyin mit Tonziffern in Pinyin mit Tonzeichen: `ni3 hao3` → `nǐ hǎo`.

use unicode_normalization::UnicodeNormalization;

fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u') || c == 'ü' || c == 'Ü'
}

fn mark(tone: u8) -> Option<char> {
    match tone {
        1 => Some('\u{304}'),
        2 => Some('\u{301}'),
        3 => Some('\u{30C}'),
        4 => Some('\u{300}'),
        _ => None,
    }
}

/// Setzt das Tonzeichen in die letzte Silbe von `letters`.
fn apply(letters: &[char], tone: u8) -> Option<String> {
    // Letzte Vokalgruppe suchen.
    let end = letters.iter().rposition(|&c| is_vowel(c));
    let target = match end {
        Some(end) => {
            let mut start = end;
            while start > 0 && is_vowel(letters[start - 1]) {
                start -= 1;
            }
            let group = &letters[start..=end];
            let pos = |want: char| group.iter().position(|c| c.to_ascii_lowercase() == want);
            let rel = pos('a').or_else(|| pos('e')).or_else(|| {
                // „ou“: das o trägt den Ton, sonst der letzte Vokal.
                match pos('o') {
                    Some(o) if group.get(o + 1).is_some_and(|c| c.to_ascii_lowercase() == 'u') => Some(o),
                    _ => None,
                }
            });
            start + rel.unwrap_or(group.len() - 1)
        }
        None => {
            // Silbische Nasale: m, n, ng.
            let lower: String = letters.iter().map(|c| c.to_ascii_lowercase()).collect();
            if !(lower.ends_with('m') || lower.ends_with('n') || lower.ends_with("ng")) {
                return None;
            }
            letters.iter().rposition(|c| matches!(c.to_ascii_lowercase(), 'm' | 'n'))?
        }
    };
    let mut out = String::new();
    for (i, &c) in letters.iter().enumerate() {
        out.push(c);
        if i == target {
            if let Some(m) = mark(tone) {
                out.push(m);
            }
        }
    }
    Some(out.nfc().collect())
}

/// Wandelt alle Silben mit Tonziffer (1–4, 5 oder 0 für den neutralen Ton).
/// `v` und `u:` werden dabei zu `ü`. Text ohne Tonziffer bleibt unverändert.
pub fn numbered_to_marks(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < chars.len() {
        if !(chars[i].is_ascii_alphabetic() || chars[i] == 'ü' || chars[i] == 'Ü') {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // Buchstabenfolge einsammeln, dabei v und u: zu ü.
        let start = i;
        let mut letters: Vec<char> = Vec::new();
        while i < chars.len() {
            let c = chars[i];
            if c == ':' && matches!(letters.last(), Some('u' | 'U')) && i > start {
                let up = letters.pop() == Some('U');
                letters.push(if up { 'Ü' } else { 'ü' });
            } else if c == 'v' {
                letters.push('ü');
            } else if c == 'V' {
                letters.push('Ü');
            } else if c.is_ascii_alphabetic() || c == 'ü' || c == 'Ü' {
                letters.push(c);
            } else {
                break;
            }
            i += 1;
        }
        let tone = chars.get(i).and_then(|c| c.to_digit(10)).filter(|d| *d <= 5);
        let after_ok = chars.get(i + 1).map_or(true, |c| !c.is_ascii_digit());
        match tone {
            Some(t) if after_ok => match apply(&letters, t as u8) {
                Some(s) => {
                    out.push_str(&s);
                    i += 1;
                }
                None => out.extend(&chars[start..i]),
            },
            _ => out.extend(&chars[start..i]),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::numbered_to_marks as p;

    #[test]
    fn basic() {
        assert_eq!(p("ni3 hao3"), "nǐ hǎo");
        assert_eq!(p("Zhong1guo2"), "Zhōngguó");
        assert_eq!(p("ma5 ma0"), "ma ma");
        assert_eq!(p("xue2 liu2 gui4 dou1"), "xué liú guì dōu");
        assert_eq!(p("xiong2 jiao4 kuai4"), "xióng jiào kuài");
    }

    #[test]
    fn umlaut() {
        assert_eq!(p("lv4 nu:3 lüe4 LV4"), "lǜ nǚ lüè LǛ");
    }

    #[test]
    fn leaves_other_text() {
        assert_eq!(p("Seite 12, vgl. 2024"), "Seite 12, vgl. 2024");
        assert_eq!(p("x2 und ng4"), "x2 und ǹg");
        assert_eq!(p("ma12"), "ma12");
    }
}

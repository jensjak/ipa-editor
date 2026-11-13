//! Unicode-Werkzeuge: Zeichen über Codepunkte eingeben, Zeichen untersuchen.

use crate::symbols::{is_combining, DOTTED_CIRCLE};

/// Liest Codepunkte wie `U+0259`, `0259 028B`, `0x259`, `\u{259}` oder `&#x259;`.
pub fn parse_codepoints(input: &str) -> Result<String, String> {
    let mut out = String::new();
    for raw in input.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let t = raw.trim().trim_start_matches("&#").trim_start_matches("\\u").trim_matches(|c| c == '{' || c == '}');
        let t = t.trim_start_matches(['U', 'u']).trim_start_matches('+');
        let t = t.trim_start_matches("0x").trim_start_matches(['x', 'X']);
        if t.is_empty() {
            continue;
        }
        let n = u32::from_str_radix(t, 16).map_err(|_| raw.to_string())?;
        let c = char::from_u32(n).filter(|c| !c.is_control()).ok_or_else(|| raw.to_string())?;
        out.push(c);
    }
    Ok(out)
}

/// `U+0259`.
pub fn code(c: char) -> String {
    format!("U+{:04X}", c as u32)
}

/// Offizieller Unicode-Name, soweit bekannt.
pub fn name(c: char) -> String {
    unicode_names2::name(c).map(|n| n.to_string()).unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharInfo {
    pub ch: char,
    /// Anzeigeform, kombinierende Zeichen mit Trägerkreis.
    pub shown: String,
    pub code: String,
    pub name: String,
}

/// Zerlegt Text in einzelne Codepunkte mit Namen.
pub fn inspect(text: &str) -> Vec<CharInfo> {
    text.chars()
        .map(|c| CharInfo {
            ch: c,
            shown: if is_combining(c) {
                format!("{DOTTED_CIRCLE}{c}")
            } else if c.is_whitespace() || c.is_control() {
                "␣".to_string()
            } else {
                c.to_string()
            },
            code: code(c),
            name: name(c),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_many_forms() {
        assert_eq!(parse_codepoints("U+0259").unwrap(), "ə");
        assert_eq!(parse_codepoints("0259 028b").unwrap(), "əʋ");
        assert_eq!(parse_codepoints("0x283, u+2D0").unwrap(), "ʃː");
        assert_eq!(parse_codepoints("\\u{259}").unwrap(), "ə");
        assert_eq!(parse_codepoints("&#x259;").unwrap(), "ə");
        assert_eq!(parse_codepoints("").unwrap(), "");
        assert!(parse_codepoints("xyz").is_err());
        assert!(parse_codepoints("110000").is_err());
        assert!(parse_codepoints("D800").is_err());
    }

    #[test]
    fn inspects() {
        let v = inspect("ə\u{303}");
        assert_eq!(v[0].code, "U+0259");
        assert_eq!(v[0].name, "LATIN SMALL LETTER SCHWA");
        assert_eq!(v[1].shown, "\u{25CC}\u{303}");
        assert_eq!(v[1].name, "COMBINING TILDE");
    }
}

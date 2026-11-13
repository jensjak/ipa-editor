//! Bearbeitungsschritte für den Markdown-Editor als reine Funktionen.
//! Alle Positionen sind Byte-Positionen im Quelltext.

/// Ersetze `src[start..end]` durch `text`; die neue Auswahl liegt relativ zum
/// Anfang des eingefügten Textes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub sel: (usize, usize),
}

impl Edit {
    /// Wendet den Schritt an (für Tests und Vorschauen).
    pub fn apply(&self, src: &str) -> String {
        format!("{}{}{}", &src[..self.start], self.text, &src[self.end..])
    }
}

/// Umschließt die Auswahl mit `open`/`close`; ist sie schon umschlossen, wird
/// die Klammerung entfernt.
pub fn wrap(src: &str, s: usize, e: usize, open: &str, close: &str) -> Edit {
    let sel = &src[s..e];
    if sel.len() >= open.len() + close.len() && sel.starts_with(open) && sel.ends_with(close) && !sel.is_empty() {
        let inner = &sel[open.len()..sel.len() - close.len()];
        return Edit { start: s, end: e, text: inner.to_string(), sel: (0, inner.len()) };
    }
    if src[..s].ends_with(open) && src[e..].starts_with(close) {
        return Edit {
            start: s - open.len(),
            end: e + close.len(),
            text: sel.to_string(),
            sel: (0, sel.len()),
        };
    }
    Edit {
        start: s,
        end: e,
        text: format!("{open}{sel}{close}"),
        sel: (open.len(), open.len() + sel.len()),
    }
}

/// Anfang und Ende der Zeilen, die die Auswahl berührt.
pub fn line_span(src: &str, s: usize, e: usize) -> (usize, usize) {
    let ls = src[..s].rfind('\n').map_or(0, |i| i + 1);
    let le = src[e..].find('\n').map_or(src.len(), |i| e + i);
    (ls, le)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    Bullet,
    Ordered,
    Quote,
    Task,
}

fn strip_ordered(line: &str) -> Option<&str> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    line[digits..].strip_prefix(". ")
}

/// Setzt oder entfernt ein Zeilenpräfix auf allen berührten Zeilen.
pub fn line_prefix(src: &str, s: usize, e: usize, kind: Prefix) -> Edit {
    let (ls, le) = line_span(src, s, e);
    let lines: Vec<&str> = src[ls..le].split('\n').collect();
    let strip = |l: &'_ str| -> Option<String> {
        match kind {
            Prefix::Bullet => l.strip_prefix("- ").filter(|r| !r.starts_with("[ ] ") && !r.starts_with("[x] ")).map(String::from),
            Prefix::Quote => l.strip_prefix("> ").map(String::from),
            Prefix::Task => l.strip_prefix("- [ ] ").or_else(|| l.strip_prefix("- [x] ")).map(String::from),
            Prefix::Ordered => strip_ordered(l).map(String::from),
        }
    };
    let filled: Vec<&&str> = lines.iter().filter(|l| !l.trim().is_empty()).collect();
    let all = !filled.is_empty() && filled.iter().all(|l| strip(l).is_some());
    let mut n = 0;
    let out: Vec<String> = lines
        .iter()
        .map(|l| {
            if all {
                return strip(l).unwrap_or_else(|| l.to_string());
            }
            if l.trim().is_empty() && lines.len() > 1 {
                return l.to_string();
            }
            n += 1;
            match kind {
                Prefix::Bullet => format!("- {l}"),
                Prefix::Quote => format!("> {l}"),
                Prefix::Task => format!("- [ ] {l}"),
                Prefix::Ordered => format!("{n}. {l}"),
            }
        })
        .collect();
    let text = out.join("\n");
    let len = text.len();
    let single = lines.len() == 1;
    Edit { start: ls, end: le, sel: if single { (len, len) } else { (0, len) }, text }
}

/// Macht die Zeile zur Überschrift der Stufe `level`; hat sie die Stufe
/// schon, wird wieder normaler Text daraus.
pub fn heading(src: &str, s: usize, level: usize) -> Edit {
    let (ls, le) = line_span(src, s, s);
    let line = &src[ls..le];
    let hashes = line.chars().take_while(|c| *c == '#').count();
    let rest = if hashes > 0 && hashes <= 6 { line[hashes..].trim_start() } else { line };
    let text = if hashes == level { rest.to_string() } else { format!("{} {rest}", "#".repeat(level)) };
    let len = text.len();
    Edit { start: ls, end: le, text, sel: (len, len) }
}

/// Fügt einen Link ein; die Auswahl wird zum Linktext.
pub fn link(src: &str, s: usize, e: usize) -> Edit {
    let sel = &src[s..e];
    if sel.starts_with("http://") || sel.starts_with("https://") {
        return Edit { start: s, end: e, text: format!("[]({sel})"), sel: (1, 1) };
    }
    let text = format!("[{sel}](https://)");
    let url = sel.len() + 3;
    Edit { start: s, end: e, sel: (url, url + 8), text }
}

/// Fügt einen Block als eigenen Absatz ein. `sel` ist die gewünschte Auswahl
/// innerhalb von `block`.
pub fn block(src: &str, s: usize, e: usize, block: &str, sel: (usize, usize)) -> Edit {
    let before = &src[..s];
    let after = &src[e..];
    let lead = if before.is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    let trail = if after.starts_with("\n\n") || after.is_empty() {
        "\n"
    } else if after.starts_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    Edit {
        start: s,
        end: e,
        text: format!("{lead}{block}{trail}"),
        sel: (lead.len() + sel.0, lead.len() + sel.1),
    }
}

/// Zeilenumbruch in einer Liste oder einem Zitat: führt das Präfix in der
/// nächsten Zeile fort; auf einem leeren Listenpunkt wird das Präfix entfernt.
/// `None` heißt: normaler Zeilenumbruch.
pub fn newline(src: &str, s: usize, e: usize) -> Option<Edit> {
    if s != e || src[..s].matches("```").count() % 2 == 1 {
        return None;
    }
    let (ls, le) = line_span(src, s, s);
    let head = &src[ls..s];
    let indent_len = head.len() - head.trim_start_matches([' ', '\t']).len();
    let (indent, body) = head.split_at(indent_len);
    let (prefix, next) = if body.starts_with("- [ ] ") || body.starts_with("- [x] ") {
        (6, "- [ ] ".to_string())
    } else if let Some(mark) = ["- ", "* ", "+ ", "> "].iter().find(|m| body.starts_with(**m)) {
        (2, mark.to_string())
    } else {
        let digits = body.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || digits > 9 || !body[digits..].starts_with(". ") {
            return None;
        }
        let n: u64 = body[..digits].parse().ok()?;
        (digits + 2, format!("{}. ", n + 1))
    };
    if body.len() == prefix && src[s..le].trim().is_empty() {
        return Some(Edit { start: ls, end: le, text: String::new(), sel: (0, 0) });
    }
    let text = format!("\n{indent}{next}");
    let len = text.len();
    Some(Edit { start: s, end: s, text, sel: (len, len) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continues_lists() {
        let apply = |src: &str| newline(src, src.len(), src.len()).map(|e| e.apply(src));
        assert_eq!(apply("- eins").as_deref(), Some("- eins\n- "));
        assert_eq!(apply("  * eins").as_deref(), Some("  * eins\n  * "));
        assert_eq!(apply("9. neun").as_deref(), Some("9. neun\n10. "));
        assert_eq!(apply("- [x] fertig").as_deref(), Some("- [x] fertig\n- [ ] "));
        assert_eq!(apply("> Zitat").as_deref(), Some("> Zitat\n> "));
        assert_eq!(apply("a\n- ").as_deref(), Some("a\n"));
        assert_eq!(apply("Text"), None);
        assert_eq!(apply("2024. Jahr").as_deref(), Some("2024. Jahr\n2025. "));
        assert_eq!(apply("```\n- x"), None);
        assert_eq!(newline("- ab", 3, 3).map(|e| e.apply("- ab")).as_deref(), Some("- a\n- b"));
        assert_eq!(newline("- ab", 1, 3), None);
    }

    #[test]
    fn wraps_and_unwraps() {
        let e = wrap("ein Wort hier", 4, 8, "**", "**");
        assert_eq!(e.apply("ein Wort hier"), "ein **Wort** hier");
        assert_eq!(e.sel, (2, 6));
        let src = "ein **Wort** hier";
        assert_eq!(wrap(src, 6, 10, "**", "**").apply(src), "ein Wort hier");
        assert_eq!(wrap(src, 4, 12, "**", "**").apply(src), "ein Wort hier");
        let e = wrap("ab", 1, 1, "[", "]");
        assert_eq!(e.apply("ab"), "a[]b");
        assert_eq!(e.sel, (1, 1));
        assert_eq!(wrap("/a/", 0, 3, "/", "/").apply("/a/"), "a");
    }

    #[test]
    fn prefixes() {
        let src = "eins\nzwei\n\ndrei";
        let e = line_prefix(src, 2, 12, Prefix::Bullet);
        assert_eq!(e.apply(src), "- eins\n- zwei\n\n- drei");
        let s2 = e.apply(src);
        assert_eq!(line_prefix(&s2, 0, s2.len(), Prefix::Bullet).apply(&s2), src);
        assert_eq!(line_prefix(src, 0, 9, Prefix::Ordered).apply(src), "1. eins\n2. zwei\n\ndrei");
        assert_eq!(line_prefix("", 0, 0, Prefix::Quote).apply(""), "> ");
        assert_eq!(line_prefix("- [ ] a", 3, 3, Prefix::Task).apply("- [ ] a"), "a");
        assert_eq!(line_prefix("- [ ] a", 3, 3, Prefix::Bullet).apply("- [ ] a"), "- - [ ] a");
    }

    #[test]
    fn headings() {
        assert_eq!(heading("Titel", 2, 2).apply("Titel"), "## Titel");
        assert_eq!(heading("## Titel", 2, 2).apply("## Titel"), "Titel");
        assert_eq!(heading("## Titel", 2, 1).apply("## Titel"), "# Titel");
        assert_eq!(heading("a\nb\nc", 2, 3).apply("a\nb\nc"), "a\n### b\nc");
    }

    #[test]
    fn links_and_blocks() {
        let e = link("siehe hier", 6, 10);
        assert_eq!(e.apply("siehe hier"), "siehe [hier](https://)");
        assert_eq!(&e.text[e.sel.0..e.sel.1], "https://");
        assert_eq!(link("https://x.de", 0, 12).apply("https://x.de"), "[](https://x.de)");
        let e = block("Text", 4, 4, "```\nx\n```", (4, 5));
        assert_eq!(e.apply("Text"), "Text\n\n```\nx\n```\n");
        assert_eq!(&e.text[e.sel.0..e.sel.1], "x");
        assert_eq!(block("", 0, 0, "x", (0, 1)).apply(""), "x\n");
        assert_eq!(block("a\nb", 2, 2, "x", (0, 1)).apply("a\nb"), "a\n\nx\n\nb");
    }
}

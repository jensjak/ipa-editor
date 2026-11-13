//! Markdown → HTML für Vorschau und Export.
//!
//! Zusätze gegenüber CommonMark: Tabellen, Fußnoten, Durchstreichung,
//! Aufgabenlisten, Hochstellung (`^55^`) und der Block ```` ```gloss ```` für
//! Interlinearglossen. Rohes HTML wird bis auf wenige harmlose Auszeichnungen
//! als Text angezeigt, gefährliche Linkziele werden entschärft.

use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};

/// Gestaltung des gerenderten Inhalts (Klasse `.md`), gemeinsam für Vorschau und Export.
pub const CONTENT_CSS: &str = include_str!("content.css");

fn esc(s: &str) -> String {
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

fn safe_url(url: &str, image: bool) -> bool {
    let u: String = url.trim().chars().filter(|c| !c.is_whitespace() && !c.is_control()).collect::<String>().to_lowercase();
    if u.starts_with("javascript:") || u.starts_with("vbscript:") || u.starts_with("file:") {
        return false;
    }
    if u.starts_with("data:") {
        return image && (u.starts_with("data:image/png") || u.starts_with("data:image/jpeg") || u.starts_with("data:image/gif") || u.starts_with("data:image/webp"));
    }
    true
}

const PLAIN_TAGS: &[&str] = &["br", "sub", "sup", "u", "small", "mark", "kbd", "wbr"];

/// Rohes HTML durchlassen? Nur einfache Tags ohne Attribute.
fn allowed_html(raw: &str) -> bool {
    let t = raw.trim();
    let Some(inner) = t.strip_prefix('<').and_then(|r| r.strip_suffix('>')) else { return false };
    let inner = inner.trim_start_matches('/').trim_end_matches('/').trim();
    PLAIN_TAGS.contains(&inner.to_ascii_lowercase().as_str())
}

// ---------------------------------------------------------------------------
// Interlinearglossen
// ---------------------------------------------------------------------------

/// Zerlegt eine Zeile in Wörter; `{mehrere Wörter}` bleiben zusammen.
fn gloss_words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0;
    for c in line.chars() {
        match c {
            '{' if depth == 0 => depth = 1,
            '}' if depth == 1 => depth = 0,
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn is_sep(c: char) -> bool {
    matches!(c, '-' | '=' | '.' | ':' | ';' | '\\' | '<' | '>' | '~' | '/' | '(' | ')' | '[' | ']' | '+' | '_' | ',')
}

/// Grammatische Kürzel (ACC, 1SG, M) werden als Kapitälchen gesetzt.
fn gloss_cell(word: &str) -> String {
    let mut parts: Vec<(String, bool)> = Vec::new();
    let mut cur = String::new();
    for c in word.chars() {
        if is_sep(c) || c.is_whitespace() {
            if !cur.is_empty() {
                parts.push((std::mem::take(&mut cur), false));
            }
            parts.push((c.to_string(), true));
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        parts.push((cur, false));
    }
    let segments = parts.iter().filter(|(_, sep)| !sep).count();
    let mut out = String::new();
    for (p, sep) in &parts {
        let letters = p.chars().filter(|c| c.is_alphabetic()).count();
        let abbr = !sep
            && letters > 0
            && p.chars().all(|c| c.is_uppercase() || c.is_ascii_digit())
            && (p.chars().count() > 1 || segments > 1);
        if abbr {
            out.push_str("<span class=\"sc\">");
            out.push_str(&esc(&p.to_lowercase()));
            out.push_str("</span>");
        } else {
            out.push_str(&esc(p));
        }
    }
    out
}

fn is_translation(line: &str) -> bool {
    line.chars().next().is_some_and(|c| matches!(c, '\'' | '"' | '‘' | '’' | '“' | '”' | '‚' | '„' | '»' | '«' | '›' | '‹'))
}

/// Rendert den Inhalt eines `gloss`-Blocks.
///
/// Erste Zeile: Objektsprache, weitere Zeilen: wortweise ausgerichtete
/// Glossen. Zeilen mit `#` am Anfang sind Überschriften, Zeilen in
/// Anführungszeichen freie Übersetzungen. Eine Leerzeile beginnt ein neues Beispiel.
pub fn render_gloss(src: &str) -> String {
    let mut out = String::new();
    for example in src.split("\n\n") {
        let mut caption = String::new();
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut free: Vec<String> = Vec::new();
        for line in example.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if let Some(c) = line.strip_prefix('#') {
                caption = c.trim().to_string();
            } else if is_translation(line) && !rows.is_empty() {
                free.push(line.to_string());
            } else {
                rows.push(gloss_words(line));
            }
        }
        if rows.is_empty() && free.is_empty() && caption.is_empty() {
            continue;
        }
        out.push_str("<div class=\"gloss\">");
        if !caption.is_empty() {
            out.push_str(&format!("<div class=\"gl-cap\">{}</div>", esc(&caption)));
        }
        let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
        if cols > 0 {
            out.push_str("<div class=\"gl-words\">");
            for c in 0..cols {
                out.push_str("<div class=\"gl-w\">");
                for (r, row) in rows.iter().enumerate() {
                    let cell = row.get(c).map(String::as_str).unwrap_or("");
                    let body = if r == 0 { esc(cell) } else { gloss_cell(cell) };
                    out.push_str(&format!("<span class=\"gl-{}\">{}</span>", r.min(2), if body.is_empty() { "&nbsp;".into() } else { body }));
                }
                out.push_str("</div>");
            }
            out.push_str("</div>");
        }
        for f in &free {
            out.push_str(&format!("<div class=\"gl-ft\">{}</div>", esc(f)));
        }
        out.push_str("</div>\n");
    }
    out
}

// ---------------------------------------------------------------------------
// Rendern
// ---------------------------------------------------------------------------

fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

/// Hochstellung `^55^` auch mitten im Wort (für Tonziffern). Der Inhalt darf
/// keine Leerzeichen enthalten.
fn push_text<'a>(events: &mut Vec<Event<'a>>, text: CowStr<'a>) {
    if !text.contains('^') {
        events.push(Event::Text(text));
        return;
    }
    let mut rest: &str = &text;
    let mut plain = String::new();
    while let Some(a) = rest.find('^') {
        let after = &rest[a + 1..];
        match after.find('^') {
            Some(b) if b > 0 && b <= 24 && !after[..b].contains(char::is_whitespace) => {
                plain.push_str(&rest[..a]);
                if !plain.is_empty() {
                    events.push(Event::Text(CowStr::from(std::mem::take(&mut plain))));
                }
                events.push(Event::InlineHtml(CowStr::from("<sup>")));
                events.push(Event::Text(CowStr::from(after[..b].to_string())));
                events.push(Event::InlineHtml(CowStr::from("</sup>")));
                rest = &after[b + 1..];
            }
            _ => {
                plain.push_str(&rest[..a + 1]);
                rest = after;
            }
        }
    }
    plain.push_str(rest);
    if !plain.is_empty() {
        events.push(Event::Text(CowStr::from(plain)));
    }
}

/// Rendert Markdown zu einem HTML-Fragment.
pub fn render(src: &str) -> String {
    let mut events: Vec<Event> = Vec::new();
    let mut gloss: Option<String> = None;
    let mut in_code = false;
    for ev in Parser::new_ext(src, options()) {
        if let Some(buf) = gloss.as_mut() {
            match ev {
                Event::Text(t) => buf.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let html = render_gloss(&gloss.take().unwrap());
                    events.push(Event::Html(CowStr::from(html)));
                }
                _ => {}
            }
            continue;
        }
        match ev {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(ref lang))) if lang.trim().eq_ignore_ascii_case("gloss") => {
                gloss = Some(String::new());
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                if allowed_html(&raw) {
                    events.push(Event::InlineHtml(raw));
                } else {
                    events.push(Event::Text(raw));
                }
            }
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
                let dest_url = if safe_url(&dest_url, false) { dest_url } else { CowStr::from("#") };
                events.push(Event::Start(Tag::Link { link_type, dest_url, title, id }));
            }
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
                let dest_url = if safe_url(&dest_url, true) { dest_url } else { CowStr::from("") };
                events.push(Event::Start(Tag::Image { link_type, dest_url, title, id }));
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code = true;
                events.push(Event::Start(Tag::CodeBlock(kind)));
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                events.push(Event::End(TagEnd::CodeBlock));
            }
            Event::Text(t) if !in_code => push_text(&mut events, t),
            other => events.push(other),
        }
    }
    if let Some(buf) = gloss {
        events.push(Event::Html(CowStr::from(render_gloss(&buf))));
    }
    let mut out = String::with_capacity(src.len() * 2);
    html::push_html(&mut out, events.into_iter());
    out
}

/// Eigenständige HTML-Datei für den Export.
pub fn export_html(title: &str, src: &str, lang: &str, serif: bool) -> String {
    let font = if serif {
        "\"Charis SIL\", Charis, \"Gentium Plus\", \"Doulos SIL\", \"Noto Serif\", \"Times New Roman\", serif"
    } else {
        "\"Noto Sans\", \"Segoe UI\", \"Helvetica Neue\", Arial, sans-serif"
    };
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"IPA-Editor\">\n<title>{title}</title>\n<style>\n\
         body {{ margin: 0; background: #fff; color: #0a100d; }}\n\
         .md {{ max-width: 46rem; margin: 0 auto; padding: 2rem 1.25rem 4rem; font-family: {font}; font-size: 1.125rem; \
         --md-line: #d6eac2; --md-soft: #ebf5e1; --md-accent: #4a5954; --md-muted: #667a73; }}\n\
         {css}</style>\n</head>\n<body>\n<main class=\"md\">\n{body}</main>\n</body>\n</html>\n",
        lang = esc(lang),
        title = esc(title),
        css = CONTENT_CSS,
        body = render(src),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_markdown() {
        let h = render("# Titel\n\nEin *Wort* und **fett**, ~~weg~~.\n\n- [x] fertig\n");
        assert!(h.contains("<h1>Titel</h1>"));
        assert!(h.contains("<em>Wort</em>"));
        assert!(h.contains("<del>weg</del>"));
        assert!(h.contains("type=\"checkbox\""));
    }

    #[test]
    fn tables_footnotes_superscript() {
        let h = render("| a | b |\n|---|---|\n| ʃ | ʒ |\n\nTon ma^55^ [^1]\n\n[^1]: Fußnote\n");
        assert!(h.contains("<table>"));
        assert!(h.contains("<sup>55</sup>"));
        assert!(h.contains("footnote-definition"));
        assert_eq!(render("a ^ b ^ c 2^10 x^^y"), "<p>a ^ b ^ c 2^10 x^^y</p>\n");
        assert_eq!(render("^x^ a^<b>^"), "<p><sup>x</sup> a^&lt;b&gt;^</p>\n");
        assert!(render("```\nma^55^\n```").contains("ma^55^"));
        assert!(render("`ma^55^`").contains("ma^55^"));
    }

    #[test]
    fn ipa_survives_untouched() {
        let h = render("[ˈʃpʁaː.xə] /a\u{303}/ -- \"x\" 'y'");
        assert!(h.contains("[ˈʃpʁaː.xə] /a\u{303}/ -- \"x\" 'y'"), "{h}");
    }

    #[test]
    fn html_is_escaped_but_simple_tags_pass() {
        let h = render("a <script>alert(1)</script> b<br>c <sub>2</sub>\n\n<div onclick=\"x()\">z</div>\n");
        assert!(!h.contains("<script>"));
        assert!(h.contains("&lt;script&gt;"));
        assert!(h.contains("<br>"));
        assert!(h.contains("<sub>2</sub>"));
        assert!(!h.contains("<div onclick"));
    }

    #[test]
    fn links_are_sanitized() {
        let h = render("[x](javascript:alert(1)) [y](https://example.org) ![z](data:text/html,x) [w](JaVaScRiPt:x)");
        assert!(!h.to_lowercase().contains("javascript:"));
        assert!(h.contains("href=\"https://example.org\""));
        assert!(!h.contains("data:text/html"));
    }

    #[test]
    fn gloss_block() {
        let h = render("```gloss\n# Deutsch\nIch hab-e ein-en Hund\n1SG hab-1SG INDEF-ACC.M Hund\n'I have a dog.'\n```\n");
        assert!(h.contains("<div class=\"gloss\">"));
        assert!(h.contains("<div class=\"gl-cap\">Deutsch</div>"));
        assert!(h.contains("<span class=\"gl-0\">hab-e</span>"));
        assert!(h.contains("<span class=\"sc\">1sg</span>"));
        assert!(h.contains("<span class=\"sc\">indef</span>-<span class=\"sc\">acc</span>.<span class=\"sc\">m</span>"));
        assert!(h.contains("<span class=\"gl-1\">Hund</span>"));
        assert!(h.contains("<div class=\"gl-ft\">'I have a dog.'</div>"));
        assert_eq!(h.matches("gl-w").count(), 4 + 1);
    }

    #[test]
    fn gloss_details() {
        assert_eq!(gloss_words("a {b c} d"), vec!["a", "b c", "d"]);
        assert_eq!(gloss_cell("I"), "I");
        assert_eq!(gloss_cell("<b>"), "&lt;b&gt;");
        let h = render_gloss("a b\nx\n\nc\ny");
        assert_eq!(h.matches("class=\"gloss\"").count(), 2);
        assert!(h.contains("&nbsp;"));
        // Nicht geschlossener Block am Dateiende.
        assert!(render("```gloss\na b\nA B").contains("gl-words"));
    }

    #[test]
    fn export_is_complete_document() {
        let h = export_html("A & B", "# Hallo", "de", true);
        assert!(h.starts_with("<!doctype html>"));
        assert!(h.contains("<title>A &amp; B</title>"));
        assert!(h.contains("<h1>Hallo</h1>"));
        assert!(h.contains(".md table"));
    }
}

//! Liniensymbole als eingebettetes SVG (24er-Raster).

use leptos::prelude::*;

fn body(name: &str) -> &'static str {
    match name {
        "menu" => r#"<path d="M4 6h16M4 12h16M4 18h16"/>"#,
        "more" => r#"<circle cx="12" cy="5" r="1.3" fill="currentColor"/><circle cx="12" cy="12" r="1.3" fill="currentColor"/><circle cx="12" cy="19" r="1.3" fill="currentColor"/>"#,
        "edit" => r#"<path d="M4 20h4L19 9l-4-4L4 16zM13 7l4 4"/>"#,
        "eye" => r#"<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"#,
        "split" => r#"<path d="M3 5h18v14H3zM12 5v14"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "trash" => r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/>"#,
        "download" => r#"<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>"#,
        "open" => r#"<path d="M3 19V5h6l2 3h10v11z"/>"#,
        "copy" => r#"<path d="M9 9h11v11H9zM5 15H4V4h11v1"/>"#,
        "print" => r#"<path d="M7 8V4h10v4M7 17H4V9h16v8h-3M7 14h10v6H7z"/>"#,
        "settings" => r#"<path d="M4 7h9M19 7h1M4 17h1M11 17h9"/><circle cx="16" cy="7" r="2.5"/><circle cx="8" cy="17" r="2.5"/>"#,
        "help" => r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.6 2.2c-.7.4-1.1 1-1.1 1.8M12 17h.01"/>"#,
        "undo" => r#"<path d="M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3"/>"#,
        "redo" => r#"<path d="M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3"/>"#,
        "link" => r#"<path d="M10 14a4 4 0 0 0 5.7 0l3-3A4 4 0 0 0 13 5.3l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3A4 4 0 0 0 11 18.7l1-1"/>"#,
        "ul" => r#"<path d="M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01"/>"#,
        "ol" => r#"<path d="M10 6h10M10 12h10M10 18h10M4 5l1.5-1v4M4 16.5c0-1.2 2.6-1.2 2.6.2 0 1-2.6 1.8-2.6 3.3h2.7"/>"#,
        "task" => r#"<path d="M3 4h6v6H3zM12 7h9M3 14h6v6H3zM12 17h9M4.5 17l1.2 1.3L7.7 16"/>"#,
        "quote" => r#"<path d="M9 7c-3 .6-5 3-5 6.5C4 16 5.3 17 7 17a2.6 2.6 0 0 0 0-5.2M19 7c-3 .6-5 3-5 6.5 0 2.5 1.3 3.5 3 3.5a2.6 2.6 0 0 0 0-5.2"/>"#,
        "table" => r#"<path d="M3 5h18v14H3zM3 10h18M3 14.5h18M9 5v14M15 5v14"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>"#,
        "close" => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        "keyboard" => r#"<path d="M2.5 6h19v12h-19zM6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>"#,
        "backspace" => r#"<path d="M9 6h12v12H9l-6-6zM13 10l4 4M17 10l-4 4"/>"#,
        "left" => r#"<path d="M15 6l-6 6 6 6"/>"#,
        "right" => r#"<path d="M9 6l6 6-6 6"/>"#,
        "enter" => r#"<path d="M19 6v7H6M10 9l-4 4 4 4"/>"#,
        "space" => r#"<path d="M5 10v4h14v-4"/>"#,
        "doc" => r#"<path d="M6 3h8l4 4v14H6zM14 3v4h4"/>"#,
        "code" => r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>"#,
        "html" => r#"<path d="M6 3h8l4 4v14H6zM14 3v4h4M10.5 12l-2 2.5 2 2.5M13.5 12l2 2.5-2 2.5"/>"#,
        "shield" => r#"<path d="M12 3l7 3v5.5c0 4.4-2.9 7.6-7 9.5-4.1-1.9-7-5.1-7-9.5V6zM9 12l2.2 2.2L15 10.4"/>"#,
        "wrench" => r#"<path d="M14.5 6a4 4 0 0 0-5 5L4 16.5 7.5 20l5.5-5.5a4 4 0 0 0 5-5L15.5 12 12 8.5z"/>"#,
        _ => "",
    }
}

/// Zeichnet ein Symbol in der aktuellen Textfarbe.
pub fn icon(name: &'static str) -> AnyView {
    view! { <svg class="ic" viewBox="0 0 24 24" aria-hidden="true" inner_html=body(name)></svg> }.into_any()
}

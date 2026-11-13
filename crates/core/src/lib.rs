//! Kernlogik des IPA-Editors: Zeichenvorrat, Umschriften, Markdown, Texthilfen.
//! Ohne Abhängigkeit zur Oberfläche, damit alles mit `cargo test` prüfbar bleibt.

pub mod edit;
pub mod langs;
pub mod markdown;
pub mod pinyin;
pub mod symbols;
pub mod text;
pub mod unicode;
pub mod xsampa;

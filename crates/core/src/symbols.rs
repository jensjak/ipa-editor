//! Zeichenvorrat des Internationalen Phonetischen Alphabets.
//!
//! Die Konsonantentabelle folgt dem erweiterten Raster (12 Artikulationsorte ×
//! stimmlos/stimmhaft), das schon die alte Electron-Version benutzt hat. Namen
//! werden aus den Merkmalen erzeugt, deutsch und englisch.

use std::sync::OnceLock;

/// Grobe Kategorie eines Zeichens, bestimmt den Reiter in der Palette.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cat {
    Consonant,
    OtherConsonant,
    Vowel,
    Diacritic,
    Supra,
    Tone,
    Sign,
}

/// Ein Eintrag der Palette.
#[derive(Clone, Debug)]
pub struct Sym {
    /// Der einzufügende Text (ein oder mehrere Codepunkte).
    pub text: &'static str,
    pub cat: Cat,
    /// Untergruppe innerhalb der Kategorie, z. B. `clicks` oder `level`.
    pub group: &'static str,
    pub en: String,
    pub de: String,
}

impl Sym {
    /// Beschriftung der Taste: kombinierende Zeichen bekommen einen Trägerkreis.
    pub fn label(&self) -> String {
        key_label(self.text)
    }
}

/// Trägerkreis für kombinierende Zeichen.
pub const DOTTED_CIRCLE: char = '\u{25CC}';

/// Ist das Zeichen ein kombinierendes Zeichen (hängt sich an das vorige)?
pub fn is_combining(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// Beschriftung für eine Taste, die `text` einfügt.
pub fn key_label(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if is_combining(c) => {
            // Bindebögen stehen zwischen zwei Trägern.
            if (c == '\u{361}' || c == '\u{35C}') && text.chars().count() == 1 {
                format!("{DOTTED_CIRCLE}{c}{DOTTED_CIRCLE}")
            } else {
                format!("{DOTTED_CIRCLE}{text}")
            }
        }
        _ => text.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Pulmonale Konsonanten
// ---------------------------------------------------------------------------

/// Artikulationsorte: (englisch, deutsch, Kurzform für Spaltenköpfe).
pub const PLACES: [(&str, &str, &str); 12] = [
    ("bilabial", "bilabial", "Bilab."),
    ("labiodental", "labiodental", "Lab.dent."),
    ("linguolabial", "linguolabial", "Ling.lab."),
    ("dental", "dental", "Dental"),
    ("alveolar", "alveolar", "Alveolar"),
    ("postalveolar", "postalveolar", "Postalv."),
    ("retroflex", "retroflex", "Retroflex"),
    ("palatal", "palatal", "Palatal"),
    ("velar", "velar", "Velar"),
    ("uvular", "uvular", "Uvular"),
    ("pharyngeal/epiglottal", "pharyngal/epiglottal", "Phar./Epigl."),
    ("glottal", "glottal", "Glottal"),
];

/// Übergeordnete Ortsklassen für die Kopfzeile: (englisch, deutsch, Anzahl Orte).
pub const PLACE_CLASSES: [(&str, &str, usize); 4] = [
    ("Labial", "Labial", 3),
    ("Coronal", "Koronal", 4),
    ("Dorsal", "Dorsal", 3),
    ("Laryngeal", "Laryngal", 2),
];

/// Eine Zeile der Konsonantentabelle.
pub struct Manner {
    pub id: &'static str,
    /// Zeilenbeschriftung.
    pub label_en: &'static str,
    pub label_de: &'static str,
    /// Bestandteil des erzeugten Namens.
    pub name_en: &'static str,
    pub name_de: &'static str,
    /// 24 Zellen: Ort × (stimmlos, stimmhaft). `""` = leer, `"#"` = gilt als unmöglich.
    pub cells: [&'static str; 24],
}

const X: &str = "#";

pub const MANNERS: [Manner; 10] = [
    Manner {
        id: "nasal",
        label_en: "Nasal",
        label_de: "Nasal",
        name_en: "nasal",
        name_de: "Nasal",
        cells: [
            "m\u{325}", "m", "", "ɱ", "", "n\u{33C}", "", "", "n\u{325}", "n", "", "", "ɳ\u{30A}", "ɳ",
            "ɲ\u{30A}", "ɲ", "ŋ\u{30A}", "ŋ", "", "ɴ", X, X, X, X,
        ],
    },
    Manner {
        id: "plosive",
        label_en: "Plosive",
        label_de: "Plosiv",
        name_en: "plosive",
        name_de: "Plosiv",
        cells: [
            "p", "b", "p\u{32A}", "b\u{32A}", "t\u{33C}", "d\u{33C}", "", "", "t", "d", "", "", "ʈ", "ɖ", "c",
            "ɟ", "k", "ɡ", "q", "ɢ", "ʡ", X, "ʔ", X,
        ],
    },
    Manner {
        id: "sibilant",
        label_en: "Sibilant fricative",
        label_de: "Sibilant",
        name_en: "sibilant fricative",
        name_de: "Sibilant",
        cells: [
            X, X, X, X, X, X, "", "", "s", "z", "ʃ", "ʒ", "ʂ", "ʐ", "ɕ", "ʑ", X, X, X, X, X, X, X, X,
        ],
    },
    Manner {
        id: "fricative",
        label_en: "Non-sibilant fricative",
        label_de: "Frikativ",
        name_en: "fricative",
        name_de: "Frikativ",
        cells: [
            "ɸ", "β", "f", "v", "θ\u{33C}", "ð\u{33C}", "θ", "ð", "θ\u{320}", "ð\u{320}",
            "ɹ\u{320}\u{30A}\u{2D4}", "ɹ\u{320}\u{2D4}", "", "ɻ\u{2D4}", "ç", "ʝ", "x", "ɣ", "χ", "ʁ", "ħ",
            "ʕ", "h", "ɦ",
        ],
    },
    Manner {
        id: "approximant",
        label_en: "Approximant",
        label_de: "Approximant",
        name_en: "approximant",
        name_de: "Approximant",
        cells: [
            "", "", "", "ʋ", "", "", "", "", "", "ɹ", "", "", "", "ɻ", "", "j", "", "ɰ", "", "", "", "", "",
            "ʔ\u{31E}",
        ],
    },
    Manner {
        id: "tap",
        label_en: "Tap/Flap",
        label_de: "Tap/Flap",
        name_en: "tap/flap",
        name_de: "Tap",
        cells: [
            "", "ⱱ\u{31F}", "", "ⱱ", "", "ɾ\u{33C}", "", "", "ɾ\u{325}", "ɾ", "", "", "ɽ\u{30A}", "ɽ", "", "",
            X, X, "", "ɢ\u{306}", "", "ʡ\u{306}", X, X,
        ],
    },
    Manner {
        id: "trill",
        label_en: "Trill",
        label_de: "Vibrant",
        name_en: "trill",
        name_de: "Vibrant",
        cells: [
            "ʙ\u{325}", "ʙ", "", "", "", "", "", "", "r\u{325}", "r", "", "", "ɽ\u{30A}r\u{325}", "ɽr", "", "",
            X, X, "ʀ\u{325}", "ʀ", "ʜ", "ʢ", X, X,
        ],
    },
    Manner {
        id: "latfric",
        label_en: "Lateral fricative",
        label_de: "Lateraler Frikativ",
        name_en: "lateral fricative",
        name_de: "lateraler Frikativ",
        cells: [
            X, X, X, X, "", "", "", "", "ɬ", "ɮ", "", "", "ɭ\u{30A}\u{2D4}", "ɭ\u{2D4}", "ʎ\u{31D}\u{30A}",
            "ʎ\u{31D}", "ʟ\u{31D}\u{30A}", "ʟ\u{31D}", "", "", X, X, X, X,
        ],
    },
    Manner {
        id: "latapprox",
        label_en: "Lateral approximant",
        label_de: "Lateraler Approximant",
        name_en: "lateral approximant",
        name_de: "lateraler Approximant",
        cells: [
            X, X, X, X, "", "", "", "", "", "l", "", "", "", "ɭ", "", "ʎ", "", "ʟ", "", "ʟ\u{320}", X, X, X, X,
        ],
    },
    Manner {
        id: "lattap",
        label_en: "Lateral tap/flap",
        label_de: "Lateraler Flap",
        name_en: "lateral tap/flap",
        name_de: "lateraler Flap",
        cells: [
            X, X, X, X, "", "", "", "", "ɺ\u{325}", "ɺ", "", "", "ɭ\u{325}\u{306}", "ɭ\u{306}", "", "ʎ\u{306}",
            "", "ʟ\u{306}", "", "", X, X, X, X,
        ],
    },
];

fn consonant_name(m: &Manner, col: usize) -> (String, String) {
    let voiced = col % 2 == 1;
    let (mut pen, mut pde, _) = PLACES[col / 2];
    // ɕ ʑ stehen in der Palatal-Spalte, heißen aber alveolopalatal.
    if m.id == "sibilant" && col / 2 == 7 {
        pen = "alveolo-palatal";
        pde = "alveolopalatal";
    }
    let de_place: String = pde.split('/').map(|p| format!("{p}er")).collect::<Vec<_>>().join("/");
    (
        format!("{} {} {}", if voiced { "voiced" } else { "voiceless" }, pen, m.name_en),
        format!("{} {} {}", if voiced { "stimmhafter" } else { "stimmloser" }, de_place, m.name_de),
    )
}

// ---------------------------------------------------------------------------
// Vokale
// ---------------------------------------------------------------------------

/// Ein Vokal mit seiner Lage im Vokaltrapez.
pub struct Vowel {
    pub text: &'static str,
    /// Höhe 0 (geschlossen) bis 6 (offen).
    pub height: u8,
    /// Lage 0.0 (vorn) bis 1.0 (hinten).
    pub back: f32,
    /// `Some(true)` gerundet, `Some(false)` ungerundet, `None` unbestimmt (ə, ɐ).
    pub rounded: Option<bool>,
}

pub const HEIGHTS: [(&str, &str, &str); 7] = [
    ("close", "geschlossener", "Geschlossen"),
    ("near-close", "fast geschlossener", "Fast geschl."),
    ("close-mid", "halbgeschlossener", "Halbgeschl."),
    ("mid", "mittlerer", "Mittel"),
    ("open-mid", "halboffener", "Halboffen"),
    ("near-open", "fast offener", "Fast offen"),
    ("open", "offener", "Offen"),
];

const fn v(text: &'static str, height: u8, back: f32, rounded: Option<bool>) -> Vowel {
    Vowel { text, height, back, rounded }
}

const U: Option<bool> = Some(false);
const R: Option<bool> = Some(true);

pub const VOWELS: [Vowel; 33] = [
    v("i", 0, 0.0, U),
    v("y", 0, 0.0, R),
    v("ɨ", 0, 0.5, U),
    v("ʉ", 0, 0.5, R),
    v("ɯ", 0, 1.0, U),
    v("u", 0, 1.0, R),
    v("ɪ", 1, 0.22, U),
    v("ʏ", 1, 0.22, R),
    v("ʊ", 1, 0.8, R),
    v("e", 2, 0.0, U),
    v("ø", 2, 0.0, R),
    v("ɘ", 2, 0.5, U),
    v("ɵ", 2, 0.5, R),
    v("ɤ", 2, 1.0, U),
    v("o", 2, 1.0, R),
    v("e\u{31E}", 3, 0.0, U),
    v("ø\u{31E}", 3, 0.0, R),
    v("ə", 3, 0.5, None),
    v("ɤ\u{31E}", 3, 1.0, U),
    v("o\u{31E}", 3, 1.0, R),
    v("ɛ", 4, 0.0, U),
    v("œ", 4, 0.0, R),
    v("ɜ", 4, 0.5, U),
    v("ɞ", 4, 0.5, R),
    v("ʌ", 4, 1.0, U),
    v("ɔ", 4, 1.0, R),
    v("æ", 5, 0.0, U),
    v("ɐ", 5, 0.5, None),
    v("a", 6, 0.0, U),
    v("ɶ", 6, 0.0, R),
    v("ä", 6, 0.5, U),
    v("ɑ", 6, 1.0, U),
    v("ɒ", 6, 1.0, R),
];

fn vowel_name(v: &Vowel) -> (String, String) {
    let (hen, hde, _) = HEIGHTS[v.height as usize];
    let (ben, bde) = if v.back < 0.15 {
        ("front", "Vorderzungenvokal")
    } else if v.back < 0.35 {
        ("near-front", "zentralisierter Vorderzungenvokal")
    } else if v.back < 0.65 {
        ("central", "Zentralvokal")
    } else if v.back < 0.9 {
        ("near-back", "zentralisierter Hinterzungenvokal")
    } else {
        ("back", "Hinterzungenvokal")
    };
    match v.rounded {
        Some(r) => (
            format!("{hen} {ben} {} vowel", if r { "rounded" } else { "unrounded" }),
            format!("{} {hde} {bde}", if r { "gerundeter" } else { "ungerundeter" }),
        ),
        None => {
            let extra = if v.text == "ə" { " (Schwa)" } else { "" };
            (format!("{hen} {ben} vowel{}", extra.to_lowercase()), format!("{hde} {bde}{extra}"))
        }
    }
}

// ---------------------------------------------------------------------------
// Übrige Zeichen: (Text, Gruppe, englisch, deutsch)
// ---------------------------------------------------------------------------

type Row = (&'static str, &'static str, &'static str, &'static str);

const OTHER_CONSONANTS: &[Row] = &[
    // Klicks
    ("ʘ", "clicks", "bilabial click", "bilabialer Klick"),
    ("ǀ", "clicks", "dental click", "dentaler Klick"),
    ("ǃ", "clicks", "(post)alveolar click", "(post)alveolarer Klick"),
    ("ǂ", "clicks", "palatal click", "palataler Klick"),
    ("ǁ", "clicks", "alveolar lateral click", "lateraler alveolarer Klick"),
    // Implosive
    ("ɓ", "implosives", "voiced bilabial implosive", "stimmhafter bilabialer Implosiv"),
    ("ɗ", "implosives", "voiced dental/alveolar implosive", "stimmhafter dentaler/alveolarer Implosiv"),
    ("ᶑ", "implosives", "voiced retroflex implosive", "stimmhafter retroflexer Implosiv"),
    ("ʄ", "implosives", "voiced palatal implosive", "stimmhafter palataler Implosiv"),
    ("ɠ", "implosives", "voiced velar implosive", "stimmhafter velarer Implosiv"),
    ("ʛ", "implosives", "voiced uvular implosive", "stimmhafter uvularer Implosiv"),
    // Ejektive
    ("ʼ", "ejectives", "ejective", "Ejektiv"),
    ("pʼ", "ejectives", "bilabial ejective", "bilabialer Ejektiv"),
    ("tʼ", "ejectives", "alveolar ejective", "alveolarer Ejektiv"),
    ("kʼ", "ejectives", "velar ejective", "velarer Ejektiv"),
    ("qʼ", "ejectives", "uvular ejective", "uvularer Ejektiv"),
    ("sʼ", "ejectives", "alveolar ejective fricative", "alveolarer ejektiver Frikativ"),
    // Koartikulierte und weitere
    ("w", "coarticulated", "voiced labial-velar approximant", "stimmhafter labiovelarer Approximant"),
    ("ʍ", "coarticulated", "voiceless labial-velar fricative", "stimmloser labiovelarer Frikativ"),
    ("ɥ", "coarticulated", "voiced labial-palatal approximant", "stimmhafter labiopalataler Approximant"),
    ("ɫ", "coarticulated", "velarized alveolar lateral approximant (dark l)", "velarisierter alveolarer Lateral (dunkles l)"),
    ("ɧ", "coarticulated", "sj-sound (simultaneous ʃ and x)", "sj-Laut (gleichzeitig ʃ und x)"),
    ("k\u{361}p", "coarticulated", "voiceless labial-velar plosive", "stimmloser labiovelarer Plosiv"),
    ("ɡ\u{361}b", "coarticulated", "voiced labial-velar plosive", "stimmhafter labiovelarer Plosiv"),
    ("ŋ\u{361}m", "coarticulated", "labial-velar nasal", "labiovelarer Nasal"),
    // Affrikaten
    ("p\u{361}f", "affricates", "voiceless labiodental affricate", "stimmlose labiodentale Affrikate"),
    ("b\u{361}v", "affricates", "voiced labiodental affricate", "stimmhafte labiodentale Affrikate"),
    ("t\u{361}s", "affricates", "voiceless alveolar affricate", "stimmlose alveolare Affrikate"),
    ("d\u{361}z", "affricates", "voiced alveolar affricate", "stimmhafte alveolare Affrikate"),
    ("t\u{361}ʃ", "affricates", "voiceless postalveolar affricate", "stimmlose postalveolare Affrikate"),
    ("d\u{361}ʒ", "affricates", "voiced postalveolar affricate", "stimmhafte postalveolare Affrikate"),
    ("t\u{361}ɕ", "affricates", "voiceless alveolo-palatal affricate", "stimmlose alveolopalatale Affrikate"),
    ("d\u{361}ʑ", "affricates", "voiced alveolo-palatal affricate", "stimmhafte alveolopalatale Affrikate"),
    ("ʈ\u{361}ʂ", "affricates", "voiceless retroflex affricate", "stimmlose retroflexe Affrikate"),
    ("ɖ\u{361}ʐ", "affricates", "voiced retroflex affricate", "stimmhafte retroflexe Affrikate"),
    ("t\u{361}θ", "affricates", "voiceless dental affricate", "stimmlose dentale Affrikate"),
    ("d\u{361}ð", "affricates", "voiced dental affricate", "stimmhafte dentale Affrikate"),
    ("c\u{361}ç", "affricates", "voiceless palatal affricate", "stimmlose palatale Affrikate"),
    ("ɟ\u{361}ʝ", "affricates", "voiced palatal affricate", "stimmhafte palatale Affrikate"),
    ("k\u{361}x", "affricates", "voiceless velar affricate", "stimmlose velare Affrikate"),
    ("ɡ\u{361}ɣ", "affricates", "voiced velar affricate", "stimmhafte velare Affrikate"),
    ("q\u{361}χ", "affricates", "voiceless uvular affricate", "stimmlose uvulare Affrikate"),
    ("t\u{361}ɬ", "affricates", "voiceless alveolar lateral affricate", "stimmlose laterale alveolare Affrikate"),
    ("d\u{361}ɮ", "affricates", "voiced alveolar lateral affricate", "stimmhafte laterale alveolare Affrikate"),
];

const OTHER_VOWELS: &[Row] = &[
    ("ɚ", "rhotic", "r-coloured mid central vowel", "r-gefärbtes Schwa"),
    ("ɝ", "rhotic", "r-coloured open-mid central vowel", "r-gefärbter halboffener Zentralvokal"),
    ("ᵻ", "extra", "near-close central unrounded vowel (non-IPA)", "ungerundeter fast geschlossener Zentralvokal (nicht IPA)"),
    ("ᵿ", "extra", "near-close central rounded vowel (non-IPA)", "gerundeter fast geschlossener Zentralvokal (nicht IPA)"),
    ("ɿ", "extra", "apical dental vowel (sinological, non-IPA)", "apikaler dentaler Vokal (Sinologie, nicht IPA)"),
    ("ʅ", "extra", "apical retroflex vowel (sinological, non-IPA)", "apikaler retroflexer Vokal (Sinologie, nicht IPA)"),
];

const DIACRITICS: &[Row] = &[
    // Phonation
    ("\u{325}", "phonation", "voiceless", "stimmlos"),
    ("\u{30A}", "phonation", "voiceless (above)", "stimmlos (oben)"),
    ("\u{32C}", "phonation", "voiced", "stimmhaft"),
    ("ʰ", "phonation", "aspirated", "aspiriert"),
    ("ʱ", "phonation", "breathy-voiced aspirated", "behaucht-stimmhaft aspiriert"),
    ("\u{324}", "phonation", "breathy voiced", "behaucht"),
    ("\u{330}", "phonation", "creaky voiced", "Knarrstimme"),
    ("ˀ", "phonation", "glottalized", "glottalisiert"),
    ("ʼ", "phonation", "ejective", "ejektiv"),
    // Artikulationsort
    ("\u{32A}", "place", "dental", "dental"),
    ("\u{346}", "place", "dentolabial (extIPA)", "dentolabial (extIPA)"),
    ("\u{33C}", "place", "linguolabial", "linguolabial"),
    ("\u{33A}", "place", "apical", "apikal"),
    ("\u{33B}", "place", "laminal", "laminal"),
    ("\u{31F}", "place", "advanced", "vorverlagert"),
    ("\u{320}", "place", "retracted", "rückverlagert"),
    ("\u{308}", "place", "centralized", "zentralisiert"),
    ("\u{33D}", "place", "mid-centralized", "zur Mitte zentralisiert"),
    ("\u{31D}", "place", "raised", "angehoben"),
    ("\u{2D4}", "place", "raised (spacing)", "angehoben (freistehend)"),
    ("\u{31E}", "place", "lowered", "gesenkt"),
    ("\u{2D5}", "place", "lowered (spacing)", "gesenkt (freistehend)"),
    ("\u{318}", "place", "advanced tongue root", "vorverlagerte Zungenwurzel"),
    ("\u{319}", "place", "retracted tongue root", "rückverlagerte Zungenwurzel"),
    // Rundung und Silbigkeit
    ("\u{339}", "shape", "more rounded", "stärker gerundet"),
    ("\u{357}", "shape", "more rounded (above)", "stärker gerundet (oben)"),
    ("\u{31C}", "shape", "less rounded", "schwächer gerundet"),
    ("\u{351}", "shape", "less rounded (above)", "schwächer gerundet (oben)"),
    ("\u{329}", "shape", "syllabic", "silbisch"),
    ("\u{30D}", "shape", "syllabic (above)", "silbisch (oben)"),
    ("\u{32F}", "shape", "non-syllabic", "unsilbisch"),
    ("\u{311}", "shape", "non-syllabic (above)", "unsilbisch (oben)"),
    ("\u{2DE}", "shape", "rhoticity", "r-gefärbt"),
    ("\u{303}", "shape", "nasalized", "nasaliert"),
    // Sekundäre Artikulation
    ("ʷ", "secondary", "labialized", "labialisiert"),
    ("ʲ", "secondary", "palatalized", "palatalisiert"),
    ("ᶣ", "secondary", "labio-palatalized", "labiopalatalisiert"),
    ("ˠ", "secondary", "velarized", "velarisiert"),
    ("ˤ", "secondary", "pharyngealized", "pharyngalisiert"),
    ("\u{334}", "secondary", "velarized or pharyngealized", "velarisiert oder pharyngalisiert"),
    // Lösung
    ("ⁿ", "release", "nasal release", "nasale Lösung"),
    ("ˡ", "release", "lateral release", "laterale Lösung"),
    ("\u{31A}", "release", "no audible release", "ohne hörbare Lösung"),
    ("ᵊ", "release", "mid central vowel release", "Lösung mit Schwa"),
    ("ᶿ", "release", "voiceless dental fricative release", "Lösung mit stimmlosem dentalem Frikativ"),
    ("ˣ", "release", "voiceless velar fricative release", "Lösung mit stimmlosem velarem Frikativ"),
    // Bindebögen
    ("\u{361}", "tie", "tie bar above (affricate or double articulation)", "Bindebogen oben (Affrikate oder Doppelartikulation)"),
    ("\u{35C}", "tie", "tie bar below (affricate or double articulation)", "Bindebogen unten (Affrikate oder Doppelartikulation)"),
];

const SUPRA: &[Row] = &[
    ("ˈ", "stress", "primary stress", "Hauptakzent"),
    ("ˌ", "stress", "secondary stress", "Nebenakzent"),
    ("ː", "length", "long", "lang"),
    ("ˑ", "length", "half-long", "halblang"),
    ("\u{306}", "length", "extra-short", "extra kurz"),
    (".", "break", "syllable break", "Silbengrenze"),
    ("|", "break", "minor (foot) group", "kleine Gruppe (Fuß)"),
    ("‖", "break", "major (intonation) group", "große Gruppe (Intonation)"),
    ("‿", "break", "linking (absence of a break)", "Bindung (keine Grenze)"),
    ("↗", "intonation", "global rise", "globaler Anstieg"),
    ("↘", "intonation", "global fall", "globaler Abfall"),
    ("ꜛ", "intonation", "upstep", "Upstep"),
    ("ꜜ", "intonation", "downstep", "Downstep"),
];

const TONES: &[Row] = &[
    // Registertöne, Diakritika
    ("\u{30B}", "level", "extra high tone", "extra hoher Ton"),
    ("\u{301}", "level", "high tone", "hoher Ton"),
    ("\u{304}", "level", "mid tone", "mittlerer Ton"),
    ("\u{300}", "level", "low tone", "tiefer Ton"),
    ("\u{30F}", "level", "extra low tone", "extra tiefer Ton"),
    // Konturtöne, Diakritika
    ("\u{30C}", "contour", "rising tone", "steigender Ton"),
    ("\u{302}", "contour", "falling tone", "fallender Ton"),
    ("\u{1DC4}", "contour", "high rising tone", "hoch steigender Ton"),
    ("\u{1DC5}", "contour", "low rising tone", "tief steigender Ton"),
    ("\u{1DC7}", "contour", "high falling tone", "hoch fallender Ton"),
    ("\u{1DC6}", "contour", "low falling tone", "tief fallender Ton"),
    ("\u{1DC8}", "contour", "rising–falling tone", "steigend-fallender Ton"),
    ("\u{1DC9}", "contour", "falling–rising tone", "fallend-steigender Ton"),
    // Tonbuchstaben nach Chao
    ("˥", "letters", "tone letter 5 (extra high)", "Tonbuchstabe 5 (extra hoch)"),
    ("˦", "letters", "tone letter 4 (high)", "Tonbuchstabe 4 (hoch)"),
    ("˧", "letters", "tone letter 3 (mid)", "Tonbuchstabe 3 (mittel)"),
    ("˨", "letters", "tone letter 2 (low)", "Tonbuchstabe 2 (tief)"),
    ("˩", "letters", "tone letter 1 (extra low)", "Tonbuchstabe 1 (extra tief)"),
    ("˩˥", "letters", "rising (15)", "steigend (15)"),
    ("˥˩", "letters", "falling (51)", "fallend (51)"),
    ("˧˥", "letters", "high rising (35)", "hoch steigend (35)"),
    ("˩˧", "letters", "low rising (13)", "tief steigend (13)"),
    ("˥˧", "letters", "high falling (53)", "hoch fallend (53)"),
    ("˧˩", "letters", "low falling (31)", "tief fallend (31)"),
    ("˨˩˦", "letters", "dipping (214)", "fallend-steigend (214)"),
    ("˧˦˧", "letters", "peaking (343)", "steigend-fallend (343)"),
    // Hochgestellte Tonziffern
    ("⁰", "digits", "superscript 0", "hochgestellte 0"),
    ("¹", "digits", "superscript 1", "hochgestellte 1"),
    ("²", "digits", "superscript 2", "hochgestellte 2"),
    ("³", "digits", "superscript 3", "hochgestellte 3"),
    ("⁴", "digits", "superscript 4", "hochgestellte 4"),
    ("⁵", "digits", "superscript 5", "hochgestellte 5"),
    ("⁶", "digits", "superscript 6", "hochgestellte 6"),
];

const SIGNS: &[Row] = &[
    ("→", "notation", "becomes / is realized as", "wird zu"),
    ("←", "notation", "comes from", "kommt von"),
    ("↔", "notation", "alternates with", "wechselt mit"),
    (">", "notation", "develops into", "entwickelt sich zu"),
    ("<", "notation", "derives from", "stammt aus"),
    ("~", "notation", "varies with", "variiert mit"),
    ("∅", "notation", "zero / null", "Null"),
    ("#", "notation", "word boundary", "Wortgrenze"),
    ("+", "notation", "morpheme boundary", "Morphemgrenze"),
    ("*", "notation", "reconstructed or ungrammatical", "rekonstruiert oder ungrammatisch"),
    ("σ", "notation", "syllable", "Silbe"),
    ("μ", "notation", "mora", "More"),
    ("ω", "notation", "prosodic word", "prosodisches Wort"),
    ("φ", "notation", "phonological phrase", "phonologische Phrase"),
    ("◌", "notation", "dotted circle (carrier for diacritics)", "Trägerkreis für Diakritika"),
    ("–", "notation", "en dash", "Halbgeviertstrich"),
    ("\u{2011}", "notation", "non-breaking hyphen", "geschützter Bindestrich"),
    ("\u{A0}", "notation", "no-break space", "geschütztes Leerzeichen"),
];

/// Klammerpaare zum Umschließen der Auswahl: (öffnend, schließend, englisch, deutsch).
pub const BRACKETS: &[(&str, &str, &str, &str)] = &[
    ("[", "]", "phonetic transcription", "phonetische Umschrift"),
    ("/", "/", "phonemic transcription", "phonemische Umschrift"),
    ("⟨", "⟩", "orthography", "Schreibung"),
    ("⟦", "⟧", "precise phonetic transcription", "genaue phonetische Umschrift"),
    ("|", "|", "morphophonemic", "morphophonemisch"),
    ("{", "}", "prosodic notation", "prosodische Notation"),
    ("(", ")", "indistinguishable or optional", "nicht unterscheidbar oder optional"),
    ("⸨", "⸩", "obscured by noise", "von Geräusch überdeckt"),
];

// ---------------------------------------------------------------------------
// Gesamtliste
// ---------------------------------------------------------------------------

fn push_rows(out: &mut Vec<Sym>, cat: Cat, rows: &[Row]) {
    for &(text, group, en, de) in rows {
        out.push(Sym { text, cat, group, en: en.to_string(), de: de.to_string() });
    }
}

/// Alle Zeichen der Palette in Anzeigereihenfolge.
pub fn all() -> &'static [Sym] {
    static ALL: OnceLock<Vec<Sym>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for m in MANNERS.iter() {
            for (col, &cell) in m.cells.iter().enumerate() {
                if cell.is_empty() || cell == X {
                    continue;
                }
                let (en, de) = consonant_name(m, col);
                out.push(Sym { text: cell, cat: Cat::Consonant, group: m.id, en, de });
            }
        }
        push_rows(&mut out, Cat::OtherConsonant, OTHER_CONSONANTS);
        for v in VOWELS.iter() {
            let (en, de) = vowel_name(v);
            out.push(Sym { text: v.text, cat: Cat::Vowel, group: "chart", en, de });
        }
        push_rows(&mut out, Cat::Vowel, OTHER_VOWELS);
        push_rows(&mut out, Cat::Diacritic, DIACRITICS);
        push_rows(&mut out, Cat::Supra, SUPRA);
        push_rows(&mut out, Cat::Tone, TONES);
        push_rows(&mut out, Cat::Sign, SIGNS);
        out
    })
}

/// Zeichen einer Kategorie und Gruppe.
pub fn in_group(cat: Cat, group: &str) -> Vec<&'static Sym> {
    all().iter().filter(|s| s.cat == cat && s.group == group).collect()
}

/// Sucht ein Zeichen über seinen Text. Diakritika gewinnen gegen gleichlautende
/// Einträge anderer Gruppen nicht, es zählt der erste Treffer.
pub fn find(text: &str) -> Option<&'static Sym> {
    all().iter().find(|s| s.text == text)
}

/// Gruppenüberschriften: (Kategorie, Gruppe, englisch, deutsch).
pub const GROUP_TITLES: &[(Cat, &str, &str, &str)] = &[
    (Cat::OtherConsonant, "clicks", "Clicks", "Klicks"),
    (Cat::OtherConsonant, "implosives", "Implosives", "Implosive"),
    (Cat::OtherConsonant, "ejectives", "Ejectives", "Ejektive"),
    (Cat::OtherConsonant, "coarticulated", "Co-articulated and other", "Koartikuliert und weitere"),
    (Cat::OtherConsonant, "affricates", "Affricates", "Affrikaten"),
    (Cat::Vowel, "rhotic", "R-coloured", "R-gefärbt"),
    (Cat::Vowel, "extra", "Beyond the IPA chart", "Außerhalb der IPA-Tabelle"),
    (Cat::Diacritic, "phonation", "Phonation", "Phonation"),
    (Cat::Diacritic, "place", "Place and tongue position", "Ort und Zungenlage"),
    (Cat::Diacritic, "shape", "Rounding, syllabicity, nasality", "Rundung, Silbigkeit, Nasalität"),
    (Cat::Diacritic, "secondary", "Secondary articulation", "Sekundäre Artikulation"),
    (Cat::Diacritic, "release", "Release", "Lösung"),
    (Cat::Diacritic, "tie", "Tie bars", "Bindebögen"),
    (Cat::Supra, "stress", "Stress", "Akzent"),
    (Cat::Supra, "length", "Length", "Länge"),
    (Cat::Supra, "break", "Breaks and linking", "Grenzen und Bindung"),
    (Cat::Supra, "intonation", "Intonation", "Intonation"),
    (Cat::Tone, "level", "Level tones", "Registertöne"),
    (Cat::Tone, "contour", "Contour tones", "Konturtöne"),
    (Cat::Tone, "letters", "Tone letters", "Tonbuchstaben"),
    (Cat::Tone, "digits", "Tone digits", "Tonziffern"),
    (Cat::Sign, "notation", "Notation", "Notation"),
];

/// Ein Suchtreffer mit Rang (kleiner ist besser).
pub struct Hit {
    pub sym: &'static Sym,
    pub rank: u8,
}

/// Volltextsuche über Zeichen, Namen (de/en), X-SAMPA und Codepunkte.
/// Mehrere Wörter müssen alle vorkommen.
pub fn search(query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let ql = q.to_lowercase();
    let words: Vec<&str> = ql.split_whitespace().collect();
    let code = ql.trim_start_matches("u+");
    let mut hits = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for s in all() {
        if seen.contains(&s.text) {
            continue;
        }
        let sampa = crate::xsampa::from_ipa(s.text);
        let rank = if s.text == q {
            0
        } else if sampa.as_deref() == Some(q) {
            1
        } else if s.text.contains(q) {
            2
        } else {
            let hay = format!("{} {}", s.en.to_lowercase(), s.de.to_lowercase());
            if words.iter().all(|w| hay.contains(w)) {
                if hay.split(|c: char| !c.is_alphanumeric()).any(|w| w == ql) {
                    3
                } else {
                    4
                }
            } else if code.len() >= 3
                && code.chars().all(|c| c.is_ascii_hexdigit())
                && s.text.chars().any(|c| format!("{:04x}", c as u32) == code)
            {
                5
            } else {
                continue;
            }
        };
        seen.push(s.text);
        hits.push(Hit { sym: s, rank });
    }
    hits.sort_by_key(|h| h.rank);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_has_expected_symbols() {
        let s = find("ʃ").unwrap();
        assert_eq!(s.en, "voiceless postalveolar sibilant fricative");
        assert_eq!(s.de, "stimmloser postalveolarer Sibilant");
        let s = find("ɕ").unwrap();
        assert_eq!(s.en, "voiceless alveolo-palatal sibilant fricative");
        let s = find("ʕ").unwrap();
        assert_eq!(s.de, "stimmhafter pharyngaler/epiglottaler Frikativ");
        assert_eq!(find("ɡ").unwrap().en, "voiced velar plosive");
        assert_eq!(find("ʋ").unwrap().en, "voiced labiodental approximant");
    }

    #[test]
    fn vowel_names() {
        assert_eq!(find("i").unwrap().en, "close front unrounded vowel");
        assert_eq!(find("ə").unwrap().de, "mittlerer Zentralvokal (Schwa)");
        assert_eq!(find("ɔ").unwrap().de, "gerundeter halboffener Hinterzungenvokal");
        assert_eq!(find("ʊ").unwrap().en, "near-close near-back rounded vowel");
    }

    #[test]
    fn no_symbol_is_empty_and_names_exist() {
        for s in all() {
            assert!(!s.text.is_empty());
            assert!(!s.en.is_empty() && !s.de.is_empty(), "Name fehlt: {}", s.text);
        }
        assert!(all().len() > 250);
    }

    #[test]
    fn labels_for_combining() {
        assert_eq!(key_label("\u{303}"), "\u{25CC}\u{303}");
        assert_eq!(key_label("\u{361}"), "\u{25CC}\u{361}\u{25CC}");
        assert_eq!(key_label("ʰ"), "ʰ");
    }

    #[test]
    fn search_finds_by_name_sampa_and_code() {
        let h = search("voiced alveolar fricative");
        assert!(h.iter().any(|h| h.sym.text == "z"));
        let h = search("S");
        assert_eq!(h[0].sym.text, "ʃ");
        let h = search("0283");
        assert!(h.iter().any(|h| h.sym.text == "ʃ"));
        let h = search("Schwa");
        assert_eq!(h[0].sym.text, "ə");
        assert!(search("  ").is_empty());
    }
}

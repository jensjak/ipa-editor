//! Längere Texte: Begrüßungsdokument, Hilfe und Datenschutz, jeweils deutsch und englisch.

pub fn welcome(en: bool) -> &'static str {
    if en { WELCOME_EN } else { WELCOME_DE }
}

pub fn help(en: bool) -> &'static str {
    if en { HELP_EN } else { HELP_DE }
}

/// Aus diesem Text erzeugt `scripts/privacy-page.py` die Seite `assets/privacy.html`.
pub fn privacy(en: bool) -> &'static str {
    if en { PRIVACY_EN } else { PRIVACY_DE }
}

const WELCOME_DE: &str = r#"# Willkommen im IPA-Editor

Ein Editor für phonetische Umschrift. Du schreibst **Markdown**, die Palette liefert die Zeichen des Internationalen Phonetischen Alphabets, und die Vorschau zeigt das Ergebnis.

## Zeichen eingeben

- Der orangefarbene Knopf **IPA** blendet die Palette ein und aus.
- Diakritika hängen sich an das Zeichen davor: n + ◌̩ ergibt n̩, t + ◌ʰ ergibt tʰ.
- Die Suche findet Zeichen über den Namen (*stimmloser Frikativ*), über X-SAMPA (`S`) oder den Codepunkt (`U+0283`).
- Unter **Werkzeuge** liegen X-SAMPA (`"haUs` wird zu ˈhaʊs), Pinyin mit Ziffern (`ni3 hao3` wird zu nǐ hǎo), Klammern und der Unicode-Inspektor.

## Beispiele

| Sprache | Schreibung | Umschrift |
|---|---|---|
| Deutsch | ⟨Sprache⟩ | [ˈʃpʁaːxə] |
| Englisch | ⟨thought⟩ | /θɔːt/ |
| Französisch | ⟨bonjour⟩ | [bɔ̃ʒuʁ] |
| Chinesisch | ⟨你好⟩ nǐ hǎo | [ni˨˩ xaʊ̯˨˩˦] |
| Japanisch | ⟨日本⟩ | [ɲihoɴ] |

Tonziffern stehen hochgestellt, wenn man sie in Zirkumflexe setzt: ma^55^, ma^35^, ma^214^, ma^51^.

## Interlinearglossen

```gloss
# Deutsch
ɪç ˈhaːbə aɪ̯n buːx ɡəˈleːzn̩
ich hab-e ein Buch ge-les-en
1SG hab-1SG INDF Buch PTCP-les-PTCP
‚Ich habe ein Buch gelesen.‘
```

Alles wird nur auf diesem Gerät gespeichert. Über das Menü oben rechts lässt sich ein Dokument als Markdown oder HTML sichern, kopieren und drucken.
"#;

const WELCOME_EN: &str = r#"# Welcome to the IPA Editor

An editor for phonetic transcription. You write **Markdown**, the palette supplies the symbols of the International Phonetic Alphabet, and the preview shows the result.

## Entering symbols

- The orange **IPA** button shows and hides the palette.
- Diacritics attach to the preceding symbol: n + ◌̩ gives n̩, t + ◌ʰ gives tʰ.
- Search finds symbols by name (*voiceless fricative*), by X-SAMPA (`S`) or by code point (`U+0283`).
- **Tools** holds X-SAMPA (`"haUs` becomes ˈhaʊs), Pinyin with digits (`ni3 hao3` becomes nǐ hǎo), brackets and the Unicode inspector.

## Examples

| Language | Spelling | Transcription |
|---|---|---|
| German | ⟨Sprache⟩ | [ˈʃpʁaːxə] |
| English | ⟨thought⟩ | /θɔːt/ |
| French | ⟨bonjour⟩ | [bɔ̃ʒuʁ] |
| Chinese | ⟨你好⟩ nǐ hǎo | [ni˨˩ xaʊ̯˨˩˦] |
| Japanese | ⟨日本⟩ | [ɲihoɴ] |

Tone digits are raised when you put them between carets: ma^55^, ma^35^, ma^214^, ma^51^.

## Interlinear glosses

```gloss
# German
ɪç ˈhaːbə aɪ̯n buːx ɡəˈleːzn̩
ich hab-e ein Buch ge-les-en
1SG have-1SG INDF book PTCP-read-PTCP
'I have read a book.'
```

Everything is stored on this device only. The menu at the top right saves a document as Markdown or HTML, copies it and prints it.
"#;

const HELP_DE: &str = r#"## Palette

Ein Klick auf eine Taste fügt das Zeichen an der Schreibmarke ein. Diakritika (mit Trägerkreis ◌ dargestellt) hängen sich an das Zeichen davor. Die Zeile über den Tasten zeigt Namen, Codepunkte und X-SAMPA der Taste unter dem Zeiger.

Mit der **Sprache** links in der Schnellzeile werden die Laute dieser Sprache hervorgehoben, dazu kommen häufige Folgen wie t͡s oder aɪ̯. Daneben stehen die zuletzt benutzten Zeichen.

Auf Geräten mit Touchscreen ersetzt die Palette die Bildschirmtastatur. Die Taste mit dem Tastatursymbol schaltet auf die normale Tastatur um; die Schnellzeile bleibt darüber stehen.

## Suche

Die Lupe sucht über Zeichen, deutsche und englische Namen, X-SAMPA und Codepunkte. Mehrere Wörter müssen alle vorkommen: `stimmhaft uvular`.

## X-SAMPA

Mit **X-SAMPA beim Tippen** (Werkzeuge oder Einstellungen) wird die Eingabe einer normalen Tastatur sofort umgewandelt:

| Getippt | Ergebnis | | Getippt | Ergebnis |
|---|---|---|---|---|
| `S` `Z` | ʃ ʒ | | `"` `%` | ˈ ˌ |
| `T` `D` | θ ð | | `:` | ː |
| `N` `R` | ŋ ʁ | | `@` `6` | ə ɐ |
| `E` `O` `9` | ɛ ɔ œ | | `I` `U` `Y` | ɪ ʊ ʏ |
| `t_h` | tʰ | | `a~` oder `a_~` | ã |
| `n=` | n̩ | | `t_s` | t͡s |

Ohne diese Einstellung lässt sich eine Auswahl nachträglich umwandeln, in beide Richtungen.

## Markdown

Überschriften mit `#`, **fett** mit `**`, *kursiv* mit `*`, Listen mit `-` oder `1.`, Zitate mit `>`, Tabellen mit `|`, Fußnoten mit `[^1]`. Dazu kommen:

- `ma^55^` setzt Ziffern hoch, auch mitten im Wort.
- Ein Codeblock mit der Sprache `gloss` wird zur Interlinearglosse: erste Zeile Objektsprache, darunter die Glossen Wort für Wort, eine Zeile in Anführungszeichen ist die freie Übersetzung, `#` leitet eine Überschrift ein. Großgeschriebene Kürzel wie `1SG` erscheinen als Kapitälchen.

## Tastenkürzel

| Kürzel | Wirkung |
|---|---|
| Strg+B, Strg+I | fett, kursiv |
| Strg+K | Link |
| Strg+S | als Markdown-Datei sichern |
| Strg+P | drucken oder als PDF sichern |
| Strg+E | Palette ein- und ausblenden |
| Strg+Z, Strg+Y | rückgängig, wiederholen |

## Speicherung

Dokumente liegen im Speicher der App auf diesem Gerät und werden bei jeder Eingabe gesichert. Es gibt kein Konto und keinen Abgleich zwischen Geräten. Wer die Daten der App löscht oder sie deinstalliert, löscht auch die Dokumente: wichtige Texte über das Menü als Datei sichern.
"#;

const HELP_EN: &str = r#"## Palette

Clicking a key inserts the symbol at the caret. Diacritics (shown on a dotted circle ◌) attach to the preceding symbol. The line above the keys shows the name, code points and X-SAMPA of the key under the pointer.

The **language** selector at the left of the quick row highlights the sounds of that language and adds frequent sequences such as t͡s or aɪ̯. Recently used symbols follow.

On touch devices the palette replaces the on-screen keyboard. The key with the keyboard icon switches to the normal keyboard; the quick row stays above it.

## Search

The magnifier searches symbols, German and English names, X-SAMPA and code points. Several words must all match: `voiced uvular`.

## X-SAMPA

With **X-SAMPA while typing** (Tools or Settings) input from an ordinary keyboard is converted at once:

| Typed | Result | | Typed | Result |
|---|---|---|---|---|
| `S` `Z` | ʃ ʒ | | `"` `%` | ˈ ˌ |
| `T` `D` | θ ð | | `:` | ː |
| `N` `R` | ŋ ʁ | | `@` `6` | ə ɐ |
| `E` `O` `9` | ɛ ɔ œ | | `I` `U` `Y` | ɪ ʊ ʏ |
| `t_h` | tʰ | | `a~` or `a_~` | ã |
| `n=` | n̩ | | `t_s` | t͡s |

Without that setting a selection can be converted afterwards, in both directions.

## Markdown

Headings with `#`, **bold** with `**`, *italic* with `*`, lists with `-` or `1.`, quotes with `>`, tables with `|`, footnotes with `[^1]`. In addition:

- `ma^55^` raises digits, even inside a word.
- A code block with the language `gloss` becomes an interlinear gloss: first line object language, below it the glosses word by word, a line in quotation marks is the free translation, `#` starts a caption. Upper-case abbreviations such as `1SG` appear in small caps.

## Shortcuts

| Shortcut | Effect |
|---|---|
| Ctrl+B, Ctrl+I | bold, italic |
| Ctrl+K | link |
| Ctrl+S | save as Markdown file |
| Ctrl+P | print or save as PDF |
| Ctrl+E | show or hide the palette |
| Ctrl+Z, Ctrl+Y | undo, redo |

## Storage

Documents live in the app's storage on this device and are saved on every keystroke. There is no account and no sync between devices. Clearing the app's data or uninstalling it also removes the documents: save important texts as files via the menu.
"#;

const PRIVACY_DE: &str = r#"Der IPA-Editor erhebt keine Daten über dich. Es gibt kein Konto, keine Werbung, keine Nutzungsanalyse und keine Absturzberichte.

## Was gespeichert wird

Deine Dokumente, die Einstellungen und die zuletzt benutzten Zeichen liegen nur auf diesem Gerät, im Speicher der App. Nichts davon wird an den Entwickler oder an Dritte übertragen.

Daten verlassen das Gerät nur, wenn du es selbst veranlasst: beim Sichern einer Datei, beim Kopieren oder beim Drucken.

Unter Android gehören die Daten der App zur Gerätesicherung. Ist sie eingeschaltet, sichert Android sie in deinem Google-Konto.

## Löschen

Einzelne Dokumente löschst du in der Dokumentenliste. Alles auf einmal verschwindet, wenn du die Daten der App löschst oder sie deinstallierst.

## Verbindungen ins Internet

Die App arbeitet ohne Netz und baut von sich aus keine Verbindungen auf. Die Android-App hat die Berechtigung für den Internetzugriff nur für das, was du selbst auslöst:

- Bindet ein Dokument ein Bild aus dem Internet ein, lädt die Vorschau es von dem Server, auf dem es liegt. Dieser Server sieht dabei wie bei jedem Abruf deine IP-Adresse.
- Links aus der Vorschau öffnen sich im Browser.

Die Rechtschreibprüfung ist anfangs ausgeschaltet. Sie stammt vom System; ob dabei Text übertragen wird, bestimmen dessen Einstellungen.

## Kontakt

Verantwortlich für die App ist Jens Frank Jakob. Fragen zum Datenschutz bitte über https://github.com/jensjak/ipa-editor/issues.
"#;

const PRIVACY_EN: &str = r#"The IPA Editor collects no data about you. There is no account, no advertising, no usage analytics and no crash reporting.

## What is stored

Your documents, the settings and the recently used characters are kept on this device only, in the app's storage. None of it is transmitted to the developer or to third parties.

Data leaves the device only when you make it do so: by saving a file, copying or printing.

On Android the app's data is part of the device backup. If that is switched on, Android backs it up to your Google account.

## Deleting

Single documents are deleted in the document list. Everything is removed at once when you clear the app's data or uninstall it.

## Internet connections

The app works offline and opens no connections by itself. The Android app holds the internet permission only for what you trigger yourself:

- If a document embeds an image from the internet, the preview loads it from the server that hosts it. As with any request, that server sees your IP address.
- Links in the preview open in the browser.

Spell checking is off at first. It is provided by the system; whether text is transmitted depends on its settings.

## Contact

Jens Frank Jakob is responsible for the app. Please send questions about privacy via https://github.com/jensjak/ipa-editor/issues.
"#;

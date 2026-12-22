# IPA-Editor

Ein Editor für Texte mit Lautschrift. Geschrieben wird Markdown, eine Palette
liefert die Zeichen des Internationalen Phonetischen Alphabets (IPA), die
Vorschau zeigt das Ergebnis. Die Anwendung ist vollständig in Rust geschrieben
und läuft ohne Server: im Browser als WebAssembly (auch offline, installierbar
als PWA) und als eigenständiges Programm unter Windows (x64 und ARM64), Linux
und Android.

<p align="center">
  <img src="fastlane/metadata/android/de-DE/images/tenInchScreenshots/1-konsonanten.png" alt="IPA-Editor: Markdown-Editor mit Vorschau und IPA-Palette (Konsonanten)" width="100%">
</p>
<p align="center">
  <img src="fastlane/metadata/android/de-DE/images/phoneScreenshots/3-vorschau.png" alt="Vorschau auf dem Handy" width="24%">
  <img src="fastlane/metadata/android/de-DE/images/phoneScreenshots/2-vokale.png" alt="Vokaltrapez auf dem Handy" width="24%">
  <img src="fastlane/metadata/android/de-DE/images/phoneScreenshots/5-suche-dunkel.png" alt="Zeichensuche im dunklen Design" width="24%">
</p>

Nachfolger des alten Electron-Programms von 2021 (Branch
[`electron-2021`](https://github.com/jensjak/ipa-editor/tree/electron-2021), Release v1.0); das teegrüne
Aussehen mit dem orangefarbenen IPA-Knopf stammt von dort.

## Herunterladen

Fertige Pakete für Windows (x64, ARM64), Linux und Android liegen unter
[Releases](https://github.com/jensjak/ipa-editor/releases), jeweils mit `SHA256SUMS` zum Prüfen. Die
Web-Fassung lässt sich selbst hosten (siehe unten).

## Was er kann

**Palette**

- Konsonanten nach Artikulationsart und -ort (auf breiten Flächen als
  IPA-Tabelle, sonst als Zeilen), Vokale im Vokaltrapez, Diakritika,
  Suprasegmentalia und Töne, Klammern und Sonderzeichen: rund 300 Zeichen,
  jedes mit deutschem und englischem Namen, Codepunkt und X-SAMPA.
- Diakritika hängen sich an das Zeichen davor (n + ◌̩ ergibt n̩).
- Suche über Namen (`stimmhaft uvular`), X-SAMPA (`S`) oder Codepunkt (`U+0283`).
- Sprachfilter (Deutsch, Englisch US/GB, Französisch, Spanisch, Italienisch,
  Chinesisch, Japanisch): hebt die Laute der Sprache hervor und bietet häufige
  Folgen wie t͡s oder aɪ̯ an. Daneben die zuletzt benutzten Zeichen.
- Auf Touch-Geräten ersetzt die Palette die Bildschirmtastatur (mit Pfeil-,
  Leer-, Zeilen- und Löschtaste); ein Knopf schaltet auf die normale Tastatur
  um, die Schnellzeile bleibt darüber stehen.

**Editor**

- Markdown mit Vorschau (nebeneinander, untereinander oder einzeln): Überschriften,
  Listen, Aufgabenlisten, Tabellen, Fußnoten, Zitate, Code, Links.
- Dazu `ma^55^` für hochgestellte Tonziffern und Codeblöcke mit der Sprache
  `gloss` für Interlinearglossen (Wort für Wort ausgerichtet, Kürzel wie `1SG`
  in Kapitälchen).
- X-SAMPA beim Tippen (`"haUs` wird zu ˈhaʊs) oder nachträglich für eine
  Auswahl, in beide Richtungen. Pinyin mit Ziffern (`ni3 hao3` wird zu nǐ hǎo).
- Unicode-Inspektor für die Auswahl, Einfügen über Codepunkte, Klammern
  `[ ]`, `/ /`, `⟨ ⟩` um die Auswahl.
- Mehrere Dokumente, bei jeder Eingabe gesichert (im Speicher des Browsers bzw.
  der App auf dem Gerät, kein Konto, kein Abgleich).
- Dateien öffnen, als Markdown oder eigenständige HTML-Datei sichern, als Text
  oder formatiert kopieren, drucken oder als PDF sichern.
- Hell und dunkel, Serifen- oder Groteskschrift (Charis und Noto Sans sind
  eingebaut, damit alle Zeichen und Diakritika überall gleich aussehen),
  Oberfläche deutsch oder englisch.

**Layouts**

- Breites Fenster: Palette rechts neben dem Text, Trennlinie verschiebbar.
- Schmales Fenster und Telefon: Palette unten; Telefon quer: Palette rechts.
- Foldables und Geräte mit zwei Bildschirmen: aufgeklappt liegt der Text auf
  der einen, die Palette auf der anderen Hälfte, die Trennlinie im Falz
  (Viewport Segments). Die Seite der Palette lässt sich auch fest einstellen.

**Tastenkürzel:** Strg+B/I fett/kursiv, Strg+K Link, Strg+S sichern,
Strg+E Palette, Strg+P drucken, Eingabe setzt Listen fort.

## Aufbau

```
crates/core   ipa-core   Zeichentabellen, X-SAMPA, Pinyin, Markdown, Glossen,
                         Textoperationen: reine Logik mit Tests, ohne Oberfläche
crates/web    ipa-web    Oberfläche mit Leptos, wird zu WebAssembly gebaut (Trunk)
src-tauri     ipa-editor Hülle mit Tauri 2 für Windows, Linux und Android;
                         bettet das fertige Web-Bündel (dist/) ein
deploy        nginx-Vorlage für die Web-Fassung
scripts       Hilfsskripte für Web-Image, native Pakete und Store-Bilder
fastlane      Texte und Bilder für den Eintrag bei Google Play
docs          Anleitung für die Veröffentlichung bei Google Play
```

Die native Hülle fügt nur drei Dinge hinzu: den Dateidialog zum Sichern, das
Schreiben genau der dort gewählten Datei und das Öffnen von Links im Browser.
Weitere Rechte hat das Fenster nicht (siehe `src-tauri/capabilities`).

## Bauen

Voraussetzung: Rust (stable) mit dem Ziel `wasm32-unknown-unknown` und
[Trunk](https://trunkrs.dev) 0.22.

```sh
cargo test -p ipa-core                  # Tests des Kerns
cd crates/web && trunk serve            # Entwicklung: http://localhost:8330
cd crates/web && trunk build --release  # Web-Bündel nach dist/
```

`dist/` ist eine statische Seite und läuft auf jedem Webserver, auch in einem
Unterverzeichnis. Für Offline-Betrieb und Zwischenablage braucht der Browser
HTTPS (oder `localhost`).

### Web-Fassung als Container

```sh
python3 scripts/nginx-conf.py           # CSP-Prüfsumme einsetzen, Dateien vorab packen
docker build -t ipa-editor .
docker compose up -d                    # http://localhost:8330
```

### Native Pakete

Erst das Web-Bündel bauen (siehe oben), dann mit der
[Tauri-CLI](https://tauri.app) 2 (`cargo install tauri-cli --version ^2 --locked`):

```sh
cd src-tauri
cargo tauri build --bundles deb,rpm                                   # Linux
cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc # Windows x64
cargo tauri build --runner cargo-xwin --target aarch64-pc-windows-msvc # Windows ARM64
cargo tauri android build --apk --target aarch64                       # Android (vorher: chmod +x gen/android/gradlew)
```

`scripts/build-native.sh` erledigt das samt Voraussetzungen in frischen
Docker-Containern (Linux unter Debian 12, damit das Paket auch auf älteren
Systemen läuft; Windows und Android unter Debian 13 wegen NSIS ≥ 3.09):

```sh
bash scripts/build-native.sh linux windows android   # Ergebnis in release/
bash scripts/build-native.sh play                    # App-Bundle für Google Play
```

Werkzeuge, SDKs und Kompilate bleiben in `.cache/` (rund 10 GB, anderer Ort
über `IPA_CACHE`), damit weitere Läufe schnell sind. Für Linux entsteht neben
`.deb` und `.rpm` ein Archiv ohne Paketverwaltung:
`tar -xzf ipa-editor-linux-x86_64.tar.gz -C ~/.local --strip-components=1`.

Windows wird von Linux aus mit `cargo-xwin` gebaut (lädt die
Microsoft-Bibliotheken; Lizenz beachten). Unter Windows nutzt die App WebView2,
das Windows 11 mitbringt; unter Windows 10 lädt der Installer es bei Bedarf
nach. Unter Linux braucht sie `libwebkit2gtk-4.1`.

Für eine signierte Android-APK erwartet das Skript `ANDROID_KEYSTORE`
(Pfad zur Keystore-Datei), `ANDROID_KEYSTORE_PASSWORD` und `ANDROID_KEY_ALIAS`;
ohne diese Angaben entsteht eine unsignierte APK (`ipa-editor-unsigned.apk`). Updates lassen sich nur über
eine APK mit demselben Schlüssel einspielen.

### Google Play

Das Ziel `play` baut `ipa-editor.aab` mit den Architekturen arm64, armv7 und
x86_64 und signiert es mit demselben Schlüssel (bei Play ist das der
Upload-Schlüssel). Texte, Symbol, Vorschaugrafik und Bildschirmfotos für den
Store-Eintrag liegen in `fastlane/metadata/android`; die Schritte in der Play
Console beschreibt [docs/play-store.md](docs/play-store.md).

## Datenschutz

Die Anwendung erhebt keine Daten und baut von sich aus keine Verbindungen auf.
Die Erklärung dazu steht in der App (Menü → Datenschutz) und als eigenständige
Seite `crates/web/assets/privacy.html` (für die öffentliche Adresse, die Google
Play verlangt). Der Text steht einmal in
`crates/web/src/texts.rs`; `python3 scripts/privacy-page.py` erzeugt daraus
die Seite, die CI prüft, dass beide zusammenpassen.


## Lizenzen

Der Quelltext steht unter der MIT-Lizenz (siehe `LICENSE`). Die eingebauten
Schriften Charis (SIL International) und Noto Sans (Google) stehen unter der
SIL Open Font License 1.1 (`crates/web/assets/fonts/OFL-*.txt`). Die Namen der
Zeichen im Unicode-Inspektor stammen aus der Unicode Character Database.

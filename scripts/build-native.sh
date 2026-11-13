#!/usr/bin/env bash
# Baut die nativen Pakete in frischen Docker-Containern.
#
#   bash scripts/build-native.sh [linux] [windows] [android] [play]
#
# Ohne Angabe: linux, windows und android. "play" baut das App-Bundle (.aab)
# für Google Play mit den Architekturen arm64, armv7 und x86_64.
#
# Voraussetzungen: Docker und ein fertiges Web-Bündel in dist/
# (cd crates/web && trunk build --release). Der Quelltext wird nur gelesen;
# die Pakete landen in release/.
#
# Werkzeuge, Windows- und Android-SDK und Kompilate bleiben in $IPA_CACHE
# (Standard: .cache/, rund 10 GB) liegen, damit weitere Läufe schnell sind. Der
# Ordner gehört root und darf jederzeit gelöscht werden.
#
# Android signieren: ANDROID_KEYSTORE (Pfad), ANDROID_KEYSTORE_PASSWORD und
# ANDROID_KEY_ALIAS setzen; sonst entstehen ipa-editor-unsigned.apk und
# ipa-editor-unsigned.aab.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
CACHE=${IPA_CACHE:-$ROOT/.cache}
OUT=$ROOT/release

[ -f dist/index.html ] || { echo "dist/ fehlt: erst 'cd crates/web && trunk build --release'." >&2; exit 1; }
[ $# -gt 0 ] || set -- linux windows android
mkdir -p "$CACHE/registry" "$OUT"

# Läuft in jedem Container zuerst: Arbeitskopie anlegen, Tauri-CLI bereitstellen.
PRELUDE='
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
. /etc/os-release
TOOLS=/cache/tools-$VERSION_CODENAME
export PATH=$TOOLS/bin:$PATH CARGO_TARGET_DIR=/cache/target-$VERSION_CODENAME
pkg() { apt-get update -qq && apt-get install -y -qq --no-install-recommends "$@" >/dev/null; }
tool() { [ -x "$TOOLS/bin/$1" ] || cargo install "$2" --version "$3" --locked --root "$TOOLS"; }
mkdir /build
tar -C /src --exclude=./target --exclude=./.cache --exclude=./release --exclude=./.git -cf - . | tar -C /build -xf -
tool cargo-tauri tauri-cli 2.12.4
cd /build/src-tauri
done_() { chown "$HOST_IDS" /out/* ; ls -l /out; }
'

run() { # run <image> [docker-Optionen …]; das Skript kommt über die Standardeingabe
  local image=$1
  shift
  docker run --rm -i -e HOST_IDS="$(id -u):$(id -g)" \
    -v "$ROOT":/src:ro -v "$OUT":/out -v "$CACHE":/cache -v "$CACHE/registry":/usr/local/cargo/registry \
    "$@" "$image" bash -c "$PRELUDE"'eval "$(cat)"'
}

# Debian 12, damit die Pakete auch auf älteren Systemen laufen (glibc 2.36).
linux() {
  run rust:1-bookworm <<'EOS'
pkg libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev file
B=$CARGO_TARGET_DIR/release/bundle
rm -rf "$B" # sonst liegen dort noch die Pakete der vorigen Version
cargo tauri build --bundles deb,rpm
cp "$B"/deb/*.deb /out/ipa-editor-linux-amd64.deb
cp "$B"/rpm/*.rpm /out/ipa-editor-linux-x86_64.rpm
# Ohne Paketverwaltung: tar -xzf … -C ~/.local --strip-components=1
tar -C "$(echo "$B"/deb/*/data)" --owner=0 --group=0 -czf /out/ipa-editor-linux-x86_64.tar.gz usr
done_
EOS
}

# Debian 13 wegen NSIS >= 3.09. cargo-xwin lädt die Microsoft-Bibliotheken.
windows() {
  run rust:1-trixie <<'EOS'
pkg nsis lld llvm clang
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
tool cargo-xwin cargo-xwin 0.23.1
export XWIN_CACHE_DIR=/cache/xwin
for pair in x86_64:x64 aarch64:arm64; do
  target=${pair%%:*}-pc-windows-msvc
  name=${pair##*:}
  rm -rf "$CARGO_TARGET_DIR/$target/release/bundle"
  cargo tauri build --runner cargo-xwin --target "$target" --bundles nsis
  cp "$CARGO_TARGET_DIR/$target"/release/bundle/nsis/*.exe "/out/ipa-editor-setup-$name.exe"
  cp "$CARGO_TARGET_DIR/$target/release/ipa-editor.exe" "/out/ipa-editor-$name.exe"
done
done_
EOS
}

# Gemeinsamer Teil für APK und App-Bundle: MODE=apk oder MODE=aab.
android_build() {
  local sign=()
  if [ -n "${ANDROID_KEYSTORE:-}" ]; then
    : "${ANDROID_KEYSTORE_PASSWORD:?fehlt}" "${ANDROID_KEY_ALIAS:?fehlt}"
    sign=(-v "$(realpath "$ANDROID_KEYSTORE")":/keystore:ro -e ANDROID_KEYSTORE_PASSWORD -e ANDROID_KEY_ALIAS)
  fi
  run rust:1-trixie -e MODE="$1" "${sign[@]}" <<'EOS'
NDK=28.2.13676358
pkg openjdk-21-jdk-headless sdkmanager unzip
export ANDROID_HOME=/cache/android-sdk GRADLE_USER_HOME=/cache/gradle
export NDK_HOME=$ANDROID_HOME/ndk/$NDK JAVA_HOME=$(echo /usr/lib/jvm/java-21-openjdk-*)
mkdir -p "$ANDROID_HOME"
[ -d "$NDK_HOME" ] || sdkmanager platform-tools "platforms;android-36" "build-tools;36.0.0" "ndk;$NDK"
yes | sdkmanager --licenses >/dev/null 2>&1 || true
chmod +x gen/android/gradlew
BT=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
OUTPUTS=gen/android/app/build/outputs
build() { # Gradle lädt beim ersten Lauf viel nach; ein Netzfehler soll nicht alles kosten.
  for attempt in 1 2 3; do
    cargo tauri android build --ci "$@" && return
    sleep 5
  done
  exit 1
}

if [ "$MODE" = apk ]; then
  rustup target add aarch64-linux-android
  build --apk --target aarch64
  APK=$OUTPUTS/apk/universal/release/app-universal-release-unsigned.apk
  # Die Bibliothek liegt unkomprimiert in der APK und muss auf 16 KB ausgerichtet sein.
  "$BT/zipalign" -c -P 16 4 "$APK"
  "$BT/aapt2" dump badging "$APK" | grep -E "^package|^targetSdk|^minSdk|^native-code"
  if [ -f /keystore ]; then
    "$BT/apksigner" sign --ks /keystore --ks-pass env:ANDROID_KEYSTORE_PASSWORD \
      --ks-key-alias "$ANDROID_KEY_ALIAS" --out /out/ipa-editor.apk "$APK"
    rm -f /out/ipa-editor.apk.idsig
    "$BT/apksigner" verify --print-certs /out/ipa-editor.apk | grep -E "DN|SHA-256"
  else
    cp "$APK" /out/ipa-editor-unsigned.apk
  fi
else
  # Für Google Play: alle üblichen Architekturen in einem Bundle, Play verteilt
  # daraus je Gerät die passende APK.
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  build --aab --target aarch64 armv7 x86_64
  AAB=$OUTPUTS/bundle/universalRelease/app-universal-release.aab
  unzip -l "$AAB" | grep -E "base/lib/|base/manifest/|BundleConfig"
  # Play verlangt für 64-Bit-Bibliotheken Segmente mit 16 KB Ausrichtung.
  rm -rf /tmp/aab && unzip -q "$AAB" "base/lib/*" -d /tmp/aab
  for so in /tmp/aab/base/lib/arm64-v8a/*.so /tmp/aab/base/lib/x86_64/*.so; do
    for align in $("$NDK_HOME"/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf -lW "$so" | awk '$1 == "LOAD" { print $NF }'); do
      [ $((align % 16384)) -eq 0 ] || { echo "Nicht auf 16 KB ausgerichtet: $so ($align)" >&2; exit 1; }
    done
  done
  if [ -f /keystore ]; then
    # Upload-Schlüssel: Play prüft damit, dass das Bundle vom Entwickler stammt.
    "$JAVA_HOME/bin/jarsigner" -keystore /keystore -storepass:env ANDROID_KEYSTORE_PASSWORD \
      -sigalg SHA256withRSA -digestalg SHA-256 -signedjar /out/ipa-editor.aab "$AAB" "$ANDROID_KEY_ALIAS" >/dev/null
    "$JAVA_HOME/bin/jarsigner" -verify /out/ipa-editor.aab | grep -E "^jar verified"
    "$JAVA_HOME/bin/keytool" -printcert -jarfile /out/ipa-editor.aab | grep -E "Owner|SHA256:"
  else
    cp "$AAB" /out/ipa-editor-unsigned.aab
  fi
fi
done_
EOS
}

android() { android_build apk; }
play() { android_build aab; }

for target in "$@"; do
  case $target in
    linux | windows | android | play) echo "== $target" && "$target" ;;
    *) echo "Unbekanntes Ziel: $target (linux, windows, android, play)" >&2 && exit 1 ;;
  esac
done

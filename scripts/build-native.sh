#!/usr/bin/env bash
# Baut die nativen Pakete in frischen Docker-Containern.
#
#   bash scripts/build-native.sh [linux] [windows] [android]    (ohne Angabe: alle drei)
#
# Voraussetzungen: Docker und ein fertiges Web-Bündel in dist/
# (cd crates/web && trunk build --release). Der Quelltext wird nur gelesen;
# die Pakete landen in release/.
#
# Werkzeuge, Windows- und Android-SDK und Kompilate bleiben in $IPA_CACHE
# (Standard: .cache/, rund 7 GB) liegen, damit weitere Läufe schnell sind. Der
# Ordner gehört root und darf jederzeit gelöscht werden.
#
# Android signieren: ANDROID_KEYSTORE (Pfad), ANDROID_KEYSTORE_PASSWORD und
# ANDROID_KEY_ALIAS setzen; sonst entsteht ipa-editor-unsigned.apk.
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
cargo tauri build --bundles deb,rpm
B=$CARGO_TARGET_DIR/release/bundle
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
  cargo tauri build --runner cargo-xwin --target "$target" --bundles nsis
  cp "$CARGO_TARGET_DIR/$target"/release/bundle/nsis/*.exe "/out/ipa-editor-setup-$name.exe"
  cp "$CARGO_TARGET_DIR/$target/release/ipa-editor.exe" "/out/ipa-editor-$name.exe"
done
done_
EOS
}

android() {
  local sign=()
  if [ -n "${ANDROID_KEYSTORE:-}" ]; then
    : "${ANDROID_KEYSTORE_PASSWORD:?fehlt}" "${ANDROID_KEY_ALIAS:?fehlt}"
    sign=(-v "$(realpath "$ANDROID_KEYSTORE")":/keystore:ro -e ANDROID_KEYSTORE_PASSWORD -e ANDROID_KEY_ALIAS)
  fi
  run rust:1-trixie "${sign[@]}" <<'EOS'
NDK=28.2.13676358
pkg openjdk-21-jdk-headless sdkmanager unzip
export ANDROID_HOME=/cache/android-sdk GRADLE_USER_HOME=/cache/gradle
export NDK_HOME=$ANDROID_HOME/ndk/$NDK JAVA_HOME=$(echo /usr/lib/jvm/java-21-openjdk-*)
mkdir -p "$ANDROID_HOME"
[ -d "$NDK_HOME" ] || sdkmanager platform-tools "platforms;android-36" "build-tools;36.0.0" "ndk;$NDK"
yes | sdkmanager --licenses >/dev/null 2>&1 || true
rustup target add aarch64-linux-android
chmod +x gen/android/gradlew
# Gradle lädt beim ersten Lauf viel nach; ein Netzfehler soll nicht alles kosten.
for attempt in 1 2 3; do
  cargo tauri android build --apk --target aarch64 --ci && break
  [ "$attempt" -lt 3 ] || exit 1
  sleep 5
done
APK=gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk
BT=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
# Die Bibliothek liegt unkomprimiert in der APK und muss auf 16 KB ausgerichtet sein.
"$BT/zipalign" -c -P 16 4 "$APK"
if [ -f /keystore ]; then
  "$BT/apksigner" sign --ks /keystore --ks-pass env:ANDROID_KEYSTORE_PASSWORD \
    --ks-key-alias "$ANDROID_KEY_ALIAS" --out /out/ipa-editor.apk "$APK"
  rm -f /out/ipa-editor.apk.idsig
  "$BT/apksigner" verify --print-certs /out/ipa-editor.apk | grep -E "DN|SHA-256"
else
  cp "$APK" /out/ipa-editor-unsigned.apk
fi
done_
EOS
}

for target in "$@"; do
  case $target in
    linux | windows | android) echo "== $target" && "$target" ;;
    *) echo "Unbekanntes Ziel: $target (linux, windows, android)" >&2 && exit 1 ;;
  esac
done

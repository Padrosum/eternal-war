#!/usr/bin/env bash
# Linux AppImage: dist/EternalWar-<sürüm>-x86_64.AppImage
#
# İkili assets/ klasörünü yanında arar (usr/bin/assets). appimagetool yoksa
# AppImage projesinin resmî "continuous" sürümünden target/ altına indirilir;
# APPIMAGETOOL=/yol/appimagetool ile başkası verilebilir.
#
# Not: ikili derlendiği makinenin glibc sürümünü ister. Geniş uyumluluk için
# eski bir dağıtımda (CI'da ubuntu-22.04) derle.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ -f assets/ui/portrait_michael.png ] || { echo "assets/ eksik: önce ./build-assets.sh" >&2; exit 1; }

cargo build --profile dist --locked

app=target/AppDir
rm -rf "$app"
mkdir -p "$app/usr/bin" "$app/usr/share/applications" "$app/usr/share/icons/hicolor/256x256/apps" "$app/usr/share/doc/eternal-war"
install -m755 target/dist/eternal-war "$app/usr/bin/eternal-war"
cp -r assets "$app/usr/bin/assets"
install -m644 packaging/eternal-war.desktop "$app/usr/share/applications/eternal-war.desktop"
install -m644 packaging/eternal-war.desktop "$app/eternal-war.desktop"
install -m644 brand/icon-256.png "$app/usr/share/icons/hicolor/256x256/apps/eternal-war.png"
install -m644 brand/icon-256.png "$app/eternal-war.png"
install -m644 brand/icon-256.png "$app/.DirIcon"
install -m644 LICENSE "$app/usr/share/doc/eternal-war/LICENSE"
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
here="$(dirname "$(readlink -f "$0")")"
exec "$here/usr/bin/eternal-war" "$@"
RUN
chmod +x "$app/AppRun"

tool="${APPIMAGETOOL:-target/appimagetool-x86_64.AppImage}"
if [ ! -x "$tool" ]; then
  curl -fL -o "$tool" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$tool"
fi

mkdir -p dist
out="dist/EternalWar-${version}-x86_64.AppImage"
# FUSE olmayan ortamlarda (CI, konteyner) araç kendini açıp çalışır.
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream "$app" "$out"
echo "$out"

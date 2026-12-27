#!/bin/bash
# Builds Linux release assets (deb, rpm, Arch package, AppImage, tar.gz and a
# raw binary for the in-app updater). Works on Ubuntu/Debian runners.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="${VERSION:-$(grep '^version = "' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)}"
# Debian, RPM and Arch package metadata do not accept Cargo's hyphen prerelease form.
DEB_VERSION="${VERSION//-/\~}"
RPM_VERSION="${VERSION%%-*}"
RPM_RELEASE=1
if [[ "$VERSION" == *-* ]]; then
    RPM_RELEASE="0.${VERSION#*-}"
    RPM_RELEASE="${RPM_RELEASE//-/.}"
fi
# pacman takes 0.2.0alpha.1 for older than 0.2.0, but 0.2.0.alpha.1 for newer.
ARCH_VERSION="${VERSION/-/}"
ARCH_VERSION="${ARCH_VERSION//-/.}"
GLIBC_MIN="${GLIBC_MIN:-2.39}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
BIN="${1:-$TARGET/release/Onda}"
CLI="${2:-$TARGET/release/onda-cli}"
OUT="${OUT:-$ROOT/dist/linux}"

test -f "$BIN" || { echo "missing binary: $BIN"; exit 1; }
test -f "$CLI" || { echo "missing CLI: $CLI"; exit 1; }
mkdir -p "$OUT"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
COMMON="$WORK/common"
mkdir -p "$COMMON/usr/bin" "$COMMON/usr/share/applications" \
         "$COMMON/usr/share/icons/hicolor/512x512/apps" \
         "$COMMON/usr/share/metainfo" \
         "$COMMON/usr/share/doc/onda"

install -m 755 "$BIN" "$COMMON/usr/bin/Onda"
install -m 755 "$CLI" "$COMMON/usr/bin/onda-cli"
strip --strip-unneeded "$COMMON/usr/bin/Onda" "$COMMON/usr/bin/onda-cli" 2>/dev/null || true
install -m 755 "$COMMON/usr/bin/Onda" "$OUT/Onda-${VERSION}-linux-x86_64"
install -m 644 "$ROOT/assets/onda_logo_512.png" "$COMMON/usr/share/icons/hicolor/512x512/apps/app.onda.Onda.png"
install -m 644 "$ROOT/packaging/linux/app.onda.Onda.desktop" "$COMMON/usr/share/applications/app.onda.Onda.desktop"
install -m 644 "$ROOT/packaging/linux/app.onda.Onda.metainfo.xml" "$COMMON/usr/share/metainfo/app.onda.Onda.metainfo.xml"
KIND=""
if [[ "$VERSION" == *-* ]]; then
    KIND=' type="development"'
fi
sed -i -E "s|<release version=\"[^\"]*\" date=\"[^\"]*\"( type=\"[^\"]*\")?|<release version=\"$VERSION\" date=\"$(date -u +%F)\"$KIND|" \
    "$COMMON/usr/share/metainfo/app.onda.Onda.metainfo.xml"
install -m 644 "$ROOT/README.md" "$COMMON/usr/share/doc/onda/README.md"
install -m 644 "$ROOT/LINUX.md" "$COMMON/usr/share/doc/onda/LINUX.md"
install -m 644 "$ROOT/LICENSE" "$COMMON/usr/share/doc/onda/LICENSE"
install -m 644 "$ROOT/THIRD-PARTY-NOTICES.md" "$COMMON/usr/share/doc/onda/THIRD-PARTY-NOTICES.md"
if [ -f "$ROOT/crates/onda-core/src/playplay/data/NOTICE.md" ]; then
    install -m 644 "$ROOT/crates/onda-core/src/playplay/data/NOTICE.md" "$COMMON/usr/share/doc/onda/PLAYPLAY_NOTICE.md"
fi

cat > "$COMMON/usr/share/doc/onda/copyright" <<EOF
Onda ${VERSION}
Copyright (c) 2026 kaiwen (kaiwendev). All rights reserved for what is new in Onda.
Code from Rustify (https://github.com/Davidonchik/rustify) is under the MIT License.
See LICENSE and THIRD-PARTY-NOTICES.md next to this file for the full texts.

Third-party notices:
The compiled binary embeds PlayPlay clean-room resources derived from
SpotiRip-Lossless (https://github.com/mcbabel/SpotiRip-Lossless), licensed
CC BY-NC-SA 4.0 (https://creativecommons.org/licenses/by-nc-sa/4.0/).
See PLAYPLAY_NOTICE.md.
EOF

# Debian / Ubuntu
cp -a "$COMMON" "$WORK/deb"
mkdir -p "$WORK/deb/DEBIAN"
SIZE=$(du -sk "$COMMON" | cut -f1)
cat > "$WORK/deb/DEBIAN/control" <<EOF
Package: onda
Version: ${DEB_VERSION}
Section: sound
Priority: optional
Architecture: amd64
Maintainer: Onda <onda@localhost>
Installed-Size: ${SIZE}
Depends: libc6 (>= ${GLIBC_MIN}), libasound2t64, libssl3t64, libgcc-s1, libzstd1, zlib1g, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libwayland-client0, libvulkan1, fonts-dejavu-core | fonts-noto-core | fonts-liberation
Recommends: xdg-utils, zenity | kdialog, mesa-vulkan-drivers
Description: Independent Spotify client with Liquid Glass UI
 Onda is a native Spotify client built in Rust with its own playback engine.
 It supports browsing, search, library, playlists, queue/autoplay, lyrics,
 equalizer with effects, local files and Discord Rich Presence.
EOF
dpkg-deb --build --root-owner-group "$WORK/deb" "$OUT/onda_${VERSION}_amd64.deb" >/dev/null

# RPM
mkdir -p "$WORK/rpm-src/onda-${VERSION}" "$WORK/rpmbuild/SPECS" "$WORK/rpmbuild/SOURCES"
cp -a "$COMMON/." "$WORK/rpm-src/onda-${VERSION}/"
tar -C "$WORK/rpm-src" -czf "$WORK/rpmbuild/SOURCES/onda-${VERSION}.tar.gz" "onda-${VERSION}"
cat > "$WORK/rpmbuild/SPECS/onda.spec" <<EOF
%global debug_package %{nil}
Name: onda
Version: ${RPM_VERSION}
Release: ${RPM_RELEASE}
Summary: Independent Spotify client with Liquid Glass UI
License: LicenseRef-Onda AND MIT AND CC-BY-NC-SA-4.0
BuildArch: x86_64
Source0: onda-${VERSION}.tar.gz
Requires: glibc >= ${GLIBC_MIN}, alsa-lib, libgcc, libxkbcommon, libxkbcommon-x11, libX11, libX11-xcb, libXcursor, libXi, libwayland-client, vulkan-loader, font(:lang=en)
%description
Onda is a native Spotify client built in Rust with its own playback engine.
It supports browsing, search, library, playlists, queue/autoplay, lyrics,
equalizer with effects, local files and Discord Rich Presence.
%prep
%setup -q -n onda-${VERSION}
%build
%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/metainfo %{buildroot}/usr/share/icons/hicolor/512x512/apps %{buildroot}/usr/share/doc/onda
install -m 0755 usr/bin/Onda %{buildroot}/usr/bin/Onda
install -m 0755 usr/bin/onda-cli %{buildroot}/usr/bin/onda-cli
install -m 0644 usr/share/applications/app.onda.Onda.desktop %{buildroot}/usr/share/applications/app.onda.Onda.desktop
install -m 0644 usr/share/metainfo/app.onda.Onda.metainfo.xml %{buildroot}/usr/share/metainfo/app.onda.Onda.metainfo.xml
install -m 0644 usr/share/icons/hicolor/512x512/apps/app.onda.Onda.png %{buildroot}/usr/share/icons/hicolor/512x512/apps/app.onda.Onda.png
cp -a usr/share/doc/onda/. %{buildroot}/usr/share/doc/onda/
%files
/usr/bin/Onda
/usr/bin/onda-cli
/usr/share/applications/app.onda.Onda.desktop
/usr/share/metainfo/app.onda.Onda.metainfo.xml
/usr/share/icons/hicolor/512x512/apps/app.onda.Onda.png
/usr/share/doc/onda
%changelog
* Sun Dec 20 2026 Onda <onda@localhost> - ${RPM_VERSION}-${RPM_RELEASE}
- Onda ${VERSION}
EOF
rpmbuild --define "_topdir $WORK/rpmbuild" -bb "$WORK/rpmbuild/SPECS/onda.spec" > "$WORK/rpmbuild.log" 2>&1 || { tail -60 "$WORK/rpmbuild.log"; exit 1; }
cp "$(find "$WORK/rpmbuild/RPMS" -name '*.rpm' | head -1)" "$OUT/onda-${VERSION}-1.x86_64.rpm"

# Portable tar.gz
mkdir -p "$WORK/tar/onda-${VERSION}-linux-x86_64"
cp "$COMMON/usr/bin/Onda" "$COMMON/usr/bin/onda-cli" "$ROOT/assets/onda_logo_512.png" \
   "$COMMON/usr/share/metainfo/app.onda.Onda.metainfo.xml" \
   "$ROOT/README.md" "$ROOT/LINUX.md" "$ROOT/LICENSE" "$ROOT/THIRD-PARTY-NOTICES.md" "$COMMON/usr/share/doc/onda/copyright" \
   "$WORK/tar/onda-${VERSION}-linux-x86_64/"
if [ -f "$COMMON/usr/share/doc/onda/PLAYPLAY_NOTICE.md" ]; then
    cp "$COMMON/usr/share/doc/onda/PLAYPLAY_NOTICE.md" "$WORK/tar/onda-${VERSION}-linux-x86_64/"
fi
cat > "$WORK/tar/onda-${VERSION}-linux-x86_64/install.sh" <<'EOF'
#!/bin/sh
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
BIN="$PREFIX/bin"
case "${XDG_DATA_HOME:-}" in
    /*) DATA="$XDG_DATA_HOME" ;;
    *) DATA="$PREFIX/share" ;;
esac
# A backslash is needed once for the quotes of Exec and once more for the value they are in.
EXEC="$(printf '%s' "$BIN/Onda" | sed -e 's/\\/\\\\\\\\/g' -e 's/["`$]/\\\\&/g' -e 's/%/%%/g')"
mkdir -p "$BIN" "$DATA/applications" "$DATA/metainfo" "$DATA/icons/hicolor/512x512/apps"
install -m 755 "$DIR/Onda" "$BIN/Onda"
install -m 755 "$DIR/onda-cli" "$BIN/onda-cli"
install -m 644 "$DIR/onda_logo_512.png" "$DATA/icons/hicolor/512x512/apps/app.onda.Onda.png"
install -m 644 "$DIR/app.onda.Onda.metainfo.xml" "$DATA/metainfo/app.onda.Onda.metainfo.xml"
cat > "$DATA/applications/app.onda.Onda.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Onda
GenericName=Music Player
Comment=Independent Spotify client
Exec="$EXEC"
Icon=app.onda.Onda
Terminal=false
Categories=AudioVideo;Audio;Player;
Keywords=music;spotify;player;streaming;
StartupNotify=true
StartupWMClass=app.onda.Onda
DESKTOP
chmod 644 "$DATA/applications/app.onda.Onda.desktop"
echo "Installed: $BIN/Onda"
EOF
chmod 755 "$WORK/tar/onda-${VERSION}-linux-x86_64/Onda" "$WORK/tar/onda-${VERSION}-linux-x86_64/onda-cli" "$WORK/tar/onda-${VERSION}-linux-x86_64/install.sh"
tar -C "$WORK/tar" -czf "$OUT/onda-${VERSION}-linux-x86_64.tar.gz" "onda-${VERSION}-linux-x86_64"

# AppImage
APPDIR="$WORK/AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/512x512/apps" "$APPDIR/usr/share/metainfo" "$APPDIR/usr/share/doc/onda"
cp -a "$COMMON/." "$APPDIR/"
cp "$COMMON/usr/share/applications/app.onda.Onda.desktop" "$APPDIR/app.onda.Onda.desktop"
cp "$ROOT/assets/onda_logo_512.png" "$APPDIR/app.onda.Onda.png"
cp "$ROOT/assets/onda_logo_512.png" "$APPDIR/.DirIcon"
printf '#!/bin/sh\nset -e\nHERE="$(dirname "$(readlink -f "$0")")"\nexec "$HERE/usr/bin/Onda" "$@"\n' > "$APPDIR/AppRun"
chmod 755 "$APPDIR/AppRun"
# What some systems lack or have in another version, such as OpenSSL 4. Found through the path in the
# binary and not LD_LIBRARY_PATH, which the browser and other programs Onda opens would get too.
# The two of libxkbcommon crash when they are not from the same version, so both are here.
mkdir -p "$APPDIR/usr/lib"
for lib in libssl.so.3 libcrypto.so.3 libXcursor.so.1 libXfixes.so.3 libXrender.so.1 libXi.so.6 libXext.so.6 \
           libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
    cp -L "/usr/lib/x86_64-linux-gnu/$lib" "$APPDIR/usr/lib/$lib"
    patchelf --set-rpath '$ORIGIN' "$APPDIR/usr/lib/$lib"
done
# Onda also looks for these without a version.
ln -s libxkbcommon.so.0 "$APPDIR/usr/lib/libxkbcommon.so"
ln -s libxkbcommon-x11.so.0 "$APPDIR/usr/lib/libxkbcommon-x11.so"
patchelf --set-rpath '$ORIGIN/../lib' "$APPDIR/usr/bin/Onda" "$APPDIR/usr/bin/onda-cli"
TOOLS="${TOOLS:-$ROOT/dist/.cache-tools}"
mkdir -p "$TOOLS"
APPIMAGETOOL="${APPIMAGETOOL:-$TOOLS/appimagetool-x86_64.AppImage}"
if [ ! -x "$APPIMAGETOOL" ]; then
    curl -L --fail --retry 3 -m 180 -o "$APPIMAGETOOL" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
    chmod +x "$APPIMAGETOOL"
fi
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUT/Onda-${VERSION}-x86_64.AppImage" > "$WORK/appimagetool.log" 2>&1 || { cat "$WORK/appimagetool.log"; exit 1; }

# Arch Linux
AROOT="$WORK/arch"
mkdir -p "$AROOT/usr/bin" "$AROOT/usr/share/applications" "$AROOT/usr/share/metainfo" "$AROOT/usr/share/icons/hicolor/512x512/apps" "$AROOT/usr/share/doc/onda"
cp "$COMMON/usr/bin/Onda" "$COMMON/usr/bin/onda-cli" "$AROOT/usr/bin/"
cp "$COMMON/usr/share/applications/app.onda.Onda.desktop" "$AROOT/usr/share/applications/"
cp "$COMMON/usr/share/metainfo/app.onda.Onda.metainfo.xml" "$AROOT/usr/share/metainfo/"
cp "$COMMON/usr/share/icons/hicolor/512x512/apps/app.onda.Onda.png" "$AROOT/usr/share/icons/hicolor/512x512/apps/"
cp -a "$COMMON/usr/share/doc/onda/." "$AROOT/usr/share/doc/onda/"
BUILDDATE=$(date +%s)
SIZE=$(du -sb "$AROOT" | cut -f1)
cat > "$AROOT/.PKGINFO" <<EOF
# Generated by package script
pkgname = onda
pkgbase = onda
pkgver = ${ARCH_VERSION}-1
pkgdesc = Independent Spotify client with Liquid Glass UI
builddate = ${BUILDDATE}
packager = Onda <onda@localhost>
size = ${SIZE}
arch = x86_64
license = custom
license = MIT
license = CC-BY-NC-SA-4.0
depend = glibc>=${GLIBC_MIN}
depend = alsa-lib
depend = openssl-3
depend = gcc-libs
depend = zstd
depend = zlib
depend = libxkbcommon
depend = libxkbcommon-x11
depend = libx11
depend = libxcursor
depend = libxi
depend = wayland
depend = vulkan-icd-loader
depend = ttf-font
optdepend = xdg-utils: open links in browser
optdepend = zenity: folder picker
optdepend = kdialog: folder picker
optdepend = mesa: software Vulkan fallback
EOF
cat > "$AROOT/.BUILDINFO" <<EOF
format = 2
pkgname = onda
pkgbase = onda
pkgver = ${ARCH_VERSION}-1
pkgarch = x86_64
packager = Onda <onda@localhost>
builddate = ${BUILDDATE}
builddir = /build
EOF
(cd "$AROOT" && LC_ALL=C.UTF-8 bsdtar --format=mtree --options='!all,use-set,type,uid,gid,mode,time,size,md5,sha256,link' --uid 0 --gid 0 -czf "$WORK/mtree" .)
mv "$WORK/mtree" "$AROOT/.MTREE"
tar --zstd --numeric-owner --owner=0 --group=0 -cf "$OUT/onda-${VERSION}-1-x86_64.pkg.tar.zst" -C "$AROOT" .PKGINFO .BUILDINFO .MTREE usr

(
  cd "$OUT"
  sha256sum "onda_${VERSION}_amd64.deb" \
            "onda-${VERSION}-1.x86_64.rpm" \
            "onda-${VERSION}-1-x86_64.pkg.tar.zst" \
            "onda-${VERSION}-linux-x86_64.tar.gz" \
            "Onda-${VERSION}-x86_64.AppImage" \
            "Onda-${VERSION}-linux-x86_64" > SHA256SUMS.txt
)
ls -lh "$OUT" | tail -12

#!/bin/bash
# Installs one Linux package on a clean system, starts Onda on a virtual screen without an account, and
# takes a picture. Also names libraries that Onda loads but the package does not bring. Runs as root in a
# container, see .github/workflows/linux-files.yml.
#   scripts/try-linux-package.sh deb|rpm|arch|appimage|tar <folder with the packages>
set -euo pipefail
kind=$1 dir=$(cd "$2" && pwd) out=${OUT:-$PWD/shots}
mkdir -p "$out"
export DEBIAN_FRONTEND=noninteractive
echo "== $(. /etc/os-release; echo "$PRETTY_NAME"), $kind"

run=(Onda)
case $kind in
deb) apt-get update -qq; apt-get install -y -qq "$dir"/onda_*_amd64.deb >/dev/null ;;
rpm) dnf install -y -q "$dir"/onda-*.rpm ;;
arch) pacman -Syu --noconfirm >/dev/null; pacman -U --noconfirm "$dir"/onda-*.pkg.tar.zst ;;
appimage)
    apt-get update -qq
    chmod +x "$dir"/Onda-*.AppImage
    run=(env APPIMAGE_EXTRACT_AND_RUN=1 "$(echo "$dir"/Onda-*.AppImage)") ;;
tar)
    apt-get update -qq
    tar -xzf "$dir"/onda-*-linux-x86_64.tar.gz -C /opt
    /opt/onda-*/install.sh
    run=("$HOME/.local/bin/Onda") ;;
esac
ldconfig; ldconfig -p | awk '{print $1}' | sort -u > /tmp/before

# These two bring no dependencies of their own: a desktop has the libraries.
if [ "$kind" = appimage ] || [ "$kind" = tar ]; then
    apt-get install -y -qq libasound2t64 libssl3t64 libxkbcommon0 libwayland-client0 libvulkan1 >/dev/null
fi
if command -v apt-get >/dev/null; then
    apt-get install -y -qq xvfb xdotool imagemagick mesa-vulkan-drivers procps fonts-noto-core >/dev/null
elif command -v dnf >/dev/null; then
    dnf install -y -q xorg-x11-server-Xvfb xdotool ImageMagick mesa-vulkan-drivers procps-ng
else
    pacman -S --noconfirm --needed xorg-server-xvfb xdotool imagemagick vulkan-swrast procps-ng >/dev/null
fi

printf 'pcm.!default { type null }\nctl.!default { type null }\n' > ~/.asoundrc
Xvfb :9 -screen 0 1280x800x24 >/dev/null 2>&1 &
export DISPLAY=:9 XDG_RUNTIME_DIR=/tmp/run; mkdir -p -m 700 /tmp/run; sleep 2
"${run[@]}" > "$out/$kind.log" 2>&1 &
app=$!
window=
for _ in $(seq 30); do
    window=$(xdotool search --onlyvisible --name Onda 2>/dev/null | head -1 || true)
    [ -n "$window" ] && break
    kill -0 $app 2>/dev/null || break
    sleep 1
done
sleep 12
tail -30 "$out/$kind.log"
if [ -z "$window" ] || ! kill -0 $app 2>/dev/null; then echo "FAILED: no window, or Onda closed"; exit 1; fi
import -window root "$out/$kind.png"
colors=$(identify -format %k "$out/$kind.png")
echo "window $(xdotool getwindowgeometry "$window" | tr '\n' ' ') colors $colors"

pid=$(pgrep -x Onda | head -1)
if [ "$kind" != appimage ] && [ "$kind" != tar ]; then
    echo "loaded, but not brought by the package:"
    awk '$6 ~ /\.so/ {print $6}' /proc/"$pid"/maps | sort -u | while read -r f; do
        n=$(basename "$f"); grep -qF "${n%%.so*}.so" /tmp/before || echo "  $f"
    done
fi
[ "$colors" -gt 50 ] || { echo "FAILED: the window is empty"; exit 1; }
echo "WORKS: $kind"

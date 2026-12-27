#!/bin/bash
# Installs one Linux package on a clean system, starts Onda on a virtual screen without an account, and
# takes a picture. Also names libraries that Onda loads but the package does not bring. Changes the system,
# so run it only on one to throw away, see .github/workflows/linux-files.yml.
#   scripts/try-linux-package.sh deb|rpm|arch|appimage|tar|flatpak|snap <folder with the packages>
set -euo pipefail
kind=$1 dir=$(cd "$2" && pwd) out=${OUT:-$PWD/shots}
mkdir -p "$out"
export DEBIAN_FRONTEND=noninteractive
sudo() { if [ "$(id -u)" = 0 ]; then "$@"; else command sudo "$@"; fi; }
echo "== $(. /etc/os-release; echo "$PRETTY_NAME"), $kind"

run=(Onda)
case $kind in
deb) apt-get update -qq; apt-get install -y -qq "$dir"/onda_*_amd64.deb >/dev/null ;;
rpm) dnf install -y -q "$dir"/onda-*.rpm ;;
arch) pacman -Syu --noconfirm >/dev/null; pacman -U --noconfirm "$dir"/onda-*.pkg.tar.zst ;;
appimage)
    chmod +x "$dir"/Onda-*.AppImage
    run=(env APPIMAGE_EXTRACT_AND_RUN=1 "$(echo "$dir"/Onda-*.AppImage)") ;;
tar)
    apt-get update -qq
    tar -xzf "$dir"/onda-*-linux-x86_64.tar.gz -C /opt
    /opt/onda-*/install.sh
    run=("$HOME/.local/bin/Onda") ;;
flatpak)
    sudo apt-get update -qq; sudo apt-get install -y -qq flatpak dbus-x11 >/dev/null
    flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
    flatpak install --user -y --noninteractive "$dir"/*.flatpak
    run=(dbus-run-session flatpak run app.onda.Onda) ;;
snap)
    sudo apt-get update -qq
    sudo snap install --dangerous "$dir"/*.snap
    snap connections onda
    run=(snap run onda) ;;
esac
sudo ldconfig; /sbin/ldconfig -p | awk '{print $1}' | sort -u > /tmp/before

# These two bring no dependencies of their own: a desktop has the libraries.
if [ "$kind" = tar ]; then
    apt-get install -y -qq libssl3t64 libxcursor1 libxi6 libxkbcommon-x11-0 >/dev/null
fi
if [ "$kind" = tar ] || [ "$kind" = appimage ]; then
    if command -v apt-get >/dev/null; then
        apt-get update -qq; apt-get install -y -qq libasound2t64 libxkbcommon0 libwayland-client0 libvulkan1 fonts-dejavu-core >/dev/null
    elif command -v dnf >/dev/null; then
        dnf install -y -q alsa-lib libxkbcommon libwayland-client vulkan-loader dejavu-sans-fonts
    else
        pacman -Syu --noconfirm --needed alsa-lib libxkbcommon wayland vulkan-icd-loader ttf-dejavu >/dev/null
    fi
fi
if command -v apt-get >/dev/null; then
    sudo apt-get install -y -qq xvfb xdotool imagemagick mesa-vulkan-drivers procps >/dev/null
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
if [ -z "$window" ] || ! kill -0 $app 2>/dev/null; then kill $app 2>/dev/null || true; wait $app && code=0 || code=$?; echo "FAILED: no window, or Onda closed with $code"; exit 1; fi
import -window root "$out/$kind.png"
colors=$(identify -format %k "$out/$kind.png")
echo "window $(xdotool getwindowgeometry "$window" | tr '\n' ' ') colors $colors"

pid=$(pgrep -x Onda | head -1)
if [[ $kind = deb || $kind = rpm || $kind = arch ]]; then
    echo "loaded, but not brought by the package:"
    awk '$6 ~ /\.so/ {print $6}' /proc/"$pid"/maps | sort -u | while read -r f; do
        n=$(basename "$f"); grep -qF "${n%%.so*}.so" /tmp/before || echo "  $f"
    done
fi
[ "$colors" -gt 50 ] || { echo "FAILED: the window is empty"; exit 1; }
echo "WORKS: $kind"

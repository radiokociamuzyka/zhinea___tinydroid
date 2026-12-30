#!/bin/bash
# flatpak.sh <tinydroid-linux-x86_64.tar.xz> <out.flatpak>: the package of dist.sh as a Flatpak in one file, for whoever has another glibc. It needs flatpak, and librsvg2-common to look at the icon.
# This is not what Flathub wants: a package there is built from the source code, by a manifest that somebody has written by hand.
set -e
T=$(realpath "$1"); O=$(realpath -m "$2"); cd "$(dirname "$0")/.."; N=io.github.zhinea.tinydroid; W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; F=$W/app/files
# (what "flatpak build-init" makes, which wants the whole SDK for it)
V=x86_64/26.08; mkdir -p "$F/tinydroid" "$F/bin" "$F/share/applications" "$W/app/var"; printf '%s\n' "[Application]" "name=$N" "runtime=org.freedesktop.Platform/$V" "sdk=org.freedesktop.Sdk/$V" > "$W/app/metadata"
tar -xJf "$T" -C "$F/tinydroid" --strip-components=1
# the program puts its version into the image when it starts for the first time, and nobody can write there later (host/src/own.rs). So it starts here once
"$F/tinydroid/tinydroid" --data "$W/data" --no-adb --no-stats --script "wait 100" > "$W/log" 2>&1 || { cat "$W/log"; exit 1; }
rm -rf "$F/tinydroid/storage"
# the data lies in ~/.var/app/io.github.zhinea.tinydroid/data
printf '%s\n' '#!/bin/sh' 'mkdir -p "$XDG_DATA_HOME/tinydroid"; exec /app/tinydroid/tinydroid --data "$XDG_DATA_HOME/tinydroid" "$@"' > "$F/bin/tinydroid"; chmod 755 "$F/bin/tinydroid"
printf '%s\n' "[Desktop Entry]" "Type=Application" "Name=Tinydroid" "Comment=Try and develop Android apps" "Exec=tinydroid" "Icon=$N" "Categories=Development;" "Keywords=Android;APK;adb;" > "$F/share/applications/$N.desktop"
install -Dm 644 assets/mascot.svg "$F/share/icons/hicolor/scalable/apps/$N.svg"; install -Dm 644 -t "$F/share/licenses/$N" LICENSE NOTICE
# x11 and ipc: the window. pulseaudio: sound. network: apps and adb. dri: the graphics card. No files of the user
flatpak build-finish "$W/app" --command=tinydroid --socket=x11 --share=ipc --socket=pulseaudio --share=network --device=dri
flatpak build-export --arch=x86_64 "$W/repo" "$W/app" stable > /dev/null
flatpak build-bundle --arch=x86_64 --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$W/repo" "$O" $N stable; ls -la "$O"

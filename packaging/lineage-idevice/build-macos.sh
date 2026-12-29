#!/bin/bash
# packaging/lineage-idevice/build-macos.sh PROGRAM VERSION OUTPUT_FOLDER: Install Android.app around PROGRAM (a build of
# crates/app's orchard-app), signed ad hoc, and Install-Android-macOS.zip of it.
set -euo pipefail
program=$1 version=$2 out=$3 here=$(cd "$(dirname "$0")" && pwd)
app="$out/Install Android.app/Contents"
[ ! -e "$out/Install Android.app" ] || { echo "$out/Install Android.app is already there" >&2; exit 1; }
mkdir -p "$app/MacOS" "$app/Resources"
cp "$program" "$app/MacOS/lineage-idevice"; chmod 755 "$app/MacOS/lineage-idevice"
cp "$here/../../LICENSE" "$here/../../NOTICE.lineage-idevice" "$app/Resources/"
cat > "$app/Info.plist" <<X
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>lineage-idevice</string>
<key>CFBundleIdentifier</key><string>io.github.apexsur.lineage-idevice</string>
<key>CFBundleName</key><string>Install Android</string>
<key>CFBundleDisplayName</key><string>Install Android</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSEnvironment</key><dict><key>ORCHARD_WINDOW</key><string>1</string></dict>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
X
codesign --force --sign - --timestamp=none "$out/Install Android.app"
(cd "$out" && ditto -c -k --sequesterRsrc --keepParent "Install Android.app" Install-Android-macOS.zip)

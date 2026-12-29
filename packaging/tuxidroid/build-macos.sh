#!/bin/bash
# packaging/tuxidroid/build-macos.sh PROGRAM VERSION OUTPUT_FOLDER: Tuxidroid.app around PROGRAM (a build of
# crates/app's orchard-app), signed ad hoc, and Tuxidroid-macOS.zip of it.
set -euo pipefail
program=$1 version=$2 out=$3 here=$(cd "$(dirname "$0")" && pwd)
app=$out/Tuxidroid.app/Contents
[ ! -e "$out/Tuxidroid.app" ] || { echo "$out/Tuxidroid.app is already there" >&2; exit 1; }
mkdir -p "$app/MacOS" "$app/Resources"
cp "$program" "$app/MacOS/tuxidroid"; chmod 755 "$app/MacOS/tuxidroid"
cp "$here/../../LICENSE" "$here/../../NOTICE.tuxidroid" "$app/Resources/"
cat > "$app/Info.plist" <<X
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>tuxidroid</string>
<key>CFBundleIdentifier</key><string>io.github.apexsur.tuxidroid</string>
<key>CFBundleName</key><string>Tuxidroid</string>
<key>CFBundleDisplayName</key><string>Tuxidroid</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSEnvironment</key><dict><key>ORCHARD_WINDOW</key><string>1</string></dict>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
X
codesign --force --sign - --timestamp=none "$out/Tuxidroid.app"
(cd "$out" && ditto -c -k --sequesterRsrc --keepParent Tuxidroid.app Tuxidroid-macOS.zip)

#!/bin/bash
# packaging/lineage-idevice/resize-hfs-n41/build.sh FOLDER: builds crates/runtime/assets/resize-hfs-n41 in FOLDER, from
# shaynelegault/resize-hfs's helper for the iPhone 5 (pull request 2, by brkosebay; MIT) and n41.patch. Needs a Mac and ldid.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); out=${1:?usage: build.sh FOLDER}
git clone -q https://github.com/shaynelegault/resize-hfs "$out/resize-hfs"; cd "$out/resize-hfs"
git fetch -q origin pull/2/head; git checkout -q 99c2fe39c094
git apply "$here/n41.patch"; sh device/ios8-n42/build.sh n41
shasum -a 256 device/ios8-n42/.build/resize-hfs-n41

#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-2.1-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(uname -sm)" = "Darwin arm64"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
case "$CARGO_TARGET_DIR" in
  /*) ;;
  *) echo "CARGO_TARGET_DIR must be absolute" >&2; exit 1 ;;
esac
export MACOSX_DEPLOYMENT_TARGET=15.0
export CARGO_BUILD_JOBS=2 CMAKE_BUILD_PARALLEL_LEVEL=2
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-headerpad_max_install_names"
root="$PWD/build/ci/macos"
deps="$root/dependencies"
app="$root/Lamynus.app"
bin="$app/Contents/MacOS"
frameworks="$app/Contents/Frameworks"
resources="$app/Contents/Resources"
mkdir -p "$deps" "$bin" "$frameworks" "$resources"

accuracy_patch="$PWD/tools/patches/occt-8.0.1-offset-d3.patch"
occt="$deps/OCCT-8_0_1"
sdk="$deps/occt-sdk"
open="$deps/opennurbs"
json="$deps/nlohmann-json"
native="$deps/native-exchange"

case "${1:-}" in
  --native-only) exec bash tools/ci/build-native-unix.sh ;;
  --bundle-only) ;;
  "") bash tools/ci/build-native-unix.sh ;;
  *) echo "Usage: $0 [--native-only | --bundle-only]" >&2; exit 2 ;;
esac
cp -P "$sdk"/lib/*.dylib "$frameworks/"

export LAMYNUS_OCCT_SDK="$sdk"
export LAMYNUS_OPENNURBS_INCLUDE="$open"
export LAMYNUS_OPENNURBS_LIB="$(dirname "$(find "$native" -name libopennurbsStatic.a -print -quit)")"
export LAMYNUS_OPENNURBS_ZLIB="$(dirname "$(find "$native" -name libzlib.a -print -quit)")"

# Bundle-only load paths. Rebind dependencies to the paired dylibs in the app.
relocate() {
  local file="$1" prefix="$2" dep id=""
  lipo "$file" -verify_arch arm64
  if [[ "$file" == *.dylib ]]; then
    id="$(otool -D "$file" | tail -n +2)"
    install_name_tool -id "@rpath/${file##*/}" "$file"
  fi
  while IFS= read -r dep; do
    [[ "$dep" != "$id" && "$dep" != "@rpath/${file##*/}" ]] || continue
    case "$dep" in
      /usr/lib/*|/System/Library/*) ;;
      *) test -f "$frameworks/${dep##*/}"
         install_name_tool -change "$dep" "$prefix/${dep##*/}" "$file" ;;
    esac
  done < <(otool -L "$file" | tail -n +2 | sed -E 's/^[[:space:]]+//; s/ \(compatibility version.*$//')
  codesign --force --sign - "$file"
}
while IFS= read -r -d '' lib; do
  relocate "$lib" '@loader_path'
done < <(find "$frameworks" -type f -name '*.dylib' -print0)
cp "$native/lamynus-exchange-native" "$bin/"
relocate "$bin/lamynus-exchange-native" '@loader_path/../Frameworks'
shasum -a 256 "$bin/lamynus-exchange-native" | cut -d ' ' -f 1 > "$resources/lamynus-exchange-native.sha256"
python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-kernel --features isolated-brep-worker \
  --bin lamynus-brep-restore-worker --bin lamynus-native-brep-worker
release="$CARGO_TARGET_DIR/release"
for worker in lamynus-brep-restore-worker lamynus-native-brep-worker; do
  cp "$release/$worker" "$bin/"
  relocate "$bin/$worker" '@loader_path/../Frameworks'
done
export LAMYNUS_BREP_WORKER_SHA256="$(shasum -a 256 "$bin/lamynus-brep-restore-worker" | cut -d ' ' -f 1)"
export LAMYNUS_NATIVE_BREP_WORKER_SHA256="$(shasum -a 256 "$bin/lamynus-native-brep-worker" | cut -d ' ' -f 1)"
python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-app --bin lamynus
cp "$release/lamynus" "$bin/"
relocate "$bin/lamynus" '@loader_path/../Frameworks'

python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-addon-matrix --lib
python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-addons --features native --bin lamynus-addon
addons="$resources/addons"
matrix="$addons/lamynus_matrix"
mkdir -p "$matrix"
ditto addons/matrix/addon "$matrix"
sed 's/@PLATFORM@/macos-arm64/g; s/@ENTRY@/liblamynus_matrix.dylib/g' \
  addons/matrix/addon/lamynus_addon.toml > "$matrix/lamynus_addon.toml"
cp "$release/liblamynus_matrix.dylib" "$matrix/"
relocate "$matrix/liblamynus_matrix.dylib" '@loader_path/../../../Frameworks'
ditto addons/ring_sizes "$addons/ring_sizes"

cp LICENSE THIRD_PARTY_NOTICES.md "$resources/"
ditto Resources/licenses "$resources/licenses"
cp "$occt/LICENSE_LGPL_21.txt" "$occt/OCCT_LGPL_EXCEPTION.txt" "$accuracy_patch" "$resources/"
cp "$occt/src/ModelingData/TKG3d/Geom/Geom_OffsetCurveUtils.pxx" "$resources/"
cp "$json/LICENSE.MIT" "$resources/nlohmann-json-LICENSE.MIT"
find "$open" -maxdepth 1 -iname 'license*' -type f -exec cp {} "$resources/" \;
version="$(python3 -c 'import json; print(json.load(open("release.json"))["version"])')"
python3 - "$app" "$version" <<'PY'
import pathlib, plistlib, struct, sys
app, version = pathlib.Path(sys.argv[1]), sys.argv[2]
# An ic10 entry stores the original 1024 x 1024 PNG without resampling.
png = pathlib.Path("Resources/branding/Lamynus-Gold-Icon.png").read_bytes()
if png[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack_from(">II", png, 16) != (1024, 1024):
    raise ValueError("Invalid Lamynus Gold PNG")
icns = struct.pack(">4sI4sI", b"icns", len(png)+16, b"ic10", len(png)+8) + png
(app / "Contents/Resources/Lamynus.icns").write_bytes(icns)
with (app / "Contents/Info.plist").open("wb") as out:
    plistlib.dump(dict(CFBundleExecutable="lamynus", CFBundleIdentifier="org.lamynus.app",
                      CFBundleName="Lamynus", CFBundleIconFile="Lamynus.icns", CFBundlePackageType="APPL",
                      CFBundleShortVersionString=version.split("-")[0],
                      CFBundleVersion=version.split("-")[0],
                      LSMinimumSystemVersion="15.0", NSHighResolutionCapable=True), out)
PY
# Contents/MacOS must hold executables only. Resources seal the addon and digest data.
for executable in "$bin"/*; do
  lipo "$executable" -verify_arch arm64
done
codesign --force --sign - "$app"
dist="$root/packages"
mkdir "$dist"
zip="$dist/Lamynus-$version-All-in-One-macOS-arm64.zip"
ditto -c -k --keepParent "$app" "$zip"
(cd "$dist"; shasum -a 256 ./*.zip > SHA256SUMS.txt; shasum -a 256 -c SHA256SUMS.txt)
extracted="$root/extracted"
ditto -x -k "$zip" "$extracted"
extracted_app="$extracted/Lamynus.app"
extracted_addons="$extracted_app/Contents/Resources/addons"
codesign --verify --deep --strict "$extracted_app"
codesign --verify --strict "$extracted_addons/lamynus_matrix/liblamynus_matrix.dylib"
python3 tools/ci/smoke_all_in_one.py --app "$extracted_app/Contents/MacOS/lamynus" \
  --addon-tool "$release/lamynus-addon" --system-addons "$extracted_addons"

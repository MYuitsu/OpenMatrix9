#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-2.1-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(uname -sm)" = "Linux x86_64"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
case "$CARGO_TARGET_DIR" in
  /*) ;;
  *) echo "CARGO_TARGET_DIR must be absolute" >&2; exit 1 ;;
esac
export CARGO_BUILD_JOBS=2
root="$PWD/build/ci/linux"
deps="$root/dependencies"
native="$deps/native-exchange"
occt="$deps/OCCT-8_0_1"
app="$root/Lamynus"
lib="$app/lib"
matrix="$app/addons/lamynus_matrix"
dist="$root/packages"
mkdir -p "$lib" "$matrix" "$dist"

export LAMYNUS_OCCT_SDK="$deps/occt-sdk"
export LAMYNUS_OPENNURBS_INCLUDE="$deps/opennurbs"
export LAMYNUS_OPENNURBS_LIB="$(dirname "$(find "$native" -name libopennurbsStatic.a -print -quit)")"
export LAMYNUS_OPENNURBS_ZLIB="$(dirname "$(find "$native" -name libzlib.a -print -quit)")"
cp -P "$LAMYNUS_OCCT_SDK"/lib/*.so* "$lib/"
# winit opens the XKB libraries at runtime, so ldd cannot discover them from lamynus.
for dependency in libxkbcommon-x11-0:libxkbcommon-x11.so.0 \
  libxkbcommon0:libxkbcommon.so.0 libxcb-xkb1:libxcb-xkb.so.1; do
  package="${dependency%%:*}"
  soname="${dependency#*:}"
  path="$(dpkg-query -L "$package" | awk -F/ -v name="$soname" '$NF == name')"
  test -f "$path"
  cp -L "$path" "$lib/$soname"
  cp "/usr/share/doc/$package/copyright" "$app/$package-copyright"
done
while IFS= read -r -d '' library; do
  patchelf --set-rpath '$ORIGIN' "$library"
done < <(find "$lib" -type f -print0)
cp "$native/lamynus-exchange-native" "$app/"
patchelf --set-rpath '$ORIGIN/lib' "$app/lamynus-exchange-native"
sha256sum "$app/lamynus-exchange-native" | cut -d ' ' -f 1 > "$app/lamynus-exchange-native.sha256"

python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-kernel --features isolated-brep-worker \
  --bin lamynus-brep-restore-worker --bin lamynus-native-brep-worker
release="$CARGO_TARGET_DIR/release"
for worker in lamynus-brep-restore-worker lamynus-native-brep-worker; do
  cp "$release/$worker" "$app/"
  patchelf --set-rpath '$ORIGIN/lib' "$app/$worker"
done
export LAMYNUS_BREP_WORKER_SHA256="$(sha256sum "$app/lamynus-brep-restore-worker" | cut -d ' ' -f 1)"
export LAMYNUS_NATIVE_BREP_WORKER_SHA256="$(sha256sum "$app/lamynus-native-brep-worker" | cut -d ' ' -f 1)"
python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-app --bin lamynus
cp "$release/lamynus" "$app/"
patchelf --set-rpath '$ORIGIN/lib' "$app/lamynus"

python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-addon-matrix --lib
python3 tools/cargo_logged.py build --locked --release -j 2 -p lamynus-addons --features native --bin lamynus-addon
cp -a addons/matrix/addon/. "$matrix/"
sed 's/@PLATFORM@/linux-x64/g; s/@ENTRY@/liblamynus_matrix.so/g' \
  addons/matrix/addon/lamynus_addon.toml > "$matrix/lamynus_addon.toml"
cp "$release/liblamynus_matrix.so" "$matrix/"
patchelf --set-rpath '$ORIGIN/../../lib' "$matrix/liblamynus_matrix.so"
cp -a addons/ring_sizes "$app/addons/ring_sizes"

cp LICENSE THIRD_PARTY_NOTICES.md "$app/"
cp Resources/branding/Lamynus-Gold-Icon.png "$app/lamynus.png"
cp -a Resources/licenses "$app/licenses"
cp "$occt/LICENSE_LGPL_21.txt" "$occt/OCCT_LGPL_EXCEPTION.txt" \
  tools/patches/occt-8.0.1-offset-d3.patch \
  "$occt/src/ModelingData/TKG3d/Geom/Geom_OffsetCurveUtils.pxx" "$app/"
cp "$deps/nlohmann-json/LICENSE.MIT" "$app/nlohmann-json-LICENSE.MIT"
find "$LAMYNUS_OPENNURBS_INCLUDE" -maxdepth 1 -iname 'license*' -type f -exec cp {} "$app/" \;

version="$(python3 -c 'import json; print(json.load(open("release.json"))["version"])')"
name="Lamynus-$version-All-in-One-Linux-x64.tar.gz"
tar -czf "$dist/$name" -C "$root" Lamynus
(cd "$dist"; sha256sum "$name" > SHA256SUMS.txt; sha256sum --check SHA256SUMS.txt)
mkdir -p "$root/extracted"
tar -xzf "$dist/$name" -C "$root/extracted"
extracted="$root/extracted/Lamynus"
python3 tools/ci/smoke_all_in_one.py --app "$extracted/lamynus" \
  --addon-tool "$release/lamynus-addon"

#!/usr/bin/env bash
# Install the checkout as a second fcitx5 input method.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
addon=karukan-im/fcitx5/fcitx5-addon
data=${XDG_DATA_HOME:-$HOME/.local/share}/fcitx5
lib=$data/karukan-dev

cargo build -p karukan-fcitx5 --target-dir "$root/target"
mkdir -p "$lib" "$data/addon" "$data/inputmethod"
tmp=$(mktemp -d "$lib/.build.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# Use a distinct ELF dependency name so loading both addons cannot reuse
# the first one's Rust engine. Cargo's Linux cdylib has no SONAME.
ln -s "$root/target/debug/libkarukan_fcitx5.so" "$tmp/libkarukan_fcitx5_dev.so"
flags=(-DKARUKAN_DEVELOPMENT -fvisibility=hidden)
if pkg-config --atleast-version=5.1.9 Fcitx5Core; then
    flags+=(-DFCITX5_HAS_CANDIDATE_SET_COMMENT)
fi
# pkg-config emits compiler and linker arguments as separate words.
"${CXX:-c++}" -std=c++20 -shared -fPIC "${flags[@]}" "$addon/src/karukan.cpp" \
    -L"$tmp" -lkarukan_fcitx5_dev '-Wl,-rpath,$ORIGIN' \
    $(pkg-config --cflags --libs Fcitx5Core xkbcommon) -o "$tmp/karukan-dev.so"

cat > "$tmp/addon.conf" <<CONF
[Addon]
Name=Karukan (Development)
Category=InputMethod
Type=SharedLibrary
Library=$lib/karukan-dev
OnDemand=True
Configurable=True
CONF
sed -e 's/^Name=Karukan$/Name=Karukan (Development)\nName[ja]=Karukan (開発版)/' \
    -e 's/^Label=Karukan$/Label=Karukan Dev/' -e 's/^Addon=karukan$/Addon=karukan-dev/' \
    "$addon/karukan.conf" > "$tmp/inputmethod.conf"

mv -f "$tmp/libkarukan_fcitx5_dev.so" "$tmp/karukan-dev.so" "$lib/"
mv -f "$tmp/addon.conf" "$data/addon/karukan-dev.conf"
mv -f "$tmp/inputmethod.conf" "$data/inputmethod/karukan-dev.conf"

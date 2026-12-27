#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
sparkle="$PWD/target/sparkle-2.11.0"
mkdir -p "$sparkle"
(
  cd "$sparkle"
  if [[ ! -f Sparkle.tar.xz ]]; then
    curl -fsSL --retry 3 -o Sparkle.tar.xz https://github.com/sparkle-project/Sparkle/releases/download/2.11.0/Sparkle-2.11.0.tar.xz
  fi
  echo '34940e60a4f8a0b1c3bcbb8a6ecc15a0708b55d0b667e9a3bfc732df354bb89e  Sparkle.tar.xz' | shasum -a256 -c -
  tar xf Sparkle.tar.xz
)
app="$PWD/target/mac-package/LanguageOS.app"
[[ ! -e "$app" ]] || { echo "Use a clean target/mac-package directory"; exit 1; }
export MACOSX_DEPLOYMENT_TARGET=12.0
mkdir -p target/LanguageOS.iconset
swift packaging/icon.swift
iconutil -c icns -o target/LanguageOS.icns target/LanguageOS.iconset
for arch in arm64 x86_64; do
  target="$arch-apple-darwin"
  if [[ $arch == arm64 ]]; then target=aarch64-apple-darwin; fi
  obj="$PWD/target/updater-$arch.o"
  xcrun clang -arch "$arch" -fobjc-arc -F"$sparkle" -c packaging/updater.m -o "$obj"
  cargo rustc --locked --release --bin languageos --target "$target" -- \
    --cfg los_sparkle -C "link-arg=$obj" -L "framework=$sparkle" \
    -C link-arg=-framework -C link-arg=Sparkle -C link-arg=-Wl,-rpath,@executable_path/../Frameworks
  cp "target/$target/release/languageos" "target/app-$arch"
  cargo build --locked --release --bin languageos --features portable --target "$target"
  if [[ "$target" = "$(rustc -vV | sed -n 's/^host: //p')" ]]; then
    cargo test --locked --release --features portable --bin languageos --target "$target"
  fi
done
mkdir -p "$app/Contents/"{MacOS,Frameworks,Resources}
lipo -create target/app-arm64 target/app-x86_64 -output "$app/Contents/MacOS/LanguageOS"
ditto "$sparkle/Sparkle.framework" "$app/Contents/Frameworks/Sparkle.framework"
cp "$sparkle/LICENSE" "$app/Contents/Resources/Sparkle-LICENSE.txt"
cp LICENSE target/LanguageOS.icns "$app/Contents/Resources/"
cp data/fonts/gentium/OFL.txt "$app/Contents/Resources/Gentium-OFL.txt"
echo "Source (MPL 2.0) https://github.com/markusmoenig/LanguageOS/tree/$(git rev-parse HEAD)" > "$app/Contents/Resources/SOURCE.txt"
plist="$app/Contents/Info.plist"
cp packaging/Info.plist "$plist"
plutil -insert CFBundleVersion -string "$version" "$plist"
plutil -insert CFBundleShortVersionString -string "$version" "$plist"
plutil -insert SUPublicEDKey -string "$(cat packaging/mac-update-key.base64)" "$plist"
plutil -lint "$plist"
for bin in "$app/Contents/MacOS/LanguageOS" "$app/Contents/Frameworks/Sparkle.framework/Sparkle"; do
  architectures=" $(lipo -archs "$bin") "
  [[ "$architectures" == *" arm64 "* && "$architectures" == *" x86_64 "* ]]
done
otool -L "$app/Contents/MacOS/LanguageOS" | grep -F '@rpath/Sparkle.framework/'

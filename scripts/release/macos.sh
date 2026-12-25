#!/usr/bin/env bash
# Baut die Release-Dateien für macOS (Apple Silicon) aus dem letzten Commit:
# Archiv mit den Programmen und Lizenztexten, Archiv mit den SBOMs, Prüfsummen.
# Braucht cargo-about, cargo-cyclonedx, trivy und jq. Ergebnis: target/release-macos/
set -euo pipefail

target=aarch64-apple-darwin
export MACOSX_DEPLOYMENT_TARGET=14.0

repo="$(cd "$(dirname "$0")/../.." && pwd)"
out="$repo/target/release-macos"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [[ -n "$(git -C "$repo" status --porcelain)" ]]; then
    echo "Es gibt nicht committete Änderungen." >&2
    exit 1
fi

git clone --quiet "$repo" "$work/src"
cd "$work/src"
src="$(pwd -P)"
version="$(cargo metadata --locked --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "lm-core").version')"
name="lm-tools-v$version-macos-arm64"
SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)"
export SOURCE_DATE_EPOCH

# Keine Pfade des Baurechners in den Programmen
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
export CARGO_TARGET_DIR="$src/target"
export RUSTFLAGS="--remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$src=/lm-tools"
export CFLAGS="-ffile-prefix-map=$cargo_home=/cargo -ffile-prefix-map=$src=/lm-tools"
export CXXFLAGS="$CFLAGS"
export CARGO_PROFILE_RELEASE_STRIP=symbols
cargo build --quiet --locked --release --workspace --bins --target "$target"

mkdir -p "$work/$name/bin" "$work/$name-sbom"
tools=()
for manifest in crates/*/src/main.rs; do
    tool="$(basename "$(dirname "$(dirname "$manifest")")")"
    tools+=("$tool")
    cp "target/$target/release/$tool" "$work/$name/bin/"
    codesign --force --sign - "$work/$name/bin/$tool" 2>/dev/null
    if LC_ALL=C grep -aqF -e "$HOME" -e "$src" "$work/$name/bin/$tool"; then
        echo "$tool enthält Pfade des Baurechners." >&2
        exit 1
    fi
done
cp LICENSE NOTICE README.md README_de.md CHANGELOG.md CHANGELOG_de.md "$work/$name/"

# Lizenzen: Rust-Bibliotheken, dazu der mitgebaute C- und C++-Code
licenses="$work/$name/THIRD-PARTY-LICENSES.txt"
cargo about generate --locked --workspace --fail --config scripts/release/about.toml \
    --output-file "$licenses" scripts/release/about.hbs
llama="$(cargo metadata --locked --format-version 1 \
    | jq -r '.packages[] | select(.name == "llama-cpp-sys-2").manifest_path | rtrimstr("Cargo.toml")')llama.cpp"
section() { printf '\n%s\n%s\n\n' "$(printf '=%.0s' {1..80})" "$1" >> "$licenses"; }
section "llama.cpp and ggml (https://github.com/ggml-org/llama.cpp)"
cat "$llama/LICENSE" >> "$licenses"
for file in "$llama"/vendor/cpp-httplib/LICENSE "$llama"/vendor/hash/*/LICENSE*; do
    section "${file#"$llama/"} (part of llama.cpp)"
    cat "$file" >> "$licenses"
done
section "JSON for Modern C++ (part of llama.cpp, https://github.com/nlohmann/json)"
{
    grep -m1 'SPDX-FileCopyrightText' "$llama/vendor/nlohmann/json.hpp" | sed 's/.*Text: /Copyright (c) /'
    sed -n '/^Permission is hereby granted/,$p' "$llama/LICENSE"
} >> "$licenses"
section "SQLite (https://www.sqlite.org/copyright.html)"
echo "SQLite is in the public domain." >> "$licenses"

# SBOM je Programm, nur mit den Abhängigkeiten für dieses Ziel
cargo cyclonedx --quiet --format json --spec-version 1.5 --target "$target" --no-build-deps \
    --override-filename sbom
for tool in "${tools[@]}"; do
    base="$work/$name-sbom/$tool-v$version-macos-arm64"
    sed "s#$src#/lm-tools#g" "crates/$tool/sbom.json" | jq . > "$base.cdx.json"
    trivy sbom --quiet --format spdx-json --output "$base.spdx.json" "$base.cdx.json"
    trivy sbom --quiet --severity HIGH,CRITICAL --exit-code 1 "$base.cdx.json" > /dev/null
done
if grep -rqF -e "$HOME" -e "$work" "$work/$name-sbom" "$licenses"; then
    echo "SBOM oder Lizenzen enthalten Pfade des Baurechners." >&2
    exit 1
fi

mkdir -p "$out"
COPYFILE_DISABLE=1 tar -C "$work" --uid 0 --gid 0 --uname root --gname wheel -czf "$out/$name.tar.gz" "$name"
COPYFILE_DISABLE=1 tar -C "$work" --uid 0 --gid 0 --uname root --gname wheel -czf "$out/$name-sbom.tar.gz" "$name-sbom"
cd "$out"
shasum -a 256 "$name.tar.gz" "$name-sbom.tar.gz" > "$name.sha256"
cat "$name.sha256"

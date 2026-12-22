#!/usr/bin/env bash
# Builds the site into `public/`, ready for any static host.
#   ./build.sh         for release
#   ./build.sh --dev   faster to build, bigger and slower to run
set -euo pipefail
cd "$(dirname "$0")"

profile=release
[[ ${1:-} == --dev ]] && profile=dev
folder=$profile
[[ $profile == dev ]] && folder=debug

version=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)
if [[ $(wasm-bindgen --version 2>/dev/null) != "wasm-bindgen $version" ]]; then
    echo "This needs wasm-bindgen $version: cargo install wasm-bindgen-cli --version $version --locked" >&2
    exit 1
fi

# Panic messages carry source paths; leave this computer's home folder out of a public file.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home"
# `build.rs` leaves the filled-in index.html in a folder that only Cargo's messages name.
filled=$(cargo build --lib --target wasm32-unknown-unknown --profile "$profile" --message-format=json-render-diagnostics |
    sed -n 's/^{"reason":"build-script-executed","package_id":"path+file:.*"out_dir":"\([^"]*\)".*/\1/p')/index.html

rm -rf public
mkdir public
cp -R web/. public/
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir public --out-name app \
    "target/wasm32-unknown-unknown/$folder/hack_portfolio.wasm"

# A new build gets new addresses, so browsers never mix an old script with a new wasm.
stamp=$(cat public/app.js public/app_bg.wasm | git hash-object --stdin | cut -c1-12)
sed "s/__VERSION__/$stamp/g" "$filled" > public/index.html
echo "Built public/ ($(du -h public/app_bg.wasm | cut -f1 | tr -d ' ') wasm)"

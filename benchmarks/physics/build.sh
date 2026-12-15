#!/bin/sh
# Uygulamanın Cargo dosyalarını ve derleme dizinini kullanma.
set -eu
cd "$(dirname "$0")"
base="$(cd ../.. && pwd)/.tools/r01"
mkdir -p "$base"
commit=cf16769bb0ede9c45d57d06068ff0689e9702f5c
if [ ! -f "$base/jolt.tar.gz" ]; then
    curl -fLsS --retry 2 "https://codeload.github.com/jrouwe/JoltPhysics/tar.gz/$commit" -o "$base/jolt.tar.gz"
fi
echo "4a6b3fed152fd0fa3d9a855f0e8ed06e74ecd5fa1021ae2e1fc3249c30d769bd  $base/jolt.tar.gz" | shasum -a 256 -c -
mkdir -p "$base/jolt"
tar -xzf "$base/jolt.tar.gz" -C "$base/jolt" --strip-components=1
export PATH="$base/build-tools/bin:$PATH"
cmake -S . -B "$base/cmake" -G Ninja -DCMAKE_BUILD_TYPE=Release -DJOLT_SOURCE="$base/jolt"
cmake --build "$base/cmake" --target trial -j 4
export JOLT_LIB="$base/cmake/lib"
cargo build --release --locked --target-dir "$base/target" -j 4

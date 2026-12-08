#!/bin/sh
# scripts/package.sh [TARGET...]: builds The Little Prince for each target, assembles its app
# folder in dist/littleprince-TARGET and writes its .gzl to dist/. With no target it builds the
# Gizlet OS package, aarch64-unknown-linux-gnu.
#
# Every target needs Python 3.11+: set PYTHON when `python3` is older or missing.
# - aarch64-unknown-linux-gnu (Gizlet OS): zig, the Rust target, and Gizlet runtime 1's
#   libraylib.so. Set GIZLET_RAYLIB_LIB to the folder holding it; gizlet/os builds it with
#   `bazel build --config=r36s //runtime:raylib`.
# - x86_64-pc-windows-msvc: Windows with Visual Studio's C++ tools, CMake and LLVM (libclang),
#   from Git Bash.
# - aarch64-apple-darwin, x86_64-apple-darwin: macOS, CMake and the Rust targets.
# - wasm32-unknown-emscripten: Emscripten 7.0.1 (emsdk_env.sh active) and the Rust target.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
python=${PYTHON:-python3}
target_dir=${CARGO_TARGET_DIR:-target}
[ $# -gt 0 ] || set -- aarch64-unknown-linux-gnu

fail() {
    echo "$1" >&2
    exit 1
}

host=$(uname -s)
for target in "$@"; do
    case "$target" in
        aarch64-unknown-linux-gnu)
            : "${GIZLET_RAYLIB_LIB:?set GIZLET_RAYLIB_LIB to the folder holding runtime 1 libraylib.so}"
            [ -f "$GIZLET_RAYLIB_LIB/libraylib.so" ] || fail "no libraylib.so in $GIZLET_RAYLIB_LIB"
            ;;
        x86_64-pc-windows-msvc)
            case "$host" in
                MINGW* | MSYS* | CYGWIN*) ;;
                *) fail "$target packages build only on Windows; CI builds them on windows-2025" ;;
            esac
            ;;
        aarch64-apple-darwin | x86_64-apple-darwin)
            [ "$host" = Darwin ] || fail "$target packages build only on macOS"
            ;;
        wasm32-unknown-emscripten)
            : "${EMSDK:?Activate Emscripten 7.0.1 with emsdk_env.sh first}"
            ;;
        *) fail "gizlet.toml declares no package for $target" ;;
    esac
done

version=$("$python" -c 'import tomllib; print(tomllib.load(open("gizlet.toml", "rb"))["version"], end="")')

for target in "$@"; do
    out=dist/littleprince-$target
    if [ "$target" = wasm32-unknown-emscripten ]; then
        GIZLET_APP_VERSION="$version" bash scripts/web.sh
        rm -rf "$out"
        mkdir -p "$out"
        cp -R dist/web/. "$out/"
        "$python" scripts/pack.py "$out" "$target"
        continue
    fi
    exe=littleprince
    if [ "$target" = aarch64-unknown-linux-gnu ]; then
        # bindgen reads raylib.h for the device: give it zig's glibc headers.
        zig_lib=$(zig env | sed -n -e 's/.*\.lib_dir = "\(.*\)".*/\1/p' -e 's/.*"lib_dir": *"\([^"]*\)".*/\1/p')
        inc=$zig_lib/libc/include
        [ -d "$inc/generic-glibc" ] || fail "zig's glibc headers are missing under $inc"
        CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$root/scripts/zig-cc" \
            CC_aarch64_unknown_linux_gnu="$root/scripts/zig-cc" \
            BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem $inc/aarch64-linux-gnu -isystem $inc/generic-glibc -isystem $inc/any-linux-any" \
            GIZLET_APP_VERSION="$version" \
            cargo build --release --locked --target "$target" --features gizlet-os
    else
        case "$target" in *-windows-*) exe=littleprince.exe ;; esac
        GIZLET_APP_VERSION="$version" cargo build --release --locked --target "$target"
    fi

    rm -rf "$out"
    mkdir -p "$out/bin" "$out/licenses" "$out/assets/hero" "$out/assets/npc"
    cp "$target_dir/$target/release/$exe" "$out/bin/$exe"
    cp LICENSE "$out/licenses/littleprince-MIT.txt"
    cp ASSETS.md "$out/licenses/assets.md"
    cp assets/hero/little-prince.glb "$out/assets/hero/"
    cp assets/hero/LICENSE.txt "$out/licenses/little-prince-model-CC0.txt"
    cp assets/npc/lamplighter.glb assets/npc/fox.glb "$out/assets/npc/"
    cp assets/npc/LICENSE.txt "$out/licenses/lamplighter-and-fox-models-CC0.txt"
    cp assets/fonts/Inter-OFL.txt "$out/licenses/inter-OFL.txt"
    cp assets/fonts/ttf-parser-MIT.txt "$out/licenses/"
    cp assets/fonts/SpaceGrotesk-OFL.txt "$out/licenses/space-grotesk-OFL.txt"
    cp assets/fonts/DroidSansFallback-LICENSE.txt "$out/licenses/droid-sans-fallback-Apache-2.0.txt"
    "$python" scripts/pack.py "$out" "$target"
done

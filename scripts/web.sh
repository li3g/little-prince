#!/usr/bin/env bash
set -euo pipefail
: "${EMSDK:?Activate Emscripten 7.0.1 with emsdk_env.sh first}"
target=wasm32-unknown-emscripten
python=${PYTHON:-python3}
sysroot="$EMSDK/upstream/emscripten/cache/sysroot"
export CMAKE_TOOLCHAIN_FILE_wasm32_unknown_emscripten="$EMSDK/upstream/emscripten/cmake/Modules/Platform/Emscripten.cmake"
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$sysroot"
export EMCC_CFLAGS="-sUSE_GLFW=3"
mkdir -p dist/web
# The controls come from gizlet-input on the page, through gizlet-device-input's emscripten library.
device_input=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "$python" -c \
  'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')
device_input=$(dirname "$device_input")
rayui=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "$python" -c \
  'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "rayui"))')
rayui=$(dirname "$rayui")
target_dir=${CARGO_TARGET_DIR:-target}
cargo rustc --release --locked --target "$target" --bin littleprince -- \
  -C link-arg=--js-library -C "link-arg=$PWD/web/saves.js" \
  -C link-arg=--js-library -C "link-arg=$device_input/web/src/emscripten.js" \
  -C link-arg=-sASYNCIFY -C link-arg=-sASYNCIFY_STACK_SIZE=131072 \
  -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sSTACK_SIZE=4194304 \
  -C link-arg=-sGL_ENABLE_GET_PROC_ADDRESS=1 -C link-arg=-sUSE_GLFW=3 \
  -C link-arg=--preload-file -C link-arg=assets/hero/little-prince.glb@/assets/hero/little-prince.glb \
  -C link-arg=--preload-file -C link-arg=assets/npc/lamplighter.glb@/assets/npc/lamplighter.glb \
  -C link-arg=--preload-file -C link-arg=assets/npc/fox.glb@/assets/npc/fox.glb
cp "$target_dir/$target/release/littleprince.js" "$target_dir/$target/release/littleprince.wasm" dist/web/
data_file=$(find "$target_dir/$target/release" -name '*.data' -print -quit)
[ -n "$data_file" ] || { echo "missing preloaded .data bundle under $target_dir/$target/release" >&2; exit 1; }
cp "$(dirname "$data_file")/"*.data dist/web/
cp web/player.js web/handheld.js web/handheld.css dist/web/
# The page loads gizlet-input from /sdk/input/1.js on the host serving it (gizlet.io or a mirror,
# which serve the game under /play/github.com/<owner>/<repo>/<tag>/, or a test server). A site without /sdk/, such as GitHub Pages, sets
# GIZLET_INPUT_URL=https://gizlet.io/sdk/input/1.js.
sed "s|\"/sdk/input/1.js\"|\"${GIZLET_INPUT_URL:-/sdk/input/1.js}\"|" web/index.html > dist/web/index.html
mkdir -p dist/web/licenses
cp LICENSE dist/web/licenses/littleprince-MIT.txt
cp ASSETS.md dist/web/licenses/assets.md
cp assets/hero/LICENSE.txt dist/web/licenses/little-prince-model-CC0.txt
cp assets/npc/LICENSE.txt dist/web/licenses/lamplighter-and-fox-models-CC0.txt
cp assets/fonts/Inter-OFL.txt dist/web/licenses/inter-OFL.txt
cp assets/fonts/ttf-parser-MIT.txt dist/web/licenses/
cp assets/fonts/SpaceGrotesk-OFL.txt dist/web/licenses/space-grotesk-OFL.txt
cp assets/fonts/DroidSansFallback-LICENSE.txt dist/web/licenses/droid-sans-fallback-Apache-2.0.txt
cp "$rayui/LICENSE" dist/web/licenses/rayui-MIT.txt
cp "$device_input/LICENSE" dist/web/licenses/gizlet-device-input-MIT.txt

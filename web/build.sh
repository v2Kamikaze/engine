#!/usr/bin/env bash
# Compila o simulador para a web (WebAssembly, alvo wasm32-unknown-emscripten) e monta `web/dist/`.
# Precisa do Emscripten (emsdk) e do alvo do Rust: `rustup target add wasm32-unknown-emscripten`.
# Uso: web/build.sh   (EMSDK_ENV aponta para o emsdk_env.sh, se não estiver em ~/.local/emsdk)
set -euo pipefail
cd "$(dirname "$0")/.."

source "${EMSDK_ENV:-$HOME/.local/emsdk/emsdk_env.sh}" > /dev/null
SYSROOT="$EMSDK/upstream/emscripten/cache/sysroot"

# o raylib-sys exige estas flags do emcc e precisa dos headers do Emscripten para gerar os bindings
export EMCC_CFLAGS="-O3 -sUSE_GLFW=3 -sASSERTIONS=1 -sWASM=1 -sASYNCIFY -sGL_ENABLE_GET_PROC_ADDRESS=1"
export BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$SYSROOT -isystem $SYSROOT/include"
# os assets são empacotados (ficam em /assets no sistema de arquivos do navegador)
export RUSTFLAGS="-C link-arg=--preload-file=assets -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sSTACK_SIZE=5242880"

cargo build --release --target wasm32-unknown-emscripten --bin engine

OUT=target/wasm32-unknown-emscripten/release
rm -rf web/dist && mkdir -p web/dist
cp web/index.html web/favicon.svg web/favicon.png web/dist/
cp "$OUT"/engine.js "$OUT"/engine.wasm web/dist/
# os assets empacotados: o emcc gera o engine.data em outra pasta do build (o mais recente)
DATA=$(find target/wasm32-unknown-emscripten -name engine.data -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2)
cp "$DATA" web/dist/engine.data
echo "pronto: web/dist ($(du -sh web/dist | cut -f1))"

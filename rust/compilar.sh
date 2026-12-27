#!/bin/sh
# Compila o jogo e copia o .wasm para a pasta servida ao navegador.
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/jogo_zumbis.wasm ../web/jogo.wasm
wc -c ../web/jogo.wasm

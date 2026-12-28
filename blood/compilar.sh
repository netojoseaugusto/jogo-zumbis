#!/bin/sh
# Compila a versão em Blood e deixa o .wasm na pasta servida ao navegador.
set -e
cd "$(dirname "$0")"
# Sem SIMD, como Rust e C, para a comparação ser justa. Para ligar: BLOOD_CPU= blood/compilar.sh
BLOOD_CPU="${BLOOD_CPU-no-simd128}" blood build zumbis --emit cdylib --target wasm32-unknown-unknown -o ../web/jogo-blood.wasm
wc -c ../web/jogo-blood.wasm

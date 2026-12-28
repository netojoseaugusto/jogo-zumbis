#!/bin/sh
# Compila a versão em Blood e deixa o .wasm na pasta servida ao navegador.
set -e
cd "$(dirname "$0")"
blood build zumbis --emit cdylib --target wasm32-unknown-unknown -o ../web/jogo-blood.wasm
wc -c ../web/jogo-blood.wasm

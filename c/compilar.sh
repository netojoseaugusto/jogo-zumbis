#!/bin/sh
# Compila a versão em C e deixa o .wasm na pasta servida ao navegador.
# Opções extras vão para o Clang: c/compilar.sh -msimd128
set -e
cd "$(dirname "$0")"
saida="${SAIDA:-../web/jogo-c.wasm}"
# Bulk memory, sign-ext e nontrapping-fptoint são padrão em Rust; aqui, são ligados
# à mão para as duas versões usarem as mesmas instruções.
"${CC:-clang}" --target=wasm32-unknown-unknown -std=c11 -O3 -flto \
    -ffreestanding -nostdlib -ffp-contract=off \
    -mbulk-memory -msign-ext -mnontrapping-fptoint \
    -Wall -Wextra -Wconversion \
    -Wl,--no-entry -Wl,--stack-first -Wl,--lto-O3 -Wl,--strip-all \
    "$@" src/*.c -o "$saida"
wc -c "$saida"

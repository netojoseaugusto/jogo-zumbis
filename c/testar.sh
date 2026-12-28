#!/bin/sh
# Compila e roda os testes nativos. Um argumento roda só os testes com esse texto
# no nome: c/testar.sh grade
set -e
cd "$(dirname "$0")"
mkdir -p build
"${CC:-cc}" -std=c11 -O2 -g -ffp-contract=off -Wall -Wextra \
    -fsanitize=address,undefined -fno-sanitize-recover=all \
    src/simulacao.c src/grade.c src/desenho.c src/visual.c tests/testes.c -lm -o build/testes
build/testes "$@"

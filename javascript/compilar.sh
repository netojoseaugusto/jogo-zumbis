#!/bin/sh
# Não há o que compilar: só copia os módulos para a pasta servida ao navegador.
set -e
cd "$(dirname "$0")"
rm -rf ../web/javascript
mkdir ../web/javascript
cp src/*.js ../web/javascript/
cat ../web/javascript/*.js | wc -c

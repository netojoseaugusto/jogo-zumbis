#!/bin/sh
# Monta o site completo em build/site: a página desta pasta e o jogo em jogo/.
# ENDERECO é o endereço público, usado na prévia do link nas redes sociais.
set -eu
cd "$(dirname "$0")/.."
ENDERECO="${ENDERECO:-https://netojoseaugusto.github.io/jogo-zumbis}"
rm -rf build/site
mkdir -p build/site/jogo
cp site/*.mp4 site/*.jpg build/site/
cp -R web/. build/site/jogo/
sed "s|__ENDERECO__|${ENDERECO%/}|g" site/index.html > build/site/index.html
echo "Pronto: build/site"
